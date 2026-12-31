//! Instalacao do arquivo do driver HAWK a partir dos bytes embutidos.

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Caminho padrao do driver HAWK quando o ambiente nao pede outro.
const CAMINHO_PADRAO: &str = r"C:\ProgramData\BlackSharp\HAWK\HAWK.sys";

/// Erros ao preparar o arquivo do driver HAWK.
#[derive(Debug, thiserror::Error)]
pub enum ErroHawkInstalador {
    /// Falha ao ler, criar ou gravar o arquivo do driver.
    #[error("nao foi possivel gravar o driver HAWK em {caminho}: {motivo}")]
    Arquivo {
        /// Caminho de destino do driver.
        caminho: String,
        /// Motivo informado pelo sistema operacional.
        motivo: String,
    },
    /// O destino existe, mas nao e um arquivo comum.
    #[error("o destino do driver HAWK nao e um arquivo: {0}")]
    DestinoInvalido(String),
}

/// Monta o erro de arquivo com o caminho e o motivo original.
fn erro_arquivo(caminho: &Path, motivo: &std::io::Error) -> ErroHawkInstalador {
    ErroHawkInstalador::Arquivo {
        caminho: caminho.display().to_string(),
        motivo: motivo.to_string(),
    }
}

/// Resolve o caminho do driver a partir do valor da variavel.
fn caminho_driver_de(valor: Option<OsString>) -> PathBuf {
    match valor {
        Some(valor) if !valor.is_empty() => PathBuf::from(valor),
        _ => PathBuf::from(CAMINHO_PADRAO),
    }
}

/// Caminho do driver, respeitando a variavel de ambiente GT_HAWK_SYS.
pub fn caminho_driver() -> PathBuf {
    caminho_driver_de(std::env::var_os("GT_HAWK_SYS"))
}

/// Nome temporario no mesmo diretorio do destino, para troca atomica.
fn caminho_temporario(destino: &Path) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let nome = destino
        .file_name()
        .and_then(|valor| valor.to_str())
        .unwrap_or("HAWK.sys");
    destino.with_file_name(format!(".{nome}.tmp-{}-{nanos}", std::process::id()))
}

/// Garante o arquivo do driver no caminho pedido sem sobrescrever um existente.
///
/// # Errors
///
/// Retorna erro quando o destino nao e um arquivo comum ou quando a pasta ou o
/// arquivo temporario nao podem ser criados.
pub fn garantir_arquivo(caminho: &Path, bytes: &[u8]) -> Result<(), ErroHawkInstalador> {
    if bytes.is_empty() {
        return Ok(());
    }
    match fs::metadata(caminho) {
        Ok(metadados) if metadados.is_file() => return Ok(()),
        Ok(_) => {
            return Err(ErroHawkInstalador::DestinoInvalido(
                caminho.display().to_string(),
            ));
        }
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {}
        Err(erro) => return Err(erro_arquivo(caminho, &erro)),
    }
    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai).map_err(|erro| erro_arquivo(pai, &erro))?;
        }
    }
    let temporario = caminho_temporario(caminho);
    let resultado = (|| -> Result<(), ErroHawkInstalador> {
        let mut arquivo = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporario)
            .map_err(|erro| erro_arquivo(&temporario, &erro))?;
        arquivo
            .write_all(bytes)
            .map_err(|erro| erro_arquivo(&temporario, &erro))?;
        arquivo
            .sync_all()
            .map_err(|erro| erro_arquivo(&temporario, &erro))?;
        drop(arquivo);
        match fs::hard_link(&temporario, caminho) {
            Ok(()) => {
                let _ = fs::remove_file(&temporario);
                Ok(())
            }
            Err(_) if caminho.is_file() => {
                let _ = fs::remove_file(&temporario);
                Ok(())
            }
            Err(erro) => Err(erro_arquivo(caminho, &erro)),
        }
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(&temporario);
    }
    resultado
}

/// Grava o driver embutido no caminho configurado para esta maquina.
///
/// # Errors
///
/// Retorna erro quando o arquivo do driver nao pode ser preparado.
pub fn garantir_driver(bytes: &[u8]) -> Result<(), ErroHawkInstalador> {
    garantir_arquivo(&caminho_driver(), bytes)
}

#[cfg(test)]
mod test {
    use super::*;

    // Cria uma pasta temporaria unica para o teste.
    fn pasta_temporaria(nome: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("gt-hawk-{nome}-{}-{nanos}", std::process::id()))
    }

    // Remove a pasta temporaria do teste ao sair do escopo.
    struct Limpeza(PathBuf);

    impl Drop for Limpeza {
        // Apaga a pasta criada pelo teste.
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // O driver e criado com as pastas necessarias e os bytes exatos.
    #[test]
    fn grava_driver_quando_arquivo_nao_existe() {
        let base = pasta_temporaria("grava");
        let _limpeza = Limpeza(base.clone());
        let caminho = base.join("BlackSharp").join("HAWK").join("HAWK.sys");
        garantir_arquivo(&caminho, b"driver-hawk").expect("gravar driver");
        assert_eq!(fs::read(&caminho).expect("ler driver"), b"driver-hawk");
    }

    // Um arquivo existente nao e substituido.
    #[test]
    fn nao_sobrescreve_driver_existente() {
        let base = pasta_temporaria("existente");
        let _limpeza = Limpeza(base.clone());
        fs::create_dir_all(&base).expect("criar pasta");
        let caminho = base.join("HAWK.sys");
        fs::write(&caminho, b"antigo").expect("gravar antigo");
        garantir_arquivo(&caminho, b"novo").expect("conferir destino");
        assert_eq!(fs::read(&caminho).expect("ler driver"), b"antigo");
    }

    // Sem bytes embutidos nada e criado.
    #[test]
    fn sem_bytes_nao_cria_arquivo() {
        let base = pasta_temporaria("vazio");
        let _limpeza = Limpeza(base.clone());
        let caminho = base.join("HAWK.sys");
        garantir_arquivo(&caminho, &[]).expect("nao criar nada");
        assert!(!caminho.exists());
    }

    // Uma pasta no destino e recusada em vez de sobrescrita.
    #[test]
    fn destino_pasta_e_recusado() {
        let base = pasta_temporaria("pasta");
        let _limpeza = Limpeza(base.clone());
        fs::create_dir_all(&base).expect("criar pasta");
        assert!(garantir_arquivo(&base, b"driver").is_err());
    }

    // O caminho padrao e usado sem a variavel e a variavel vazia.
    #[test]
    fn caminho_do_driver_usa_variavel_quando_valida() {
        assert_eq!(caminho_driver_de(None), PathBuf::from(CAMINHO_PADRAO));
        assert_eq!(
            caminho_driver_de(Some(OsString::new())),
            PathBuf::from(CAMINHO_PADRAO)
        );
        assert_eq!(
            caminho_driver_de(Some(OsString::from(r"C:\teste\HAWK.sys"))),
            PathBuf::from(r"C:\teste\HAWK.sys")
        );
    }
}
