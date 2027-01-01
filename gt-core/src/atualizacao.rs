//! Versao e leitura da ultima release do GitHub, sem acesso a rede.

/// Nome do asset do instalador nas releases.
pub const NOME_ASSET_INSTALADOR: &str = "taskmanager-temps-setup.exe";
/// Repositorio das releases.
pub const REPOSITORIO: &str = "markus-aiassistant-gustassou/taskmanager-temps";
/// AppId do instalador Inno Setup, o mesmo em todas as versoes.
pub const APP_ID_INSTALADOR: &str = "{7C4E2A91-5B3D-4E8F-A6C2-1D9B0E3F5A72}";

const PREFIXO_URL_DOWNLOAD: &str =
    "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/";

/// Asset do instalador da versao nova, como publicado no GitHub.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstaladorDisponivel {
    /// Nome do arquivo.
    pub nome: String,
    /// URL publica de download.
    pub url: String,
    /// Tamanho em bytes informado pela release.
    pub tamanho_bytes: i64,
    /// SHA-256 hex informado pela release.
    pub sha256: String,
}

/// Release mais recente encontrada, com o instalador dela quando existir.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InfoAtualizacao {
    /// Tag da release, como v0.9.0.
    pub tag: String,
    /// Versao normalizada, como 0.9.0.
    pub versao: String,
    /// URL da pagina da release.
    pub pagina_url: String,
    /// Notas da release.
    pub notas: String,
    /// Instalador publicado, quando houver.
    pub instalador: Option<InstaladorDisponivel>,
}

/// Resultado da verificacao: se ha versao nova e qual e.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResultadoVerificacao {
    /// Verdadeiro quando a versao publicada e maior que a atual.
    pub tem_atualizacao: bool,
    /// Versao em execucao.
    pub versao_atual: String,
    /// Informacoes da release mais recente.
    pub info: Option<InfoAtualizacao>,
}

/// Converte uma versao em texto para a tupla maior, menor e correcao.
fn versao_tupla(texto: &str) -> Option<(i64, i64, i64)> {
    let limpo = texto.trim();
    let limpo = if limpo.starts_with('v') || limpo.starts_with('V') {
        &limpo[1..]
    } else {
        limpo
    };
    if limpo.is_empty() {
        return None;
    }
    let partes: Vec<&str> = limpo.split('.').collect();
    if partes.is_empty() || partes.len() > 4 {
        return None;
    }
    let mut numeros = [0i64; 3];
    for (i, parte) in partes.iter().take(3).enumerate() {
        if parte.is_empty() || !parte.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        numeros[i] = parte.parse().ok()?;
    }
    if partes.len() == 4 {
        let quarta = partes[3];
        if quarta.is_empty() || !quarta.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let _: i64 = quarta.parse().ok()?;
    }
    Some((numeros[0], numeros[1], numeros[2]))
}

/// Normaliza uma tag como "v0.7.0" para "0.7.0"; None quando nao e versao valida.
pub fn normalizar_versao(texto: &str) -> Option<String> {
    let (maior, menor, correcao) = versao_tupla(texto)?;
    Some(format!("{maior}.{menor}.{correcao}"))
}

/// Verdadeiro quando a versao nova e maior que a atual.
pub fn tem_atualizacao(versao_atual: &str, versao_nova: &str) -> bool {
    match (versao_tupla(versao_atual), versao_tupla(versao_nova)) {
        (Some(atual), Some(nova)) => nova > atual,
        _ => false,
    }
}

/// Monta as informacoes basicas de um objeto de release, sem os assets.
fn dados_da_release(raiz: &serde_json::Value) -> Option<InfoAtualizacao> {
    let tag = raiz.get("tag_name")?.as_str().unwrap_or("").to_string();
    let versao = normalizar_versao(&tag)?;
    Some(InfoAtualizacao {
        tag,
        versao,
        pagina_url: raiz
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        notas: raiz.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        instalador: None,
    })
}

/// Extrai um SHA-256 valido (prefixo `sha256:` opcional) em 64 digitos hex.
fn digest_sha256(texto: &str) -> Option<String> {
    let texto = texto.trim();
    let hex = match texto.get(..7) {
        Some(prefixo) if prefixo.eq_ignore_ascii_case("sha256:") => texto.get(7..)?,
        _ => texto,
    };
    (hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| hex.to_string())
}

/// Interpreta o JSON da ultima release; None quando a tag nao e uma versao valida.
///
/// # Errors
///
/// Nao devolve erro: JSON invalido ou tag invalida resultam em `None`, como no C#.
pub fn interpretar_release(json: &str) -> Option<InfoAtualizacao> {
    let raiz: serde_json::Value = serde_json::from_str(json).ok()?;
    let mut info = dados_da_release(&raiz)?;

    let assets = raiz.get("assets").and_then(|v| v.as_array());
    for asset in assets.into_iter().flatten() {
        let nome = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if !nome.eq_ignore_ascii_case(NOME_ASSET_INSTALADOR) {
            continue;
        }
        let url = asset
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !url.to_lowercase().starts_with(PREFIXO_URL_DOWNLOAD) {
            continue;
        }
        let digest = asset.get("digest").and_then(|v| v.as_str()).unwrap_or("");
        let Some(sha256) = digest_sha256(digest) else {
            continue;
        };
        let tamanho = asset.get("size").and_then(|v| v.as_i64()).unwrap_or(0);
        info.instalador = Some(InstaladorDisponivel {
            nome: nome.to_string(),
            url: url.to_string(),
            tamanho_bytes: tamanho,
            sha256,
        });
        break;
    }
    Some(info)
}

