//! Estado das paginas e dos trabalhadores em segundo plano.

use std::collections::VecDeque;
use std::sync::atomic::AtomicU32;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Instant;

use gt_core::atualizacao::{InfoAtualizacao, ResultadoVerificacao};
use gt_core::desempenho::DesempenhoLeitura;
use gt_core::grafico::AmostraFrequencia;
use gt_core::historico_aplicativos::{ErroHistorico, HistoricoAplicativosLeitura};
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::{IdentidadeProcesso, ProcessoLeitura, TotaisSistema};
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use gt_platform::acoes::ClassePrioridade;
use gt_platform::atualizador::{ErroAtualizacao, InstalacaoRegistrada, InstaladorVerificado};
use gt_platform::processo_detalhes::ProcessoDetalhes;
use gt_platform::pawnio_instalador::ErroInstalacaoPawnio;

use crate::alerta_temperatura::AlertaTemperatura;
use crate::ordenacao::OrdenacaoPagina;
use crate::trabalhadores::Trabalhador;
/// Pedido feito ao trabalhador de atualizacoes.
pub enum PedidoAtualizacao {
    /// Consulta a ultima release e a instalacao atual.
    Verificar(String),
    /// Baixa e confere o instalador.
    Baixar {
        /// Release com o instalador.
        info: InfoAtualizacao,
        /// Progresso em porcentagem compartilhado com a interface.
        progresso: Arc<AtomicU32>,
    },
}

/// Pedido feito ao trabalhador de processos.
pub enum PedidoProcessos {
    /// Le uma amostra de processos e totais.
    Amostrar {
        /// Nome completo da conta, em vez do nome curto.
        nome_completo: bool,
        /// Le memoria e motores de GPU por processo.
        incluir_gpu: bool,
        /// Coleta os totais do PDH.
        incluir_pdh: bool,
        /// Preenche os campos completos de todos os processos.
        completa: bool,
    },
    /// Encerra a sessao ETW de rede sem encerrar a thread.
    PausarRede,
    /// Pausa a rede, confirma e permite encerrar a thread.
    Encerrar(mpsc::Sender<()>),
}

/// Etapa da leitura de processos da abertura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtapaProc {
    /// Ainda nao pedida.
    NaoIniciada,
    /// Esperando a primeira amostra enxuta.
    RapidaPendente,
    /// Esperando o complemento dos campos de detalhe.
    Enriquecendo,
    /// Dados completos; as proximas amostras sao normais.
    Completa,
}

/// Estado dos botoes de acao do cabecalho na ultima atualizacao.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BotoesAcoes {
    pub finalizar: bool,
    pub eficiencia: bool,
    pub hab_inicio: bool,
    pub desab_inicio: bool,
    pub prop_inicio: bool,
    pub desconectar: bool,
    pub logoff: bool,
    pub iniciar_srv: bool,
    pub parar_srv: bool,
    pub reiniciar_srv: bool,
}

/// Resposta do trabalhador de processos.
pub enum RespostaProcessos {
    /// Leitura completa de processos e totais.
    Amostra(Vec<ProcessoLeitura>, TotaisSistema),
    /// Rede pausada, sem nova amostra.
    Pausado,
    /// Trabalhador pronto para terminar.
    Encerrado,
}

/// Resposta do trabalhador de atualizacoes.
pub enum RespostaAtualizacao {
    /// Resultado da consulta, se a copia esta instalada e o registro encontrado.
    Verificado(
        Result<
            (ResultadoVerificacao, bool, Option<InstalacaoRegistrada>),
            ErroAtualizacao,
        >,
    ),
    /// Caminho do instalador baixado e conferido.
    Baixado(Result<InstaladorVerificado, ErroAtualizacao>),
}

/// Estado da verificacao ou instalacao de atualizacao, guardado sem texto pronto.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum StatusAtualizacao {
    /// Ainda nao verificado nesta sessao.
    #[default]
    Inicial,
    /// Consultando o GitHub.
    Verificando,
    /// Versao nova disponivel e instalavel.
    Disponivel { versao: String, instalado: bool },
    /// Ja esta na versao mais recente.
    MaisRecente { versao: String, instalado: bool },
    /// Baixando o instalador.
    Baixando { versao: String, porcentagem: u32 },
    /// Download conferido; iniciando a instalacao.
    Instalando,
    /// O instalador nao pode ser iniciado.
    FalhaInstalar,
    /// Resposta sem release valida.
    FalhaGenerica,
    /// Falha tipada da verificacao ou do download.
    Erro(ErroAtualizacao),
}

/// Pedido feito ao trabalhador de sensores.
pub enum PedidoSensores {
    /// Le sensores, restrito a CPU e GPU quando verdadeiro.
    Ler(bool),
    /// Recarrega a deteccao do PawnIO e le tudo de novo.
    Recarregar,
}

