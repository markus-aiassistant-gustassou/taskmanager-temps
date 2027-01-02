//! Respostas de atualizacao e gravacao da configuracao.

use std::sync::atomic::Ordering;

use gt_core::atualizacao::{InfoAtualizacao, ResultadoVerificacao};
use gt_platform::atualizador::{self, ErroAtualizacao};
use gt_platform::diagnostico;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::estado_paginas::{PedidoAtualizacao, RespostaAtualizacao, StatusAtualizacao};
use crate::idioma_app;
use crate::{Dados, MainWindow};

/// Grava a configuração atual e registra a falha no diagnóstico.
pub(crate) fn salvar_config(est: &mut EstadoApp) {
    if let Err(erro) = est.config.salvar() {
        diagnostico::registrar("Configuracao", &erro.to_string());
    }
}

/// Diz se o banner de atualizacao deve aparecer.
pub(crate) fn aviso_deve_aparecer(
    disponivel: bool,
    baixando: bool,
    versao: Option<&str>,
    dispensada: &str,
) -> bool {
    disponivel
        && !baixando
        && versao.is_some_and(|valor| !valor.is_empty() && valor != dispensada)
}

/// Decide o status e a disponibilidade quando a verificacao falha.
pub(crate) fn efeito_falha_verificacao(
    manual: bool,
    disponivel_anterior: bool,
    status_anterior: &StatusAtualizacao,
    erro: ErroAtualizacao,
) -> (bool, StatusAtualizacao) {
    let status = if manual {
        StatusAtualizacao::Erro(erro)
    } else {
        status_anterior.clone()
    };
    (disponivel_anterior, status)
}

/// Pede uma verificacao no trabalhador, manual pelo botao ou automatica na abertura.
pub(crate) fn iniciar_verificacao(ui: &MainWindow, est: &mut EstadoApp, manual: bool) {
    match acao_verificacao(est.paginas.atual_pendente, est.paginas.atual_baixando, manual) {
        AcaoVerificacao::Ignorar => {}
        AcaoVerificacao::PromoverManual => {
            est.paginas.atual_manual = true;
            est.paginas.atualizacao_status = StatusAtualizacao::Verificando;
            let dados = ui.global::<Dados>();
            idioma_app::aplicar_status(&dados, est.idioma, &est.paginas.atualizacao_status);
        }
        AcaoVerificacao::Iniciar { manual } => {
            est.paginas.atual_pendente = true;
            est.paginas.atual_manual = manual;
            if manual {
                est.paginas.atualizacao_status = StatusAtualizacao::Verificando;
                let dados = ui.global::<Dados>();
                idioma_app::aplicar_status(&dados, est.idioma, &est.paginas.atualizacao_status);
            }
            est.paginas
                .atual_worker
                .pedir(PedidoAtualizacao::Verificar(env!("CARGO_PKG_VERSION").to_string()));
        }
    }
}

/// O que fazer quando chega um pedido de verificacao.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AcaoVerificacao {
    /// Ja existe uma verificacao em andamento e o pedido nao muda nada.
    Ignorar,
    /// Comeca uma nova verificacao, manual ou automatica.
    Iniciar { manual: bool },
    /// Aproveita a verificacao automatica pendente e a trata como manual.
    PromoverManual,
}

/// Decide a acao de um pedido de verificacao conforme o estado atual.
pub(crate) fn acao_verificacao(
    pendente: bool,
    baixando: bool,
    manual: bool,
) -> AcaoVerificacao {
    if baixando {
        return AcaoVerificacao::Ignorar;
    }
    if pendente {
        return if manual {
            AcaoVerificacao::PromoverManual
        } else {
            AcaoVerificacao::Ignorar
        };
    }
    AcaoVerificacao::Iniciar { manual }
}

/// Preenche o estado de atualizacao com uma versao simulada para capturas diagnosticas.
pub(crate) fn simular_atualizacao_disponivel(ui: &MainWindow, est: &mut EstadoApp, versao: &str) {
    let versao = versao.trim();
    if versao.is_empty() {
        return;
    }
    est.paginas.atual_info = Some(InfoAtualizacao {
        tag: format!("v{versao}"),
        versao: versao.to_string(),
        ..Default::default()
    });
    est.paginas.atual_instalado = true;
    est.paginas.atual_disponivel = true;
    est.paginas.atualizacao_status = StatusAtualizacao::Disponivel {
        versao: versao.to_string(),
        instalado: true,
    };
    let dados = ui.global::<Dados>();
    idioma_app::aplicar_status(&dados, est.idioma, &est.paginas.atualizacao_status);
    dados.set_atualizacao_disponivel(true);
    idioma_app::aplicar_aviso_atualizacao(&dados, est);
}

