//! Download do instalador da atualizacao com conferencia de tamanho e SHA-256.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use gt_core::atualizacao::InfoAtualizacao;
use sha2::{Digest, Sha256};

use crate::atualizador::ErroAtualizacao;
use crate::http::{self, ErroHttp};

/// Erro de download quando a conexao ou a escrita falham.
fn erro_download_conexao() -> ErroAtualizacao {
    ErroAtualizacao::nova(
        "Não foi possível baixar a atualização. Verifique sua conexão e tente novamente.",
    )
}

/// Erro de download quando o GitHub responde fora de 2xx.
fn erro_download_http(codigo: u16) -> ErroAtualizacao {
    ErroAtualizacao::nova(format!(
        "Não foi possível baixar a atualização (HTTP {codigo}). Tente novamente em alguns instantes."
    ))
}

/// Apaga o arquivo baixado quando a atualizacao falha.
fn apagar_se_existir(caminho: &Path) {
    let _ = std::fs::remove_file(caminho);
}

/// Copia o fluxo para o arquivo avisando a porcentagem quando ha total.
fn copiar_fluxo<R: Read + ?Sized>(
    caminho: &Path,
    corpo: &mut R,
    total: u64,
    progresso: Option<&dyn Fn(u32)>,
) -> std::io::Result<()> {
    let mut arquivo = File::create(caminho)?;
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
    Ok(())
}

/// SHA-256 do arquivo em hexadecimal maiusculo.
fn sha256_arquivo(caminho: &Path) -> std::io::Result<String> {
    let mut arquivo = File::open(caminho)?;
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
        texto.push_str(&format!("{byte:02X}"));
    }
    Ok(texto)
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
) -> Result<PathBuf, ErroAtualizacao> {
    let Some(instalador) = info.instalador.as_ref() else {
        return Err(ErroAtualizacao::nova(
            "A versão nova não trouxe o instalador esperado.",
        ));
    };
    let destino = destino.map(Path::to_path_buf).unwrap_or_else(|| {
        std::env::temp_dir().join(format!("taskmanager-temps-setup-{}.exe", info.versao))
    });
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
    if copiar_fluxo(&destino, resposta.corpo.as_mut(), total, progresso).is_err() {
        apagar_se_existir(&destino);
        return Err(erro_download_conexao());
    }
    if let Some(avisar) = progresso {
        avisar(100);
    }
    if instalador.tamanho_bytes > 0 {
        let baixado = std::fs::metadata(&destino)
            .map(|metadados| metadados.len() as i64)
            .unwrap_or(-1);
        if baixado != instalador.tamanho_bytes {
            apagar_se_existir(&destino);
            return Err(ErroAtualizacao::nova(
                "O arquivo baixado está incompleto. Nada foi instalado; tente baixar de novo.",
            ));
        }
    }
    let hash = sha256_arquivo(&destino).map_err(|_| {
        apagar_se_existir(&destino);
        erro_download_conexao()
    })?;
    if !hash.eq_ignore_ascii_case(&instalador.sha256) {
        apagar_se_existir(&destino);
        return Err(ErroAtualizacao::nova(
            "O arquivo baixado não confere com o publicado no GitHub. Nada foi instalado.",
        ));
    }
    Ok(destino)
}
