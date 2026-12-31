//! Registro dos callbacks de dialogos, menu e acoes de cabecalho.

use std::cell::RefCell;
use std::rc::Rc;

use gt_core::idioma::{self, dialogo};
use gt_platform::acoes_shell;
use slint::ComponentHandle;

use crate::acoes_paginas;
use crate::dialogos::{
    caixa_clicada, confirmar_dialogo, fechar_dialogo, fechar_menu, menu_item_clicado,
    perguntar_pawnio, texto,
};
use crate::estado::EstadoApp;
use crate::{Dados, MainWindow};

/// Liga os callbacks de dialogos, menu e acoes de cabecalho.
pub fn registrar_callbacks_dialogos(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_menu_contexto(move |tipo, id, x, y| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        crate::menus::abrir_menu_contexto(&ui, &mut est, &tipo, id, x, y);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_menu_item_clicado(move |indice| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        menu_item_clicado(&ui, &mut est, indice);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_menu_fechado(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        fechar_menu(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_dialogo_confirmado(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        confirmar_dialogo(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_dialogo_cancelado(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        fechar_dialogo(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_caixa_clicada(move |indice| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        caixa_clicada(&ui, &mut est, indice);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_acao_cabecalho(move |nome| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        acoes_paginas::acao_cabecalho(&ui, &mut est, &nome);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_instalar_pawnio(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        perguntar_pawnio(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_procurar_arquivo(move || {
        let idioma = estado_cb.borrow().idioma;
        let titulo = idioma::texto(idioma, dialogo::DIALOGO_PROCURAR_TITULO);
        let filtro = montar_filtro_arquivos(
            idioma::texto(idioma, dialogo::ARQUIVO_FILTRO_TODOS),
            idioma::texto(idioma, dialogo::ARQUIVO_FILTRO_PROGRAMAS),
        );
        let Some(caminho) = acoes_shell::procurar_arquivo(titulo, &filtro) else {
            return;
        };
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        ui.global::<Dados>()
            .set_nova_tarefa_texto(texto(format!("\"{caminho}\"")));
    });
}

/// Monta os pares descricao e padrao exigidos por `GetOpenFileNameW`.
fn montar_filtro_arquivos(todos: &str, programas: &str) -> String {
    format!("{todos}\0*.*\0{programas}\0*.exe\0")
}

#[cfg(test)]
mod test {
    use super::montar_filtro_arquivos;

    // O filtro precisa alternar descricao e padrao, terminando com zero duplo.
    #[test]
    fn filtro_tem_pares_de_descricao_e_padrao() {
        let filtro = montar_filtro_arquivos("Todos os arquivos", "Programas (*.exe)");
        assert_eq!(
            filtro,
            "Todos os arquivos\0*.*\0Programas (*.exe)\0*.exe\0"
        );
    }
}
