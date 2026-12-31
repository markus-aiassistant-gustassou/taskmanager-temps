//! Download do instalador da atualizacao com conferencia de tamanho e SHA-256.

use std::ffi::c_void;
use std::fmt::Write as _;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::{Path, PathBuf};

use gt_core::atualizacao::InfoAtualizacao;
use sha2::{Digest, Sha256};

use crate::atualizador::ErroAtualizacao;
use crate::http::{self, ErroHttp};

const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const GENERIC_READ: u32 = 0x8000_0000;
const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn ReOpenFile(
        arquivo: *mut c_void,
        acesso: u32,
        compartilhamento: u32,
        flags: u32,
    ) -> *mut c_void;
}

#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(
        algoritmo: *mut c_void,
        buffer: *mut u8,
        tamanho: u32,
        flags: u32,
    ) -> i32;
}

/// Instalador baixado e conferido, ainda travado por um handle somente leitura.
#[derive(Debug)]
pub struct InstaladorVerificado {
    /// Caminho do arquivo baixado na pasta temporaria.
    pub caminho: PathBuf,
    /// Handle somente leitura, com compartilhamento apenas de leitura.
    pub arquivo: File,
}

/// Sufixo hexadecimal aleatorio de 16 bytes, ou None quando o gerador falha.
pub(crate) fn sufixo_aleatorio() -> Option<String> {
    let mut bytes = [0u8; 16];
    // SAFETY: buffer local de 16 bytes e algoritmo nulo com a flag do gerador do sistema.
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status != 0 {
        return None;
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut texto = String::with_capacity(32);
    for byte in bytes {
        texto.push(HEX[(byte >> 4) as usize] as char);
        texto.push(HEX[(byte & 0x0f) as usize] as char);
    }
    Some(texto)
}

/// Erro de download quando a conexao ou a escrita falham.
fn erro_download_conexao() -> ErroAtualizacao {
    ErroAtualizacao::BaixarConexao
}

/// Erro de download quando o GitHub responde fora de 2xx.
fn erro_download_http(codigo: u16) -> ErroAtualizacao {
    ErroAtualizacao::BaixarHttp(codigo)
}

/// Apaga o arquivo baixado quando a atualizacao falha.
fn apagar_se_existir(caminho: &Path) {
    let _ = std::fs::remove_file(caminho);
}

/// Extrai um SHA-256 valido (prefixo `sha256:` opcional) em 64 digitos hex.
fn sha256_do_digest(texto: &str) -> Option<&str> {
    let texto = texto.trim();
    let hex = match texto.get(..7) {
        Some(prefixo) if prefixo.eq_ignore_ascii_case("sha256:") => texto.get(7..)?,
        _ => texto,
    };
    if hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(hex)
    } else {
        None
    }
}

/// Abre um arquivo novo com leitura e escrita, sem escrita nem exclusao alheias.
fn abrir_novo(caminho: &Path) -> std::io::Result<File> {
    let arquivo = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(caminho)?;
    let atributos = arquivo.metadata()?.file_attributes();
    if atributos & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        drop(arquivo);
        let _ = std::fs::remove_file(caminho);
        return Err(std::io::Error::other(
            "arquivo do instalador e um reparse point",
        ));
    }
    Ok(arquivo)
}

/// Cria o arquivo do instalador com nome aleatorio na pasta temporaria.
fn criar_arquivo(destino: Option<&Path>) -> std::io::Result<(PathBuf, File)> {
    if let Some(caminho) = destino {
        let arquivo = abrir_novo(caminho)?;
        return Ok((caminho.to_path_buf(), arquivo));
    }
    for _ in 0..8 {
        let Some(sufixo) = sufixo_aleatorio() else {
            return Err(std::io::Error::other("falha ao gerar nome aleatorio"));
        };
        let caminho = std::env::temp_dir().join(format!("taskmanager-temps-setup-{sufixo}.exe"));
        match abrir_novo(&caminho) {
            Ok(arquivo) => return Ok((caminho, arquivo)),
            Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(erro) => return Err(erro),
        }
    }
    Err(std::io::Error::other(
        "nao foi possivel criar arquivo temporario unico",
    ))
}

