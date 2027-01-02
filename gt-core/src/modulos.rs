//! Tabela única de módulos opt-out, no padrão do app Android.
//!
//! Cada módulo declara chave estável, padrão de fábrica e pai opcional.
//! O valor cru fica no mapa persistido; o estado efetivo exige o próprio
//! valor ligado e todos os pais ligados. Desligar o pai nunca reescreve o
//! valor cru do filho. A página Configurações não é módulo: é onde o
//! usuário religaria qualquer coisa, por isso não tem interruptor.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Módulo ligável do aplicativo, na ordem de leitura da tela de módulos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ModuloId {
    /// Página Processos, núcleo duplo de listas de processos.
    PaginaProcessos = 0,
    /// Página Detalhes, núcleo duplo de listas de processos.
    PaginaDetalhes,
    /// Página Desempenho.
    PaginaDesempenho,
    /// Gráfico de frequência de 60 s na página Desempenho.
    GraficoFrequencia,
    /// Cartões de informação do sistema na página Desempenho.
    InfoSistemaDesempenho,
    /// Página Temperaturas.
    PaginaTemperaturas,
    /// Sensores da placa-mãe (driver HAWK).
    SensoresPlacaMae,
    /// Sensores de vídeo na página Temperaturas.
    SensoresVideo,
    /// Sensores de discos na página Temperaturas.
    SensoresDiscos,
    /// Ventoinhas na página Temperaturas.
    SensoresVentoinhas,
    /// Página Histórico (SRUM).
    PaginaHistorico,
    /// Exportar o histórico para CSV.
    ExportarHistoricoCsv,
    /// Página Inicialização.
    PaginaInicializacao,
    /// Página Usuários.
    PaginaUsuarios,
    /// Página Serviços.
    PaginaServicos,
    /// Botão e menu Iniciar serviço.
    ServicoIniciar,
    /// Botão e menu Parar serviço.
    ServicoParar,
    /// Botão e menu Reiniciar serviço.
    ServicoReiniciar,
    /// Ação Finalizar tarefa.
    AcaoFinalizarTarefa,
    /// Ação Modo de eficiência.
    AcaoModoEficiencia,
    /// Ação Afinidade de processador.
    AcaoAfinidade,
    /// Ação Nova tarefa.
    AcaoNovaTarefa,
    /// Ação Propriedades.
    AcaoPropriedades,
    /// Exportar lista para CSV.
    AcaoExportarCsv,
    /// Pesquisar na web pelo menu de contexto.
    PesquisarNaWeb,
    /// Copiar linhas para a área de transferência.
    CopiarLinhas,
    /// Ícones de processo extraídos sob demanda.
    IconesProcessos,
    /// Intensidade de cor do mapa de calor nas células.
    MapaDeCalor,
    /// Coluna de memória de GPU; desligada por padrão.
    ColunaGpuMemoria,
    /// Coluna de motor de GPU; desligada por padrão.
    ColunaGpuMotor,
    /// Pré-carga automática dos 7 passos após o primeiro conteúdo.
    PrecargaAutomatica,
    /// Ícone e menu da bandeja.
    Bandeja,
    /// Texto da dica da bandeja com CPU e sensor mais quente.
    BandejaDica,
    /// Botão de recolher a barra lateral e recolhimento em janela estreita.
    BarraLateralRecolhivel,
    /// Atalhos de teclado da janela.
    AtalhosTeclado,
    /// Campo de busca global da barra de título.
    BuscaGlobal,
    /// Menus de contexto das listas.
    MenusDeContexto,
    /// Cartão e ação de substituir o Gerenciador de Tarefas (IFEO).
    SubstituirGerenciadorTarefas,
    /// Cartão e ação de abrir sem pedir administrador.
    AberturaSemAdministrador,
    /// Seção de atualizações.
    Atualizacao,
    /// Verificar atualização manualmente.
    VerificarAtualizacao,
    /// Baixar e instalar atualização.
    BaixarEInstalarAtualizacao,
    /// Notas de atualização.
    NotasDeAtualizacao,
    /// Escrita de diagnostico.log.
    DiagnosticoLog,
}

