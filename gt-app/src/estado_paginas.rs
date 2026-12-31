//! Estado das paginas e dos trabalhadores em segundo plano.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Instant;

use gt_core::atualizacao::{InfoAtualizacao, ResultadoVerificacao};
use gt_core::desempenho::DesempenhoLeitura;
use gt_core::grafico::AmostraFrequencia;
use gt_core::historico_aplicativos::{ErroHistorico, HistoricoAplicativosLeitura};
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::{ProcessoLeitura, TotaisSistema};
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use gt_platform::acoes::ClassePrioridade;
use gt_platform::atualizador::{self, ErroAtualizacao};
use gt_platform::desempenho_sampler::DesempenhoSampler;
use gt_platform::processo_detalhes::ProcessoDetalhes;
use gt_platform::processo_sampler::ProcessoSampler;
use gt_platform::pawnio_instalador::ErroInstalacaoPawnio;
use gt_platform::sampler_sensores::SensorSampler;
use gt_platform::{
    historico_sampler, info_sistema, inicializacao, pawnio_instalador, processo_detalhes, sessoes,
    servicos,
};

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

/// Resposta do trabalhador de atualizacoes.
pub enum RespostaAtualizacao {
    /// Resultado da consulta e se a copia esta instalada.
    Verificado(Result<(ResultadoVerificacao, bool), ErroAtualizacao>),
    /// Caminho do instalador baixado e conferido.
    Baixado(Result<PathBuf, ErroAtualizacao>),
}

/// Estado da verificacao ou instalacao de atualizacao, guardado sem texto pronto.
#[derive(Debug, Clone, Default)]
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
    VerDetalhes(u32),
    /// Traz a janela principal do processo para frente.
    AlternarPara(u32),
    /// Finaliza o processo, com a arvore e a pergunta opcionais.
    Finalizar(u32, bool, bool),
    /// Finaliza depois da confirmacao da caixa de dialogo.
    FinalizarConfirmado(u32, bool),
    /// Alterna o modo de eficiencia, perguntando antes quando preciso.
    Eficiencia(u32),
    /// Alterna o modo de eficiencia depois da confirmacao.
    EficienciaConfirmada(u32),
    /// Define a prioridade, confirmando antes no tempo real.
    Prioridade(u32, ClassePrioridade),
    /// Define a prioridade depois da confirmacao.
    PrioridadeConfirmada(u32, ClassePrioridade),
    /// Abre a caixa de afinidade do processador.
    AbrirAfinidade(u32),
    /// Depura o processo no Visual Studio.
    Depurar(u32),
    /// Cria o arquivo de despejo de memoria do processo.
    Despejo(u32),
    /// Abre o Explorer mostrando o arquivo do processo.
    AbrirLocal(u32),
    /// Abre as propriedades do arquivo do processo.
    Propriedades(u32),
    /// Pesquisa o processo online no navegador padrao.
    Pesquisar(u32),
    /// Mostra ou oculta a coluna de memoria da GPU.
    GpuMemoria(bool),
    /// Mostra ou oculta a coluna de motor da GPU.
    GpuMotor(bool),
    /// Abre a selecao de colunas de processos.
    SelecionarColunas,
    /// Alterna o item de inicializacao escolhido.
    IniAlternar(i32),
    /// Abre as propriedades do item de inicializacao.
    IniPropriedades(i32),
    /// Abre o local do arquivo do item de inicializacao.
    IniAbrirLocal(i32),
    /// Controla o servico, confirmando parar e reiniciar.
    ServicoControlar(String, String, String),
    /// Controla o servico depois da confirmacao.
    ServicoControlarConfirmado(String, String),
    /// Desconecta a sessao escolhida, depois de confirmar.
    UsuarioDesconectar(i32),
    /// Faz logoff da sessao escolhida, depois de confirmar.
    UsuarioLogoff(i32),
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
}