/// Aplica a resposta do trabalhador de atualização e o progresso do download.
pub(crate) fn receber_atualizacao(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    while let Some(resposta) = est.paginas.atual_worker.tentar_receber() {
        match resposta {
            RespostaAtualizacao::Verificado(resultado) => {
                est.paginas.atual_pendente = false;
                let manual = est.paginas.atual_manual;
                est.paginas.atual_manual = false;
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
                        est.paginas.atual_disponivel = disponivel;
                        dados.set_atualizacao_disponivel(disponivel);
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Verificar", &erro.to_string());
                        let anterior = est.paginas.atualizacao_status.clone();
                        let disponivel_anterior = est.paginas.atual_disponivel;
                        let (disponivel, status) = efeito_falha_verificacao(
                            manual,
                            disponivel_anterior,
                            &anterior,
                            erro,
                        );
                        est.paginas.atual_disponivel = disponivel;
                        est.paginas.atualizacao_status = status;
                        dados.set_atualizacao_disponivel(disponivel);
                        if manual {
                            idioma_app::aplicar_status(
                                &dados,
                                est.idioma,
                                &est.paginas.atualizacao_status,
                            );
                        }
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
                        let disponivel =
                            est.paginas.atual_info.is_some() && est.paginas.atual_instalado;
                        est.paginas.atual_disponivel = disponivel;
                        dados.set_atualizacao_disponivel(disponivel);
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
    idioma_app::aplicar_aviso_atualizacao(&dados, est);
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

    // O banner aparece para versao nova, mas nao durante o download nem para versao dispensada.
    #[test]
    fn banner_obedece_disponibilidade_download_e_dispensa() {
        assert!(aviso_deve_aparecer(true, false, Some("0.21.4"), ""));
        assert!(!aviso_deve_aparecer(false, false, Some("0.21.4"), ""));
        assert!(!aviso_deve_aparecer(true, true, Some("0.21.4"), ""));
        assert!(!aviso_deve_aparecer(true, false, Some("0.21.4"), "0.21.4"));
        assert!(!aviso_deve_aparecer(true, false, None, ""));
        assert!(aviso_deve_aparecer(true, false, Some("0.21.5"), "0.21.4"));
    }

    // Falha manual mostra erro sem apagar a atualizacao conhecida; automatica fica silenciosa.
    #[test]
    fn falha_da_verificacao_preserva_aviso_e_respeita_modo() {
        let anterior = StatusAtualizacao::Disponivel {
            versao: "0.21.4".to_string(),
            instalado: true,
        };
        let erro = ErroAtualizacao::VerificarConexao;
        let (disponivel, status) =
            efeito_falha_verificacao(true, true, &anterior, erro.clone());
        assert!(disponivel);
        assert_eq!(status, StatusAtualizacao::Erro(erro.clone()));
        let (disponivel, status) = efeito_falha_verificacao(false, true, &anterior, erro);
        assert!(disponivel);
        assert_eq!(status, anterior);
    }

    // Clicar em verificar durante a consulta automatica promove o pedido para manual.
    #[test]
    fn manual_durante_verificacao_automatica_promove_pedido() {
        assert_eq!(
            acao_verificacao(false, false, false),
            AcaoVerificacao::Iniciar { manual: false }
        );
        assert_eq!(
            acao_verificacao(false, false, true),
            AcaoVerificacao::Iniciar { manual: true }
        );
        assert_eq!(
            acao_verificacao(true, false, false),
            AcaoVerificacao::Ignorar
        );
        assert_eq!(
            acao_verificacao(true, false, true),
            AcaoVerificacao::PromoverManual
        );
        assert_eq!(
            acao_verificacao(false, true, true),
            AcaoVerificacao::Ignorar
        );
        assert_eq!(
            acao_verificacao(true, true, true),
            AcaoVerificacao::Ignorar
        );
    }
}