impl ModuloId {
    /// Todos os módulos na ordem de leitura.
    pub const TODOS: &[ModuloId] = &[
        ModuloId::PaginaProcessos,
        ModuloId::PaginaDetalhes,
        ModuloId::PaginaDesempenho,
        ModuloId::GraficoFrequencia,
        ModuloId::InfoSistemaDesempenho,
        ModuloId::PaginaTemperaturas,
        ModuloId::SensoresPlacaMae,
        ModuloId::SensoresVideo,
        ModuloId::SensoresDiscos,
        ModuloId::SensoresVentoinhas,
        ModuloId::PaginaHistorico,
        ModuloId::ExportarHistoricoCsv,
        ModuloId::PaginaInicializacao,
        ModuloId::PaginaUsuarios,
        ModuloId::PaginaServicos,
        ModuloId::ServicoIniciar,
        ModuloId::ServicoParar,
        ModuloId::ServicoReiniciar,
        ModuloId::AcaoFinalizarTarefa,
        ModuloId::AcaoModoEficiencia,
        ModuloId::AcaoAfinidade,
        ModuloId::AcaoNovaTarefa,
        ModuloId::AcaoPropriedades,
        ModuloId::AcaoExportarCsv,
        ModuloId::PesquisarNaWeb,
        ModuloId::CopiarLinhas,
        ModuloId::IconesProcessos,
        ModuloId::MapaDeCalor,
        ModuloId::ColunaGpuMemoria,
        ModuloId::ColunaGpuMotor,
        ModuloId::PrecargaAutomatica,
        ModuloId::Bandeja,
        ModuloId::BandejaDica,
        ModuloId::BarraLateralRecolhivel,
        ModuloId::AtalhosTeclado,
        ModuloId::BuscaGlobal,
        ModuloId::MenusDeContexto,
        ModuloId::SubstituirGerenciadorTarefas,
        ModuloId::AberturaSemAdministrador,
        ModuloId::Atualizacao,
        ModuloId::VerificarAtualizacao,
        ModuloId::BaixarEInstalarAtualizacao,
        ModuloId::NotasDeAtualizacao,
        ModuloId::DiagnosticoLog,
    ];

