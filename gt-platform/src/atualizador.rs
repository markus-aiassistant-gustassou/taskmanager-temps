//! Verificacao de versao nova no GitHub, download conferido e instalador.
//!
//! Nada e consultado em segundo plano: so age quando o usuario pede.

use std::fmt;
use std::io::Read;
use std::path::Path;

use gt_core::atualizacao::{
    interpretar_release, interpretar_releases, normalizar_versao, tem_atualizacao,
    InfoAtualizacao, ResultadoVerificacao, APP_ID_INSTALADOR, REPOSITORIO,
};

use crate::acoes_shell::executar_shell;
use crate::arquivo_versao::obter_versao_arquivo;
use crate::http::{self, ErroHttp};
use crate::registro::ChaveRegistro;
pub use crate::atualizador_download::baixar_instalador;

const ARGUMENTOS_INSTALACAO_SILENCIOSA: &str =
    "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS";

/// Falha da atualizacao com a mensagem pronta para mostrar ao usuario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroAtualizacao {
    mensagem: String,
}

impl ErroAtualizacao {
    /// Cria o erro com a mensagem exibida.
    pub(crate) fn nova(texto: impl Into<String>) -> Self {
        Self {
            mensagem: texto.into(),
        }
    }

    /// Texto da falha, como mostrado na pagina Configuracoes.
    pub fn mensagem(&self) -> &str {
        &self.mensagem
    }
}

impl fmt::Display for ErroAtualizacao {
    /// Escreve a mensagem amigavel.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(&self.mensagem)
    }
}

impl std::error::Error for ErroAtualizacao {}

/// Erro de verificacao quando a conexao ou o JSON falham.
fn erro_verificar_conexao() -> ErroAtualizacao {
    ErroAtualizacao::nova(
        "Não foi possível verificar atualizações agora. Verifique sua conexão e tente novamente.",
    )
}

/// Erro de verificacao quando o GitHub responde fora de 2xx.
fn erro_verificar_http(codigo: u16) -> ErroAtualizacao {
    ErroAtualizacao::nova(format!(
        "Não foi possível verificar atualizações agora (HTTP {codigo}). Tente novamente em alguns instantes."
    ))
}

/// URL da ultima release publicada.
fn url_api_ultima_release() -> String {
    format!("https://api.github.com/repos/{REPOSITORIO}/releases/latest")
}

/// URL da lista de releases publicadas.
fn url_api_releases() -> String {
    format!("https://api.github.com/repos/{REPOSITORIO}/releases?per_page=100")
}

/// Erro ao carregar as notas quando a conexao falha.
fn erro_notas_conexao() -> ErroAtualizacao {
    ErroAtualizacao::nova(
        "Não foi possível carregar as notas de atualização agora. Verifique sua conexão e tente novamente.",
    )
}

/// Erro ao carregar as notas quando o GitHub responde fora de 2xx.
fn erro_notas_http(codigo: u16) -> ErroAtualizacao {
    ErroAtualizacao::nova(format!(
        "Não foi possível carregar as notas de atualização agora (HTTP {codigo}). Tente novamente em alguns instantes."
    ))
}

/// Versao do executavel em execucao, com tres partes, como `0.8.1`.
pub fn versao_atual() -> String {
    let bruto = std::env::current_exe()
        .ok()
        .map(|caminho| obter_versao_arquivo(&caminho.to_string_lossy()))
        .unwrap_or_default();
    normalizar_versao(&bruto).unwrap_or_else(|| "0.0.0".to_string())
}

/// Faz um GET na API do GitHub e devolve o corpo como texto.
fn obter_texto(url: &str) -> Result<String, ErroHttp> {
    let agente = http::agente(30, 30);
    let user_agent = format!("taskmanager-temps/{}", self::versao_atual());
    let cabecalhos = [
        ("User-Agent", user_agent.as_str()),
        ("Accept", "application/vnd.github+json"),
    ];
    let mut resposta = http::obter(url, &cabecalhos, &agente)?;
    if !(200..300).contains(&resposta.status) {
        return Err(ErroHttp::Status(resposta.status));
    }
    let mut json = String::new();
    if resposta.corpo.read_to_string(&mut json).is_err() {
        return Err(ErroHttp::Transporte);
    }
    Ok(json)
}

