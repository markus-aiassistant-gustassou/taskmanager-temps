//! Janela nativa: handle, bandeja e fechamento.

use gt_platform::janela;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::MainWindow;

/// Handle nativo da janela, para as chamadas do Windows.
pub(crate) fn alca_da_janela(ui: &MainWindow) -> Option<isize> {
    let janela = ui.window();
    let alca = janela.window_handle();
    let bruto = HasWindowHandle::window_handle(&alca).ok()?;
    match bruto.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get() as isize),
        _ => None,
    }
}

/// Esconde a janela minimizada e mostra o icone na bandeja.
pub(crate) fn ocultar_para_bandeja(ui: &MainWindow, est: &mut EstadoApp) {
    if est.oculto_bandeja {
        return;
    }
    let mostrou = est
        .bandeja
        .as_ref()
        .is_some_and(|bandeja| bandeja.mostrar());
    if mostrou {
        est.oculto_bandeja = true;
        est.ativa = false;
        if ui.hide().is_err() {
            est.oculto_bandeja = false;
            est.ativa = true;
            if let Some(bandeja) = est.bandeja.as_ref() {
                let _ = bandeja.ocultar();
            }
        }
    } else {
        gt_platform::diagnostico::registrar(
            "Bandeja",
            "Nao foi possivel mostrar o icone da bandeja.",
        );
    }
}

/// Volta com a janela escondida na bandeja.
pub(crate) fn restaurar_da_bandeja(ui: &MainWindow, est: &mut EstadoApp) {
    if !est.oculto_bandeja {
        return;
    }
    est.oculto_bandeja = false;
    if let Some(bandeja) = est.bandeja.as_ref() {
        let _ = bandeja.ocultar();
    }
    ui.window().set_minimized(false);
    let _ = ui.show();
    if let Some(alca) = alca_da_janela(ui) {
        let _ = janela::trazer_para_frente(alca);
    }
    est.foco_anterior = None;
}

/// Fecha o aplicativo e encerra o loop da interface.
pub(crate) fn fechar(ui: &MainWindow) {
    let _ = ui.hide();
    let _ = slint::quit_event_loop();
}
