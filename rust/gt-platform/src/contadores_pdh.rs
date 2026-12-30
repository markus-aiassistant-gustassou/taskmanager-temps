//! Contadores de desempenho do Windows (PDH) em uma unica consulta.

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::hawk::winapi::para_wide;
use crate::registro::ChaveRegistro;

type Handle = *mut c_void;

const FORMATO_DOUBLE: u32 = 0x0000_0200;
const PDH_MORE_DATA: u32 = 0x8000_07D2;
const INTERVALO_EXPANSAO: Duration = Duration::from_secs(5);

#[repr(C)]
struct ValorFormatado {
    status: u32,
    _reservado: u32,
    valor: f64,
}

#[link(name = "pdh")]
unsafe extern "system" {
    fn PdhOpenQueryW(fonte: *const u16, reservado: usize, consulta: *mut Handle) -> u32;
    fn PdhAddEnglishCounterW(
        consulta: Handle,
        caminho: *const u16,
        reservado: usize,
        contador: *mut Handle,
    ) -> u32;
    fn PdhCollectQueryData(consulta: Handle) -> u32;
    fn PdhGetFormattedCounterValue(
        contador: Handle,
        formato: u32,
        tipo_retornado: *mut u32,
        valor: *mut ValorFormatado,
    ) -> u32;
    fn PdhEnumObjectItemsW(
        fonte_dados: *const u16,
        maquina: *const u16,
        objeto: *const u16,
        contadores: *mut u16,
        tamanho_contadores: *mut u32,
        instancias: *mut u16,
        tamanho_instancias: *mut u32,
        nivel_detalhe: u32,
        flags: u32,
    ) -> u32;
    fn PdhRemoveCounter(contador: Handle) -> u32;
    fn PdhCloseQuery(consulta: Handle) -> u32;
}

/// Consulta PDH com contadores por categoria, contador e instancia.
pub struct ContadoresPdh {
    consulta: Handle,
    desejados: Vec<(String, String)>,
    contadores: HashMap<String, Handle>,
    instancias: HashMap<String, HashSet<String>>,
    ultima_expansao: HashMap<String, Instant>,
    pub disponivel: bool,
}

// SAFETY: os handles PDH so sao usados pela thread dona do amostrador;
// mover a consulta entre threads nao cria acesso concorrente ao mesmo handle.
unsafe impl Send for ContadoresPdh {}