    /// Chave estável persistida no mapa de módulos; nunca renomear.
    pub fn chave(self) -> &'static str {
        match self {
            ModuloId::PaginaProcessos => "PaginaProcessos",
            ModuloId::PaginaDetalhes => "PaginaDetalhes",
            ModuloId::PaginaDesempenho => "PaginaDesempenho",
            ModuloId::GraficoFrequencia => "GraficoFrequencia",
            ModuloId::InfoSistemaDesempenho => "InfoSistemaDesempenho",
            ModuloId::PaginaTemperaturas => "PaginaTemperaturas",
            ModuloId::SensoresPlacaMae => "SensoresPlacaMae",
            ModuloId::SensoresVideo => "SensoresVideo",
            ModuloId::SensoresDiscos => "SensoresDiscos",
            ModuloId::SensoresVentoinhas => "SensoresVentoinhas",
            ModuloId::PaginaHistorico => "PaginaHistorico",
            ModuloId::ExportarHistoricoCsv => "ExportarHistoricoCsv",
            ModuloId::PaginaInicializacao => "PaginaInicializacao",
            ModuloId::PaginaUsuarios => "PaginaUsuarios",
            ModuloId::PaginaServicos => "PaginaServicos",
            ModuloId::ServicoIniciar => "ServicoIniciar",
            ModuloId::ServicoParar => "ServicoParar",
            ModuloId::ServicoReiniciar => "ServicoReiniciar",
            ModuloId::AcaoFinalizarTarefa => "AcaoFinalizarTarefa",
            ModuloId::AcaoModoEficiencia => "AcaoModoEficiencia",
            ModuloId::AcaoAfinidade => "AcaoAfinidade",
            ModuloId::AcaoNovaTarefa => "AcaoNovaTarefa",
            ModuloId::AcaoPropriedades => "AcaoPropriedades",
            ModuloId::AcaoExportarCsv => "AcaoExportarCsv",
            ModuloId::PesquisarNaWeb => "PesquisarNaWeb",
            ModuloId::CopiarLinhas => "CopiarLinhas",
            ModuloId::IconesProcessos => "IconesProcessos",
            ModuloId::MapaDeCalor => "MapaDeCalor",
            ModuloId::ColunaGpuMemoria => "ColunaGpuMemoria",
            ModuloId::ColunaGpuMotor => "ColunaGpuMotor",
            ModuloId::PrecargaAutomatica => "PrecargaAutomatica",
            ModuloId::Bandeja => "Bandeja",
            ModuloId::BandejaDica => "BandejaDica",
            ModuloId::BarraLateralRecolhivel => "BarraLateralRecolhivel",
            ModuloId::AtalhosTeclado => "AtalhosTeclado",
            ModuloId::BuscaGlobal => "BuscaGlobal",
            ModuloId::MenusDeContexto => "MenusDeContexto",
            ModuloId::SubstituirGerenciadorTarefas => "SubstituirGerenciadorTarefas",
            ModuloId::AberturaSemAdministrador => "AberturaSemAdministrador",
            ModuloId::Atualizacao => "Atualizacao",
            ModuloId::VerificarAtualizacao => "VerificarAtualizacao",
            ModuloId::BaixarEInstalarAtualizacao => "BaixarEInstalarAtualizacao",
            ModuloId::NotasDeAtualizacao => "NotasDeAtualizacao",
            ModuloId::DiagnosticoLog => "DiagnosticoLog",
        }
    }

    /// Comportamento de fábrica: ligado, salvo as colunas de GPU.
    pub fn padrao(self) -> bool {
        !matches!(self, ModuloId::ColunaGpuMemoria | ModuloId::ColunaGpuMotor)
    }

    /// Pai do qual este módulo depende, quando existe.
    pub const fn pai(self) -> Option<ModuloId> {
        match self {
            ModuloId::GraficoFrequencia | ModuloId::InfoSistemaDesempenho => {
                Some(ModuloId::PaginaDesempenho)
            }
            ModuloId::SensoresPlacaMae
            | ModuloId::SensoresVideo
            | ModuloId::SensoresDiscos
            | ModuloId::SensoresVentoinhas => Some(ModuloId::PaginaTemperaturas),
            ModuloId::ExportarHistoricoCsv => Some(ModuloId::PaginaHistorico),
            ModuloId::ServicoIniciar | ModuloId::ServicoParar | ModuloId::ServicoReiniciar => {
                Some(ModuloId::PaginaServicos)
            }
            ModuloId::ColunaGpuMemoria | ModuloId::ColunaGpuMotor => {
                Some(ModuloId::PaginaProcessos)
            }
            ModuloId::BandejaDica => Some(ModuloId::Bandeja),
            ModuloId::VerificarAtualizacao
            | ModuloId::BaixarEInstalarAtualizacao
            | ModuloId::NotasDeAtualizacao => Some(ModuloId::Atualizacao),
            _ => None,
        }
    }

    /// Posição do módulo na ordem de leitura, usada como índice do retrato.
    pub fn indice(self) -> usize {
        self as usize
    }

    /// Módulo da chave informada, quando a chave é conhecida.
    pub fn de_chave(chave: &str) -> Option<ModuloId> {
        ModuloId::TODOS.iter().copied().find(|id| id.chave() == chave)
    }
}

/// Quantidade de módulos na tabela.
pub const QUANTIDADE_MODULOS: usize = ModuloId::TODOS.len();

/// Valor cru guardado para o módulo, ou o padrão quando a chave não existe.
pub fn valor_cru(mapa: &BTreeMap<String, bool>, id: ModuloId) -> bool {
    mapa.get(id.chave()).copied().unwrap_or_else(|| id.padrao())
}

