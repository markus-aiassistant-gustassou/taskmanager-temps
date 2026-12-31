//! Instalacao do driver PawnIO a partir dos bytes embutidos no aplicativo.
//!
//! Espelha o PawnIoInstalador do C#: grava o instalador oficial embutido em
//! um arquivo temporario, executa com -install ate terminar, apaga o arquivo
//! e devolve o codigo de saida.

use std::fmt;
use std::fs::OpenOptions;
use std::io::Write;
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};

use gt_core::idioma::{self, erros, Idioma};

/// Falha ao instalar o driver PawnIO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroInstalacaoPawnio {
    /// A compilacao nao embutiu o instalador.
    SemInstaladorEmbutido,
    /// Nao foi possivel gravar o instalador temporario.
    Gravar(String),
    /// Nao foi possivel iniciar o instalador.
    Iniciar(String),
}

impl ErroInstalacaoPawnio {
    /// Texto para a interface no idioma pedido.
    pub fn mensagem(&self, idioma: Idioma) -> String {
        match self {
            Self::SemInstaladorEmbutido => {
                idioma::texto(idioma, erros::ERRO_PAWNIO_SEM_INSTALADOR).to_string()
            }
            Self::Gravar(detalhe) if detalhe.is_empty() => {
                idioma::texto(idioma, erros::ERRO_PAWNIO_GRAVAR_SEM_DETALHE).to_string()
            }
            Self::Gravar(detalhe) => {
                idioma::formatar(idioma, erros::ERRO_PAWNIO_GRAVAR, &[detalhe])
            }
            Self::Iniciar(detalhe) => {
                idioma::formatar(idioma, erros::ERRO_PAWNIO_INICIAR, &[detalhe])
            }
        }
    }
}

impl fmt::Display for ErroInstalacaoPawnio {
    /// Escreve a mensagem em portugues para diagnosticos.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(&self.mensagem(Idioma::Portugues))
    }
}

impl std::error::Error for ErroInstalacaoPawnio {}

/// Grava os bytes em arquivo temporario unico e devolve o caminho.
fn gravar_temporario(bytes: &[u8]) -> Result<std::path::PathBuf, ErroInstalacaoPawnio> {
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
                    .map_err(|erro| ErroInstalacaoPawnio::Gravar(erro.to_string()))?;
                return Ok(caminho);
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(erro) => {
                return Err(ErroInstalacaoPawnio::Gravar(erro.to_string()));
            }
        }
    }
    Err(ErroInstalacaoPawnio::Gravar(String::new()))
}

/// Instala o PawnIO a partir dos bytes embutidos e devolve o codigo de saida.
pub fn instalar(bytes_setup: &[u8]) -> Result<i32, ErroInstalacaoPawnio> {
    if bytes_setup.is_empty() {
        return Err(ErroInstalacaoPawnio::SemInstaladorEmbutido);
    }
    let caminho = gravar_temporario(bytes_setup)?;
    let resultado = crate::processo_externo::comando_oculto(&caminho)
        .arg("-install")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|erro| ErroInstalacaoPawnio::Iniciar(erro.to_string()));
    let _ = std::fs::remove_file(&caminho);
    resultado.map(|status| status.code().unwrap_or(-1))
}

#[cfg(test)]
mod test {
    use super::{ErroInstalacaoPawnio, instalar};

    // Sem bytes embutidos, a instalacao falha com a orientacao do winget.
    #[test]
    fn sem_bytes_embutidos_recusa() {
        let erro = instalar(&[]).unwrap_err();
        assert_eq!(erro, ErroInstalacaoPawnio::SemInstaladorEmbutido);
        assert!(erro.to_string().contains("winget install namazso.PawnIO"));
    }
}
