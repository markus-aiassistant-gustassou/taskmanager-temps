//! Script de compilacao: gera o codigo Rust da interface Slint e embute o
//! instalador do PawnIO quando GT_PAWNIO_SETUP_EXE aponta para o arquivo.

use std::env;
use std::path::{Path, PathBuf};

fn main() {
    slint_build::compile("ui/main.slint").expect("compilar ui/main.slint");
    println!("cargo:rerun-if-env-changed=GT_PAWNIO_SETUP_EXE");
    let expressao = match env::var_os("GT_PAWNIO_SETUP_EXE") {
        Some(caminho) if Path::new(&caminho).exists() => {
            println!("cargo:rerun-if-changed={}", caminho.to_string_lossy());
            format!("include_bytes!(r#\"{}\"#)", caminho.to_string_lossy())
        }
        _ => "&[]".to_string(),
    };
    let destino = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR do build")).join("pawnio_setup.rs");
    std::fs::write(
        &destino,
        format!("pub static PAWNIO_SETUP: &[u8] = {expressao};\n"),
    )
    .expect("gravar pawnio_setup.rs");
}
