//! Contadores de desempenho do Windows (PDH) lidos em bloco.
//!
//! Cada par categoria e contador entra com um curinga de instancia e a leitura
//! traz todas as instancias de uma vez. Isso evita enumerar objetos, traduzir
//! nomes pelo registro e criar um contador para cada instancia.

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;

use crate::hawk::winapi::para_wide;

type Handle = *mut c_void;

const FORMATO_DOUBLE: u32 = 0x0000_0200;
const PDH_MORE_DATA: u32 = 0x8000_07D2;

#[repr(C)]
struct ValorFormatado {
    status: u32,
    _reservado: u32,
    valor: f64,
}

#[repr(C)]
struct ItemValor {
    nome: *mut u16,
    valor: ValorFormatado,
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
    fn PdhGetFormattedCounterArrayW(
        contador: Handle,
        formato: u32,
        tamanho_buffer: *mut u32,
        itens: *mut u32,
        buffer: *mut c_void,
    ) -> u32;
    fn PdhCloseQuery(consulta: Handle) -> u32;
}

/// Copia um nome de instancia terminado em zero vindo do buffer do PDH.
///
/// # Safety
///
/// `ponteiro` precisa apontar para uma cadeia UTF-16 terminada em zero viva
/// durante a leitura.
unsafe fn ler_nome(ponteiro: *const u16) -> String {
    let mut unidades: Vec<u16> = Vec::new();
    for posicao in 0..1024 {
        // SAFETY: o chamador garante que a cadeia existe na memoria.
        let unidade = unsafe { *ponteiro.add(posicao) };
        if unidade == 0 {
            break;
        }
        unidades.push(unidade);
    }
    String::from_utf16_lossy(&unidades)
}

/// Consulta PDH com todos os contadores lidos em bloco.
pub struct ContadoresPdh {
    consulta: Handle,
    desejados: Vec<(String, String)>,
    contadores: HashMap<String, Handle>,
    falhos: HashSet<String>,
    valores: HashMap<String, HashMap<String, f64>>,
    instancias: HashMap<String, Vec<String>>,
    /// Verdadeiro quando a consulta abriu.
    pub disponivel: bool,
}

// SAFETY: os handles PDH so sao usados pela thread dona do amostrador;
// mover a consulta entre threads nao cria acesso concorrente ao mesmo handle.
unsafe impl Send for ContadoresPdh {}

