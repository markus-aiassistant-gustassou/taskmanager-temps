//! Callbacks da interface.

use std::cell::RefCell;
use std::rc::Rc;

use gt_core::idioma::{self, config, erros, telas};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::callbacks_atualizacao::salvar_config;
use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::modelos_desempenho_cartoes;
use crate::modelos_listas;
use crate::paginas::aplicar_config_dados;
use crate::{Dados, MainWindow};
/// Liga os callbacks do modelo global de dados.
pub fn registrar_callbacks(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_processo_clicado(move |pid| {
        let pid = pid.max(0) as u32;
        let mut est = estado_cb.borrow_mut();
        let Some(identidade) = crate::modelos_selecao::identidade_por_pid(&est, pid) else {
            return;
        };
        est.paginas.selecionado = Some(identidade);
        drop(est);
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
        let Some(identidade) = crate::modelos_selecao::identidade_por_pid(&est, pid) else {
            return;
        };
        est.paginas.selecionado = Some(identidade);
        est.paginas.det_identidade = None;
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
        let Some(identidade) = crate::modelos_selecao::identidade_por_pid(&est, pid) else {
            return;
        };
        est.paginas.selecionado = Some(identidade);
        est.paginas.det_identidade = None;
        est.paginas.det_ultimo = None;
        ui.global::<Dados>().set_processo_selecionado(pid as i32);
        ui.global::<Dados>().set_detalhe_selecionado(pid as i32);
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
        let Some(identidade) = crate::modelos_selecao::identidade_por_pid(&est, pid) else {
            return;
        };
        est.paginas.selecionado = Some(identidade);
        est.paginas.det_identidade = None;
        est.paginas.det_ultimo = None;
        ui.global::<Dados>().set_processo_selecionado(pid as i32);
        ui.global::<Dados>().set_detalhe_selecionado(pid as i32);
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_fechar(move || {
        {
            let mut est = estado_cb.borrow_mut();
            est.paginas.selecionado = None;
            est.paginas.det_identidade = None;
            est.paginas.det_ultimo = None;
            let titulo = idioma::texto(est.idioma, telas::DETALHE_TITULO_INICIAL);
            if let Some(ui) = ui_fraca.upgrade() {
                let dados_ui = ui.global::<Dados>();
                dados_ui.set_detalhe_selecionado(-1);
                dados_ui.set_processo_selecionado(-1);
                dados_ui.set_detalhe_titulo(SharedString::from(titulo));
                dados_ui.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<
                    crate::LinhaInfo,
                >::new())));
            }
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
        modelos_desempenho_cartoes::definir_desempenho(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_inicializacao_clicado(move |indice| {
        let mut est = estado_cb.borrow_mut();
        let selecionado = crate::modelos_selecao::item_inicializacao_at(&est, indice);
        est.paginas.inicializacao_selecionada = selecionado.map(|item| item.chave);
        let novo_indice = if est.paginas.inicializacao_selecionada.is_some() { indice } else { -1 };
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_inicializacao_selecionado(novo_indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_inicializacao_duplo_clique(move |indice| {
        let mut est = estado_cb.borrow_mut();
        let selecionado = crate::modelos_selecao::item_inicializacao_at(&est, indice);
        est.paginas.inicializacao_selecionada = selecionado.map(|item| item.chave);
        let novo_indice = if est.paginas.inicializacao_selecionada.is_some() { indice } else { -1 };
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_inicializacao_selecionado(novo_indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_usuario_clicado(move |indice| {
        let mut est = estado_cb.borrow_mut();
        let sessao = crate::modelos_selecao::usuario_at(&est, indice);
        est.paginas.usuario_selecionado =
            sessao.map(|sessao| sessao.sessao_id.max(0) as u32);
        let novo_indice = if est.paginas.usuario_selecionado.is_some() { indice } else { -1 };
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_usuarios_selecionado(novo_indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_servico_clicado(move |indice| {
        let mut est = estado_cb.borrow_mut();
        let servico = crate::modelos_selecao::servico_at(&est, indice);
        est.paginas.servico_selecionado = servico.map(|servico| servico.nome);
        let novo_indice = if est.paginas.servico_selecionado.is_some() { indice } else { -1 };
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_servicos_selecionado(novo_indice);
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
        if let Some(alca) = crate::janela_app::alca_da_janela(&ui) {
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
            "AlertarTemperatura" => {
                est.config.alerta_temperatura_ligado = valor;
                est.paginas.alerta.rearmar();
            }
            "IniciarComWindows" => {
                if gt_platform::inicio_windows::definir(valor) {
                    est.config.iniciar_com_windows = valor;
                } else {
                    est.config.iniciar_com_windows = false;
                    gt_platform::diagnostico::registrar(
                        "IniciarComWindows",
                        "Falha ao gravar a par do Windows no registro do usuario.",
                    );
                }
            }
            _ => {}
        }
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
        if nome.as_str() == "MostrarHistoricoDeTodosOsProcessos" && est.pagina == 3 {
            modelos_listas::definir_historico(&ui, &mut est);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_limite_alerta_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.limite_alerta_temperatura_c = valor;
        est.paginas.alerta.rearmar();
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_idioma_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        crate::idioma_app::definir_idioma(&ui, &mut est, valor.as_str());
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_verificar_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        crate::callbacks_atualizacao::iniciar_verificacao(&ui, &mut est, true);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_fechar_aviso_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        let Some(versao) = est
            .paginas
            .atual_info
            .as_ref()
            .map(|info| info.versao.clone())
        else {
            return;
        };
        est.config.atualizacao_dispensada = versao;
        crate::callbacks_atualizacao::salvar_config(&mut est);
        crate::idioma_app::aplicar_aviso_atualizacao(&ui.global::<Dados>(), &est);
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
        let idioma = est.idioma;
        let titulo = idioma::texto(idioma, erros::ATUALIZACAO_CONFIRMAR_TITULO);
        let mensagem = idioma::formatar(
            idioma,
            erros::ATUALIZACAO_CONFIRMAR_MSG,
            &[info.versao.as_str()],
        );
        let botao = idioma::texto(idioma, config::CONFIG_BAIXAR_INSTALAR);
        crate::dialogos::abrir_confirmar(
            &ui,
            &mut est,
            titulo,
            &mensagem,
            botao,
            AcaoPendente::BaixarAtualizacao,
        );
    });

    crate::callbacks_lista::registrar(ui, estado);
}
