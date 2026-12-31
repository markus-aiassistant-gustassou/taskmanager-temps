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
use gt_core::idioma::{self, Idioma};
use gt_core::idioma::erros;

use crate::acoes_shell::executar_shell;
use crate::arquivo_versao::obter_versao_arquivo;
use crate::http::{self, ErroHttp};
use crate::registro::ChaveRegistro;
pub use crate::atualizador_download::baixar_instalador;

const ARGUMENTOS_INSTALACAO_SILENCIOSA: &str =
    "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS";

/// Falha da atualizacao que a interface traduz no idioma ativo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroAtualizacao {
    /// Falha de conexao ou JSON invalido ao verificar.
    VerificarConexao,
    /// GitHub respondeu fora de 2xx ao verificar.
    VerificarHttp(u16),
    /// Resposta da ultima release sem tag valida.
    RespostaInvalida,
    /// Release nova ainda sem instalador publicado.
    SemInstalador(String),
    /// Falha de conexao ou JSON invalido ao carregar notas.
    NotasConexao,
    /// GitHub respondeu fora de 2xx ao carregar notas.
    NotasHttp(u16),
    /// Falha de conexao ou escrita durante o download.
    BaixarConexao,
    /// GitHub respondeu fora de 2xx ao baixar.
    BaixarHttp(u16),
    /// Release sem o asset do instalador.
    BaixarSemInstalador,
    /// Tamanho baixado diferente do publicado.
    BaixarIncompleto,
    /// Hash SHA-256 diferente do publicado.
    BaixarHash,
}

impl ErroAtualizacao {
    /// Texto da falha no idioma pedido, como mostrado na interface.
    pub fn mensagem(&self, idioma: Idioma) -> String {
        match self {
            Self::VerificarConexao => idioma::texto(idioma, erros::ERRO_ATUALIZAR_CONEXAO).to_string(),
            Self::VerificarHttp(codigo) => {
                idioma::formatar(idioma, erros::ERRO_ATUALIZAR_HTTP, &[&codigo.to_string()])
            }
            Self::RespostaInvalida => {
                idioma::texto(idioma, erros::ATUALIZACAO_FALHA_GENERICA).to_string()
            }
            Self::SemInstalador(versao) => {
                idioma::formatar(idioma, erros::ERRO_ATUALIZAR_SEM_INSTALADOR, &[versao])
            }
            Self::NotasConexao => idioma::texto(idioma, erros::ERRO_NOTAS_CONEXAO).to_string(),
            Self::NotasHttp(codigo) => {
                idioma::formatar(idioma, erros::ERRO_NOTAS_HTTP, &[&codigo.to_string()])
            }
            Self::BaixarConexao => idioma::texto(idioma, erros::ERRO_BAIXAR_CONEXAO).to_string(),
            Self::BaixarHttp(codigo) => {
                idioma::formatar(idioma, erros::ERRO_BAIXAR_HTTP, &[&codigo.to_string()])
            }
            Self::BaixarSemInstalador => {
                idioma::texto(idioma, erros::ERRO_BAIXAR_SEM_INSTALADOR).to_string()
            }
            Self::BaixarIncompleto => {
                idioma::texto(idioma, erros::ERRO_BAIXAR_INCOMPLETO).to_string()
            }
            Self::BaixarHash => idioma::texto(idioma, erros::ERRO_BAIXAR_HASH).to_string(),
        }
    }
}

impl fmt::Display for ErroAtualizacao {
    /// Escreve a mensagem em portugues para diagnosticos e testes.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(&self.mensagem(Idioma::Portugues))
    }
}

impl std::error::Error for ErroAtualizacao {}

/// Erro de verificacao quando a conexao ou o JSON falham.
fn erro_verificar_conexao() -> ErroAtualizacao {
    ErroAtualizacao::VerificarConexao
}

/// Erro de verificacao quando o GitHub responde fora de 2xx.
fn erro_verificar_http(codigo: u16) -> ErroAtualizacao {
    ErroAtualizacao::VerificarHttp(codigo)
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
    ErroAtualizacao::NotasConexao
}

/// Erro ao carregar as notas quando o GitHub responde fora de 2xx.
fn erro_notas_http(codigo: u16) -> ErroAtualizacao {
    ErroAtualizacao::NotasHttp(codigo)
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
        return Err(ErroAtualizacao::RespostaInvalida);
    };
    let tem = tem_atualizacao(versao_atual, &info.versao);
    if tem && info.instalador.is_none() {
        return Err(ErroAtualizacao::SemInstalador(info.versao.clone()));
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
