//! Ganchos de diagnostico para abrir telas e simular atualizacao em capturas.

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

use crate::callbacks_atualizacao;
use crate::estado::EstadoApp;
use crate::{Dados, MainWindow};

/// Abre a pagina e a barra laterais pedidas pelas variaveis de captura.
pub(crate) fn preparar_janela(ui: &MainWindow) {
    // Captura diagnostica: GT_ABRIR_NOTAS abre a janela de notas ao iniciar.
    if std::env::var_os("GT_ABRIR_NOTAS").is_some() {
        ui.global::<Dados>().invoke_abrir_notas_atualizacao();
    }
    // Captura diagnostica: GT_PAGINA_TESTE abre a pagina pelo indice, de 0 a 8.
    if let Ok(valor) = std::env::var("GT_PAGINA_TESTE") {
        if let Ok(indice) = valor.trim().parse::<i32>() {
            if (0..=8).contains(&indice) {
                ui.set_pagina_atual(indice);
                ui.invoke_pagina_mudou(indice);
            }
        }
    }
    // Captura diagnostica: GT_BARRA_ABERTA mantem a barra lateral aberta em janela estreita.
    if std::env::var_os("GT_BARRA_ABERTA").is_some() {
        ui.set_barra_escolha_manual(true);
        ui.set_colapsada(false);
    }
}

/// Usa a versao simulada da captura ou dispara a consulta automatica de atualizacao.
pub(crate) fn iniciar_atualizacao(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let mut est = estado.borrow_mut();
    if let Ok(versao) = std::env::var("GT_ATUALIZACAO_SIMULADA") {
        if !versao.trim().is_empty() {
            callbacks_atualizacao::simular_atualizacao_disponivel(ui, &mut est, &versao);
            return;
        }
    }
    callbacks_atualizacao::iniciar_verificacao(ui, &mut est, false);
}
