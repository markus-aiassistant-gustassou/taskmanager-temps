//! Ponto de entrada do aplicativo e ligacao dos callbacks da janela Slint.

use std::error::Error;

use slint::ComponentHandle;

slint::include_modules!();

// Abre a janela, liga os callbacks e executa o loop da interface.
fn main() {
    if let Err(erro) = executar() {
        eprintln!("Nao foi possivel abrir o Gerenciador de Tarefas: {erro}");
        std::process::exit(1);
    }
}

/// Cria a janela principal, liga os callbacks e roda o loop da interface.
///
/// # Errors
///
/// Retorna erro quando a plataforma nao consegue criar a janela ou o loop
/// da interface termina com falha.
fn executar() -> Result<(), Box<dyn Error>> {
    let ui = MainWindow::new()?;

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
            if let Err(erro) = ui.hide() {
                eprintln!("Nao foi possivel fechar a janela: {erro}");
            }
        }
    });

    ui.run()?;
    Ok(())
}