/// Acao guardada para executar depois da confirmacao ou do menu.
#[derive(Clone)]
pub enum AcaoPendente {
    /// Nenhuma acao.
    Nenhuma,
    /// Abre os detalhes do processo escolhido.
    VerDetalhes(IdentidadeProcesso),
    /// Traz a janela principal do processo para frente.
    AlternarPara(IdentidadeProcesso),
    /// Finaliza o processo, com a arvore e a pergunta opcionais.
    Finalizar(IdentidadeProcesso, bool, bool),
    /// Finaliza depois da confirmacao da caixa de dialogo.
    FinalizarConfirmado(IdentidadeProcesso, bool),
    /// Alterna o modo de eficiencia, perguntando antes quando preciso.
    Eficiencia(IdentidadeProcesso),
    /// Alterna o modo de eficiencia depois da confirmacao.
    EficienciaConfirmada(IdentidadeProcesso),
    /// Define a prioridade, confirmando antes no tempo real.
    Prioridade(IdentidadeProcesso, ClassePrioridade),
    /// Define a prioridade depois da confirmacao.
    PrioridadeConfirmada(IdentidadeProcesso, ClassePrioridade),
    /// Abre a caixa de afinidade do processador.
    AbrirAfinidade(IdentidadeProcesso),
    /// Depura o processo no Visual Studio.
    Depurar(IdentidadeProcesso),
    /// Cria o arquivo de despejo de memoria do processo.
    Despejo(IdentidadeProcesso),
    /// Abre o Explorer mostrando o arquivo do processo.
    AbrirLocal(IdentidadeProcesso),
    /// Abre as propriedades do arquivo do processo.
    Propriedades(IdentidadeProcesso),
    /// Pesquisa o processo online no navegador padrao.
    Pesquisar(IdentidadeProcesso),
    /// Mostra ou oculta a coluna de memoria da GPU.
    GpuMemoria(bool),
    /// Mostra ou oculta a coluna de motor da GPU.
    GpuMotor(bool),
    /// Abre a selecao de colunas de processos.
    SelecionarColunas,
    /// Alterna o item de inicializacao escolhido.
    IniAlternar(String),
    /// Abre as propriedades do item de inicializacao.
    IniPropriedades(String),
    /// Abre o local do arquivo do item de inicializacao.
    IniAbrirLocal(String),
    /// Controla o servico, confirmando parar e reiniciar.
    ServicoControlar(String, String, String),
    /// Controla o servico depois da confirmacao.
    ServicoControlarConfirmado(String, String),
    /// Desconecta a sessao escolhida, depois de confirmar.
    UsuarioDesconectar(u32),
    /// Faz logoff da sessao escolhida, depois de confirmar.
    UsuarioLogoff(u32),
    /// Desconecta ou faz logoff depois da confirmacao.
    UsuarioConfirmado(u32, String, bool),
    /// Baixa e instala a atualizacao confirmada.
    BaixarAtualizacao,
    /// Instala o driver PawnIO embutido.
    InstalarPawnio,
    /// Abre o console de servicos do Windows.
    AbrirServicosMsc,
    /// Abre o gerenciamento de contas de usuarios.
    AbrirGerenciarContas,
    /// Copia o texto montado do item escolhido para a area de transferencia.
    CopiarDetalhes(String),
}