/// Copia o fluxo para o arquivo avisando a porcentagem quando ha total.
fn copiar_fluxo<R: Read + ?Sized>(
    arquivo: &mut File,
    corpo: &mut R,
    total: u64,
    progresso: Option<&dyn Fn(u32)>,
) -> std::io::Result<()> {
    let mut buffer = vec![0u8; 81920];
    let mut lidos: u64 = 0;
    loop {
        let lido = corpo.read(&mut buffer)?;
        if lido == 0 {
            break;
        }
        arquivo.write_all(&buffer[..lido])?;
        lidos += lido as u64;
        if total > 0 {
            if let Some(avisar) = progresso {
                avisar(((lidos * 100) / total) as u32);
            }
        }
    }
    arquivo.flush()
}

/// SHA-256 do arquivo aberto, em hexadecimal maiusculo, relendo desde o inicio.
fn sha256_arquivo(arquivo: &mut File) -> std::io::Result<String> {
    arquivo.seek(SeekFrom::Start(0))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 65536];
    loop {
        let lido = arquivo.read(&mut buffer)?;
        if lido == 0 {
            break;
        }
        hasher.update(&buffer[..lido]);
    }
    let resumo = hasher.finalize();
    let mut texto = String::with_capacity(64);
    for byte in resumo {
        let _ = write!(texto, "{byte:02X}");
    }
    Ok(texto)
}

