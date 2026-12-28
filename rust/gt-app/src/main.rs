use slint::ComponentHandle;

slint::include_modules!();

fn main() {
    let ui = MainWindow::new().expect("criar janela principal");

    let fraca = ui.as_weak();
    ui.on_pagina_mudou(move |indice| {
        if let Some(ui) = fraca.upgrade() {
            ui.set_pagina_atual(indice);
        }
    });

    let fraca = ui.as_weak();
    ui.on_minimizar(move || {
        if let Some(ui) = fraca.upgrade() {
            ui.window().set_minimized(true);
        }
    });

    let fraca = ui.as_weak();
    ui.on_maximizar(move || {
        if let Some(ui) = fraca.upgrade() {
            let janela = ui.window();
            janela.set_maximized(!janela.is_maximized());
        }
    });

    let fraca = ui.as_weak();
    ui.on_fechar(move || {
        if let Some(ui) = fraca.upgrade() {
            let _ = ui.hide();
        }
    });

    ui.run().expect("executar a janela");
}
