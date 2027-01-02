//! Regra unica de coleta: janela escondida ou minimizada nao coleta nada;
//! cada pagina visivel coleta somente o que mostra. Página ou grupo
//! desligado no retrato de módulos devolve pedido vazio naquele ponto.

use crate::modulos::{ModuloId, ModulosEfetivos};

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

/// Grupos da leitura completa de sensores pedidos à plataforma.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GruposSensores {
    /// Temperaturas da placa-mãe pelo driver HAWK.
    pub placa: bool,
    /// Sensores de vídeo na página Temperaturas.
    pub video: bool,
    /// Temperaturas dos discos.
    pub discos: bool,
    /// Ventoinhas da placa-mãe.
    pub ventoinhas: bool,
}

/// Modo de uma leitura de sensores pedida ao trabalhador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoSensores {
    /// Somente CPU e GPU, como a página Desempenho pede.
    Restrito,
    /// Leitura completa, com os grupos ligados.
    Completo(GruposSensores),
}

impl ModoSensores {
    /// Verdadeiro quando a leitura é restrita a CPU e GPU.
    pub fn restrito(self) -> bool {
        matches!(self, ModoSensores::Restrito)
    }

    /// Grupos da leitura completa; nenhum grupo na restrita.
    pub fn grupos(self) -> GruposSensores {
        match self {
            ModoSensores::Restrito => GruposSensores::default(),
            ModoSensores::Completo(grupos) => grupos,
        }
    }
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
    /// Grupos ligados da leitura completa de sensores.
    pub grupos_sensores: GruposSensores,
}

/// Módulo da página, quando a página pode ser desligada.
fn modulo_da_pagina(pagina: PaginaColeta) -> Option<ModuloId> {
    match pagina {
        PaginaColeta::Processos => Some(ModuloId::PaginaProcessos),
        PaginaColeta::Desempenho => Some(ModuloId::PaginaDesempenho),
        PaginaColeta::Temperaturas => Some(ModuloId::PaginaTemperaturas),
        PaginaColeta::Historico => Some(ModuloId::PaginaHistorico),
        PaginaColeta::Inicializacao => Some(ModuloId::PaginaInicializacao),
        PaginaColeta::Usuarios => Some(ModuloId::PaginaUsuarios),
        PaginaColeta::Detalhes => Some(ModuloId::PaginaDetalhes),
        PaginaColeta::Servicos => Some(ModuloId::PaginaServicos),
        PaginaColeta::Configuracoes => None,
    }
}