/// Estado das paginas e dos trabalhadores em segundo plano.
pub struct EstadoPaginas {
    /// Amostra de processos.
    pub proc_worker: Trabalhador<bool, (Vec<ProcessoLeitura>, TotaisSistema)>,
    pub proc_pendente: bool,
    pub proc_ultima: Vec<ProcessoLeitura>,
    pub proc_totais: TotaisSistema,
    pub proc_proxima: Instant,
    /// Desempenho e informacoes do sistema.
    pub des_worker: Trabalhador<(), (DesempenhoLeitura, InfoSistema)>,
    pub des_pendente: bool,
    pub des_ultima: Option<DesempenhoLeitura>,
    pub des_info: Option<InfoSistema>,
    pub des_proxima: Instant,
    pub hist_cpu: VecDeque<f64>,
    pub hist_memoria: VecDeque<f64>,
    pub hist_disco: VecDeque<f64>,
    pub hist_rede: VecDeque<f64>,
    pub hist_gpu: VecDeque<f64>,
    pub hist_frequencia_cpu: VecDeque<AmostraFrequencia>,
    pub hist_clock_gpu: VecDeque<AmostraFrequencia>,
    pub origem_graficos: Instant,
    pub cartao: usize,
    /// Sensores unificados.
    pub sen_worker: Trabalhador<PedidoSensores, SensoresLeitura>,
    pub sen_pendente: bool,
    pub sen_ultima: Option<SensoresLeitura>,
    pub sen_proxima: Instant,
    /// Historico SRUM.
    pub hist_worker: Trabalhador<(), Result<HistoricoAplicativosLeitura, ErroHistorico>>,
    pub hist_pendente: bool,
    pub hist_ultima: Option<HistoricoAplicativosLeitura>,
    pub hist_erro: bool,
    pub hist_proxima: Instant,
    pub hist_carregado: bool,
    /// Inicializacao.
    pub ini_worker: Trabalhador<(), Vec<ItemInicializacao>>,
    pub ini_pendente: bool,
    pub ini_ultima: Vec<ItemInicializacao>,
    pub ini_carregada: bool,
    pub inicializacao_selecionada: i32,
    /// Servicos.
    pub srv_worker: Trabalhador<(), Vec<ItemServico>>,
    pub srv_pendente: bool,
    pub srv_ultima: Vec<ItemServico>,
    pub srv_proxima: Instant,
    pub servico_selecionado: i32,
    /// Sessoes WTS.
    pub ses_worker: Trabalhador<bool, Vec<SessaoUsuario>>,
    pub ses_pendente: bool,
    pub ses_ultima: Vec<SessaoUsuario>,
    pub ses_proxima: Instant,
    pub usuario_selecionado: i32,
    /// Detalhes do processo escolhido.
    pub det_worker: Trabalhador<(u32, i64, Vec<ProcessoLeitura>), Option<ProcessoDetalhes>>,
    pub det_pendente: bool,
    pub det_ultimo: Option<ProcessoDetalhes>,
    pub det_pid: u32,
    pub selecionado_pid: u32,
    /// Atualizacao automatica.
    pub atual_worker: Trabalhador<PedidoAtualizacao, RespostaAtualizacao>,
    pub atual_pendente: bool,
    pub atual_info: Option<InfoAtualizacao>,
    pub atual_instalado: bool,
    pub atual_baixando: bool,
    pub atual_progresso: Option<Arc<AtomicU32>>,
    pub atualizacao_status: StatusAtualizacao,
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
    pub afinidade_pid: u32,
    pub mostrar_gpu_memoria: bool,
    pub mostrar_gpu_motor: bool,
    /// Controle de pagina e coleta.
    pub ultima_pagina: usize,
    pub pode_coletar: bool,
}

