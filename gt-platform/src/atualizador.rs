//! Verificacao de versao nova no GitHub, download conferido e instalador.
//!
//! Nada e consultado em segundo plano: so age quando o usuario pede.

use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

use gt_core::atualizacao::{
    interpretar_release, interpretar_releases, normalizar_versao, tem_atualizacao,
    InfoAtualizacao, ResultadoVerificacao, APP_ID_INSTALADOR, REPOSITORIO,
};
use gt_core::idioma::{self, Idioma};
use gt_core::idioma::erros;

use crate::acoes_shell::executar_shell;
use crate::arquivo_versao::obter_versao_arquivo;
use crate::atualizador_download::sufixo_aleatorio;
use crate::http::{self, ErroHttp};
use crate::registro::{ChaveRegistro, RaizRegistro};
pub use crate::atualizador_download::{baixar_instalador, InstaladorVerificado};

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

/// Instalacao registrada no Windows, com a pasta e a origem do registro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstalacaoRegistrada {
    /// Pasta de instalacao informada no registro.
    pub pasta: String,
    /// Verdadeiro quando o registro esta em HKCU (instalacao por usuario).
    pub por_usuario: bool,
}

impl InstalacaoRegistrada {
    /// Modo de instalacao correspondente a origem do registro.
    pub fn modo(&self) -> ModoInstalacao {
        if self.por_usuario {
            ModoInstalacao::PorUsuario
        } else {
            ModoInstalacao::TodosUsuarios
        }
    }
}

impl fmt::Display for InstalacaoRegistrada {
    /// Mostra a pasta registrada, como texto para diagnosticos.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(&self.pasta)
    }
}

/// Modo como o instalador deve registrar a atualizacao.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoInstalacao {
    /// Para todos os usuarios, no registro da maquina.
    TodosUsuarios,
    /// Para o usuario atual, com /CURRENTUSER.
    PorUsuario,
}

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

/// Le a pasta registrada numa chave da lista de programas instalados.
fn pasta_da_chave(
    raiz: RaizRegistro,
    subchave: &str,
    por_usuario: bool,
) -> Option<InstalacaoRegistrada> {
    let chave = ChaveRegistro::abrir_em(raiz, subchave)?;
    let pasta = chave.texto("InstallLocation")?;
    if pasta.trim().is_empty() {
        return None;
    }
    Some(InstalacaoRegistrada {
        pasta,
        por_usuario,
    })
}

/// Pasta que contem o executavel em execucao, como texto.
fn pasta_do_executavel() -> Option<String> {
    std::env::current_exe()
        .ok()
        .and_then(|caminho| caminho.parent().map(|pai| pai.to_string_lossy().into_owned()))
}

/// Escolhe o registro cuja pasta corresponde a do executavel, ou o primeiro.
fn escolher_instalacao(
    registros: &[InstalacaoRegistrada],
    pasta_exe: &str,
) -> Option<InstalacaoRegistrada> {
    registros
        .iter()
        .find(|registro| mesma_pasta(&registro.pasta, pasta_exe))
        .or_else(|| registros.first())
        .cloned()
}

/// Pasta de instalacao registrada no Windows, quando existir.
pub fn pasta_instalada() -> Option<InstalacaoRegistrada> {
    let sufixo = format!("{APP_ID_INSTALADOR}_is1");
    let subchave = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{sufixo}");
    let subchave_wow =
        format!(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{sufixo}");
    let subchave_usuario = format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{sufixo}");
    let mut registros = Vec::new();
    if let Some(registro) = pasta_da_chave(RaizRegistro::Maquina, &subchave, false) {
        registros.push(registro);
    }
    if let Some(registro) = pasta_da_chave(RaizRegistro::Maquina, &subchave_wow, false) {
        registros.push(registro);
    }
    if let Some(registro) = pasta_da_chave(RaizRegistro::Usuario, &subchave_usuario, true) {
        registros.push(registro);
    }
    match pasta_do_executavel() {
        Some(pasta_exe) => escolher_instalacao(&registros, &pasta_exe),
        None => registros.into_iter().next(),
    }
}

/// Diz se o executavel em execucao esta na pasta registrada da instalacao.
pub fn esta_instalado() -> (bool, Option<InstalacaoRegistrada>) {
    let Some(registro) = pasta_instalada() else {
        return (false, None);
    };
    let instalado = pasta_do_executavel()
        .map(|pasta_exe| mesma_pasta(&registro.pasta, &pasta_exe))
        .unwrap_or(false);
    (instalado, Some(registro))
}

/// Nome aleatorio do log do instalador dentro da pasta temporaria.
fn caminho_log_instalador() -> Option<PathBuf> {
    let sufixo = sufixo_aleatorio()?;
    Some(std::env::temp_dir().join(format!("taskmanager-temps-update-{sufixo}.log")))
}

/// Inicia o instalador em modo silencioso usando o arquivo ainda travado.
pub fn iniciar_instalador(instalador: &InstaladorVerificado, modo: ModoInstalacao) -> bool {
    let caminho = instalador.caminho.to_string_lossy();
    let caminho_exe: &str = &caminho;
    if caminho_exe.trim().is_empty()
        || !Path::new(caminho_exe).exists()
        || instalador.arquivo.metadata().is_err()
    {
        crate::diagnostico::registrar(
            "Atualizacao.Instalar",
            "Instalador verificado indisponivel para execucao.",
        );
        return false;
    }
    let Some(log) = caminho_log_instalador() else {
        crate::diagnostico::registrar(
            "Atualizacao.Instalar",
            "Nao foi possivel gerar o nome aleatorio do log do instalador.",
        );
        return false;
    };
    let mut argumentos = String::from(ARGUMENTOS_INSTALACAO_SILENCIOSA);
    if modo == ModoInstalacao::PorUsuario {
        argumentos.push_str(" /CURRENTUSER");
    }
    argumentos.push_str(&format!(" /LOG=\"{}\"", log.display()));
    let iniciado = executar_shell(None, caminho_exe, Some(&argumentos), None);
    if !iniciado {
        crate::diagnostico::registrar(
            "Atualizacao.Instalar",
            "Nao foi possivel iniciar o instalador silencioso.",
        );
    }
    iniciado
}

#[cfg(test)]
#[path = "atualizador_testes.rs"]
mod test;
