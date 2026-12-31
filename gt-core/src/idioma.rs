//! Idiomas do aplicativo: preferencia, resolucao e catalogo de textos.

#[macro_use]
mod catalogo_macro;
pub mod acoes;
pub mod base;
pub mod config;
pub mod dialogo;
pub mod dominio;
pub mod erros;
pub mod telas;

/// Idioma efetivo usado para exibir textos, numeros e datas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Idioma {
    /// Portugues do Brasil.
    Portugues,
    /// Ingles dos Estados Unidos.
    Ingles,
    /// Espanhol neutro.
    Espanhol,
    /// Chines simplificado.
    Chines,
}

impl Idioma {
    /// Todos os idiomas suportados, na ordem exibida no seletor.
    pub const TODOS: [Idioma; 4] = [
        Idioma::Portugues,
        Idioma::Ingles,
        Idioma::Espanhol,
        Idioma::Chines,
    ];

    /// Codigo salvo e usado pela interface Slint.
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Portugues => "pt-BR",
            Self::Ingles => "en",
            Self::Espanhol => "es",
            Self::Chines => "zh-CN",
        }
    }

    /// Nome do idioma escrito no proprio idioma.
    pub fn nome_nativo(self) -> &'static str {
        match self {
            Self::Portugues => "Português",
            Self::Ingles => "English",
            Self::Espanhol => "Español",
            Self::Chines => "简体中文",
        }
    }

    /// Nome da familia de fonte para o idioma.
    pub fn fonte(self) -> &'static str {
        match self {
            Self::Chines => "Microsoft YaHei UI",
            _ => "Segoe UI Variable Text",
        }
    }
}

/// Valor padrao da preferencia de idioma na configuracao.
pub const PREFERENCIA_SISTEMA: &str = "Sistema";

/// Converte uma etiqueta de idioma, como `pt-BR` ou `zh-Hans-CN`, no idioma suportado.
pub fn idioma_por_tag(tag: &str) -> Option<Idioma> {
    let normalizado = tag.trim().trim_matches('"').to_lowercase().replace('_', "-");
    if normalizado.is_empty() {
        return None;
    }
    let primario = normalizado
        .split(['-', '@', '.'])
        .next()
        .unwrap_or("");
    match primario {
        "pt" => Some(Idioma::Portugues),
        "en" => Some(Idioma::Ingles),
        "es" => Some(Idioma::Espanhol),
        "zh" => Some(Idioma::Chines),
        _ => None,
    }
}

/// Idioma para uma etiqueta do Windows, com ingles como reserva.
pub fn resolver_sistema(tag_sistema: &str) -> Idioma {
    idioma_por_tag(tag_sistema).unwrap_or(Idioma::Ingles)
}

/// Resolve a preferencia salva usando a etiqueta do idioma do Windows.
pub fn resolver(preferencia: &str, tag_sistema: &str) -> Idioma {
    let preferencia = preferencia.trim();
    if preferencia.is_empty() || preferencia.eq_ignore_ascii_case(PREFERENCIA_SISTEMA) {
        return resolver_sistema(tag_sistema);
    }
    idioma_por_tag(preferencia).unwrap_or_else(|| resolver_sistema(tag_sistema))
}

/// Normaliza a preferencia salva para um dos valores canonicos.
pub fn normalizar_preferencia(preferencia: &str) -> String {
    match preferencia.trim() {
        "pt-BR" => "pt-BR".to_string(),
        "en" => "en".to_string(),
        "es" => "es".to_string(),
        "zh-CN" => "zh-CN".to_string(),
        "" => PREFERENCIA_SISTEMA.to_string(),
        outra if outra.eq_ignore_ascii_case(PREFERENCIA_SISTEMA) => {
            PREFERENCIA_SISTEMA.to_string()
        }
        outra => match idioma_por_tag(outra) {
            Some(Idioma::Portugues) => "pt-BR".to_string(),
            Some(Idioma::Ingles) => "en".to_string(),
            Some(Idioma::Espanhol) => "es".to_string(),
            Some(Idioma::Chines) => "zh-CN".to_string(),
            None => PREFERENCIA_SISTEMA.to_string(),
        },
    }
}

