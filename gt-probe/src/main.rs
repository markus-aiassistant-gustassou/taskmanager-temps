//! Sonda de diagnostico do taskmanager-temps, sem abrir a interface.

mod atualizacao;
mod bandeja;
mod desempenho;
mod historico;
mod paginas;
mod processos;
mod sensores;
mod sensores_unificados;
mod tempos;

/// Ponto de entrada da sonda: escolhe o tema pelo primeiro argumento.
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("processos") => processos::sondar(),
        Some("desempenho") => desempenho::sondar(),
        Some("paginas") => paginas::sondar(),
        Some("historico") => historico::sondar(),
        Some("sensores") => sensores_unificados::sondar(),
        Some("atualizacao") => {
            if !atualizacao::sondar() {
                std::process::exit(1);
            }
        }
        Some("bandeja") => bandeja::sondar(),
        Some("tempos") => tempos::sondar(),
        _ => sensores::sondar(),
    }
}
