//! Estado compartilhado da janela principal.

use std::cell::RefCell;
use std::rc::Rc;

use gt_core::configuracao::Configuracao;
use gt_core::idioma::Idioma;
use gt_platform::bandeja::Bandeja;

use crate::estado_paginas::EstadoPaginas;

/// Dados que as paginas e a janela consultam e alteram.
pub struct EstadoApp {
    /// Configuracao carregada no inicio.
    pub config: Configuracao,
    /// Idioma efetivo do aplicativo.
    pub idioma: Idioma,
    /// Indice da pagina visivel.
    pub pagina: usize,
    /// Verdadeiro quando a janela esta oculta na bandeja.
    pub oculto_bandeja: bool,
    /// Verdadeiro quando a janela esta visivel e nao minimizada.
    pub ativa: bool,
    /// Foco anterior da janela, para minimizar em uso.
    pub foco_anterior: Option<bool>,
    /// Icone da bandeja, quando criado.
    pub bandeja: Option<Bandeja>,
    /// Texto da busca da janela.
    pub busca: String,
    /// Atualizacao pausada pelo usuario.
    pub pausado: bool,
    /// Pede uma coleta unica, mesmo pausado.
    pub forcar: bool,
    /// Retrato efetivo dos módulos, recalculado só quando a configuração muda.
    pub modulos: gt_core::modulos::ModulosEfetivos,
    /// Estado das paginas e dos trabalhadores.
    pub paginas: EstadoPaginas,
    /// Modelos persistentes das listas grandes.
    pub modelos: crate::modelos_estado::ModelosListas,
}

/// Estado compartilhado entre a interface e os temporizadores.
pub type Estado = Rc<RefCell<EstadoApp>>;

/// Indice da pagina a partir do nome gravado na configuracao.
pub fn indice_pagina(nome: &str) -> usize {
    match nome {
        "Processos" => 0,
        "Desempenho" => 1,
        "Temperaturas" => 2,
        "Historico" => 3,
        "Inicializacao" => 4,
        "Usuarios" => 5,
        "Detalhes" => 6,
        "Servicos" => 7,
        "Configuracoes" => 8,
        _ => 0,
    }
}

/// Cria o estado com a pagina inicial e a bandeja ja preparada.
pub fn novo(config: Configuracao, bandeja: Option<Bandeja>, idioma: Idioma) -> Estado {
    let modulos = config.modulos_efetivos();
    let pagina = indice_pagina(&gt_core::modulos::pagina_reserva(
        &modulos,
        &config.pagina_inicial,
    ));
    Rc::new(RefCell::new(EstadoApp {
        config,
        modulos,
        idioma,
        pagina,
        oculto_bandeja: false,
        ativa: true,
        foco_anterior: None,
        bandeja,
        busca: String::new(),
        pausado: false,
        forcar: false,
        paginas: crate::estado_paginas::EstadoPaginas::novo(modulos),
        modelos: crate::modelos_estado::ModelosListas::novo(),
    }))
}

#[cfg(test)]
mod test {
    use super::*;

    // Os nomes gravados na configuracao viram os indices das paginas.
    #[test]
    fn nomes_das_paginas() {
        assert_eq!(indice_pagina("Processos"), 0);
        assert_eq!(indice_pagina("Desempenho"), 1);
        assert_eq!(indice_pagina("Temperaturas"), 2);
        assert_eq!(indice_pagina("Historico"), 3);
        assert_eq!(indice_pagina("Inicializacao"), 4);
        assert_eq!(indice_pagina("Usuarios"), 5);
        assert_eq!(indice_pagina("Detalhes"), 6);
        assert_eq!(indice_pagina("Servicos"), 7);
        assert_eq!(indice_pagina("Configuracoes"), 8);
        assert_eq!(indice_pagina("desconhecida"), 0);
    }
}