/// Interpreta a lista de releases do GitHub, sem rascunhos nem pre-releases.
///
/// A lista volta da versao mais nova para a mais antiga; None quando o JSON
/// nao e uma lista.
pub fn interpretar_releases(json: &str) -> Option<Vec<InfoAtualizacao>> {
    let raiz: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    let mut notas: Vec<InfoAtualizacao> = raiz
        .iter()
        .filter(|item| {
            !item.get("draft").and_then(|v| v.as_bool()).unwrap_or(false)
                && !item.get("prerelease").and_then(|v| v.as_bool()).unwrap_or(false)
        })
        .filter_map(dados_da_release)
        .collect();
    notas.sort_by(|a, b| versao_tupla(&b.tag).cmp(&versao_tupla(&a.tag)));
    Some(notas)
}

/// Acha o fechamento de uma marcacao aberta em `inicio`, respeitando aninhamento.
fn fim_marcacao(bytes: &[u8], inicio: usize, abre: u8, fecha: u8) -> Option<usize> {
    let mut nivel = 1usize;
    for (pos, byte) in bytes.iter().enumerate().skip(inicio) {
        if *byte == abre {
            nivel += 1;
        } else if *byte == fecha {
            nivel -= 1;
            if nivel == 0 {
                return Some(pos);
            }
        }
    }
    None
}

/// Remove marcacao inline (links, imagens, destaque e codigo) de um trecho.
fn limpar_trecho(linha: &str) -> String {
    let bytes = linha.as_bytes();
    let mut saida = String::with_capacity(linha.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let imagem = bytes[i] == b'!' && bytes.get(i + 1) == Some(&b'[');
        if imagem || bytes[i] == b'[' {
            let abre_texto = if imagem { i + 2 } else { i + 1 };
            if let Some(fim_texto) = fim_marcacao(bytes, abre_texto, b'[', b']') {
                if bytes.get(fim_texto + 1) == Some(&b'(') {
                    if let Some(fim_url) = fim_marcacao(bytes, fim_texto + 2, b'(', b')') {
                        saida.push_str(&limpar_trecho(&linha[abre_texto..fim_texto]));
                        i = fim_url + 1;
                        continue;
                    }
                }
            }
        }
        if bytes[i..].starts_with(b"**") || bytes[i..].starts_with(b"__") {
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            i += 1;
            continue;
        }
        let Some(caractere) = linha[i..].chars().next() else {
            break;
        };
        saida.push(caractere);
        i += caractere.len_utf8();
    }
    saida
}

/// Remove marcacao Markdown simples, como links, imagens, negrito e codigo inline.
fn limpar_marcacao_inline(linha: &str) -> String {
    limpar_trecho(linha).trim().to_string()
}

/// Converte as notas Markdown da release em texto legivel pela interface.
///
/// A linha de verificacao e a secao de arquivos e SHA-256 ficam fora das
/// notas exibidas no aplicativo.
pub fn formatar_notas(texto: &str) -> String {
    let normalizado = texto.replace("\r\n", "\n").replace('\r', "\n");
    let mut linhas: Vec<String> = Vec::new();
    for bruta in normalizado.split('\n') {
        let inicio = bruta.trim().trim_start_matches('#').trim();
        let minuscula = inicio.to_lowercase();
        if minuscula == "sha-256"
            || minuscula.starts_with("sha-256:")
            || minuscula.starts_with("verificação:")
            || minuscula.ends_with("sha-256:")
        {
            break;
        }
        let mut linha = bruta.trim().to_string();
        for prefixo in ["### ", "## ", "# ", "> "] {
            if let Some(resto) = linha.strip_prefix(prefixo) {
                linha = resto.trim().to_string();
                break;
            }
        }
        if let Some(resto) = linha.strip_prefix("- ").or_else(|| linha.strip_prefix("* ")) {
            linha = format!("• {}", limpar_marcacao_inline(resto));
        } else {
            linha = limpar_marcacao_inline(&linha);
        }
        if linha.is_empty() {
            if linhas.last().is_some_and(|ultima| !ultima.is_empty()) {
                linhas.push(String::new());
            }
        } else {
            linhas.push(linha);
        }
    }
    while linhas.last().is_some_and(|linha| linha.is_empty()) {
        linhas.pop();
    }
    linhas.join("\n")
}

#[cfg(test)]
#[path = "atualizacao_testes.rs"]
mod test;
