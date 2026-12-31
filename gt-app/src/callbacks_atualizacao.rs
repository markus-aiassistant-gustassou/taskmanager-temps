//! Respostas de atualizacao e gravacao da configuracao.

use std::sync::atomic::Ordering;

use gt_platform::atualizador;
use gt_platform::diagnostico;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::estado_paginas::{RespostaAtualizacao, StatusAtualizacao};
use crate::idioma_app;
use crate::{Dados, MainWindow};

/// Grava a configuração atual e registra a falha no diagnóstico.
pub(crate) fn salvar_config(est: &mut EstadoApp) {
    if let Err(erro) = est.config.salvar() {
        diagnostico::registrar("Configuracao", &erro.to_string());
    }
}

/// Aplica a resposta do trabalhador de atualização e o progresso do download.
pub(crate) fn receber_atualizacao(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    while let Some(resposta) = est.paginas.atual_worker.tentar_receber() {
        match resposta {
            RespostaAtualizacao::Verificado(resultado) => {
                est.paginas.atual_pendente = false;
                match resultado {
                    Ok((verificacao, instalacao)) => {
                        let instalado = instalacao.is_some();
                        est.paginas.atual_instalado = instalado;
                        est.paginas.atual_instalacao = instalacao;
                        let info = verificacao.info.clone();
                        est.paginas.atual_info = if verificacao.tem_atualizacao {
                            info.clone()
                        } else {
                            None
                        };
                        let status = if verificacao.tem_atualizacao {
                            match &info {
                                Some(info) => StatusAtualizacao::Disponivel {
                                    versao: info.versao.clone(),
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
                        est.paginas.atualizacao_status = status;
                        idioma_app::aplicar_status(
                            &dados,
                            est.idioma,
                            &est.paginas.atualizacao_status,
                        );
                        dados.set_atualizacao_disponivel(
                            verificacao.tem_atualizacao && instalado && info.is_some(),
                        );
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
