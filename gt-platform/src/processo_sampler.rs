//! Amostrador de processos: retrato unico, PDH, ETW e cache de informacoes.

use std::collections::HashMap;
use std::time::Instant;

use crate::contadores_pdh::ContadoresPdh;
use crate::rede_etw::RedePorProcessoEtw;

/// Estado anterior de um processo para calculo da amostra seguinte.
pub(crate) struct Estado {
    pub(crate) ticks: i64,
    pub(crate) leitura: u64,
    pub(crate) escrita: u64,
    pub(crate) hora: Instant,
    pub(crate) inicio_ticks: i64,
}

/// Informacoes estaveis de um processo, em cache por PID e inicio.
#[derive(Clone)]
pub(crate) struct InfoCache {
    pub(crate) caminho: String,
    pub(crate) descricao: String,
    pub(crate) amigavel: String,
    pub(crate) usuario: String,
    pub(crate) arquitetura: String,
    pub(crate) editor: String,
    pub(crate) nome_exe: String,
    pub(crate) inicio_ticks: i64,
    pub(crate) primeiro_servico: Option<String>,
    pub(crate) parent_pid: u32,
    pub(crate) nome_completo: bool,
    pub(crate) detalhes_completos: bool,
}

/// O que uma leitura de processos deve buscar.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpcoesAmostra {
    /// Nome completo da conta, em vez do nome curto.
    pub nome_completo: bool,
    /// Le memoria dedicada e uso de motores de GPU por processo.
    pub incluir_gpu: bool,
    /// Coleta os totais de CPU, disco e rede pelo PDH.
    pub incluir_pdh: bool,
    /// Preenche conta, arquitetura, processo pai e empresa de todos os processos.
    pub completa: bool,
}

/// Amostrador de processos e totais do sistema.
pub struct ProcessoSampler {
    pub(crate) anterior: HashMap<u32, Estado>,
    pub(crate) info: HashMap<u32, InfoCache>,
    pub(crate) pdh: ContadoresPdh,
    pub(crate) etw: Option<RedePorProcessoEtw>,
    pub(crate) etw_tentado: bool,
    pub(crate) servicos: HashMap<u32, Vec<String>>,
    pub(crate) ultima_leitura_servicos: Option<Instant>,
    pub(crate) ultima_amostra: Option<Instant>,
    /// Diagnostico de custo por etapa da ultima amostra, em ms.
    pub diag_etw_ms: u64,
    /// Diagnostico de custo dos servicos, em ms.
    pub diag_servicos_ms: u64,
    /// Diagnostico de custo da GPU por processo, em ms.
    pub diag_gpu_ms: u64,
    /// Diagnostico de custo do retrato, em ms.
    pub diag_retrato_ms: u64,
    /// Diagnostico de custo das janelas, em ms.
    pub diag_janelas_ms: u64,
    /// Diagnostico de custo do laco de processos, em ms.
    pub diag_loop_ms: u64,
    /// Diagnostico de custo da lista de processos, em ms.
    pub diag_get_processes_ms: u64,
    /// Diagnostico de custo dos totais, em ms.
    pub diag_totais_ms: u64,
}

/// Milissegundos decorridos desde um instante.
pub(crate) fn ms_desde(inicio: Instant) -> u64 {
    inicio.elapsed().as_millis() as u64
}

/// Verdadeiro quando o diagnostico por etapas esta ligado por GT_DEBUG_ETAPAS.
pub(crate) fn etapas_ligadas() -> bool {
    use std::sync::OnceLock;
    static LIGADAS: OnceLock<bool> = OnceLock::new();
    *LIGADAS.get_or_init(|| std::env::var_os("GT_DEBUG_ETAPAS").is_some())
}

/// Escreve uma marca de etapa quando o diagnostico esta ligado.
pub(crate) fn registrar_etapa(mensagem: std::fmt::Arguments<'_>) {
    if etapas_ligadas() {
        eprintln!("{mensagem}");
    }
}

impl ProcessoSampler {
    /// Amostrador novo, sem abrir a sessao ETW ate a primeira amostra.
    pub fn new() -> Self {
        Self {
            anterior: HashMap::new(),
            info: HashMap::new(),
            pdh: ContadoresPdh::new(),
            etw: None,
            etw_tentado: false,
            servicos: HashMap::new(),
            ultima_leitura_servicos: None,
            ultima_amostra: None,
            diag_etw_ms: 0,
            diag_servicos_ms: 0,
            diag_gpu_ms: 0,
            diag_retrato_ms: 0,
            diag_janelas_ms: 0,
            diag_loop_ms: 0,
            diag_get_processes_ms: 0,
            diag_totais_ms: 0,
        }
    }

    /// Verdadeiro quando a rede por processo esta disponivel.
    pub fn rede_disponivel(&self) -> bool {
        self.etw.as_ref().is_some_and(|etw| etw.disponivel)
    }

    /// Encerra a sessao ETW de rede; a proxima amostra a recria.
    pub fn pausar_rede(&mut self) {
        if let Some(etw) = &mut self.etw {
            etw.parar();
        }
        self.etw = None;
        self.etw_tentado = false;
        self.ultima_amostra = None;
    }

}


impl Default for ProcessoSampler {
    /// Amostrador novo, como `new`.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // A amostra real contem o processo de teste e totais coerentes.
    #[test]
    fn amostra_contem_processo_atual() {
        let mut sampler = ProcessoSampler::new();
        let opcoes = OpcoesAmostra {
            completa: true,
            incluir_pdh: true,
            ..Default::default()
        };
        let (itens, totais) = sampler.amostrar(opcoes);
        assert!(itens.len() > 10, "itens={}", itens.len());
        assert!(itens.iter().any(|i| i.pid == std::process::id()));
        assert_eq!(totais.processos as usize, itens.len());
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let (itens2, _) = sampler.amostrar(opcoes);
        assert!(itens2.iter().any(|i| i.pid == std::process::id()));
        sampler.pausar_rede();
    }
}
