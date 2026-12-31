//! Callbacks da interface e recebimento das respostas de atualizacao.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use gt_platform::atualizador;
use gt_platform::diagnostico;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::estado_paginas::{PedidoAtualizacao, RespostaAtualizacao};
use crate::modelos_desempenho;
use crate::modelos_listas;
use crate::paginas::{aplicar_config_dados, texto};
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
                    Ok((verificacao, instalado)) => {
                        est.paginas.atual_instalado = instalado;
                        let info = verificacao.info.clone();
                        est.paginas.atual_info = if verificacao.tem_atualizacao {
                            info.clone()
                        } else {
                            None
                        };
                        let status = if verificacao.tem_atualizacao {
                            match &info {
                                Some(info) => format!(
                                    "Versão {} disponível.{}",
                                    info.versao,
                                    if instalado {
                                        ""
                                    } else {
                                        " Esta cópia é portátil: use o instalador para poder atualizar pelo próprio programa."
                                    }
                                ),
                                None => "Não foi possível verificar atualizações agora. Tente novamente em alguns instantes.".to_string(),
                            }
                        } else {
                            format!(
                                "Você já está na versão mais recente ({}).{}",
                                verificacao.versao_atual,
                                if instalado { "" } else { " Esta é uma cópia portátil." }
                            )
                        };
                        dados.set_atualizacao_status(texto(status));
                        dados.set_atualizacao_disponivel(
                            verificacao.tem_atualizacao && instalado && info.is_some(),
                        );
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Verificar", erro.mensagem());
                        dados.set_atualizacao_status(texto(erro.mensagem().to_string()));
                        dados.set_atualizacao_disponivel(false);
                    }
                }
            }
            RespostaAtualizacao::Baixado(resultado) => {
                est.paginas.atual_baixando = false;
                est.paginas.atual_progresso = None;
                match resultado {
                    Ok(caminho) => {
                        dados.set_atualizacao_status(texto(
                            "Download conferido. Instalando a atualização: o programa vai fechar e reabrir.",
                        ));
                        if atualizador::iniciar_instalador(&caminho.to_string_lossy()) {
                            let _ = ui.hide();
                            let _ = slint::quit_event_loop();
                        } else {
                            dados.set_atualizacao_status(texto(
                                "Não foi possível iniciar o instalador. Tente de novo em alguns instantes.",
                            ));
                        }
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Instalar", erro.mensagem());
                        dados.set_atualizacao_status(texto(erro.mensagem().to_string()));
                        dados.set_atualizacao_disponivel(
                            est.paginas.atual_info.is_some() && est.paginas.atual_instalado,
                        );
                    }
                }
            }
        }
    }
    if est.paginas.atual_baixando {
        if let (Some(progresso), Some(info)) = (
            est.paginas.atual_progresso.as_ref(),
            est.paginas.atual_info.as_ref(),
        ) {
            let porcentagem = progresso.load(Ordering::Relaxed);
            dados.set_atualizacao_status(texto(format!(
                "Baixando a versão {}... {}%",
                info.versao, porcentagem
            )));
        }
    }
}

