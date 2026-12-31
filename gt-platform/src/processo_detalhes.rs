//! Detalhes de um processo, lidos sob demanda para o painel lateral.

use std::path::Path;

use gt_core::arvore;
use gt_core::calculos::nome_sem_extensao;
use gt_core::processo::{IdentidadeProcesso, ProcessoLeitura};

use crate::arquivo_versao;
use crate::assinatura;
use crate::linha_comando;
use crate::processo_nativo;
use crate::processo_recursos;
use crate::processo_identidade::identidade_confere;
use crate::servicos_scm;
use crate::snapshot;

/// Detalhes completos de um processo selecionado.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProcessoDetalhes {
    /// Identificador do processo.
    pub pid: u32,
    /// Nome amigavel ou do executavel.
    pub nome: String,
    /// Caminho completo da imagem.
    pub caminho: String,
    /// Linha de comando quando legivel.
    pub linha_comando: String,
    /// Inicio do processo em ticks FILETIME.
    pub inicio_ticks: i64,
    /// Identificador do pai.
    pub pai_pid: u32,
    /// Nome amigavel do pai na amostra.
    pub pai_nome: String,
    /// Filhos na amostra, como `Nome (PID)`.
    pub filhos: Vec<String>,
    /// Servicos hospedados pelo processo.
    pub servicos: Vec<String>,
    /// Editor do arquivo.
    pub editor: String,
    /// Estado da assinatura digital.
    pub assinatura_estado: String,
    /// Publicador do certificado embutido.
    pub publicador: String,
}

/// Le linha de comando, pai, filhos, servicos e assinatura de um processo.
pub fn ler(pid: u32, inicio_ticks: i64, amostra: &[ProcessoLeitura]) -> Option<ProcessoDetalhes> {
    let identidade = IdentidadeProcesso { pid, inicio_ticks };
    if pid != 0 && inicio_ticks != 0 && !identidade_confere(&identidade) {
        return None;
    }
    let da_amostra = amostra.iter().find(|item| {
        if inicio_ticks != 0 {
            item.tem_identidade(&identidade)
        } else {
            item.pid == pid
        }
    });

    let mut caminho = da_amostra.map(|i| i.caminho.clone()).unwrap_or_default();
    let mut nome = da_amostra.map(|i| i.nome_amigavel.clone()).unwrap_or_default();
    let mut comeco = if inicio_ticks != 0 {
        inicio_ticks
    } else {
        da_amostra.map(|i| i.inicio_ticks).unwrap_or(0)
    };
    let mut pai_pid = da_amostra.map(|i| i.parent_pid).unwrap_or(0);

    if pid != 0 {
        let existe = da_amostra.is_some()
            || snapshot::listar_processos().iter().any(|p| p.pid == pid);
        if !existe {
            return None;
        }
        if caminho.is_empty() {
            caminho = processo_nativo::obter_caminho_imagem(pid)
                .or_else(|| processo_nativo::obter_caminho_completo(pid))
                .unwrap_or_default();
        }
        if nome.is_empty() {
            nome = snapshot::listar_processos()
                .into_iter()
                .find(|p| p.pid == pid)
                .map(|p| nome_sem_extensao(&p.nome_exe))
                .filter(|n| !n.is_empty())
                .unwrap_or_default();
        }
        if comeco == 0 {
            if let Some((inicio, _)) = processo_recursos::obter_tempos(pid) {
                comeco = inicio;
            }
        }
        if pai_pid == 0 {
            pai_pid = processo_nativo::obter_processo_pai(pid);
        }
    } else if nome.is_empty() {
        nome = "System Idle Process".to_string();
    }

    let referencia = ProcessoLeitura {
        pid,
        parent_pid: pai_pid,
        inicio_ticks: comeco,
        ..Default::default()
    };
    let mut pai_nome = String::new();
    let mut filhos: Vec<String> = Vec::new();
    for item in amostra {
        if item.pid == pai_pid {
            pai_nome = item.nome_amigavel.clone();
        }
        if arvore::pai_valido(item, &referencia) {
            filhos.push(format!("{} ({})", item.nome_amigavel, item.pid));
        }
    }
    filhos.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));

    let mut servicos: Vec<String> = Vec::new();
    if let Some(lista) = servicos_scm::obter_servicos_por_pid().get(&pid) {
        servicos.extend(lista.iter().cloned());
    }

    let mut editor = String::new();
    let mut assinatura_estado = "Não disponível".to_string();
    let mut publicador = String::new();
    if !caminho.is_empty() && Path::new(&caminho).exists() {
        editor = arquivo_versao::obter_editor_arquivo(&caminho);
        let (estado, nome_publicador) = assinatura::verificar_assinatura(&caminho);
        assinatura_estado = estado;
        publicador = nome_publicador;
    }

    if pid != 0 && inicio_ticks != 0 && !identidade_confere(&identidade) {
        return None;
    }
    Some(ProcessoDetalhes {
        pid,
        nome,
        caminho,
        linha_comando: linha_comando::obter_linha_comando(pid).unwrap_or_default(),
        inicio_ticks: comeco,
        pai_pid,
        pai_nome,
        filhos,
        servicos,
        editor,
        assinatura_estado,
        publicador,
    })
}

#[cfg(test)]
mod test {
    use super::*;

    // Detalhes do processo atual trazem caminho e assinatura do sistema.
    #[test]
    fn detalhes_do_processo_atual() {
        let pid = std::process::id();
        let detalhes = ler(pid, 0, &[]).expect("detalhes atuais");
        assert_eq!(detalhes.pid, pid);
        assert!(!detalhes.linha_comando.is_empty());
    }

    // PID inexistente devolve None.
    #[test]
    fn detalhes_de_pid_inexistente() {
        assert!(ler(999_999, 0, &[]).is_none());
    }

    // Inicio diferente do processo atual recusa os detalhes antes de ler dados.
    #[test]
    fn identidade_errada_recusa_detalhes() {
        let pid = std::process::id();
        let (inicio, _) = processo_recursos::obter_tempos(pid).expect("tempo do processo");
        assert!(ler(pid, inicio + 1, &[]).is_none());
    }
}
