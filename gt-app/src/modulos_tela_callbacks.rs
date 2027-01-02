//! Callbacks da tela Configurações gerada pelo catálogo.
//!
//! Alternar módulo, ciclar escolha, clicar ação e salvar perfil. Cada
//! callback roda só no gesto do usuário e reconstrói o modelo ao fim.

use gt_core::modulos::ModuloId;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::modulos_tela::{ciclar_escolha, montar_modelo, txt};
use crate::{Dados, MainWindow};

/// Liga os callbacks da tela gerada de Configurações.
pub(crate) fn registrar(ui: &MainWindow, estado: &std::rc::Rc<std::cell::RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_config_modulo_mudou(move |chave, valor| {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let Some(id) = ModuloId::de_chave(chave.as_str()) else { return };
        let mut est = estado_cb.borrow_mut();
        crate::modulos_ui::aplicar(&ui, &mut est, id, valor);
        montar_modelo(&ui, &est);
    });
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_config_escolha_ciclo(move |campo| {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let mut est = estado_cb.borrow_mut();
        ciclar_escolha(&ui, &mut est, campo.as_str());
        montar_modelo(&ui, &est);
    });
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_config_acao_clicou(move |campo| {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let dados = ui.global::<Dados>();
        match campo.as_str() {
            "salvar-perfil" => {
                dados.set_perfil_nome_texto(slint::SharedString::default());
                dados.set_perfil_dialogo_visivel(true);
                return;
            }
            "perfil-padrao" | "restaurar-modulos" => {
                let mut est = estado_cb.borrow_mut();
                est.config.restaurar_modulos_padrao();
                crate::callbacks_atualizacao::salvar_config(&mut est);
                crate::modulos_ui::recarregar(&ui, &mut est);
                montar_modelo(&ui, &est);
                return;
            }
            _ if campo.as_str().starts_with("perfil:") => {
                let nome = campo.as_str()[7..].to_string();
                let mut est = estado_cb.borrow_mut();
                if est.config.aplicar_perfil_modulos(&nome) {
                    crate::callbacks_atualizacao::salvar_config(&mut est);
                    crate::modulos_ui::recarregar(&ui, &mut est);
                }
                montar_modelo(&ui, &est);
                return;
            }
            _ => {}
        }
        let permitido = {
            let est = estado_cb.borrow();
            match campo.as_str() {
                "verificar" => est.modulos.ligado(ModuloId::VerificarAtualizacao),
                "notas" => est.modulos.ligado(ModuloId::NotasDeAtualizacao),
                "baixar" => est.modulos.ligado(ModuloId::BaixarEInstalarAtualizacao),
                "substituir" => est.modulos.ligado(ModuloId::SubstituirGerenciadorTarefas),
                "abertura" => est.modulos.ligado(ModuloId::AberturaSemAdministrador),
                _ => false,
            }
        };
        if !permitido {
            return;
        }
        match campo.as_str() {
            "verificar" => dados.invoke_verificar_atualizacao(),
            "notas" => dados.invoke_abrir_notas_atualizacao(),
            "baixar" => dados.invoke_instalar_atualizacao(),
            "substituir" => dados.invoke_avancado_substituicao_alternar(),
            "abertura" => dados.invoke_avancado_abertura_alternar(),
            _ => {}
        }
        let est = estado_cb.borrow();
        montar_modelo(&ui, &est);
    });
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_perfil_salvar_confirmado(move || {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let dados = ui.global::<Dados>();
        let nome = dados.get_perfil_nome_texto().to_string();
        let mut est = estado_cb.borrow_mut();
        match est.config.salvar_perfil_modulos(&nome) {
            Ok(()) => {
                crate::callbacks_atualizacao::salvar_config(&mut est);
                dados.set_perfil_dialogo_visivel(false);
                montar_modelo(&ui, &est);
            }
            Err(erro) => {
                use gt_core::perfis_modulos::ErroPerfilModulos;
                let chave = match erro {
                    ErroPerfilModulos::NomeInvalido => "PERFIL_ERRO_NOME",
                    ErroPerfilModulos::NomeRepetido => "PERFIL_ERRO_REPETIDO",
                    ErroPerfilModulos::LimiteExcedido => "PERFIL_ERRO_MAXIMO",
                    ErroPerfilModulos::ConjuntoIdentico => "PERFIL_ERRO_IDENTICO",
                };
                let titulo = txt(&est, "PERFIL_SALVAR_TITULO");
                let mensagem = txt(&est, chave);
                dados.set_perfil_dialogo_visivel(false);
                crate::dialogos::abrir_aviso(&ui, &mut est, &titulo, &mensagem);
            }
        }
    });
    let ui_fraca = ui.as_weak();
    dados.on_perfil_cancelar(move || {
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_perfil_dialogo_visivel(false);
        }
    });
}

