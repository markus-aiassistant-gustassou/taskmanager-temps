//! Instalacao do driver PawnIO a partir dos bytes embutidos no aplicativo.
//!
//! Espelha o PawnIoInstalador do C#: grava o instalador oficial embutido em
//! um arquivo temporario, executa com -install ate terminar, apaga o arquivo
//! e devolve o codigo de saida.

use std::fs::OpenOptions;
use std::io::Write;
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};

/// Mensagem usada quando a compilacao nao embutiu o instalador do PawnIO.
pub const SEM_INSTALADOR_EMBUTIDO: &str = "Esta compilação não tem o instalador do PawnIO embutido. Instale pelo winget com: winget install namazso.PawnIO";

/// Grava os bytes em arquivo temporario unico e devolve o caminho.
fn gravar_temporario(bytes: &[u8]) -> Result<std::path::PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for tentativa in 0..16u32 {
        let caminho = std::env::temp_dir().join(format!(
            "PawnIO_setup_{}_{}_{}.exe",
            std::process::id(),
            nanos,
            tentativa
        ));
        match OpenOptions::new().write(true).create_new(true).open(&caminho) {
            Ok(mut arquivo) => {
                arquivo
                    .write_all(bytes)
                    .map_err(|erro| format!("Não foi possível gravar o instalador do PawnIO: {erro}"))?;
                return Ok(caminho);
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(erro) => {
                return Err(format!(
                    "Não foi possível gravar o instalador do PawnIO: {erro}"
                ))
            }
        }
    }
    Err("Não foi possível gravar o instalador do PawnIO.".to_string())
}

/// Instala o PawnIO a partir dos bytes embutidos e devolve o codigo de saida.
pub fn instalar(bytes_setup: &[u8]) -> Result<i32, String> {
    if bytes_setup.is_empty() {
        return Err(SEM_INSTALADOR_EMBUTIDO.to_string());
    }
    let caminho = gravar_temporario(bytes_setup)?;
    let resultado = crate::processo_externo::comando_oculto(&caminho)
        .arg("-install")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|erro| format!("Não foi possível iniciar o instalador do PawnIO: {erro}"));
    let _ = std::fs::remove_file(&caminho);
    resultado.map(|status| status.code().unwrap_or(-1))
}

#[cfg(test)]
mod test {
    use super::{instalar, SEM_INSTALADOR_EMBUTIDO};

    // Sem bytes embutidos, a instalacao falha com a orientacao do winget.
    #[test]
    fn sem_bytes_embutidos_recusa() {
        let erro = instalar(&[]).unwrap_err();
        assert_eq!(erro, SEM_INSTALADOR_EMBUTIDO);
        assert!(erro.contains("winget install namazso.PawnIO"));
    }
}
