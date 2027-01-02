//! Registro dos callbacks de lista: ordenação, teclado, histórico e colunas.

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

use crate::callbacks_lista::{aplicar_ordem, publicar_ordens, tratar_tecla};
use crate::estado::EstadoApp;
use crate::{modelos_selecao, teclas, Dados, MainWindow};

/// Liga ordenação pelo cabeçalho, teclado das listas, clique no histórico e redimensionamento das colunas.
pub fn registrar(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();
    let estado_digito = Rc::clone(estado);
    dados.on_pagina_do_digito(move |texto| {
        let est = estado_digito.borrow();
        if !est.modulos.ligado(gt_core::modulos::ModuloId::AtalhosTeclado) {
            return -1;
        }
        let Some(pagina) = teclas::pagina_do_digito(texto.as_str()) else {
            return -1;
        };
        let modulo = [
            gt_core::modulos::ModuloId::PaginaProcessos,
            gt_core::modulos::ModuloId::PaginaDesempenho,
            gt_core::modulos::ModuloId::PaginaTemperaturas,
            gt_core::modulos::ModuloId::PaginaHistorico,
            gt_core::modulos::ModuloId::PaginaInicializacao,
            gt_core::modulos::ModuloId::PaginaUsuarios,
            gt_core::modulos::ModuloId::PaginaDetalhes,
            gt_core::modulos::ModuloId::PaginaServicos,
        ]
        .get(pagina)
        .copied();
        match modulo {
            Some(id) if !est.modulos.ligado(id) => -1,
            _ => pagina as i32,
        }
    });
    publicar_ordens(&dados, &estado.borrow());

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_ordenar_cabecalho(move |pagina, coluna| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        aplicar_ordem(&ui, &mut est, pagina.as_str(), coluna.as_str());
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_tecla_lista(move |acao| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        tratar_tecla(&ui, &mut est, acao.as_str());
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_historico_clicado(move |indice| {
        let mut est = estado_cb.borrow_mut();
        let chave = if indice >= 0 {
            modelos_selecao::historico_exibidos(&est)
                .get(indice as usize)
                .map(|item| item.chave.clone())
        } else {
            None
        };
        let valido = chave.is_some();
        est.paginas.historico_selecionado = chave;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>()
                .set_historico_selecionado(if valido { indice } else { -1 });
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_exportar_historico(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        if !est.modulos.ligado(gt_core::modulos::ModuloId::ExportarHistoricoCsv)
            || !est.modulos.ligado(gt_core::modulos::ModuloId::AcaoExportarCsv)
        {
            return;
        }
        crate::exportar_csv::executar(&ui, &mut est);
    });

    crate::colunas::registrar(&dados, estado);
}
