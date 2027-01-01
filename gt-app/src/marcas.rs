//! Marcas opcionais de tempo da abertura, ligadas por GT_DIAGNOSTICO_TEMPO.

use std::sync::OnceLock;
use std::time::Instant;

static ORIGEM: OnceLock<Instant> = OnceLock::new();
static LIGADAS: OnceLock<bool> = OnceLock::new();

/// Verdadeiro quando as marcas foram pedidas pelo ambiente.
fn ligadas() -> bool {
    *LIGADAS.get_or_init(|| {
        std::env::var_os("GT_DIAGNOSTICO_TEMPO")
            .is_some_and(|valor| !valor.is_empty())
    })
}

/// Guarda o instante inicial do aplicativo.
pub fn iniciar() {
    let _ = ORIGEM.get_or_init(Instant::now);
    let _ = ligadas();
}

/// Grava uma marca em stderr, quando as marcas estao ligadas.
pub fn marcar(evento: &str) {
    if !ligadas() {
        return;
    }
    let origem = *ORIGEM.get_or_init(Instant::now);
    eprintln!(
        "[tempo] {} {:.1} ms",
        evento,
        origem.elapsed().as_secs_f64() * 1000.0
    );
}