impl EstadoPaginas {
    /// Sobe os trabalhadores e prepara os campos de controle.
    pub fn novo() -> Self {
        let proc_worker = Trabalhador::novo(
            || ProcessoSampler::new(),
            |sampler, nome_completo: bool| sampler.amostrar(nome_completo),
        );
        let des_worker = Trabalhador::novo(
            || (DesempenhoSampler::new(), info_sistema::ler()),
            |estado, _: ()| {
                let (sampler, info) = estado;
                (sampler.amostrar(), info.clone())
            },
        );
        let sen_worker = Trabalhador::novo(
            || SensorSampler::new(),
            |sampler, pedido: PedidoSensores| match pedido {
                PedidoSensores::Ler(restrito) => sampler.ler(restrito),
                PedidoSensores::Recarregar => {
                    sampler.recarregar();
                    sampler.ler(false)
                }
            },
        );
        let hist_worker = Trabalhador::novo(
            || (),
            |_, _: ()| historico_sampler::ler(None),
        );
        let ini_worker = Trabalhador::novo(|| (), |_, _: ()| inicializacao::ler_inicializacao());
        let srv_worker = Trabalhador::novo(|| (), |_, _: ()| servicos::ler_servicos());
        let ses_worker = Trabalhador::novo(
            || (),
            |_, completo: bool| sessoes::ler_sessoes_para_ui(completo),
        );
        let det_worker = Trabalhador::novo(
            || (),
            |_, (pid, inicio, amostra): (u32, i64, Vec<ProcessoLeitura>)| {
                processo_detalhes::ler(pid, inicio, &amostra)
            },
        );
        let pawn_worker = Trabalhador::novo(|| (), |_, _: ()| {
            pawnio_instalador::instalar(crate::pawnio_embutido::PAWNIO_SETUP)
        });
        let atual_worker = Trabalhador::novo(|| (), |_, pedido: PedidoAtualizacao| match pedido {
            PedidoAtualizacao::Verificar(versao) => {
                let instalado = atualizador::esta_instalado().0;
                let resultado = atualizador::verificar(&versao).map(|r| (r, instalado));
                RespostaAtualizacao::Verificado(resultado)
            }
            PedidoAtualizacao::Baixar { info, progresso } => {
                let avisar = move |p: u32| {
                    progresso.store(p, Ordering::Relaxed);
                };
                RespostaAtualizacao::Baixado(atualizador::baixar_instalador(&info, None, Some(&avisar)))
            }
        });
        let notas_worker = Trabalhador::novo(|| (), |_, _: ()| atualizador::listar_notas());
        let agora = Instant::now();
        Self {
            proc_worker,
            proc_pendente: false,
            proc_ultima: Vec::new(),
            proc_totais: TotaisSistema::default(),
            proc_proxima: agora,
            des_worker,
            des_pendente: false,
            des_ultima: None,
            des_info: None,
            des_proxima: agora,
            hist_cpu: VecDeque::new(),
            hist_memoria: VecDeque::new(),
            hist_disco: VecDeque::new(),
            hist_rede: VecDeque::new(),
            hist_gpu: VecDeque::new(),
            hist_frequencia_cpu: VecDeque::new(),
            hist_clock_gpu: VecDeque::new(),
            origem_graficos: agora,
            cartao: 0,
            sen_worker,
            sen_pendente: false,
            sen_ultima: None,
            sen_proxima: agora,
            hist_worker,
            hist_pendente: false,
            hist_ultima: None,
            hist_erro: false,
            hist_proxima: agora,
            hist_carregado: false,
            ini_worker,
            ini_pendente: false,
            ini_ultima: Vec::new(),
            ini_carregada: false,
            inicializacao_selecionada: -1,
            srv_worker,
            srv_pendente: false,
            srv_ultima: Vec::new(),
            srv_proxima: agora,
            servico_selecionado: -1,
            ses_worker,
            ses_pendente: false,
            ses_ultima: Vec::new(),
            ses_proxima: agora,
            usuario_selecionado: -1,
            det_worker,
            det_pendente: false,
            det_ultimo: None,
            det_pid: 0,
            selecionado_pid: 0,
            atual_worker,
            atual_pendente: false,
            atual_info: None,
            atual_instalado: false,
            atual_baixando: false,
            atual_progresso: None,
            atualizacao_status: StatusAtualizacao::Inicial,
            notas_worker,
            notas_pendente: false,
            pawn_worker,
            pawn_pendente: false,
            pawn_perguntado: false,
            dialogo_pendente: None,
            menu_acoes: Vec::new(),
            afinidade_pid: 0,
            mostrar_gpu_memoria: false,
            mostrar_gpu_motor: false,
            ultima_pagina: usize::MAX,
            pode_coletar: false,
        }
    }

    /// Reinicia os prazos das proximas coletas.
    pub fn reiniciar_prazos(&mut self, agora: Instant) {
        self.proc_proxima = agora;
        self.des_proxima = agora;
        self.sen_proxima = agora;
        self.hist_proxima = agora;
        self.srv_proxima = agora;
        self.ses_proxima = agora;
    }
}
