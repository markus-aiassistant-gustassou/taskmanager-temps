//! Regra unica de coleta: janela escondida ou minimizada nao coleta nada;
//! cada pagina visivel coleta somente o que mostra.

/// Paginas do programa para fins de coleta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaginaColeta {
    /// Lista de processos agrupada.
    Processos,
    /// Pagina de desempenho do sistema.
    Desempenho,
    /// Pagina de temperaturas do hardware.
    Temperaturas,
    /// Historico de aplicativos.
    Historico,
    /// Aplicativos de inicializacao.
    Inicializacao,
    /// Usuarios e sessoes.
    Usuarios,
    /// Lista completa de processos.
    Detalhes,
    /// Servicos do Windows.
    Servicos,
    /// Configuracoes e atualizacoes.
    Configuracoes,
}

/// O que pode ser coletado na pagina visivel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoliticaColeta {
    /// Coletar processos e totais.
    pub processos: bool,
    /// Coletar a pagina de desempenho.
    pub desempenho: bool,
    /// Ler sensores somente de CPU e GPU.
    pub sensores_cpu_gpu: bool,
    /// Ler todos os sensores.
    pub sensores_completos: bool,
    /// Ler sessoes de usuario.
    pub usuarios: bool,
    /// Ler a inicializacao uma vez.
    pub inicializacao_uma_vez: bool,
    /// Ler servicos periodicamente.
    pub servicos_periodico: bool,
    /// Ler o historico periodicamente.
    pub historico_periodico: bool,
}

/// Calcula a politica de coleta para a pagina, a visibilidade e a pausa.
pub fn para(pagina: PaginaColeta, janela_visivel: bool, pausado: bool) -> PoliticaColeta {
    if !janela_visivel || pausado {
        return PoliticaColeta::default();
    }
    match pagina {
        PaginaColeta::Processos | PaginaColeta::Detalhes => PoliticaColeta {
            processos: true,
            ..Default::default()
        },
        PaginaColeta::Usuarios => PoliticaColeta {
            processos: true,
            usuarios: true,
            ..Default::default()
        },
        PaginaColeta::Desempenho => PoliticaColeta {
            desempenho: true,
            sensores_cpu_gpu: true,
            ..Default::default()
        },
        PaginaColeta::Temperaturas => PoliticaColeta {
            sensores_completos: true,
            ..Default::default()
        },
        PaginaColeta::Inicializacao => PoliticaColeta {
            inicializacao_uma_vez: true,
            ..Default::default()
        },
        PaginaColeta::Servicos => PoliticaColeta {
            servicos_periodico: true,
            ..Default::default()
        },
        PaginaColeta::Historico => PoliticaColeta {
            historico_periodico: true,
            ..Default::default()
        },
        PaginaColeta::Configuracoes => PoliticaColeta::default(),
    }
}

#[cfg(test)]
mod test {
    use super::PaginaColeta::*;
    use super::*;

    // Cada pagina visivel coleta apenas o que a propria tela mostra.
    #[test]
    fn paginas_visiveis_coletam_o_que_mostram() {
        assert!(para(Processos, true, false).processos);
        assert!(para(Detalhes, true, false).processos);
        let usuarios = para(Usuarios, true, false);
        assert!(usuarios.processos && usuarios.usuarios);
        let desempenho = para(Desempenho, true, false);
        assert!(desempenho.desempenho && desempenho.sensores_cpu_gpu && !desempenho.sensores_completos);
        let temperaturas = para(Temperaturas, true, false);
        assert!(temperaturas.sensores_completos && !temperaturas.desempenho);
        assert!(para(Inicializacao, true, false).inicializacao_uma_vez);
        assert!(para(Servicos, true, false).servicos_periodico);
        assert!(para(Historico, true, false).historico_periodico);
    }

    // Minimizado, pausado ou em Configuracoes, nada e coletado.
    #[test]
    fn escondido_pausado_ou_configuracoes_nao_coleta() {
        assert!(!para(Processos, false, false).processos);
        assert!(!para(Desempenho, false, false).desempenho);
        assert!(!para(Temperaturas, false, false).sensores_completos);
        assert!(!para(Servicos, false, false).servicos_periodico);
        assert!(!para(Processos, true, true).processos);
        assert!(!para(Desempenho, true, true).desempenho);
        let config = para(Configuracoes, true, false);
        assert!(!config.processos && !config.desempenho);
    }
}