/// Liga os callbacks do modelo global de dados.
pub fn registrar_callbacks(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_processo_clicado(move |pid| {
        let pid = pid.max(0) as u32;
        estado_cb.borrow_mut().paginas.selecionado_pid = pid;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_processo_selecionado(pid as i32);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_processo_duplo_clique(move |pid| {
        let pid = pid.max(0) as u32;
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.selecionado_pid = pid;
        est.paginas.det_pid = 0;
        est.paginas.det_ultimo = None;
        est.pagina = 6;
        if ui.get_pausado() {
            ui.set_pausado(false);
            est.pausado = false;
        }
        ui.set_pagina_atual(6);
        let dados_ui = ui.global::<Dados>();
        dados_ui.set_processo_selecionado(pid as i32);
        dados_ui.set_detalhe_selecionado(pid as i32);
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_clicado(move |pid| {
        let pid = pid.max(0) as u32;
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.selecionado_pid = pid;
        est.paginas.det_pid = 0;
        est.paginas.det_ultimo = None;
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_duplo_clique(move |pid| {
        let pid = pid.max(0) as u32;
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.selecionado_pid = pid;
        est.paginas.det_pid = 0;
        est.paginas.det_ultimo = None;
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_fechar(move || {
        {
            let mut est = estado_cb.borrow_mut();
            est.paginas.selecionado_pid = 0;
            est.paginas.det_pid = 0;
            est.paginas.det_ultimo = None;
        }
        if let Some(ui) = ui_fraca.upgrade() {
            let dados_ui = ui.global::<Dados>();
            dados_ui.set_detalhe_selecionado(0);
            dados_ui.set_processo_selecionado(0);
            dados_ui.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<
                crate::LinhaInfo,
            >::new())));
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_cartao_clicado(move |id| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.cartao = id.clamp(0, 4) as usize;
        modelos_desempenho::definir_desempenho(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_inicializacao_clicado(move |indice| {
        estado_cb.borrow_mut().paginas.inicializacao_selecionada = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_inicializacao_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_inicializacao_duplo_clique(move |indice| {
        estado_cb.borrow_mut().paginas.inicializacao_selecionada = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_inicializacao_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_usuario_clicado(move |indice| {
        estado_cb.borrow_mut().paginas.usuario_selecionado = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_usuarios_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_servico_clicado(move |indice| {
        estado_cb.borrow_mut().paginas.servico_selecionado = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_servicos_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_tema_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.tema = valor.to_string();
        salvar_config(&mut est);
        let contraste = gt_platform::janela::alto_contraste_ativo();
        let escuro = crate::tema::escuro_pela_configuracao(&est.config.tema);
        crate::tema::aplicar(&ui, escuro, contraste);
        if let Some(alca) = crate::alca_da_janela(&ui) {
            let _ = gt_platform::janela::aplicar_modo_escuro_na_moldura(alca, escuro);
        }
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_pagina_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.pagina_inicial = valor.to_string();
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_velocidade_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.velocidade_atualizacao = valor.to_string();
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_opcao_mudou(move |nome, valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        match nome.as_str() {
            "SempreVisivel" => {
                est.config.sempre_visivel = valor;
                ui.set_sempre_visivel(valor);
            }
            "MinimizarEmUso" => est.config.minimizar_em_uso = valor,
            "OcultarAoMinimizar" => est.config.ocultar_ao_minimizar = valor,
            "MostrarNomeCompletoDaConta" => est.config.mostrar_nome_completo_da_conta = valor,
            "MostrarHistoricoDeTodosOsProcessos" => est.config.mostrar_historico_todos = valor,
            "PerguntarAntesDoModoDeEficiencia" => est.config.perguntar_antes_eficiencia = valor,
            "SeguirSelecionado" => est.config.seguir_selecionado = valor,
            _ => {}
        }
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_verificar_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        if est.paginas.atual_pendente || est.paginas.atual_baixando {
            return;
        }
        est.paginas.atual_pendente = true;
        let dados_ui = ui.global::<Dados>();
        dados_ui.set_atualizacao_status(texto("Verificando atualizações no GitHub..."));
        dados_ui.set_atualizacao_disponivel(false);
        est.paginas
            .atual_worker
            .pedir(PedidoAtualizacao::Verificar(env!("CARGO_PKG_VERSION").to_string()));
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_instalar_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        if est.paginas.atual_baixando {
            return;
        }
        let Some(info) = est.paginas.atual_info.clone() else {
            return;
        };
        let progresso = Arc::new(AtomicU32::new(0));
        est.paginas.atual_baixando = true;
        est.paginas.atual_progresso = Some(Arc::clone(&progresso));
        let dados_ui = ui.global::<Dados>();
        dados_ui.set_atualizacao_status(texto(format!(
            "Baixando a versão {}... 0%",
            info.versao
        )));
        est.paginas
            .atual_worker
            .pedir(PedidoAtualizacao::Baixar { info, progresso });
    });
}
