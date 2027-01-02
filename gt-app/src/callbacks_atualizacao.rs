//! Respostas de atualizacao e gravacao da configuracao.

use std::sync::atomic::Ordering;

use gt_core::atualizacao::{InfoAtualizacao, ResultadoVerificacao};
use gt_platform::atualizador;
use gt_platform::diagnostico;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::estado_paginas::{RespostaAtualizacao, StatusAtualizacao};
use crate::idioma_app;
use crate::{Dados, MainWindow};

/// Grava a configuração atual e registra a falha no diagnóstico.
/// Toda mudança de configuração recalcula o retrato aqui, uma vez só.
pub(crate) fn salvar_config(est: &mut EstadoApp) {
    if let Err(erro) = est.config.salvar() {
        diagnostico::registrar("Configuracao", &erro.to_string());
    }
    est.modulos = est.config.modulos_efetivos();
    diagnostico::definir_ativo(est.modulos.ligado(gt_core::modulos::ModuloId::DiagnosticoLog));
}

/// Aplica a resposta do trabalhador de atualização e o progresso do download.
pub(crate) fn receber_atualizacao(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    while let Some(resposta) = est.paginas.atual_worker.tentar_receber() {
        match resposta {
            RespostaAtualizacao::Verificado(resultado) => {
                est.paginas.atual_pendente = false;
                match resultado {
                    Ok((verificacao, instalado, instalacao)) => {
                        est.paginas.atual_instalado = instalado;
                        est.paginas.atual_instalacao = instalacao;
                        let (info, status, disponivel) =
                            estado_verificacao(&verificacao, instalado);
                        est.paginas.atual_info = info;
                        est.paginas.atualizacao_status = status;
                        idioma_app::aplicar_status(
                            &dados,
                            est.idioma,
                            &est.paginas.atualizacao_status,
                        );
                        dados.set_atualizacao_disponivel(disponivel);
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Verificar", &erro.to_string());
                        est.paginas.atualizacao_status = StatusAtualizacao::Erro(erro);
                        idioma_app::aplicar_status(
                            &dados,
                            est.idioma,
                            &est.paginas.atualizacao_status,
                        );
                        dados.set_atualizacao_disponivel(false);
                    }
                }
            }
            RespostaAtualizacao::Baixado(resultado) => {
                est.paginas.atual_baixando = false;
                dados.set_atualizacao_baixando(false);
                est.paginas.atual_progresso = None;
                match resultado {
                    Ok(instalador) => {
                        est.paginas.atualizacao_status = StatusAtualizacao::Instalando;
                        idioma_app::aplicar_status(
                            &dados,
                            est.idioma,
                            &est.paginas.atualizacao_status,
                        );
                        let modo = est
                            .paginas
                            .atual_instalacao
                            .as_ref()
                            .map(atualizador::InstalacaoRegistrada::modo)
                            .unwrap_or(atualizador::ModoInstalacao::TodosUsuarios);
                        if atualizador::iniciar_instalador(&instalador, modo) {
                            let _ = ui.hide();
                            let _ = slint::quit_event_loop();
                        } else {
                            est.paginas.atualizacao_status = StatusAtualizacao::FalhaInstalar;
                            idioma_app::aplicar_status(
                                &dados,
                                est.idioma,
                                &est.paginas.atualizacao_status,
                            );
                        }
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Instalar", &erro.to_string());
                        est.paginas.atualizacao_status = StatusAtualizacao::Erro(erro);
                        idioma_app::aplicar_status(
                            &dados,
                            est.idioma,
                            &est.paginas.atualizacao_status,
                        );
                        dados.set_atualizacao_disponivel(
                            est.paginas.atual_info.is_some() && est.paginas.atual_instalado,
                        );
                    }
                }
            }
        }
    }
    if est.paginas.atual_baixando {
        let versao = est.paginas.atual_info.as_ref().map(|info| info.versao.clone());
        let porcentagem = est
            .paginas
            .atual_progresso
            .as_ref()
            .map(|progresso| progresso.load(Ordering::Relaxed));
        if let (Some(versao), Some(porcentagem)) = (versao, porcentagem) {
            est.paginas.atualizacao_status = StatusAtualizacao::Baixando {
                versao,
                porcentagem,
            };
            idioma_app::aplicar_status(&dados, est.idioma, &est.paginas.atualizacao_status);
        }
    }
}

/// Decide o status e a disponibilidade do botao a partir da verificacao e do modo da copia.
pub(crate) fn estado_verificacao(
    verificacao: &ResultadoVerificacao,
    instalado: bool,
) -> (Option<InfoAtualizacao>, StatusAtualizacao, bool) {
    let info = verificacao.info.clone();
    let info_atual = if verificacao.tem_atualizacao {
        info.clone()
    } else {
        None
    };
    let status = if verificacao.tem_atualizacao {
        match &info {
            Some(item) => StatusAtualizacao::Disponivel {
                versao: item.versao.clone(),
                instalado,
            },
            None => StatusAtualizacao::FalhaGenerica,
        }
    } else {
        StatusAtualizacao::MaisRecente {
            versao: verificacao.versao_atual.clone(),
            instalado,
        }
    };
    let disponivel = verificacao.tem_atualizacao && instalado && info_atual.is_some();
    (info_atual, status, disponivel)
}

#[cfg(test)]
mod test {
    use super::*;

    /// Resultado sintetico com versao nova disponivel.
    fn verificacao_com_nova_versao() -> ResultadoVerificacao {
        ResultadoVerificacao {
            tem_atualizacao: true,
            versao_atual: "0.16.0".to_string(),
            info: Some(InfoAtualizacao {
                tag: "v0.16.1".to_string(),
                versao: "0.16.1".to_string(),
                pagina_url: String::new(),
                notas: String::new(),
                instalador: None,
            }),
        }
    }

    // A copia portatil recebe o status de portatil e nao ganha botao de instalar.
    #[test]
    fn portatil_nao_oferece_instalacao() {
        let (info, status, disponivel) =
            estado_verificacao(&verificacao_com_nova_versao(), false);
        assert!(info.is_some());
        assert_eq!(
            status,
            StatusAtualizacao::Disponivel {
                versao: "0.16.1".to_string(),
                instalado: false
            }
        );
        assert!(!disponivel);
    }

    // A copia instalada pode oferecer o botao quando ha versao nova.
    #[test]
    fn instalada_oferece_instalacao() {
        let (_, status, disponivel) = estado_verificacao(&verificacao_com_nova_versao(), true);
        assert_eq!(
            status,
            StatusAtualizacao::Disponivel {
                versao: "0.16.1".to_string(),
                instalado: true
            }
        );
        assert!(disponivel);
    }
}