/// Estado efetivo: valor cru ligado e todos os pais efetivamente ligados.
pub fn efetivo(mapa: &BTreeMap<String, bool>, id: ModuloId) -> bool {
    valor_cru(mapa, id) && id.pai().is_none_or(|pai| efetivo(mapa, pai))
}

/// Verdadeiro quando ao menos uma lista de processos fica efetiva.
pub fn nucleo_ok(mapa: &BTreeMap<String, bool>) -> bool {
    efetivo(mapa, ModuloId::PaginaProcessos) || efetivo(mapa, ModuloId::PaginaDetalhes)
}

/// Nome da página correspondente ao módulo, quando o módulo é uma página.
fn nome_da_pagina(id: ModuloId) -> Option<&'static str> {
    match id {
        ModuloId::PaginaProcessos => Some("Processos"),
        ModuloId::PaginaDesempenho => Some("Desempenho"),
        ModuloId::PaginaTemperaturas => Some("Temperaturas"),
        ModuloId::PaginaHistorico => Some("Historico"),
        ModuloId::PaginaInicializacao => Some("Inicializacao"),
        ModuloId::PaginaUsuarios => Some("Usuarios"),
        ModuloId::PaginaDetalhes => Some("Detalhes"),
        ModuloId::PaginaServicos => Some("Servicos"),
        _ => None,
    }
}

/// Página pedida quando efetiva; senão a primeira efetiva na ordem de
/// reserva (Processos, Detalhes, Desempenho, Configurações).
pub fn pagina_reserva(retrato: &ModulosEfetivos, nome: &str) -> &'static str {
    if nome == "Configuracoes" {
        return "Configuracoes";
    }
    for id in ModuloId::TODOS {
        if nome_da_pagina(*id) == Some(nome) && retrato.ligado(*id) {
            return nome_da_pagina(*id).unwrap_or("Processos");
        }
    }
    for id in [
        ModuloId::PaginaProcessos,
        ModuloId::PaginaDetalhes,
        ModuloId::PaginaDesempenho,
    ] {
        if retrato.ligado(id) {
            return nome_da_pagina(id).unwrap_or("Configuracoes");
        }
    }
    "Configuracoes"
}

/// Desserializa o mapa de módulos ignorando valores que não são booleanos.
/// Chaves desconhecidas booleanas são preservadas para a próxima gravação.
pub fn desserializar_mapa<'de, D>(deserializer: D) -> Result<BTreeMap<String, bool>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let valor = serde_json::Value::deserialize(deserializer)?;
    let mut mapa = BTreeMap::new();
    if let serde_json::Value::Object(objeto) = valor {
        for (chave, entrada) in objeto {
            if let serde_json::Value::Bool(ligado) = entrada {
                mapa.insert(chave, ligado);
            }
        }
    }
    Ok(mapa)
}

/// Retrato efetivo de todos os módulos, montado uma vez por mudança de
/// configuração. Cópia barata: o ciclo só lê campos `bool` já calculados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModulosEfetivos {
    bits: [bool; QUANTIDADE_MODULOS],
}

impl ModulosEfetivos {
    /// Calcula o retrato efetivo a partir do mapa cru persistido.
    pub fn montar(mapa: &BTreeMap<String, bool>) -> Self {
        let mut bits = [false; QUANTIDADE_MODULOS];
        for id in ModuloId::TODOS {
            bits[id.indice()] = efetivo(mapa, *id);
        }
        Self { bits }
    }

    /// Retrato com tudo no padrão de fábrica.
    pub fn padrao() -> Self {
        Self::montar(&BTreeMap::new())
    }

    /// Verdadeiro quando o módulo está efetivamente ligado.
    pub fn ligado(&self, id: ModuloId) -> bool {
        self.bits[id.indice()]
    }
}

impl Default for ModulosEfetivos {
    /// Retrato padrão de fábrica.
    fn default() -> Self {
        Self::padrao()
    }
}

#[cfg(test)]
#[path = "modulos_testes.rs"]
mod test;