impl ContadoresPdh {
    /// Abre a consulta PDH vazia.
    pub fn new() -> Self {
        let mut consulta: Handle = std::ptr::null_mut();
        // SAFETY: fonte nula usa a maquina local e `consulta` aponta para a
        // variavel que recebe o handle; nao ha dado reservado do chamador.
        let retorno = unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut consulta) };
        Self {
            consulta,
            desejados: Vec::new(),
            contadores: HashMap::new(),
            instancias: HashMap::new(),
            ultima_expansao: HashMap::new(),
            disponivel: retorno == 0 && !consulta.is_null(),
        }
    }

    /// Registra um par categoria e contador para a proxima coleta.
    pub fn registrar(&mut self, categoria: &str, contador: &str) {
        let par = (categoria.to_string(), contador.to_string());
        if !self.desejados.contains(&par) {
            self.desejados.push(par);
        }
    }

    /// Expande instancias quando preciso e coleta todos os contadores.
    pub fn coletar(&mut self) -> bool {
        if !self.disponivel {
            return false;
        }
        self.atualizar_instancias_se_preciso();
        // SAFETY: a consulta esta aberta e nao e usada por outra thread.
        let retorno = unsafe { PdhCollectQueryData(self.consulta) };
        retorno == 0
    }

    /// Instancias conhecidas da categoria na ultima expansao.
    pub fn instancias(&self, categoria: &str) -> Vec<String> {
        match self.instancias.get(categoria) {
            Some(conjunto) => {
                let mut lista: Vec<String> = conjunto.iter().cloned().collect();
                lista.sort();
                lista
            }
            None => Vec::new(),
        }
    }

    /// Le o valor formatado de um contador, ou zero quando nao existe.
    pub fn ler(&self, categoria: &str, contador: &str, instancia: &str) -> f64 {
        let chave = format!("{categoria}|{contador}|{instancia}");
        let Some(handle) = self.contadores.get(&chave) else {
            return 0.0;
        };
        let mut tipo_retornado: u32 = 0;
        let mut valor = ValorFormatado {
            status: 0,
            _reservado: 0,
            valor: 0.0,
        };
        // SAFETY: o handle veio de PdhAddEnglishCounterW desta consulta e
        // os ponteiros de saida apontam para variaveis locais validas.
        let retorno = unsafe {
            PdhGetFormattedCounterValue(
                *handle,
                FORMATO_DOUBLE,
                &mut tipo_retornado,
                &mut valor,
            )
        };
        if retorno != 0 || valor.status != 0 || !valor.valor.is_finite() {
            return 0.0;
        }
        valor.valor
    }

    /// PID de um nome de instancia de GPU (`pid_1234_luid_...`).
    pub fn tentar_pid(instancia: &str) -> Option<u32> {
        let resto = instancia.strip_prefix("pid_")?;
        let fim = resto.find('_')?;
        if fim == 0 {
            return None;
        }
        resto[..fim].parse::<u32>().ok()
    }

    /// Atualiza o conjunto de instancias e os contadores de cada categoria.
    fn atualizar_instancias_se_preciso(&mut self) {
        let mut categorias: Vec<String> = Vec::new();
        for (categoria, _) in &self.desejados {
            if !categorias.contains(categoria) {
                categorias.push(categoria.clone());
            }
        }

        for categoria in categorias {
            let precisa = !self.instancias.contains_key(&categoria)
                || self
                    .ultima_expansao
                    .get(&categoria)
                    .is_some_and(|quando| quando.elapsed() >= INTERVALO_EXPANSAO);
            if !precisa {
                continue;
            }

            let nomes = enumerar_instancias(&categoria);
            self.ultima_expansao.insert(categoria.clone(), Instant::now());
            let novo_conjunto: HashSet<String> = nomes.iter().cloned().collect();

            if let Some(atual) = self.instancias.get(&categoria) {
                if *atual == novo_conjunto {
                    continue;
                }
            }

            let remover: Vec<String> = self
                .contadores
                .keys()
                .filter(|chave| {
                    let mut partes = chave.splitn(3, '|');
                    let cat_par = partes.next().unwrap_or("");
                    let _contador = partes.next();
                    let inst_par = partes.next().unwrap_or("");
                    cat_par == categoria && !novo_conjunto.contains(inst_par)
                })
                .cloned()
                .collect();
            for chave in remover {
                if let Some(handle) = self.contadores.remove(&chave) {
                    // SAFETY: handle criado por esta consulta e ainda aberto.
                    unsafe {
                        PdhRemoveCounter(handle);
                    }
                }
            }

            for (cat_par, contador) in self.desejados.clone() {
                if cat_par != categoria {
                    continue;
                }
                for instancia in &nomes {
                    let chave = format!("{categoria}|{contador}|{instancia}");
                    if self.contadores.contains_key(&chave) {
                        continue;
                    }
                    let caminho = format!("\\{categoria}({instancia})\\{contador}");
                    let caminho_wide = para_wide(&caminho);
                    let mut handle: Handle = std::ptr::null_mut();
                    // SAFETY: a consulta esta aberta e o caminho termina em zero.
                    let retorno = unsafe {
                        PdhAddEnglishCounterW(
                            self.consulta,
                            caminho_wide.as_ptr(),
                            0,
                            &mut handle,
                        )
                    };
                    if retorno == 0 && !handle.is_null() {
                        self.contadores.insert(chave, handle);
                    }
                }
            }

            self.instancias.insert(categoria, novo_conjunto);
        }
    }

    /// Fecha a consulta uma unica vez.
    pub fn fechar(&mut self) {
        if !self.consulta.is_null() {
            // SAFETY: a consulta foi aberta por PdhOpenQueryW e nao sera reusada.
            unsafe {
                PdhCloseQuery(self.consulta);
            }
            self.consulta = std::ptr::null_mut();
        }
        self.disponivel = false;
        self.contadores.clear();
    }
}

