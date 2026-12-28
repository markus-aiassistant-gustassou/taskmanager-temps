//! Script de compilacao: gera o codigo Rust da interface Slint.

fn main() {
    slint_build::compile("ui/main.slint").expect("compilar ui/main.slint");
}
