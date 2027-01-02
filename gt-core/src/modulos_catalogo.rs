//! Catálogo da tela Configurações: seções e linhas na ordem de leitura.
//!
//! A tela apenas desenha este catálogo. Linha de módulo liga valor cru;
//! linha de preferência liga campo fino existente; linha de escolha só
//! cicla o valor; linha de ação dispara o caminho que já existia.
//! A página Configurações não é módulo: é onde o usuário religaria
//! qualquer coisa, por isso não tem interruptor próprio.

use crate::modulos::ModuloId;

/// Tipo da linha desenhada na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoLinha {
    /// Interruptor de módulo, com valor cru persistido.
    Modulo,
    /// Interruptor de campo fino existente da configuração.
    Preferencia,
    /// Escolha cíclica de valor existente.
    Escolha,
    /// Botão de ação já existente no aplicativo.
    Acao,
}

/// Uma linha da tela Configurações.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Linha {
    /// Tipo do controle desenhado.
    pub tipo: TipoLinha,
    /// Chave do título no catálogo de textos.
    pub titulo_chave: &'static str,
    /// Chave do resumo no catálogo de textos.
    pub resumo_chave: &'static str,
    /// Módulo da linha, quando ela é um interruptor de módulo.
    pub modulo: Option<ModuloId>,
    /// Campo da configuração ou nome da ação, conforme o tipo.
    pub campo: Option<&'static str>,
    /// Módulo pai que só desabilita a linha quando efetivamente desligado.
    pub pai: Option<ModuloId>,
}

/// Uma seção da tela, com módulo mestre opcional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Secao {
    /// Identificador estável da seção.
    pub id: &'static str,
    /// Chave do título no catálogo de textos.
    pub titulo_chave: &'static str,
    /// Módulo mestre desenhado no cabeçalho da seção.
    pub mestre: Option<ModuloId>,
    /// Linhas da seção na ordem de leitura.
    pub linhas: &'static [Linha],
}

/// Linha de interruptor de módulo.
const fn m(id: ModuloId, titulo: &'static str, resumo: &'static str) -> Linha {
    Linha {
        tipo: TipoLinha::Modulo,
        titulo_chave: titulo,
        resumo_chave: resumo,
        modulo: Some(id),
        campo: None,
        pai: id.pai(),
    }
}

/// Linha de interruptor de campo fino, com pai opcional só para desabilitar.
const fn p(
    campo: &'static str,
    titulo: &'static str,
    resumo: &'static str,
    pai: Option<ModuloId>,
) -> Linha {
    Linha {
        tipo: TipoLinha::Preferencia,
        titulo_chave: titulo,
        resumo_chave: resumo,
        modulo: None,
        campo: Some(campo),
        pai,
    }
}

/// Linha de escolha cíclica de valor existente.
const fn e(
    campo: &'static str,
    titulo: &'static str,
    resumo: &'static str,
    pai: Option<ModuloId>,
) -> Linha {
    Linha {
        tipo: TipoLinha::Escolha,
        titulo_chave: titulo,
        resumo_chave: resumo,
        modulo: None,
        campo: Some(campo),
        pai,
    }
}

/// Linha de ação, desabilitada quando o pai está desligado.
const fn a(
    campo: &'static str,
    titulo: &'static str,
    resumo: &'static str,
    pai: Option<ModuloId>,
) -> Linha {
    Linha {
        tipo: TipoLinha::Acao,
        titulo_chave: titulo,
        resumo_chave: resumo,
        modulo: None,
        campo: Some(campo),
        pai,
    }
}