impl Default for ContadoresPdh {
    /// Consulta PDH nova, como `new`.
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ContadoresPdh {
    /// Fecha a consulta ao descartar o amostrador.
    fn drop(&mut self) {
        self.fechar();
    }
}

/// Enumera as instancias de uma categoria com `PdhEnumObjectItemsW`.
fn enumerar_instancias(categoria: &str) -> Vec<String> {
    // O PDH enumera pelo nome localizado do objeto; o caminho dos
    // contadores usa o nome ingles por meio de PdhAddEnglishCounterW.
    let categoria_wide = para_wide(&nome_objeto_localizado(categoria));
    let mut tamanho_contadores: u32 = 0;
    let mut tamanho_instancias: u32 = 0;
    // SAFETY: buffer nulo com tamanho zero apenas consulta o tamanho necessario.
    let _ = unsafe {
        PdhEnumObjectItemsW(
            std::ptr::null(),
            std::ptr::null(),
            categoria_wide.as_ptr(),
            std::ptr::null_mut(),
            &mut tamanho_contadores,
            std::ptr::null_mut(),
            &mut tamanho_instancias,
            400,
            0,
        )
    };
    if tamanho_instancias == 0 {
        return Vec::new();
    }
    for _tentativa in 0..2 {
        let mut contadores = vec![0u16; (tamanho_contadores.max(1)) as usize];
        let mut instancias = vec![0u16; tamanho_instancias as usize];
        let mut tamanho_contadores_atual = contadores.len() as u32;
        let mut tamanho_instancias_atual = instancias.len() as u32;
        // SAFETY: os buffers tem os tamanhos declarados nos ponteiros.
        let retorno = unsafe {
            PdhEnumObjectItemsW(
                std::ptr::null(),
                std::ptr::null(),
                categoria_wide.as_ptr(),
                contadores.as_mut_ptr(),
                &mut tamanho_contadores_atual,
                instancias.as_mut_ptr(),
                &mut tamanho_instancias_atual,
                400,
                0,
            )
        };
        if retorno == PDH_MORE_DATA {
            tamanho_contadores = tamanho_contadores_atual;
            tamanho_instancias = tamanho_instancias_atual;
            continue;
        }
        if retorno != 0 {
            return Vec::new();
        }
        return dividir_multi_string(&instancias);
    }
    Vec::new()
}

/// Traduz o nome ingles de um objeto de desempenho para o nome localizado
/// do Windows, consultando as tabelas do Perflib uma unica vez.
fn nome_objeto_localizado(ingles: &str) -> String {
    static MAPA: OnceLock<HashMap<String, String>> = OnceLock::new();
    let mapa = MAPA.get_or_init(|| {
        let mut resultado: HashMap<String, String> = HashMap::new();
        let ingles_tabela = ChaveRegistro::abrir(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\009",
        )
        .and_then(|chave| chave.multi_string("Counter"))
        .unwrap_or_default();
        let local_tabela = ChaveRegistro::abrir(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\CurrentLanguage",
        )
        .and_then(|chave| chave.multi_string("Counter"))
        .unwrap_or_default();
        let mut por_indice: HashMap<&str, &str> = HashMap::new();
        for par in local_tabela.chunks_exact(2) {
            por_indice.insert(par[0].as_str(), par[1].as_str());
        }
        for par in ingles_tabela.chunks_exact(2) {
            if let Some(localizado) = por_indice.get(par[0].as_str()) {
                resultado
                    .entry(par[1].to_lowercase())
                    .or_insert_with(|| (*localizado).to_string());
            }
        }
        resultado
    });
    mapa.get(&ingles.to_lowercase())
        .cloned()
        .unwrap_or_else(|| ingles.to_string())
}

/// Divide uma cadeia multipla terminada em zero duplo em textos.
fn dividir_multi_string(buffer: &[u16]) -> Vec<String> {
    let mut nomes: Vec<String> = Vec::new();
    let mut inicio = 0usize;
    for fim in 0..buffer.len() {
        if buffer[fim] == 0 {
            if fim > inicio {
                nomes.push(String::from_utf16_lossy(&buffer[inicio..fim]));
            } else if inicio > 0 {
                break;
            }
            inicio = fim + 1;
        }
    }
    nomes
}

#[cfg(test)]
mod test {
    use super::ContadoresPdh;

    // Nome de instancia de GPU com PID e sem PID segue o C#.
    #[test]
    fn tenta_pid_da_instancia() {
        assert_eq!(
            ContadoresPdh::tentar_pid("pid_1234_luid_0_0x1_engtype_3D"),
            Some(1234)
        );
        assert_eq!(ContadoresPdh::tentar_pid("1234"), None);
        assert_eq!(ContadoresPdh::tentar_pid("pid__x"), None);
        assert_eq!(ContadoresPdh::tentar_pid(""), None);
    }
}