/// Texto do catalogo para a chave. Chave desconhecida devolve um marcador.
pub fn texto(idioma: Idioma, chave: &str) -> &'static str {
    base::texto(idioma, chave)
        .or_else(|| config::texto(idioma, chave))
        .or_else(|| dialogo::texto(idioma, chave))
        .or_else(|| telas::texto(idioma, chave))
        .or_else(|| acoes::texto(idioma, chave))
        .or_else(|| erros::texto(idioma, chave))
        .or_else(|| dominio::texto(idioma, chave))
        .unwrap_or("?")
}

/// Verdadeiro quando a chave existe em algum grupo do catalogo.
pub fn chave_existe(chave: &str) -> bool {
    grupos().iter().any(|grupo| grupo(Idioma::Portugues, chave).is_some())
}

/// Lista as funcoes de consulta de cada grupo do catalogo.
fn grupos() -> [fn(Idioma, &str) -> Option<&'static str>; 7] {
    [
        base::texto,
        config::texto,
        dialogo::texto,
        telas::texto,
        acoes::texto,
        erros::texto,
        dominio::texto,
    ]
}

/// Escolhe o texto singular ou plural conforme a quantidade.
pub fn texto_plural<'a>(
    idioma: Idioma,
    quantidade: usize,
    singular: &'a str,
    plural: &'a str,
) -> &'static str {
    if quantidade == 1 {
        texto(idioma, singular)
    } else {
        texto(idioma, plural)
    }
}

/// Troca os marcadores `{0}`, `{1}` e assim por diante pelos argumentos.
pub fn preencher(template: &str, argumentos: &[&str]) -> String {
    let mut saida = String::with_capacity(template.len());
    let mut restante = template;
    while let Some(inicio) = restante.find('{') {
        saida.push_str(&restante[..inicio]);
        let depois = &restante[inicio + 1..];
        let Some(fim) = depois.find('}') else {
            saida.push('{');
            restante = depois;
            continue;
        };
        let indice = &depois[..fim];
        if !indice.is_empty() && indice.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(posicao) = indice.parse::<usize>() {
                if let Some(valor) = argumentos.get(posicao) {
                    saida.push_str(valor);
                } else {
                    saida.push('{');
                    saida.push_str(indice);
                    saida.push('}');
                }
                restante = &depois[fim + 1..];
                continue;
            }
        }
        saida.push('{');
        restante = depois;
    }
    saida.push_str(restante);
    saida
}

