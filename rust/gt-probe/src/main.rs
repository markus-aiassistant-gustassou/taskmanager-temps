//! Sonda de diagnostico do taskmanager-temps, sem abrir a interface.

mod desempenho;
mod processos;
mod sensores;

/// Ponto de entrada da sonda: escolhe o tema pelo primeiro argumento.
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("processos") => processos::sondar(),
        Some("desempenho") => desempenho::sondar(),
        _ => sensores::sondar(),
    }
}
