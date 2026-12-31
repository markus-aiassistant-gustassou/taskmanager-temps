//! Macro que gera as chaves e o mapa dos quatro idiomas de um grupo de textos.

macro_rules! catalogo {
    ($($nome:ident : $pt:literal | $en:literal | $es:literal | $zh:literal),* $(,)?) => {
        $(
            #[allow(dead_code)]
            pub const $nome: &str = stringify!($nome);
        )*

        pub(crate) fn texto(
            idioma: crate::idioma::Idioma,
            chave: &str,
        ) -> Option<&'static str> {
            Some(match chave {
                $(
                    stringify!($nome) => match idioma {
                        crate::idioma::Idioma::Portugues => $pt,
                        crate::idioma::Idioma::Ingles => $en,
                        crate::idioma::Idioma::Espanhol => $es,
                        crate::idioma::Idioma::Chines => $zh,
                    },
                )*
                _ => return None,
            })
        }

        #[cfg(test)]
        pub(crate) fn entradas() -> &'static [(&'static str, [&'static str; 4])] {
            &[
                $(
                    (stringify!($nome), [$pt, $en, $es, $zh]),
                )*
            ]
        }
    };
}
