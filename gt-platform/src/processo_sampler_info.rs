//! Informacoes estaveis de cada processo, com cache por PID e inicio.

use gt_core::calculos::{nome_conta_exibicao, nome_sem_extensao};

use crate::arquivo_versao;
use crate::processo_conta;
use crate::processo_nativo;
use crate::processo_sampler::{InfoCache, ProcessoSampler};
use crate::snapshot::ProcessoSnapshot;

/// Texto de prioridade a partir da prioridade base do retrato.
pub(crate) fn prioridade_texto_base(prioridade_base: i32) -> &'static str {
    match prioridade_base {
        i32::MIN..=4 => "Baixa",
        5 | 6 => "Abaixo do normal",
        7..=9 => "Normal",
        10..=12 => "Acima do normal",
        13..=23 => "Alta",
        _ => "Tempo real",
    }
}

/// Texto e modo de eficiencia a partir da classe do Windows.
pub(crate) fn classe_prioridade_texto(classe: u32) -> (&'static str, bool) {
    match classe {
        0x0040 => ("Baixa", true),
        0x4000 => ("Abaixo do normal", false),
        0x0020 => ("Normal", false),
        0x8000 => ("Acima do normal", false),
        0x0080 => ("Alta", false),
        0x0100 => ("Tempo real", false),
        _ => ("Normal", false),
    }
}

/// Nome de conta exibido para o processo, curto ou completo.
pub(crate) fn nome_conta(pid: u32, completo: bool) -> String {
    let (dominio, nome) = processo_conta::obter_conta(pid);
    nome_conta_exibicao(&dominio, &nome, completo)
}


impl ProcessoSampler {
    /// Informacoes estaveis do processo, com cache por PID, inicio e modo de conta.
    pub(crate) fn obter_info(
        &mut self,
        registro: &ProcessoSnapshot,
        inicio_ticks: i64,
        nome_completo: bool,
        completo: bool,
    ) -> InfoCache {
        let pid = registro.pid;
        if let Some(cache) = self.info.get_mut(&pid) {
            if cache.inicio_ticks == inicio_ticks {
                if cache.detalhes_completos && cache.nome_completo != nome_completo && completo {
                    cache.usuario = nome_conta(pid, nome_completo);
                    cache.nome_completo = nome_completo;
                } else if !cache.detalhes_completos {
                    if completo {
                        cache.usuario = nome_conta(pid, nome_completo);
                        cache.arquitetura = processo_conta::obter_arquitetura(pid);
                        let mut parent_pid = processo_nativo::obter_processo_pai(pid);
                        if parent_pid == 0 && pid > 4 {
                            parent_pid = registro.pid_pai;
                        }
                        cache.parent_pid = parent_pid;
                        cache.editor = arquivo_versao::obter_editor_arquivo(&cache.caminho);
                        cache.nome_completo = nome_completo;
                        cache.detalhes_completos = true;
                    }
                }
                if let Some(lista) = self.servicos.get(&pid) {
                    if let Some(primeiro) = lista.first() {
                        cache.primeiro_servico = Some(primeiro.clone());
                    }
                }
                return cache.clone();
            }
        }

        let caminho = processo_nativo::obter_caminho_imagem(pid)
            .or_else(|| processo_nativo::obter_caminho_completo(pid))
            .unwrap_or_default();
        let descricao = arquivo_versao::obter_descricao_arquivo(&caminho);
        let nome_sem_extensao_snap = nome_sem_extensao(&registro.nome_exe);
        let amigavel = if descricao.trim().is_empty() {
            nome_sem_extensao_snap.clone()
        } else {
            descricao.clone()
        };
        let nome_arquivo = caminho.rsplit(['\\', '/']).next().unwrap_or("");
        let nome_exe = if !nome_arquivo.is_empty() {
            nome_arquivo.to_string()
        } else if !registro.nome_exe.is_empty() {
            registro.nome_exe.clone()
        } else {
            String::new()
        };
        let primeiro_servico = self
            .servicos
            .get(&pid)
            .and_then(|lista| lista.first())
            .cloned();
        let mut parent_pid = 0;
        let mut usuario = String::new();
        let mut arquitetura = String::new();
        let mut editor = String::new();
        if completo {
            parent_pid = processo_nativo::obter_processo_pai(pid);
            if parent_pid == 0 && pid > 4 {
                parent_pid = registro.pid_pai;
            }
            usuario = nome_conta(pid, nome_completo);
            arquitetura = processo_conta::obter_arquitetura(pid);
            editor = arquivo_versao::obter_editor_arquivo(&caminho);
        }

        let info = InfoCache {
            caminho,
            descricao,
            amigavel,
            usuario,
            arquitetura,
            editor,
            nome_exe,
            inicio_ticks,
            primeiro_servico,
            parent_pid,
            nome_completo: if completo { nome_completo } else { false },
            detalhes_completos: completo,
        };
        self.info.insert(pid, info.clone());
        info
    }
}