/// Estado das paginas e dos trabalhadores em segundo plano.
pub struct EstadoPaginas {
    /// Amostra de processos.
    pub proc_worker: Trabalhador<PedidoProcessos, RespostaProcessos>,
    pub proc_pendente: bool,
    pub rede_pausada: bool,
    pub proc_ultima: Vec<ProcessoLeitura>,
    pub proc_totais: TotaisSistema,
    pub proc_proxima: Instant,
    pub proc_etapa: EtapaProc,
    /// Cache e carregamento dos icones da pagina Processos.
    pub icones_proc: crate::icones_processos::IconesProcessos,
    /// Desempenho e informacoes do sistema.
    pub des_worker: Trabalhador<(), (DesempenhoLeitura, InfoSistema)>,
    pub des_pendente: bool,
    pub des_ultima: Option<DesempenhoLeitura>,
    pub des_info: Option<InfoSistema>,
    pub des_proxima: Instant,
    pub hist_cpu: VecDeque<AmostraFrequencia>,
    pub hist_memoria: VecDeque<AmostraFrequencia>,
    pub hist_disco: VecDeque<AmostraFrequencia>,
    pub hist_rede: VecDeque<AmostraFrequencia>,
    pub hist_gpu: VecDeque<AmostraFrequencia>,
    pub hist_frequencia_cpu: VecDeque<AmostraFrequencia>,
    pub hist_clock_gpu: VecDeque<AmostraFrequencia>,
    pub origem_graficos: Instant,
    pub cartao: usize,
    /// Sensores unificados.
    pub sen_worker: Trabalhador<PedidoSensores, SensoresLeitura>,
    pub sen_pendente: bool,
    pub sen_ultima: Option<SensoresLeitura>,
    /// A ultima leitura completa de sensores ja foi feita.
    pub sen_completa: bool,
    /// O pedido de sensores em andamento pediu so CPU e GPU.
    pub sen_restrita: bool,
    /// A proxima leitura de sensores deve reabrir os drivers.
    pub sen_recarregar: bool,
    pub sen_proxima: Instant,
    /// Historico SRUM.
    pub hist_worker: Trabalhador<(), Result<HistoricoAplicativosLeitura, ErroHistorico>>,
    pub hist_pendente: bool,
    pub hist_ultima: Option<HistoricoAplicativosLeitura>,
    pub hist_erro: Option<ErroHistorico>,
    pub hist_proxima: Instant,
    pub hist_carregado: bool,
    pub historico_selecionado: Option<String>,
    /// Ultimo texto aplicado na dica da bandeja.
    pub dica_bandeja_atual: String,
    /// Maquina de estado do alerta de temperatura.
    pub alerta: AlertaTemperatura,
    pub ordenacao_historico: OrdenacaoPagina,
    /// Inicializacao.
    pub ini_worker: Trabalhador<(), Vec<ItemInicializacao>>,
    pub ini_pendente: bool,
    pub ini_recarregar: bool,
    pub ini_ultima: Vec<ItemInicializacao>,
    pub ini_carregada: bool,
    pub inicializacao_selecionada: Option<String>,
    pub ordenacao_inicializacao: OrdenacaoPagina,
    /// Servicos.
    pub srv_worker: Trabalhador<(), Vec<ItemServico>>,
    pub srv_pendente: bool,
    pub srv_recarregar: bool,
    pub srv_ultima: Vec<ItemServico>,
    pub srv_carregada: bool,
    pub srv_proxima: Instant,
    /// Controle de servico em andamento.
    pub srv_controle_worker: Trabalhador<(String, String), bool>,
    pub srv_controle_pendente: Option<(String, String)>,
    pub servico_selecionado: Option<String>,
    pub ordenacao_servicos: OrdenacaoPagina,
    /// Sessoes WTS.
    pub ses_worker: Trabalhador<bool, Vec<SessaoUsuario>>,
    pub ses_pendente: bool,
    pub ses_recarregar: bool,
    pub ses_ultima: Vec<SessaoUsuario>,
    pub ses_carregada: bool,
    pub ses_proxima: Instant,
    pub usuario_selecionado: Option<u32>,
    pub ordenacao_usuarios: OrdenacaoPagina,
    /// Detalhes do processo escolhido.
    pub det_worker: Trabalhador<(u32, i64, Vec<ProcessoLeitura>), Option<ProcessoDetalhes>>,
    pub det_pendente: bool,
    pub det_ultimo: Option<ProcessoDetalhes>,
    pub det_identidade: Option<IdentidadeProcesso>,
    pub selecionado: Option<IdentidadeProcesso>,
    pub ordenacao_processos: OrdenacaoPagina,
    pub ordenacao_detalhes: OrdenacaoPagina,
    /// Atualizacao automatica.
    pub atual_worker: Trabalhador<PedidoAtualizacao, RespostaAtualizacao>,
    pub atual_pendente: bool,
    pub atual_info: Option<InfoAtualizacao>,
    pub atual_instalado: bool,
    pub atual_instalacao: Option<InstalacaoRegistrada>,
    pub atual_baixando: bool,
    pub atual_progresso: Option<Arc<AtomicU32>>,
    pub atualizacao_status: StatusAtualizacao,
    /// Ha versao nova instalavel conhecida na sessao.
    pub atual_disponivel: bool,
    /// A verificacao em andamento foi pedida pelo botao, nao pela abertura.
    pub atual_manual: bool,
    /// Notas das releases publicadas, buscadas sob demanda.
    pub notas_worker: Trabalhador<(), Result<Vec<InfoAtualizacao>, ErroAtualizacao>>,
    pub notas_pendente: bool,
    /// Instalacao do PawnIO em segundo plano.
    pub pawn_worker: Trabalhador<(), Result<i32, ErroInstalacaoPawnio>>,
    pub pawn_pendente: bool,
    pub pawn_perguntado: bool,
    /// Dialogos, menus e colunas opcionais de processos.
    pub dialogo_pendente: Option<AcaoPendente>,
    pub menu_acoes: Vec<AcaoPendente>,
    pub afinidade: Option<IdentidadeProcesso>,
    pub mostrar_gpu_memoria: bool,
    pub mostrar_gpu_motor: bool,
    /// Botoes de cabecalho ja enviados e o ultimo caminho de inicializacao conferido.
    pub botoes_acoes: BotoesAcoes,
    pub caminho_inicio_cache: Option<(String, bool)>,
    /// Controle de pagina e coleta.
    pub ultima_pagina: usize,
    pub pode_coletar: bool,
    /// A primeira pagina ja mostrou conteudo e a pre-carga pode comecar.
    pub precarga_liberada: bool,
    /// Proximo passo da fila de pre-carga.
    pub precarga_passo: usize,
    /// Quando o proximo passo da fila pode ser disparado.
    pub precarga_proxima: Instant,
    /// Instante em que a fila de pre-carga comecou, para os passos adiados.
    pub precarga_inicio: Instant,
}