/// Monta uma frase do catalogo substituindo os marcadores pelos argumentos.
pub fn formatar(idioma: Idioma, chave: &str, argumentos: &[&str]) -> String {
    preencher(texto(idioma, chave), argumentos)
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use super::*;

    /// Extrai os marcadores de posicao presentes no texto.
    fn marcadores(texto: &str) -> Vec<String> {
        let mut achados = Vec::new();
        let mut restante = texto;
        while let Some(inicio) = restante.find('{') {
            let depois = &restante[inicio + 1..];
            let Some(fim) = depois.find('}') else {
                break;
            };
            let chave = &depois[..fim];
            if !chave.is_empty() && chave.chars().all(|c| c.is_ascii_digit()) {
                achados.push(chave.to_string());
            }
            restante = &depois[fim + 1..];
        }
        achados.sort();
        achados.dedup();
        achados
    }

    // O idioma explicito vence; Sistema usa o Windows; desconhecido cai em ingles.
    #[test]
    fn resolve_preferencia_e_sistema() {
        assert_eq!(resolver("en", "pt-BR"), Idioma::Ingles);
        assert_eq!(resolver("es", "pt-BR"), Idioma::Espanhol);
        assert_eq!(resolver("zh-CN", "en-US"), Idioma::Chines);
        assert_eq!(resolver("Sistema", "pt-BR"), Idioma::Portugues);
        assert_eq!(resolver("", "es-MX"), Idioma::Espanhol);
        assert_eq!(resolver("Sistema", "fr-FR"), Idioma::Ingles);
        assert_eq!(resolver("invalido", "pt-BR"), Idioma::Portugues);
        assert_eq!(resolver("Sistema", ""), Idioma::Ingles);
        assert_eq!(idioma_por_tag("pt_PT"), Some(Idioma::Portugues));
        assert_eq!(idioma_por_tag("zh-Hans-CN"), Some(Idioma::Chines));
        assert_eq!(idioma_por_tag("fr-FR"), None);
    }

    // Preferencia salva e normalizada para os codigos canonicos.
    #[test]
    fn normaliza_preferencia() {
        assert_eq!(normalizar_preferencia("Sistema"), "Sistema");
        assert_eq!(normalizar_preferencia("sistema"), "Sistema");
        assert_eq!(normalizar_preferencia("pt-BR"), "pt-BR");
        assert_eq!(normalizar_preferencia("pt_PT"), "pt-BR");
        assert_eq!(normalizar_preferencia("zh"), "zh-CN");
        assert_eq!(normalizar_preferencia("xx"), "Sistema");
        assert_eq!(normalizar_preferencia(""), "Sistema");
    }

    // Todos os grupos tem as quatro traducoes, sem vazios nem marcadores diferentes.
    #[test]
    fn catalogo_completo() {
        let mut nomes = HashSet::new();
        for grupo in grupos() {
            let _ = grupo;
        }
        let listas = [
            base::entradas(),
            config::entradas(),
            dialogo::entradas(),
            telas::entradas(),
            acoes::entradas(),
            erros::entradas(),
            dominio::entradas(),
        ];
        for lista in listas {
            for (chave, traducoes) in lista {
                assert!(nomes.insert(*chave), "chave duplicada: {chave}");
                for traducao in traducoes {
                    assert!(!traducao.trim().is_empty(), "traducao vazia em {chave}");
                }
                let esperado = marcadores(traducoes[0]);
                for traducao in &traducoes[1..] {
                    assert_eq!(
                        marcadores(traducao),
                        esperado,
                        "marcadores diferentes em {chave}"
                    );
                }
            }
        }
    }

    // A substituicao de marcadores aceita ordem trocada e ignora texto solto.
    #[test]
    fn preenche_marcadores() {
        assert_eq!(preencher("{0} de {1}", &["4", "8"]), "4 de 8");
        assert_eq!(preencher("{1}, {0}", &["a", "b"]), "b, a");
        assert_eq!(preencher("sem marcador", &["x"]), "sem marcador");
        assert_eq!(preencher("{2}", &["x"]), "{2}");
        assert_eq!(preencher("{x} {0}", &["y"]), "{x} y");
    }

    // Chave existente e conhecida; chave inventada fica visivel para detectar erro.
    #[test]
    fn chave_desconhecida() {
        assert!(chave_existe(base::BASE_APP_MARCA));
        assert!(!chave_existe("CHAVE_QUE_NAO_EXISTE"));
        assert_eq!(texto(Idioma::Portugues, "NAO_EXISTE"), "?");
    }

    // Plural usa singular apenas para uma unidade.
    #[test]
    fn plural_seleciona_forma() {
        assert_eq!(
            preencher(
                texto_plural(
                    Idioma::Portugues,
                    1,
                    telas::DESEMPENHO_CARTAO_REDE_UM,
                    telas::DESEMPENHO_CARTAO_REDE_VARIOS,
                ),
                &["1"],
            ),
            "1 adaptador"
        );
        assert_eq!(
            preencher(
                texto_plural(
                    Idioma::Ingles,
                    0,
                    telas::DESEMPENHO_CARTAO_REDE_UM,
                    telas::DESEMPENHO_CARTAO_REDE_VARIOS,
                ),
                &["0"],
            ),
            "0 adapters"
        );
    }
}
