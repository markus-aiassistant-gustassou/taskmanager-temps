//! Helpers compartilhados pela montagem dos modelos das paginas.

use slint::SharedString;

use crate::LinhaInfo;

/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Cria uma linha de rotulo e valor do painel de informacoes.
pub(crate) fn linha(rotulo: &str, valor: impl Into<String>) -> LinhaInfo {
    LinhaInfo {
        rotulo: texto(rotulo.to_string()),
        valor: texto(valor.into()),
    }
}

/// Verdadeiro quando o valor contem a busca, ignorando maiusculas e minusculas.
pub(crate) fn contem(valor: &str, busca: &str) -> bool {
    busca.trim().is_empty() || valor.to_lowercase().contains(&busca.trim().to_lowercase())
}