/// Seções e linhas da tela Configurações, na ordem de leitura.
pub const SECOES: &[Secao] = &[
    Secao {
        id: "paginas",
        titulo_chave: "CONFIG_SECAO_PAGINAS",
        mestre: None,
        linhas: &[
            m(ModuloId::PaginaProcessos, "MOD_PAGINA_PROCESSOS_TITULO", "MOD_PAGINA_PROCESSOS_RESUMO"),
            m(ModuloId::PaginaDetalhes, "MOD_PAGINA_DETALHES_TITULO", "MOD_PAGINA_DETALHES_RESUMO"),
            m(ModuloId::PaginaDesempenho, "MOD_PAGINA_DESEMPENHO_TITULO", "MOD_PAGINA_DESEMPENHO_RESUMO"),
            m(ModuloId::GraficoFrequencia, "MOD_GRAFICO_FREQUENCIA_TITULO", "MOD_GRAFICO_FREQUENCIA_RESUMO"),
            m(ModuloId::InfoSistemaDesempenho, "MOD_INFO_SISTEMA_TITULO", "MOD_INFO_SISTEMA_RESUMO"),
            m(ModuloId::PaginaTemperaturas, "MOD_PAGINA_TEMPERATURAS_TITULO", "MOD_PAGINA_TEMPERATURAS_RESUMO"),
            m(ModuloId::SensoresPlacaMae, "MOD_SENSORES_PLACA_TITULO", "MOD_SENSORES_PLACA_RESUMO"),
            m(ModuloId::SensoresVideo, "MOD_SENSORES_VIDEO_TITULO", "MOD_SENSORES_VIDEO_RESUMO"),
            m(ModuloId::SensoresDiscos, "MOD_SENSORES_DISCOS_TITULO", "MOD_SENSORES_DISCOS_RESUMO"),
            m(ModuloId::SensoresVentoinhas, "MOD_SENSORES_VENTOINHAS_TITULO", "MOD_SENSORES_VENTOINHAS_RESUMO"),
            m(ModuloId::PaginaHistorico, "MOD_PAGINA_HISTORICO_TITULO", "MOD_PAGINA_HISTORICO_RESUMO"),
            m(ModuloId::ExportarHistoricoCsv, "MOD_EXPORTAR_HISTORICO_TITULO", "MOD_EXPORTAR_HISTORICO_RESUMO"),
            m(ModuloId::PaginaInicializacao, "MOD_PAGINA_INICIALIZACAO_TITULO", "MOD_PAGINA_INICIALIZACAO_RESUMO"),
            m(ModuloId::PaginaUsuarios, "MOD_PAGINA_USUARIOS_TITULO", "MOD_PAGINA_USUARIOS_RESUMO"),
            m(ModuloId::PaginaServicos, "MOD_PAGINA_SERVICOS_TITULO", "MOD_PAGINA_SERVICOS_RESUMO"),
            m(ModuloId::ServicoIniciar, "MOD_SERVICO_INICIAR_TITULO", "MOD_SERVICO_INICIAR_RESUMO"),
            m(ModuloId::ServicoParar, "MOD_SERVICO_PARAR_TITULO", "MOD_SERVICO_PARAR_RESUMO"),
            m(ModuloId::ServicoReiniciar, "MOD_SERVICO_REINICIAR_TITULO", "MOD_SERVICO_REINICIAR_RESUMO"),
        ],
    },
    Secao {
        id: "processos",
        titulo_chave: "CONFIG_SECAO_PROCESSOS",
        mestre: None,
        linhas: &[
            m(ModuloId::AcaoFinalizarTarefa, "MOD_ACAO_FINALIZAR_TITULO", "MOD_ACAO_FINALIZAR_RESUMO"),
            m(ModuloId::AcaoModoEficiencia, "MOD_ACAO_EFICIENCIA_TITULO", "MOD_ACAO_EFICIENCIA_RESUMO"),
            m(ModuloId::AcaoAfinidade, "MOD_ACAO_AFINIDADE_TITULO", "MOD_ACAO_AFINIDADE_RESUMO"),
            m(ModuloId::AcaoNovaTarefa, "MOD_ACAO_NOVA_TAREFA_TITULO", "MOD_ACAO_NOVA_TAREFA_RESUMO"),
            m(ModuloId::AcaoPropriedades, "MOD_ACAO_PROPRIEDADES_TITULO", "MOD_ACAO_PROPRIEDADES_RESUMO"),
            m(ModuloId::AcaoExportarCsv, "MOD_ACAO_EXPORTAR_CSV_TITULO", "MOD_ACAO_EXPORTAR_CSV_RESUMO"),
            m(ModuloId::PesquisarNaWeb, "MOD_PESQUISAR_WEB_TITULO", "MOD_PESQUISAR_WEB_RESUMO"),
            m(ModuloId::CopiarLinhas, "MOD_COPIAR_LINHAS_TITULO", "MOD_COPIAR_LINHAS_RESUMO"),
            m(ModuloId::IconesProcessos, "MOD_ICONES_TITULO", "MOD_ICONES_RESUMO"),
            m(ModuloId::MapaDeCalor, "MOD_MAPA_DE_CALOR_TITULO", "MOD_MAPA_DE_CALOR_RESUMO"),
            m(ModuloId::ColunaGpuMemoria, "MOD_COLUNA_GPU_MEMORIA_TITULO", "MOD_COLUNA_GPU_MEMORIA_RESUMO"),
            m(ModuloId::ColunaGpuMotor, "MOD_COLUNA_GPU_MOTOR_TITULO", "MOD_COLUNA_GPU_MOTOR_RESUMO"),
        ],
    },
    Secao {
        id: "coleta",
        titulo_chave: "CONFIG_SECAO_COLETA",
        mestre: None,
        linhas: &[m(
            ModuloId::PrecargaAutomatica,
            "MOD_PRECARGA_TITULO",
            "MOD_PRECARGA_RESUMO",
        )],
    },
    Secao {
        id: "bandeja",
        titulo_chave: "CONFIG_SECAO_BANDEJA",
        mestre: Some(ModuloId::Bandeja),
        linhas: &[
            m(ModuloId::BandejaDica, "MOD_BANDEJA_DICA_TITULO", "MOD_BANDEJA_DICA_RESUMO"),
            p("AlertarTemperatura", "CONFIG_ALERTAR_TEMPERATURA", "PREF_ALERTAR_TEMPERATURA_RESUMO", Some(ModuloId::Bandeja)),
            e("limite_alerta", "CONFIG_LIMITE_ALERTA", "ESCOLHA_LIMITE_RESUMO", Some(ModuloId::Bandeja)),
            p("OcultarAoMinimizar", "CONFIG_OCULTAR_AO_MINIMIZAR", "PREF_OCULTAR_AO_MINIMIZAR_RESUMO", Some(ModuloId::Bandeja)),
        ],
    },
    Secao {
        id: "janela",
        titulo_chave: "CONFIG_SECAO_JANELA",
        mestre: None,
        linhas: &[
            e("tema", "CONFIG_TEMA_APP", "CONFIG_TEMA_DESC", None),
            e("idioma", "CONFIG_IDIOMA_APP", "CONFIG_IDIOMA_DESC", None),
            e("velocidade", "CONFIG_VELOCIDADE", "CONFIG_VELOCIDADE_DESC", None),
            e("pagina_inicial", "CONFIG_PAGINA_INICIAL", "CONFIG_PAGINA_DESC", None),
            p("SempreVisivel", "CONFIG_SEMPRE_VISIVEL", "PREF_SEMPRE_VISIVEL_RESUMO", None),
            p("MinimizarEmUso", "CONFIG_MINIMIZAR_EM_USO", "PREF_MINIMIZAR_EM_USO_RESUMO", None),
            p("SeguirSelecionado", "CONFIG_SEGUIR_SELECIONADO", "PREF_SEGUIR_SELECIONADO_RESUMO", None),
            m(ModuloId::BarraLateralRecolhivel, "MOD_BARRA_RECOLHIVEL_TITULO", "MOD_BARRA_RECOLHIVEL_RESUMO"),
            m(ModuloId::AtalhosTeclado, "MOD_ATALHOS_TITULO", "MOD_ATALHOS_RESUMO"),
            m(ModuloId::BuscaGlobal, "MOD_BUSCA_GLOBAL_TITULO", "MOD_BUSCA_GLOBAL_RESUMO"),
            m(ModuloId::MenusDeContexto, "MOD_MENUS_CONTEXTO_TITULO", "MOD_MENUS_CONTEXTO_RESUMO"),
        ],
    },
    Secao {
        id: "integracao",
        titulo_chave: "CONFIG_SECAO_INTEGRACAO",
        mestre: None,
        linhas: &[
            p("MostrarNomeCompletoDaConta", "CONFIG_NOME_COMPLETO", "PREF_NOME_COMPLETO_RESUMO", None),
            p("MostrarHistoricoDeTodosOsProcessos", "CONFIG_HISTORICO_TODOS", "PREF_HISTORICO_TODOS_RESUMO", None),
            p("PerguntarAntesDoModoDeEficiencia", "CONFIG_PERGUNTAR_EFICIENCIA", "PREF_PERGUNTAR_EFICIENCIA_RESUMO", None),
            p("IniciarComWindows", "CONFIG_INICIAR_WINDOWS", "PREF_INICIAR_WINDOWS_RESUMO", None),
            m(ModuloId::SubstituirGerenciadorTarefas, "MOD_SUBSTITUIR_TITULO", "MOD_SUBSTITUIR_RESUMO"),
            a("substituir", "CONFIG_AVANCADO_SUBSTITUIR_TITULO", "CONFIG_AVANCADO_SUBSTITUIR_DESC", Some(ModuloId::SubstituirGerenciadorTarefas)),
            m(ModuloId::AberturaSemAdministrador, "MOD_ABERTURA_SEM_ADMIN_TITULO", "MOD_ABERTURA_SEM_ADMIN_RESUMO"),
            a("abertura", "CONFIG_AVANCADO_ABERTURA_TITULO", "CONFIG_AVANCADO_ABERTURA_DESC", Some(ModuloId::AberturaSemAdministrador)),
        ],
    },
    Secao {
        id: "atualizacoes",
        titulo_chave: "CONFIG_ATUALIZACOES",
        mestre: Some(ModuloId::Atualizacao),
        linhas: &[
            m(ModuloId::VerificarAtualizacao, "MOD_VERIFICAR_TITULO", "MOD_VERIFICAR_RESUMO"),
            m(ModuloId::BaixarEInstalarAtualizacao, "MOD_BAIXAR_TITULO", "MOD_BAIXAR_RESUMO"),
            m(ModuloId::NotasDeAtualizacao, "MOD_NOTAS_TITULO", "MOD_NOTAS_RESUMO"),
            a("verificar", "CONFIG_VERIFICAR", "CONFIG_STATUS_INICIAL", Some(ModuloId::VerificarAtualizacao)),
            a("notas", "CONFIG_NOTAS", "ACAO_NOTAS_RESUMO", Some(ModuloId::NotasDeAtualizacao)),
            a("baixar", "CONFIG_BAIXAR_INSTALAR", "ACAO_BAIXAR_RESUMO", Some(ModuloId::BaixarEInstalarAtualizacao)),
        ],
    },
    Secao {
        id: "perfis",
        titulo_chave: "PERFIL_SECAO_TITULO",
        mestre: None,
        linhas: &[
            a("salvar-perfil", "PERFIL_SALVAR_TITULO", "PERFIL_SALVAR_RESUMO", None),
            a("perfil-padrao", "PERFIL_PADRAO_TITULO", "PERFIL_PADRAO_RESUMO", None),
            a("restaurar-modulos", "PERFIL_RESTAURAR_TITULO", "PERFIL_RESTAURAR_RESUMO", None),
        ],
    },
    Secao {
        id: "diagnostico",
        titulo_chave: "CONFIG_SECAO_DIAGNOSTICO",
        mestre: None,
        linhas: &[m(
            ModuloId::DiagnosticoLog,
            "MOD_DIAGNOSTICO_TITULO",
            "MOD_DIAGNOSTICO_RESUMO",
        )],
    },
];

#[cfg(test)]
mod test {
    use super::*;
    use crate::idioma;
    use std::collections::BTreeSet;

    // Toda linha do catálogo tem textos nos quatro idiomas e módulo único.
    #[test]
    fn catalogo_completo_e_sem_modulo_repetido() {
        let mut vistos = BTreeSet::new();
        for secao in SECOES {
            assert!(idioma::chave_existe(secao.titulo_chave), "seção {}", secao.id);
            if let Some(id) = secao.mestre {
                assert!(vistos.insert(id.indice()), "mestre repetido {}", id.chave());
            }
            for linha in secao.linhas {
                assert!(idioma::chave_existe(linha.titulo_chave), "título {}", linha.titulo_chave);
                assert!(idioma::chave_existe(linha.resumo_chave), "resumo {}", linha.resumo_chave);
                if let Some(id) = linha.modulo {
                    assert!(vistos.insert(id.indice()), "módulo repetido {}", id.chave());
                    assert_eq!(linha.tipo, TipoLinha::Modulo);
                }
            }
        }
        assert_eq!(vistos.len(), ModuloId::TODOS.len(), "todo módulo tem linha");
    }
}
