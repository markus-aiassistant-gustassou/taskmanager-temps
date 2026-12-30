//! Leitura de um processo produzida pela plataforma Windows.

use serde::{Deserialize, Serialize};

/// Uma linha de processo com todos os valores medidos em um instante.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProcessoLeitura {
    /// Identificador do processo.
    pub pid: u32,
    /// Identificador do processo pai, ou zero quando não foi possível obter.
    pub parent_pid: u32,
    /// Nome do executável, com extensão quando conhecida.
    pub nome_executavel: String,
    /// Nome amigável vindo da descrição do arquivo, ou o nome do executável.
    pub nome_amigavel: String,
    /// Grupo exibido na página Processos.
    pub grupo: String,
    /// Caminho completo do executável, quando acessível.
    pub caminho: String,
    /// Descrição do arquivo, como aparece em Detalhes.
    pub descricao: String,
    /// Empresa do executável, quando registrada nos dados do arquivo.
    pub editor: String,
    /// Usuário dono do processo, já traduzido para nomes conhecidos.
    pub usuario: String,
    /// Sessão do Windows em que o processo roda.
    pub sessao_id: u32,
    /// Texto de estado, como Em execução ou Não respondendo.
    pub status: String,
    /// Arquitetura do processo, como x64 ou x86.
    pub arquitetura: String,
    /// Prioridade atual em português.
    pub prioridade: String,
    /// Uso de processador em percentual da capacidade total.
    pub cpu_percentual: f64,
    /// Memória usada na forma do conjunto de trabalho.
    pub memoria_bytes: i64,
    /// Memória privada, usada na página Detalhes.
    pub memoria_privada_bytes: i64,
    /// Leitura e gravação em disco, em bytes por segundo.
    pub disco_bytes_por_segundo: f64,
    /// Tráfego de rede em bytes por segundo.
    pub rede_bytes_por_segundo: f64,
    /// Memória dedicada de GPU usada pelo processo.
    pub gpu_memoria_bytes: i64,
    /// Uso de motor de GPU em percentual.
    pub gpu_motor_percentual: f64,
    /// Número de threads.
    pub threads: u32,
    /// Número de identificadores abertos.
    pub identificadores: u32,
    /// Verdadeiro quando a prioridade está em modo de eficiência.
    pub modo_eficiencia: bool,
    /// Tempo total de CPU em segundos.
    pub tempo_cpu_segundos: f64,
    /// Janela principal do processo, quando existe.
    pub janela_principal: Option<usize>,
    /// Título da janela principal, quando existe.
    pub titulo_janela: String,
}

impl ProcessoLeitura {
    /// Verdadeiro quando o texto da busca encontra este processo.
    pub fn corresponde_busca(&self, filtro: &str) -> bool {
        let termo = filtro.trim();
        if termo.is_empty() {
            return true;
        }
        self.nome_amigavel
            .to_lowercase()
            .contains(&termo.to_lowercase())
            || self
                .nome_executavel
                .to_lowercase()
                .contains(&termo.to_lowercase())
            || self
                .descricao
                .to_lowercase()
                .contains(&termo.to_lowercase())
            || self.editor.to_lowercase().contains(&termo.to_lowercase())
            || self.pid.to_string() == termo
    }
}

/// Totais do sistema em um instante.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TotaisSistema {
    /// Uso total de processador em percentual.
    #[serde(rename = "CpuPercentual")]
    pub cpu_percentual: f64,
    /// Bytes totais de memória física.
    #[serde(rename = "MemoriaTotalBytes")]
    pub memoria_total_bytes: i64,
    /// Bytes em uso de memória física.
    #[serde(rename = "MemoriaEmUsoBytes")]
    pub memoria_em_uso_bytes: i64,
    /// Percentual de atividade de disco.
    #[serde(rename = "DiscoPercentual")]
    pub disco_percentual: f64,
    /// Tráfego total de rede em bytes por segundo.
    #[serde(rename = "RedeBytesPorSegundo")]
    pub rede_bytes_por_segundo: f64,
    /// Número de processos.
    #[serde(rename = "Processos")]
    pub processos: u32,
    /// Número total de threads.
    #[serde(rename = "Threads")]
    pub threads: u32,
    /// Número total de identificadores.
    #[serde(rename = "Identificadores")]
    pub identificadores: u32,
    /// Uso total de GPU em percentual.
    #[serde(rename = "GpuPercentual")]
    pub gpu_percentual: f64,
    /// Memória de GPU usada em bytes.
    #[serde(rename = "GpuMemoriaBytes")]
    pub gpu_memoria_bytes: i64,
}

#[cfg(test)]
mod test {
    use super::*;

    // Busca encontra por PID e por trecho do nome, sem achar texto ausente.
    #[test]
    fn busca_por_pid_e_nome() {
        let item = ProcessoLeitura {
            pid: 4720,
            nome_executavel: "ApplicationFrameHost.exe".to_string(),
            nome_amigavel: "Host de Aplicação".to_string(),
            ..Default::default()
        };
        assert!(item.corresponde_busca("4720"));
        assert!(item.corresponde_busca("applicationframe"));
        assert!(!item.corresponde_busca("zzzzinexistente"));
        assert!(item.corresponde_busca(""));
    }
}
