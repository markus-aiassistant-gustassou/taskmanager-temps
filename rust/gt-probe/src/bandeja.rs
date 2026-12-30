//! Sonda da bandeja: mostra o icone por alguns segundos e registra comandos.

use std::time::{Duration, Instant};

use gt_platform::bandeja::Bandeja;

/// Cria a bandeja, mostra por quatro segundos e oculta.
pub fn sondar() {
    let Some(bandeja) = Bandeja::nova() else {
        println!("BANDEJA_ERRO criacao");
        return;
    };
    let mostrou = bandeja.mostrar();
    println!("bandeja mostrou={mostrou}");
    if mostrou {
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_secs(4) {
            while let Some(comando) = bandeja.tentar_comando() {
                println!("comando={comando:?}");
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        println!("ocultar={}", bandeja.ocultar());
    }
    println!("bandeja ok");
}
