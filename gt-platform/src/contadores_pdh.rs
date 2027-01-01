//! Contadores de desempenho do Windows (PDH) lidos em bloco.
//!
//! Cada par categoria e contador entra com um curinga de instancia e a leitura
//! traz todas as instancias de uma vez. Quando o bloco de um contador volta
//! vazio, o caminho reserva le instancia por instancia, como antes de 0.14.0.

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;

use crate::contadores_pdh_bloco::{ler_em_bloco, ValorFormatado, FORMATO_DOUBLE};
use crate::contadores_pdh_instancias::enumerar_instancias;
use crate::hawk::winapi::para_wide;

type Handle = *mut c_void;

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
    fn PdhRemoveCounter(contador: Handle) -> u32;
    fn PdhCloseQuery(consulta: Handle) -> u32;
}

/// Verdadeiro quando a leitura em bloco sem itens pede o caminho reserva.
fn bloco_vazio_pede_reserva(quantidade_itens: usize) -> bool {
    quantidade_itens == 0
}

/// Consulta PDH com todos os contadores lidos em bloco.
pub struct ContadoresPdh {
    consulta: Handle,
    desejados: Vec<(String, String)>,
    contadores: HashMap<String, Handle>,
    falhos: HashSet<String>,
    valores: HashMap<String, HashMap<String, f64>>,
    instancias: HashMap<String, Vec<String>>,
    reserva: HashMap<String, Handle>,
    falhos_reserva: HashSet<String>,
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
            reserva: HashMap::new(),
            falhos_reserva: HashSet::new(),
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
        let handles: Vec<(String, Handle)> =
            self.contadores.iter().map(|(c, h)| (c.clone(), *h)).collect();
        for (chave, handle) in &handles {
            let categoria = chave.split_once('|').map_or("", |(antes, _)| antes);
            let contador = chave.split_once('|').map_or("", |(_, depois)| depois);
            let itens = ler_em_bloco(*handle);
            let itens = if bloco_vazio_pede_reserva(itens.len()) {
                self.ler_reserva(categoria, contador)
            } else {
                itens
            };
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

    /// Le um contador instancia por instancia, o caminho reserva do bloco.
    fn ler_reserva(&mut self, categoria: &str, contador: &str) -> Vec<(String, f64)> {
        let chave_contador = format!("{categoria}|{contador}");
        let prefixo = format!("{chave_contador}|");
        let mut handles: Vec<(String, Handle)> = self
            .reserva
            .iter()
            .filter(|(chave, _)| chave.starts_with(&prefixo))
            .map(|(chave, handle)| (chave[prefixo.len()..].to_string(), *handle))
            .collect();
        if handles.is_empty() && !self.falhos_reserva.contains(&chave_contador) {
            let mut adicionou = false;
            for instancia in enumerar_instancias(categoria) {
                let chave = format!("{prefixo}{instancia}");
                if self.reserva.contains_key(&chave) {
                    continue;
                }
                let caminho = format!("\\{categoria}({instancia})\\{contador}");
                let caminho_wide = para_wide(&caminho);
                let mut handle: Handle = std::ptr::null_mut();
                // SAFETY: a consulta esta aberta e o caminho termina em zero.
                let retorno = unsafe {
                    PdhAddEnglishCounterW(self.consulta, caminho_wide.as_ptr(), 0, &mut handle)
                };
                if retorno == 0 && !handle.is_null() {
                    self.reserva.insert(chave, handle);
                    adicionou = true;
                }
            }
            if adicionou {
                // SAFETY: a consulta esta aberta e nao e usada por outra thread.
                let _ = unsafe { PdhCollectQueryData(self.consulta) };
                handles = self
                    .reserva
                    .iter()
                    .filter(|(chave, _)| chave.starts_with(&prefixo))
                    .map(|(chave, handle)| (chave[prefixo.len()..].to_string(), *handle))
                    .collect();
            } else {
                self.falhos_reserva.insert(chave_contador);
            }
        }
        let mut resultado: Vec<(String, f64)> = Vec::new();
        for (instancia, handle) in handles {
            let mut tipo_retornado: u32 = 0;
            let mut valor = ValorFormatado {
                status: 0,
                _reservado: 0,
                valor: 0.0,
            };
            // SAFETY: o handle veio de PdhAddEnglishCounterW desta consulta e
            // os ponteiros de saida apontam para variaveis locais validas.
            let retorno = unsafe {
                PdhGetFormattedCounterValue(handle, FORMATO_DOUBLE, &mut tipo_retornado, &mut valor)
            };
            let numero = if retorno == 0 && valor.status == 0 && valor.valor.is_finite() {
                valor.valor
            } else {
                0.0
            };
            resultado.push((instancia, numero));
        }
        resultado
    }

    /// Fecha a consulta uma unica vez e devolve o primeiro codigo de erro do
    /// PDH, ou zero quando tudo fechou bem.
    pub fn fechar(&mut self) -> u32 {
        let mut primeiro_erro = 0u32;
        if !self.consulta.is_null() {
            // PdhRemoveCounter exige a consulta ainda aberta: remover depois de
            // PdhCloseQuery devolve 0xC0000BBC (handle invalido).
            for handle in self.reserva.values() {
                // SAFETY: o handle foi criado por esta consulta, que ainda esta aberta.
                let retorno = unsafe { PdhRemoveCounter(*handle) };
                if retorno != 0 && primeiro_erro == 0 {
                    primeiro_erro = retorno;
                }
            }
            // SAFETY: a consulta foi aberta por PdhOpenQueryW, os contadores da
            // reserva ja foram removidos e ela nao sera reusada.
            let retorno = unsafe { PdhCloseQuery(self.consulta) };
            if retorno != 0 && primeiro_erro == 0 {
                primeiro_erro = retorno;
            }
            self.consulta = std::ptr::null_mut();
        }
        self.disponivel = false;
        self.reserva.clear();
        self.falhos_reserva.clear();
        self.contadores.clear();
        self.valores.clear();
        self.instancias.clear();
        primeiro_erro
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

    /// Leitura em bloco com itens nao pede o caminho reserva.
    #[test]
    fn bloco_com_itens_nao_pede_reserva() {
        assert!(!super::bloco_vazio_pede_reserva(3));
    }

    /// Leitura em bloco vazia pede o caminho reserva por instancia.
    #[test]
    fn bloco_vazio_pede_reserva() {
        assert!(super::bloco_vazio_pede_reserva(0));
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

    // Fechar com contador na reserva remove o contador antes de fechar a consulta.
    #[test]
    fn fechar_remove_contador_da_reserva_sem_erro() {
        let mut pdh = ContadoresPdh::new();
        assert!(pdh.disponivel, "consulta PDH abriu");
        let caminho = super::para_wide("\\Processor(_Total)\\% Processor Time");
        let mut handle: super::Handle = std::ptr::null_mut();
        // SAFETY: a consulta esta aberta e o caminho termina em zero.
        let retorno = unsafe {
            super::PdhAddEnglishCounterW(pdh.consulta, caminho.as_ptr(), 0, &mut handle)
        };
        assert_eq!(retorno, 0, "contador Processor registrado");
        assert!(!handle.is_null(), "handle do contador valido");
        pdh.reserva
            .insert("Processor|% Processor Time|_Total".to_string(), handle);
        assert_eq!(pdh.fechar(), 0, "fechar sem erro do PDH");
        assert!(pdh.consulta.is_null());
        assert!(pdh.reserva.is_empty());
        assert!(!pdh.disponivel);
    }
}
