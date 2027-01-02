//! Temporizadores de diagnóstico visual usados em testes de tela.
//!
//! GT_CAPTURA salva um instantâneo em PPM e fecha o aplicativo;
//! GT_TROCAR_IDIOMA troca o idioma depois de abrir. Fora de teste,
//! nenhuma das duas variáveis está definida e nada acontece.

use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};

use crate::{janela_app, Dados, MainWindow};

/// Liga os temporizadores de captura e de troca de idioma.
/// Os temporizadores devolvidos precisam ficar vivos até o fim do loop.
pub(crate) fn registrar(ui: &MainWindow) -> (Timer, Timer) {
    let timer_captura = Timer::default();
    if let Ok(caminho) = std::env::var("GT_CAPTURA") {
        if !caminho.trim().is_empty() {
            let atraso = std::env::var("GT_CAPTURA_MS")
                .ok()
                .and_then(|valor| valor.parse::<u64>().ok())
                .unwrap_or(1500);
            let ui_captura = ui.as_weak();
            timer_captura.start(
                TimerMode::SingleShot,
                Duration::from_millis(atraso),
                move || {
                    let Some(ui) = ui_captura.upgrade() else {
                        return;
                    };
                    let Ok(quadro) = ui.window().take_snapshot() else {
                        janela_app::fechar(&ui);
                        return;
                    };
                    let mut ppm =
                        format!("P6\n{} {}\n255\n", quadro.width(), quadro.height()).into_bytes();
                    for pixel in quadro.as_slice() {
                        ppm.extend_from_slice(&[pixel.r, pixel.g, pixel.b]);
                    }
                    let _ = std::fs::write(&caminho, ppm);
                    janela_app::fechar(&ui);
                },
            );
        }
    }
    let timer_troca = Timer::default();
    if let Ok(destino) = std::env::var("GT_TROCAR_IDIOMA") {
        if !destino.trim().is_empty() {
            let ui_troca = ui.as_weak();
            timer_troca.start(TimerMode::SingleShot, Duration::from_millis(1000), move || {
                if let Some(ui) = ui_troca.upgrade() {
                    ui.global::<Dados>()
                        .invoke_config_idioma_mudou(slint::SharedString::from(destino.clone()));
                }
            });
        }
    }
    (timer_captura, timer_troca)
}
