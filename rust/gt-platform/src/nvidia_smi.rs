//! Cache da chamada ao nvidia-smi para temperatura, clocks e potencia.

use crate::processo_externo;

/// Valores recentes do nvidia-smi, chamado no maximo a cada 5 segundos.
#[derive(Debug, Clone, Default)]
pub(crate) struct CacheNvidia {
    pub(crate) temp: f64,
    pub(crate) clock: f64,
    pub(crate) mem: f64,
    pub(crate) power: f64,
}

/// Uma chamada ao nvidia-smi com temperatura, clocks e potencia.
pub(crate) fn executar() -> Option<CacheNvidia> {
    let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut caminho = std::path::PathBuf::from(&raiz).join("System32").join("nvidia-smi.exe");
    if !caminho.exists() {
        let programas = std::env::var_os("ProgramFiles").unwrap_or_else(|| "C:\\Program Files".into());
        caminho = std::path::PathBuf::from(programas)
            .join("NVIDIA Corporation")
            .join("NVSMI")
            .join("nvidia-smi.exe");
        if !caminho.exists() {
            return None;
        }
    }
    let texto = processo_externo::executar(
        &caminho.to_string_lossy(),
        "--query-gpu=temperature.gpu,clocks.gr,clocks.mem,power.draw --format=csv,noheader,nounits",
        1500,
    )?;
    let primeira = texto.lines().next().unwrap_or("");
    let partes: Vec<&str> = primeira.split(',').map(|p| p.trim()).collect();
    if partes.is_empty() {
        return None;
    }
    let ler = |indice: usize| -> f64 {
        partes
            .get(indice)
            .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    Some(CacheNvidia {
        temp: ler(0),
        clock: ler(1),
        mem: ler(2),
        power: ler(3),
    })
}