/// Calcula a politica de coleta para a pagina, a visibilidade, a pausa e
/// o retrato de módulos. Página desligada não coleta nada.
pub fn para(
    pagina: PaginaColeta,
    janela_visivel: bool,
    pausado: bool,
    modulos: &ModulosEfetivos,
) -> PoliticaColeta {
    if !janela_visivel || pausado {
        return PoliticaColeta::default();
    }
    if let Some(id) = modulo_da_pagina(pagina) {
        if !modulos.ligado(id) {
            return PoliticaColeta::default();
        }
    }
    let nucleo = modulos.ligado(ModuloId::PaginaProcessos)
        || modulos.ligado(ModuloId::PaginaDetalhes);
    match pagina {
        PaginaColeta::Processos | PaginaColeta::Detalhes => PoliticaColeta {
            processos: nucleo,
            ..Default::default()
        },
        PaginaColeta::Usuarios => PoliticaColeta {
            processos: nucleo,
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
            grupos_sensores: GruposSensores {
                placa: modulos.ligado(ModuloId::SensoresPlacaMae),
                video: modulos.ligado(ModuloId::SensoresVideo),
                discos: modulos.ligado(ModuloId::SensoresDiscos),
                ventoinhas: modulos.ligado(ModuloId::SensoresVentoinhas),
            },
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
    use crate::modulos::{ModuloId, ModulosEfetivos};
    use std::collections::BTreeMap;

    /// Retrato de fábrica para os casos sem desligamento.
    fn padrao() -> ModulosEfetivos {
        ModulosEfetivos::padrao()
    }

    /// Retrato com os pares desligados informados.
    fn desligando(pares: &[ModuloId]) -> ModulosEfetivos {
        let mapa: BTreeMap<String, bool> =
            pares.iter().map(|id| (id.chave().to_string(), false)).collect();
        ModulosEfetivos::montar(&mapa)
    }

    // Cada pagina visivel coleta apenas o que a propria tela mostra.
    #[test]
    fn paginas_visiveis_coletam_o_que_mostram() {
        assert!(para(Processos, true, false, &padrao()).processos);
        assert!(para(Detalhes, true, false, &padrao()).processos);
        let usuarios = para(Usuarios, true, false, &padrao());
        assert!(usuarios.processos && usuarios.usuarios);
        let desempenho = para(Desempenho, true, false, &padrao());
        assert!(desempenho.desempenho && desempenho.sensores_cpu_gpu && !desempenho.sensores_completos);
        let temperaturas = para(Temperaturas, true, false, &padrao());
        assert!(temperaturas.sensores_completos && !temperaturas.desempenho);
        assert!(temperaturas.grupos_sensores.placa);
        assert!(temperaturas.grupos_sensores.video);
        assert!(temperaturas.grupos_sensores.discos);
        assert!(temperaturas.grupos_sensores.ventoinhas);
        assert!(para(Inicializacao, true, false, &padrao()).inicializacao_uma_vez);
        assert!(para(Servicos, true, false, &padrao()).servicos_periodico);
        assert!(para(Historico, true, false, &padrao()).historico_periodico);
    }

    // Minimizado, pausado ou em Configuracoes, nada e coletado.
    #[test]
    fn escondido_pausado_ou_configuracoes_nao_coleta() {
        assert!(!para(Processos, false, false, &padrao()).processos);
        assert!(!para(Desempenho, false, false, &padrao()).desempenho);
        assert!(!para(Temperaturas, false, false, &padrao()).sensores_completos);
        assert!(!para(Servicos, false, false, &padrao()).servicos_periodico);
        assert!(!para(Processos, true, true, &padrao()).processos);
        assert!(!para(Desempenho, true, true, &padrao()).desempenho);
        let config = para(Configuracoes, true, false, &padrao());
        assert!(!config.processos && !config.desempenho);
    }

    // Pagina desligada devolve politica vazia, igual a janela escondida.
    #[test]
    fn pagina_desligada_nao_coleta() {
        let retrato = desligando(&[ModuloId::PaginaServicos, ModuloId::PaginaHistorico]);
        assert_eq!(
            para(Servicos, true, false, &retrato),
            PoliticaColeta::default()
        );
        assert_eq!(
            para(Historico, true, false, &retrato),
            PoliticaColeta::default()
        );
        assert!(para(Processos, true, false, &retrato).processos);
    }

    // Grupo de sensor desligado zera so o pedido daquele grupo.
    #[test]
    fn grupo_desligado_zera_o_grupo() {
        let retrato = desligando(&[ModuloId::SensoresPlacaMae, ModuloId::SensoresDiscos]);
        let temperaturas = para(Temperaturas, true, false, &retrato);
        assert!(temperaturas.sensores_completos);
        assert!(!temperaturas.grupos_sensores.placa);
        assert!(temperaturas.grupos_sensores.video);
        assert!(!temperaturas.grupos_sensores.discos);
        assert!(temperaturas.grupos_sensores.ventoinhas);
    }

    // Desempenho mantem a coleta restrita mesmo com SensoresVideo desligado.
    #[test]
    fn desempenho_mantem_restrito_com_video_desligado() {
        let retrato = desligando(&[ModuloId::SensoresVideo, ModuloId::SensoresPlacaMae]);
        let desempenho = para(Desempenho, true, false, &retrato);
        assert!(desempenho.desempenho && desempenho.sensores_cpu_gpu);
    }

    // Usuarios sem nenhuma lista de processos nao pede processos.
    #[test]
    fn usuarios_sem_nucleo_nao_pede_processos() {
        let retrato = desligando(&[ModuloId::PaginaProcessos, ModuloId::PaginaDetalhes]);
        let usuarios = para(Usuarios, true, false, &retrato);
        assert!(!usuarios.processos && usuarios.usuarios);
    }
}
