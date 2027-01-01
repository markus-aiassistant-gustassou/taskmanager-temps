//! Regras puras dos atalhos de teclado das listas.

/// Página (0 a 8) para um texto de tecla de dígito, quando ele é de 1 a 9.
pub fn pagina_do_digito(tecla: &str) -> Option<usize> {
    match tecla.parse::<usize>() {
        Ok(digito) if (1..=9).contains(&digito) => Some(digito - 1),
        _ => None,
    }
}

/// Próximo índice da lista ao descer ou subir, sem passar dos limites.
pub fn proximo_indice(atual: i32, total: usize, descer: bool) -> i32 {
    if total == 0 {
        return -1;
    }
    let ultimo = total as i32 - 1;
    if atual < 0 {
        return if descer { 0 } else { ultimo };
    }
    if descer {
        (atual + 1).min(ultimo)
    } else {
        (atual - 1).max(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Dígito de 1 a 9 vira o índice da página; outro texto não vira nada.
    #[test]
    fn digito_vira_pagina() {
        assert_eq!(pagina_do_digito("1"), Some(0));
        assert_eq!(pagina_do_digito("9"), Some(8));
        assert_eq!(pagina_do_digito("0"), None);
        assert_eq!(pagina_do_digito("a"), None);
        assert_eq!(pagina_do_digito(""), None);
    }

    // Índice seguinte respeita os limites da lista e começa do primeiro ou do último.
    #[test]
    fn proximo_indice_limitado() {
        assert_eq!(proximo_indice(-1, 5, true), 0);
        assert_eq!(proximo_indice(-1, 5, false), 4);
        assert_eq!(proximo_indice(2, 5, true), 3);
        assert_eq!(proximo_indice(4, 5, true), 4);
        assert_eq!(proximo_indice(0, 5, false), 0);
        assert_eq!(proximo_indice(3, 0, true), -1);
    }
}
