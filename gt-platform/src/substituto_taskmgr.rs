//! Substituicao do Gerenciador de Tarefas do Windows pela chave IFEO.

use std::fmt;
use std::path::Path;

use crate::registro::{ChaveRegistro, RaizRegistro};

/// Subchave do Windows que decide qual programa abre no lugar do Gerenciador de Tarefas.
const SUBCHAVE_PADRAO: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe";
/// Valor lido pelo Windows para lancar o programa substituto.
const VALOR_DEBUGGER: &str = "Debugger";

/// Estado atual da substituicao em relacao ao executavel informado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoSubstituicao {
    /// O Gerenciador de Tarefas do Windows abre o executavel atual.
    Ativa,
    /// Nao existe substituicao configurada.
    Inativa,
    /// Outro programa esta configurado para substituir o Gerenciador de Tarefas.
    OutroPrograma(String),
}

/// Falhas ao alterar a substituicao.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroSubstituicao {
    /// O Windows nao permitiu gravar ou apagar o valor no registro.
    SemPermissao,
}

impl fmt::Display for ErroSubstituicao {
    /// Escreve a explicacao em portugues para diagnosticos.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(match self {
            Self::SemPermissao => "o Windows nao permitiu alterar a chave do Gerenciador de Tarefas",
        })
    }
}

impl std::error::Error for ErroSubstituicao {}

/// Texto gravado no valor Debugger: caminho completo entre aspas.
pub fn formatar_debugger(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

/// Normaliza um caminho para comparacao: sem aspas, sem barra final e em minusculas.
pub fn normalizar(caminho: &str) -> String {
    let mut texto = caminho.trim();
    if texto.len() >= 2 && texto.starts_with('"') && texto.ends_with('"') {
        texto = &texto[1..texto.len() - 1];
    }
    texto.trim().trim_end_matches('\\').to_lowercase()
}

/// Verdadeiro quando o valor aponta para o executavel informado.
fn mesmo_caminho(valor: &str, exe: &Path) -> bool {
    normalizar(valor) == normalizar(&exe.to_string_lossy())
}

/// Le o estado da substituicao em uma subchave informada.
pub fn estado_em(subchave: &str, exe: &Path) -> Result<EstadoSubstituicao, ErroSubstituicao> {
    let Some(chave) = ChaveRegistro::abrir_em(RaizRegistro::Maquina, subchave) else {
        return Ok(EstadoSubstituicao::Inativa);
    };
    match chave.texto(VALOR_DEBUGGER) {
        None => Ok(EstadoSubstituicao::Inativa),
        Some(valor) if mesmo_caminho(&valor, exe) => Ok(EstadoSubstituicao::Ativa),
        Some(valor) => Ok(EstadoSubstituicao::OutroPrograma(valor)),
    }
}

/// Le o estado da substituicao do Gerenciador de Tarefas do Windows.
pub fn estado(exe: &Path) -> Result<EstadoSubstituicao, ErroSubstituicao> {
    estado_em(SUBCHAVE_PADRAO, exe)
}

/// Ativa a substituicao em uma subchave informada, preservando os demais valores.
pub fn ativar_em(subchave: &str, exe: &Path) -> Result<(), ErroSubstituicao> {
    let chave = ChaveRegistro::criar_em(RaizRegistro::Maquina, subchave)
        .ok_or(ErroSubstituicao::SemPermissao)?;
    let valor = formatar_debugger(exe);
    if chave.definir_texto(VALOR_DEBUGGER, &valor) {
        Ok(())
    } else {
        Err(ErroSubstituicao::SemPermissao)
    }
}

/// Ativa a substituicao do Gerenciador de Tarefas do Windows.
pub fn ativar(exe: &Path) -> Result<(), ErroSubstituicao> {
    ativar_em(SUBCHAVE_PADRAO, exe)
}

/// Remove a substituicao somente quando ela aponta para o executavel informado.
///
/// Devolve verdadeiro quando removeu o valor. Valor de outro programa fica intacto.
pub fn desativar_em(subchave: &str, exe: &Path) -> Result<bool, ErroSubstituicao> {
    let Some(chave_leitura) = ChaveRegistro::abrir_em(RaizRegistro::Maquina, subchave) else {
        return Ok(false);
    };
    let Some(valor) = chave_leitura.texto(VALOR_DEBUGGER) else {
        return Ok(false);
    };
    if !mesmo_caminho(&valor, exe) {
        return Ok(false);
    }
    drop(chave_leitura);
    let chave = ChaveRegistro::abrir_escrita_em(RaizRegistro::Maquina, subchave)
        .ok_or(ErroSubstituicao::SemPermissao)?;
    if chave.apagar_valor(VALOR_DEBUGGER) {
        Ok(true)
    } else {
        Err(ErroSubstituicao::SemPermissao)
    }
}

/// Remove a substituicao do Gerenciador de Tarefas quando ela e deste executavel.
pub fn desativar(exe: &Path) -> Result<bool, ErroSubstituicao> {
    desativar_em(SUBCHAVE_PADRAO, exe)
}

#[cfg(test)]
#[path = "substituto_taskmgr_testes.rs"]
mod test;