impl ContadoresPdh {
    /// Abre a consulta vazia.
    pub fn new() -> Self {
        let mut consulta: Handle = std::ptr::null_mut();
        // SAFETY: fonte nula usa a maquina local e a consulta sai pela variavel.
        let retorno = unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut consulta) };
        Self {
            consulta,
            desejados: Vec::new(),
            contadores: HashMap::new(),
            falhos: HashSet::new(),
            valores: HashMap::new(),
            instancias: HashMap::new(),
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

    /// Registra no PDH um contador ainda nao tentado e guarda o handle.
    /// Devolve verdadeiro quando um contador novo foi acrescentado.
    fn preparar_contador(&mut self, categoria: &str, contador: &str) -> bool {
        if !self.disponivel {
            return false;
        }
        let chave = format!("{categoria}|{contador}");
        if self.contadores.contains_key(&chave) || self.falhos.contains(&chave) {
            return false;
        }
        let caminho = format!("\\{categoria}(*)\\{contador}");
        let caminho_wide = para_wide(&caminho);
        let mut handle: Handle = std::ptr::null_mut();
        // SAFETY: a consulta esta aberta e o caminho termina em zero.
        let retorno = unsafe {
            PdhAddEnglishCounterW(self.consulta, caminho_wide.as_ptr(), 0, &mut handle)
        };
        if retorno == 0 && !handle.is_null() {
            self.contadores.insert(chave, handle);
            true
        } else {
            self.falhos.insert(chave);
            false
        }
    }

    /// Coleta todos os contadores e atualiza os valores por instancia.
    pub fn coletar(&mut self) -> bool {
        if !self.disponivel {
            return false;
        }
        let desejados = self.desejados.clone();
        let mut adicionou = false;
        for (categoria, contador) in &desejados {
            adicionou |= self.preparar_contador(categoria, contador);
        }
        if self.contadores.is_empty() {
            return false;
        }
        if adicionou {
            // A primeira coleta depois de registrar so cria o contexto das
            // instancias; a leitura em bloco precisa de uma coleta seguinte.
            // SAFETY: a consulta esta aberta e nao e usada por outra thread.
            let _ = unsafe { PdhCollectQueryData(self.consulta) };
        }
        // SAFETY: a consulta esta aberta e nao e usada por outra thread.
        let retorno = unsafe { PdhCollectQueryData(self.consulta) };
        if retorno != 0 {
            return false;
        }
        let mut novos_valores: HashMap<String, HashMap<String, f64>> = HashMap::new();
        let mut por_categoria: HashMap<String, Vec<String>> = HashMap::new();
        for (chave, handle) in &self.contadores {
            let categoria = chave.split_once('|').map_or("", |(antes, _)| antes);
            let itens = self.ler_em_bloco(*handle);
            let mut mapa: HashMap<String, f64> = HashMap::with_capacity(itens.len());
            let nomes = por_categoria.entry(categoria.to_string()).or_default();
            for (nome, valor) in itens {
                nomes.push(nome.clone());
                mapa.insert(nome, if adicionou { 0.0 } else { valor });
            }
            novos_valores.insert(chave.clone(), mapa);
        }
        for nomes in por_categoria.values_mut() {
            nomes.sort();
            nomes.dedup();
        }
        self.valores = novos_valores;
        self.instancias = por_categoria;
        true
    }

    /// Instancias conhecidas da categoria na ultima coleta.
    pub fn instancias(&self, categoria: &str) -> Vec<String> {
        self.instancias.get(categoria).cloned().unwrap_or_default()
    }

    /// Le o valor formatado de um contador, ou zero quando nao existe.
    pub fn ler(&self, categoria: &str, contador: &str, instancia: &str) -> f64 {
        let chave = format!("{categoria}|{contador}");
        self.valores
            .get(&chave)
            .and_then(|mapa| mapa.get(instancia))
            .copied()
            .unwrap_or(0.0)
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

    /// Le todas as instancias de um contador em uma chamada ao PDH.
    fn ler_em_bloco(&self, handle: Handle) -> Vec<(String, f64)> {
        let mut resultado: Vec<(String, f64)> = Vec::new();
        let mut tamanho: u32 = 0;
        let mut quantidade: u32 = 0;
        // SAFETY: buffer nulo mede o tamanho necessario e a quantidade de itens.
        let retorno = unsafe {
            PdhGetFormattedCounterArrayW(
                handle,
                FORMATO_DOUBLE,
                &mut tamanho,
                &mut quantidade,
                std::ptr::null_mut(),
            )
        };
        if tamanho == 0 || quantidade == 0 || (retorno != 0 && retorno != PDH_MORE_DATA) {
            return resultado;
        }
        for _tentativa in 0..2 {
            let palavras = (tamanho as usize).div_ceil(8);
            let mut buffer: Vec<u64> = vec![0; palavras];
            let mut tamanho_real = tamanho;
            let mut quantidade_real = quantidade;
            // SAFETY: o buffer tem espaco para o tamanho medido acima e fica
            // vivo durante a leitura dos itens.
            let retorno = unsafe {
                PdhGetFormattedCounterArrayW(
                    handle,
                    FORMATO_DOUBLE,
                    &mut tamanho_real,
                    &mut quantidade_real,
                    buffer.as_mut_ptr().cast::<c_void>(),
                )
            };
            if retorno == PDH_MORE_DATA {
                tamanho = tamanho_real;
                quantidade = quantidade_real.max(quantidade);
                continue;
            }
            if retorno != 0 {
                return resultado;
            }
            let bytes_disponiveis = buffer.len().saturating_mul(8);
            let bytes_itens = (quantidade_real as usize)
                .saturating_mul(std::mem::size_of::<ItemValor>());
            if bytes_itens > bytes_disponiveis {
                return resultado;
            }
            let base = buffer.as_ptr().cast::<ItemValor>();
            for indice in 0..quantidade_real as usize {
                // SAFETY: o indice cabe no buffer conferido acima.
                let item = unsafe { &*base.add(indice) };
                if item.nome.is_null() {
                    continue;
                }
                // SAFETY: o nome aponta para dentro do buffer da chamada do PDH,
                // ainda vivo enquanto o buffer nao e liberado.
                let nome = unsafe { ler_nome(item.nome) };
                if !nome.is_empty() {
                    let valor = if item.valor.status == 0 && item.valor.valor.is_finite() {
                        item.valor.valor
                    } else {
                        0.0
                    };
                    resultado.push((nome, valor));
                }
            }
            return resultado;
        }
        resultado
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
        self.valores.clear();
        self.instancias.clear();
    }
}

impl Default for ContadoresPdh {
    /// Consulta nova, como `new`.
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

    // A consulta em bloco abre, coleta e le contadores reais sem entrar em panico.
    #[test]
    fn consulta_em_bloco_abre_e_coleta() {
        let mut pdh = ContadoresPdh::new();
        assert!(pdh.disponivel);
        pdh.registrar("Processor", "% Processor Time");
        pdh.registrar("GPU Engine", "Utilization Percentage");
        let _ = pdh.coletar();
        let _ = pdh.instancias("Processor");
        let _ = pdh.ler("Processor", "% Processor Time", "_Total");
        let _ = pdh.ler("GPU Engine", "Utilization Percentage", "inexistente");
    }
}