/// Interpreta a resposta da API e diz se ha versao nova.
fn verificar_em(url: &str, versao_atual: &str) -> Result<ResultadoVerificacao, ErroAtualizacao> {
    let json = match obter_texto(url) {
        Ok(json) => json,
        Err(ErroHttp::Status(codigo)) => return Err(erro_verificar_http(codigo)),
        Err(ErroHttp::Transporte) => return Err(erro_verificar_conexao()),
    };
    if serde_json::from_str::<serde_json::Value>(&json).is_err() {
        return Err(erro_verificar_conexao());
    }
    let Some(info) = interpretar_release(&json) else {
        return Err(ErroAtualizacao::nova(
            "Não foi possível verificar atualizações agora. Tente novamente em alguns instantes.",
        ));
    };
    let tem = tem_atualizacao(versao_atual, &info.versao);
    if tem && info.instalador.is_none() {
        return Err(ErroAtualizacao::nova(format!(
            "A versão {} foi publicada, mas o instalador dela ainda não está disponível. Tente mais tarde.",
            info.versao
        )));
    }
    Ok(ResultadoVerificacao {
        tem_atualizacao: tem,
        versao_atual: versao_atual.to_string(),
        info: Some(info),
    })
}

/// Consulta a ultima release no GitHub e diz se ha versao nova.
///
/// # Errors
///
/// Retorna `ErroAtualizacao` com a mensagem para mostrar quando a rede falha,
/// o GitHub responde com erro ou a release nao tem instalador.
pub fn verificar(versao_atual: &str) -> Result<ResultadoVerificacao, ErroAtualizacao> {
    verificar_em(&url_api_ultima_release(), versao_atual)
}

/// Busca a lista de releases com notas e devolve a mais nova primeiro.
fn listar_notas_em(url: &str) -> Result<Vec<InfoAtualizacao>, ErroAtualizacao> {
    let json = match obter_texto(url) {
        Ok(json) => json,
        Err(ErroHttp::Status(codigo)) => return Err(erro_notas_http(codigo)),
        Err(ErroHttp::Transporte) => return Err(erro_notas_conexao()),
    };
    if serde_json::from_str::<serde_json::Value>(&json).is_err() {
        return Err(erro_notas_conexao());
    }
    interpretar_releases(&json).ok_or_else(erro_notas_conexao)
}

/// Consulta as releases publicadas no GitHub para mostrar as notas de atualizacao.
///
/// # Errors
///
/// Retorna `ErroAtualizacao` com a mensagem para mostrar quando a rede falha,
/// o GitHub responde com erro ou a resposta nao e a lista esperada.
pub fn listar_notas() -> Result<Vec<InfoAtualizacao>, ErroAtualizacao> {
    listar_notas_em(&url_api_releases())
}

/// Compara duas pastas ignorando caixa e barras finais, como no Windows.
fn mesma_pasta(instalada: &str, base: &str) -> bool {
    let limpar = |texto: &str| {
        texto
            .trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_lowercase()
    };
    limpar(instalada) == limpar(base)
}

/// Pasta de instalacao registrada no Windows, quando existir.
pub fn pasta_instalada() -> Option<String> {
    let subchave = format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{APP_ID_INSTALADOR}_is1"
    );
    let subchave_wow = format!(
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{APP_ID_INSTALADOR}_is1"
    );
    for caminho in [subchave, subchave_wow] {
        if let Some(chave) = ChaveRegistro::abrir(&caminho) {
            if let Some(pasta) = chave.texto("InstallLocation") {
                if !pasta.is_empty() {
                    return Some(pasta);
                }
            }
        }
    }
    None
}

/// Diz se o executavel em execucao esta na pasta registrada da instalacao.
pub fn esta_instalado() -> (bool, Option<String>) {
    let Some(pasta) = pasta_instalada() else {
        return (false, None);
    };
    let base = std::env::current_exe()
        .ok()
        .and_then(|caminho| caminho.parent().map(|pai| pai.to_path_buf()));
    let instalado = base
        .map(|pasta_exe| mesma_pasta(&pasta, &pasta_exe.to_string_lossy()))
        .unwrap_or(false);
    (instalado, Some(pasta))
}

/// Inicia o instalador em modo silencioso; quem chama fecha o app em seguida.
pub fn iniciar_instalador(caminho: &str) -> bool {
    if caminho.trim().is_empty() || !Path::new(caminho).exists() {
        return false;
    }
    let log = std::env::temp_dir().join("taskmanager-temps-update.log");
    let argumentos = format!(
        "{ARGUMENTOS_INSTALACAO_SILENCIOSA} /LOG=\"{}\"",
        log.display()
    );
    executar_shell(None, caminho, Some(&argumentos), None)
}

#[cfg(test)]
#[path = "atualizador_testes.rs"]
mod test;
