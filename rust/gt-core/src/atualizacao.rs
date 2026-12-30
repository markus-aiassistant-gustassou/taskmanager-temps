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

/// Interpreta o JSON da ultima release; None quando a tag nao e uma versao valida.
///
/// # Errors
///
/// Nao devolve erro: JSON invalido ou tag invalida resultam em `None`, como no C#.
pub fn interpretar_release(json: &str) -> Option<InfoAtualizacao> {
    let raiz: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = raiz.get("tag_name")?.as_str().unwrap_or("").to_string();
    let versao = normalizar_versao(&tag)?;
    let mut info = InfoAtualizacao {
        tag,
        versao,
        pagina_url: raiz
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        notas: raiz.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        instalador: None,
    };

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
        let sha256 = if digest.len() >= 7 && digest[..7].eq_ignore_ascii_case("sha256:") {
            &digest[7..]
        } else {
            digest
        };
        let tamanho = asset.get("size").and_then(|v| v.as_i64()).unwrap_or(0);
        info.instalador = Some(InstaladorDisponivel {
            nome: nome.to_string(),
            url: url.to_string(),
            tamanho_bytes: tamanho,
            sha256: sha256.trim().to_string(),
        });
        break;
    }
    Some(info)
}

#[cfg(test)]
mod test {
    use super::*;

    const JSON_RELEASE: &str = r#"{
      "tag_name": "v0.9.0",
      "html_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/tag/v0.9.0",
      "body": "Notas da versao de teste.",
      "assets": [
        {
          "name": "taskmanager-temps.exe",
          "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v0.9.0/taskmanager-temps.exe",
          "size": 999,
          "digest": "sha256:0000"
        },
        {
          "name": "taskmanager-temps-setup.exe",
          "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v0.9.0/taskmanager-temps-setup.exe",
          "size": 12345,
          "digest": "sha256:ABC123def"
        }
      ]
    }"#;

    // Normalizacao aceita espacos e o prefixo v, e rejeita texto invalido.
    #[test]
    fn normalizar_e_comparar_versoes() {
        assert_eq!(normalizar_versao(" v1.2.3 ").as_deref(), Some("1.2.3"));
        assert_eq!(normalizar_versao("lixo"), None);
        assert!(tem_atualizacao("0.7.0", "v0.8.0"));
        assert!(!tem_atualizacao("0.7.0", "0.7.0"));
        assert!(!tem_atualizacao("0.8.0", "0.7.0"));
        assert!(!tem_atualizacao("0.7.0", "lixo"));
    }

    // A release de teste resolve a versao e o asset do instalador.
    #[test]
    fn interpretar_release_encontra_setup() {
        let info = interpretar_release(JSON_RELEASE).expect("release valida");
        assert_eq!(info.versao, "0.9.0");
        let instalador = info.instalador.expect("instalador presente");
        assert_eq!(instalador.nome, "taskmanager-temps-setup.exe");
        assert_eq!(instalador.tamanho_bytes, 12345);
        assert!(instalador.sha256.eq_ignore_ascii_case("ABC123def"));
    }

    // Sem o asset do instalador, a release continua valida sem instalador.
    #[test]
    fn interpretar_release_sem_setup() {
        let json = JSON_RELEASE.replace("taskmanager-temps-setup.exe", "outro.exe");
        let info = interpretar_release(&json).expect("release valida");
        assert!(info.instalador.is_none());
    }
}