/// Reabre o mesmo arquivo por handle, somente para leitura, com compartilhamento de leitura.
///
/// O Windows nao aceita compartilhamento apenas de leitura enquanto o handle
/// de escrita esta aberto. A primeira reabertura aceita escrita compartilhada
/// so durante a troca; o handle de escrita e fechado e a segunda reabertura
/// ja pede compartilhamento somente de leitura. Nenhuma etapa usa o caminho.
fn reabrir_somente_leitura(arquivo: File) -> std::io::Result<File> {
    let original = arquivo.as_raw_handle();
    // SAFETY: handle de escrita ainda valido durante a chamada.
    let intermediario = unsafe {
        ReOpenFile(
            original,
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            0,
        )
    };
    if intermediario.is_null() || intermediario as usize == usize::MAX {
        return Err(std::io::Error::last_os_error());
    }
    drop(arquivo);
    // SAFETY: handle recem-reaberto e valido; a posse passa para o File.
    let leitura = unsafe { File::from_raw_handle(intermediario) };
    // SAFETY: handle somente leitura ainda aberto durante a chamada.
    let final_bruto = unsafe { ReOpenFile(leitura.as_raw_handle(), GENERIC_READ, FILE_SHARE_READ, 0) };
    if final_bruto.is_null() || final_bruto as usize == usize::MAX {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: handle recem-reaberto e valido; a posse passa para o File.
    Ok(unsafe { File::from_raw_handle(final_bruto) })
}

/// Confere tamanho e hash do arquivo aberto e devolve o handle somente leitura.
fn conferir_arquivo(
    caminho: PathBuf,
    mut arquivo: File,
    tamanho_bytes: i64,
    sha256_esperado: &str,
) -> Result<InstaladorVerificado, ErroAtualizacao> {
    let resultado = (|| -> Result<(), ErroAtualizacao> {
        if tamanho_bytes > 0 {
            let baixado = arquivo
                .metadata()
                .map(|metadados| metadados.len() as i64)
                .unwrap_or(-1);
            if baixado != tamanho_bytes {
                return Err(ErroAtualizacao::BaixarIncompleto);
            }
        }
        let hash = sha256_arquivo(&mut arquivo).map_err(|_| erro_download_conexao())?;
        if !hash.eq_ignore_ascii_case(sha256_esperado) {
            return Err(ErroAtualizacao::BaixarHash);
        }
        Ok(())
    })();
    if let Err(erro) = resultado {
        drop(arquivo);
        apagar_se_existir(&caminho);
        return Err(erro);
    }
    match reabrir_somente_leitura(arquivo) {
        Ok(leitura) => Ok(InstaladorVerificado {
            caminho,
            arquivo: leitura,
        }),
        Err(_) => {
            apagar_se_existir(&caminho);
            Err(erro_download_conexao())
        }
    }
}

/// Baixa o instalador conferindo tamanho e SHA-256; apaga o arquivo se nao conferir.
///
/// # Errors
///
/// Retorna `ErroAtualizacao` com a mensagem para mostrar quando nao ha
/// instalador na release, o download falha ou o arquivo nao confere.
pub fn baixar_instalador(
    info: &InfoAtualizacao,
    destino: Option<&Path>,
    progresso: Option<&dyn Fn(u32)>,
) -> Result<InstaladorVerificado, ErroAtualizacao> {
    let Some(instalador) = info.instalador.as_ref() else {
        return Err(ErroAtualizacao::BaixarSemInstalador);
    };
    let Some(sha256_esperado) = sha256_do_digest(&instalador.sha256) else {
        return Err(ErroAtualizacao::BaixarSemInstalador);
    };
    let sha256_esperado = sha256_esperado.to_string();
    let agente = http::agente(1800, 60);
    let user_agent = format!("taskmanager-temps/{}", crate::atualizador::versao_atual());
    let mut resposta = match http::obter(&instalador.url, &[("User-Agent", &user_agent)], &agente) {
        Ok(resposta) => resposta,
        Err(ErroHttp::Status(codigo)) => return Err(erro_download_http(codigo)),
        Err(ErroHttp::Transporte) => return Err(erro_download_conexao()),
    };
    if !(200..300).contains(&resposta.status) {
        return Err(erro_download_http(resposta.status));
    }
    let total = if instalador.tamanho_bytes > 0 {
        instalador.tamanho_bytes as u64
    } else {
        resposta.tamanho.unwrap_or(0)
    };
    let (caminho, mut arquivo) = match criar_arquivo(destino) {
        Ok(par) => par,
        Err(_) => return Err(erro_download_conexao()),
    };
    if copiar_fluxo(&mut arquivo, resposta.corpo.as_mut(), total, progresso).is_err() {
        drop(arquivo);
        apagar_se_existir(&caminho);
        return Err(erro_download_conexao());
    }
    if let Some(avisar) = progresso {
        avisar(100);
    }
    conferir_arquivo(caminho, arquivo, instalador.tamanho_bytes, &sha256_esperado)
}

#[cfg(test)]
mod test {
    use super::*;

    // Digests validos aceitam prefixo e qualquer caixa; ausentes ou invalidos sao recusados.
    #[test]
    fn valida_digest_sha256() {
        let hex = "A1B2C3D4E5F60718293A4B5C6D7E8F90A1B2C3D4E5F60718293A4B5C6D7E8F90";
        assert_eq!(sha256_do_digest(hex), Some(hex));
        assert_eq!(sha256_do_digest(&format!("sha256:{hex}")), Some(hex));
        assert_eq!(sha256_do_digest(&format!("SHA256:{hex}")), Some(hex));
        assert_eq!(sha256_do_digest("sha256:abc123"), None);
        assert_eq!(sha256_do_digest(""), None);
        assert_eq!(sha256_do_digest("123456ç"), None);
        assert_eq!(sha256_do_digest(&"z".repeat(64)), None);
    }

    // Gerador do sistema devolve sufixo hexadecimal de 32 digitos.
    #[test]
    fn sufixo_aleatorio_e_hexadecimal() {
        let sufixo = sufixo_aleatorio().expect("gerador do sistema");
        assert_eq!(sufixo.len(), 32);
        assert!(sufixo.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}
