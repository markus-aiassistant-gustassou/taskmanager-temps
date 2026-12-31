//! Dados das paginas: trabalhadores, cadencia, atualizacao e callbacks.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gt_core::atualizacao::{InfoAtualizacao, ResultadoVerificacao};
use gt_core::desempenho::DesempenhoLeitura;
use gt_core::historico_aplicativos::HistoricoAplicativosLeitura;
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::{ProcessoLeitura, TotaisSistema};
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use gt_platform::atualizador::{self, ErroAtualizacao};
use gt_platform::desempenho_sampler::DesempenhoSampler;
use gt_platform::processo_detalhes::ProcessoDetalhes;
use gt_platform::processo_sampler::ProcessoSampler;
use gt_platform::sampler_sensores::SensorSampler;
use gt_platform::{
    diagnostico, historico_sampler, info_sistema, inicializacao, processo_detalhes, sessoes,
    servicos,
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_desempenho;
use crate::modelos_listas;
use crate::trabalhadores::Trabalhador;
use crate::{Dados, MainWindow};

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
    pub cartao: usize,
    /// Sensores unificados.
    pub sen_worker: Trabalhador<bool, SensoresLeitura>,
    pub sen_pendente: bool,
    pub sen_ultima: Option<SensoresLeitura>,
    pub sen_proxima: Instant,
    /// Historico SRUM.
    pub hist_worker: Trabalhador<(), Result<HistoricoAplicativosLeitura, String>>,
    pub hist_pendente: bool,
    pub hist_ultima: Option<HistoricoAplicativosLeitura>,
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
            |sampler, restrito: bool| sampler.ler(restrito),
        );
        let hist_worker = Trabalhador::novo(
            || (),
            |_, _: ()| historico_sampler::ler(None).map_err(|erro| erro.to_string()),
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
            cartao: 0,
            sen_worker,
            sen_pendente: false,
            sen_ultima: None,
            sen_proxima: agora,
            hist_worker,
            hist_pendente: false,
            hist_ultima: None,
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

fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

fn aplicar_config_dados(dados: &Dados, config: &gt_core::configuracao::Configuracao) {
    dados.set_config_tema(texto(config.tema.clone()));
    dados.set_config_pagina_inicial(texto(config.pagina_inicial.clone()));
    dados.set_config_velocidade(texto(config.velocidade_atualizacao.clone()));
    dados.set_config_sempre_visivel(config.sempre_visivel);
    dados.set_config_minimizar_em_uso(config.minimizar_em_uso);
    dados.set_config_ocultar_ao_minimizar(config.ocultar_ao_minimizar);
    dados.set_config_nome_completo(config.mostrar_nome_completo_da_conta);
    dados.set_config_historico_todos(config.mostrar_historico_todos);
    dados.set_config_perguntar_eficiencia(config.perguntar_antes_eficiencia);
    dados.set_config_seguir_selecionado(config.seguir_selecionado);
}

/// Preenche os textos iniciais da pagina de configuracoes.
pub fn iniciar(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    dados.set_versao_instalada(texto(format!(
        "Versão instalada: {}",
        env!("CARGO_PKG_VERSION")
    )));
    aplicar_config_dados(&dados, &est.config);
}

/// Processa respostas, prazos e pedidos de coleta.
pub fn ciclo(ui: &MainWindow, est: &mut EstadoApp) {
    receber_processos(ui, est);
    receber_desempenho(ui, est);
    receber_sensores(ui, est);
    receber_historico(ui, est);
    receber_inicializacao(ui, est);
    receber_servicos(ui, est);
    receber_sessoes(ui, est);
    receber_detalhes(ui, est);
    receber_atualizacao(ui, est);
    let agora = Instant::now();
    let pagina = est.pagina;
    let mut reiniciar = false;
    if pagina != est.paginas.ultima_pagina {
        est.paginas.ultima_pagina = pagina;
        reiniciar = true;
        match pagina {
            0 => modelos_listas::definir_processos(ui, est),
            1 => modelos_desempenho::definir_desempenho(ui, est),
            2 => modelos_desempenho::definir_temperaturas(ui, est),
            3 => {
                est.paginas.hist_carregado = false;
                modelos_listas::definir_historico(ui, est);
            }
            4 => {
                est.paginas.ini_carregada = false;
                modelos_listas::definir_inicializacao(ui, est);
            }
            5 => modelos_listas::definir_usuarios(ui, est),
            6 => modelos_listas::definir_detalhes(ui, est),
            7 => {
                est.paginas.srv_proxima = agora;
                modelos_listas::definir_servicos(ui, est);
            }
            _ => {}
        }
    }
    if est.forcar && est.ativa {
        reiniciar = true;
        if pagina == 3 {
            est.paginas.hist_carregado = false;
        }
        if pagina == 4 {
            est.paginas.ini_carregada = false;
        }
    }
    if reiniciar {
        est.paginas.reiniciar_prazos(agora);
    }
    let pode = est.ativa && (!est.pausado || est.forcar);
    if pode != est.paginas.pode_coletar {
        est.paginas.pode_coletar = pode;
        if pode {
            est.paginas.reiniciar_prazos(agora);
        }
    }
    if pode {
        let intervalo = Duration::from_millis(est.config.intervalo_ms());
        match pagina {
            0 | 5 | 6 => {
                if !est.paginas.proc_pendente && agora >= est.paginas.proc_proxima {
                    est.paginas.proc_pendente = true;
                    est.paginas.proc_proxima = agora + intervalo;
                    est.paginas
                        .proc_worker
                        .pedir(est.config.mostrar_nome_completo_da_conta);
                }
                if pagina == 5
                    && !est.paginas.ses_pendente
                    && agora >= est.paginas.ses_proxima
                {
                    est.paginas.ses_pendente = true;
                    est.paginas.ses_proxima = agora + intervalo;
                    est.paginas
                        .ses_worker
                        .pedir(est.config.mostrar_nome_completo_da_conta);
                }
                if pagina == 6
                    && !est.paginas.det_pendente
                    && est.paginas.selecionado_pid != 0
                    && est.paginas.det_pid != est.paginas.selecionado_pid
                {
                    if let Some(item) = est
                        .paginas
                        .proc_ultima
                        .iter()
                        .find(|p| p.pid == est.paginas.selecionado_pid)
                    {
                        est.paginas.det_pendente = true;
                        est.paginas.det_pid = item.pid;
                        let pedido = (
                            item.pid,
                            item.inicio_ticks,
                            est.paginas.proc_ultima.clone(),
                        );
                        est.paginas.det_worker.pedir(pedido);
                    }
                }
            }
            1 | 2 => {
                if !est.paginas.des_pendente && agora >= est.paginas.des_proxima {
                    est.paginas.des_pendente = true;
                    est.paginas.des_proxima = agora + intervalo;
                    est.paginas.des_worker.pedir(());
                }
                if !est.paginas.sen_pendente && agora >= est.paginas.sen_proxima {
                    est.paginas.sen_pendente = true;
                    est.paginas.sen_proxima = agora + intervalo;
                    est.paginas.sen_worker.pedir(pagina != 2);
                }
            }
            3 => {
                if !est.paginas.hist_pendente
                    && (!est.paginas.hist_carregado || agora >= est.paginas.hist_proxima)
                {
                    est.paginas.hist_pendente = true;
                    est.paginas.hist_proxima = agora + Duration::from_secs(60);
                    est.paginas.hist_worker.pedir(());
                }
            }
            4 => {
                if !est.paginas.ini_pendente && !est.paginas.ini_carregada {
                    est.paginas.ini_pendente = true;
                    est.paginas.ini_worker.pedir(());
                }
            }
            7 => {
                if !est.paginas.srv_pendente && agora >= est.paginas.srv_proxima {
                    est.paginas.srv_pendente = true;
                    est.paginas.srv_proxima = agora + intervalo;
                    est.paginas.srv_worker.pedir(());
                }
            }
            _ => {}
        }
    }
    est.forcar = false;
}

fn receber_processos(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some((itens, totais)) = est.paginas.proc_worker.tentar_receber() {
        est.paginas.proc_pendente = false;
        est.paginas.proc_ultima = itens;
        est.paginas.proc_totais = totais;
        recebeu = true;
    }
    if !recebeu {
        return;
    }
    match est.pagina {
        0 => modelos_listas::definir_processos(ui, est),
        5 => modelos_listas::definir_usuarios(ui, est),
        6 => modelos_listas::definir_detalhes(ui, est),
        _ => {}
    }
}

fn receber_desempenho(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some((leitura, info)) = est.paginas.des_worker.tentar_receber() {
        est.paginas.des_pendente = false;
        est.paginas.des_ultima = Some(leitura);
        est.paginas.des_info = Some(info);
        modelos_desempenho::registrar_amostra(est);
        recebeu = true;
    }
    if recebeu && est.pagina == 1 {
        modelos_desempenho::definir_desempenho(ui, est);
    }
}

fn receber_sensores(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(leitura) = est.paginas.sen_worker.tentar_receber() {
        est.paginas.sen_pendente = false;
        est.paginas.sen_ultima = Some(leitura);
        recebeu = true;
    }
    if recebeu {
        match est.pagina {
            2 => modelos_desempenho::definir_temperaturas(ui, est),
            1 => modelos_desempenho::definir_desempenho(ui, est),
            _ => {}
        }
    }
}

fn receber_historico(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.hist_worker.tentar_receber() {
        est.paginas.hist_pendente = false;
        est.paginas.hist_carregado = true;
        match resultado {
            Ok(leitura) => est.paginas.hist_ultima = Some(leitura),
            Err(erro) => {
                est.paginas.hist_ultima = None;
                diagnostico::registrar("Historico", &erro);
                if est.pagina == 3 {
                    ui.global::<Dados>().set_historico_estado(texto(erro));
                    ui.global::<Dados>()
                        .set_historico(ModelRc::new(VecModel::from(Vec::new())));
                }
                continue;
            }
        }
        if est.pagina == 3 {
            modelos_listas::definir_historico(ui, est);
        }
    }
}

fn receber_inicializacao(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(itens) = est.paginas.ini_worker.tentar_receber() {
        est.paginas.ini_pendente = false;
        est.paginas.ini_ultima = itens;
        est.paginas.ini_carregada = true;
        if est.pagina == 4 {
            modelos_listas::definir_inicializacao(ui, est);
        }
    }
}

fn receber_servicos(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(itens) = est.paginas.srv_worker.tentar_receber() {
        est.paginas.srv_pendente = false;
        est.paginas.srv_ultima = itens;
        recebeu = true;
    }
    if recebeu && est.pagina == 7 {
        modelos_listas::definir_servicos(ui, est);
    }
}

fn receber_sessoes(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(itens) = est.paginas.ses_worker.tentar_receber() {
        est.paginas.ses_pendente = false;
        est.paginas.ses_ultima = itens;
        recebeu = true;
    }
    if recebeu && est.pagina == 5 {
        modelos_listas::definir_usuarios(ui, est);
    }
}

fn receber_detalhes(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.det_worker.tentar_receber() {
        est.paginas.det_pendente = false;
        if let Some(detalhe) = &resultado {
            if detalhe.pid == est.paginas.selecionado_pid {
                est.paginas.det_ultimo = Some(detalhe.clone());
            }
        } else if est.paginas.det_pid == est.paginas.selecionado_pid {
            est.paginas.det_ultimo = None;
        }
        if est.pagina == 6 {
            modelos_listas::definir_detalhes(ui, est);
        }
    }
}

fn receber_atualizacao(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    while let Some(resposta) = est.paginas.atual_worker.tentar_receber() {
        match resposta {
            RespostaAtualizacao::Verificado(resultado) => {
                est.paginas.atual_pendente = false;
                match resultado {
                    Ok((verificacao, instalado)) => {
                        est.paginas.atual_instalado = instalado;
                        let info = verificacao.info.clone();
                        est.paginas.atual_info = if verificacao.tem_atualizacao {
                            info.clone()
                        } else {
                            None
                        };
                        let status = if verificacao.tem_atualizacao {
                            match &info {
                                Some(info) => format!(
                                    "Versão {} disponível.{}",
                                    info.versao,
                                    if instalado {
                                        ""
                                    } else {
                                        " Esta cópia é portátil: use o instalador para poder atualizar pelo próprio programa."
                                    }
                                ),
                                None => "Não foi possível verificar atualizações agora. Tente novamente em alguns instantes.".to_string(),
                            }
                        } else {
                            format!(
                                "Você já está na versão mais recente ({}).{}",
                                verificacao.versao_atual,
                                if instalado { "" } else { " Esta é uma cópia portátil." }
                            )
                        };
                        dados.set_atualizacao_status(texto(status));
                        dados.set_atualizacao_disponivel(
                            verificacao.tem_atualizacao && instalado && info.is_some(),
                        );
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Verificar", erro.mensagem());
                        dados.set_atualizacao_status(texto(erro.mensagem().to_string()));
                        dados.set_atualizacao_disponivel(false);
                    }
                }
            }
            RespostaAtualizacao::Baixado(resultado) => {
                est.paginas.atual_baixando = false;
                est.paginas.atual_progresso = None;
                match resultado {
                    Ok(caminho) => {
                        dados.set_atualizacao_status(texto(
                            "Download conferido. Instalando a atualização: o programa vai fechar e reabrir.",
                        ));
                        if atualizador::iniciar_instalador(&caminho.to_string_lossy()) {
                            let _ = ui.hide();
                            let _ = slint::quit_event_loop();
                        } else {
                            dados.set_atualizacao_status(texto(
                                "Não foi possível iniciar o instalador. Tente de novo em alguns instantes.",
                            ));
                        }
                    }
                    Err(erro) => {
                        diagnostico::registrar("Atualizacao.Instalar", erro.mensagem());
                        dados.set_atualizacao_status(texto(erro.mensagem().to_string()));
                        dados.set_atualizacao_disponivel(
                            est.paginas.atual_info.is_some() && est.paginas.atual_instalado,
                        );
                    }
                }
            }
        }
    }
    if est.paginas.atual_baixando {
        if let (Some(progresso), Some(info)) = (
            est.paginas.atual_progresso.as_ref(),
            est.paginas.atual_info.as_ref(),
        ) {
            let porcentagem = progresso.load(Ordering::Relaxed);
            dados.set_atualizacao_status(texto(format!(
                "Baixando a versão {}... {}%",
                info.versao, porcentagem
            )));
        }
    }
}

/// Reconstroi os modelos visiveis depois de mudar a busca.
pub fn ao_buscar(ui: &MainWindow, est: &mut EstadoApp) {
    match est.pagina {
        0 => modelos_listas::definir_processos(ui, est),
        3 => modelos_listas::definir_historico(ui, est),
        4 => modelos_listas::definir_inicializacao(ui, est),
        5 => modelos_listas::definir_usuarios(ui, est),
        6 => modelos_listas::definir_detalhes(ui, est),
        7 => modelos_listas::definir_servicos(ui, est),
        _ => {}
    }
}

fn salvar_config(est: &mut EstadoApp) {
    if let Err(erro) = est.config.salvar() {
        diagnostico::registrar("Configuracao", &erro.to_string());
    }
}

/// Liga os callbacks do modelo global de dados.
pub fn registrar_callbacks(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_processo_clicado(move |pid| {
        let pid = pid.max(0) as u32;
        estado_cb.borrow_mut().paginas.selecionado_pid = pid;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_processo_selecionado(pid as i32);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_processo_duplo_clique(move |pid| {
        let pid = pid.max(0) as u32;
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.selecionado_pid = pid;
        est.paginas.det_pid = 0;
        est.paginas.det_ultimo = None;
        est.pagina = 6;
        if ui.get_pausado() {
            ui.set_pausado(false);
            est.pausado = false;
        }
        ui.set_pagina_atual(6);
        let dados_ui = ui.global::<Dados>();
        dados_ui.set_processo_selecionado(pid as i32);
        dados_ui.set_detalhe_selecionado(pid as i32);
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_clicado(move |pid| {
        let pid = pid.max(0) as u32;
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.selecionado_pid = pid;
        est.paginas.det_pid = 0;
        est.paginas.det_ultimo = None;
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_duplo_clique(move |pid| {
        let pid = pid.max(0) as u32;
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.selecionado_pid = pid;
        est.paginas.det_pid = 0;
        est.paginas.det_ultimo = None;
        modelos_listas::definir_detalhes(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_detalhe_fechar(move || {
        {
            let mut est = estado_cb.borrow_mut();
            est.paginas.selecionado_pid = 0;
            est.paginas.det_pid = 0;
            est.paginas.det_ultimo = None;
        }
        if let Some(ui) = ui_fraca.upgrade() {
            let dados_ui = ui.global::<Dados>();
            dados_ui.set_detalhe_selecionado(0);
            dados_ui.set_processo_selecionado(0);
            dados_ui.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<
                crate::LinhaInfo,
            >::new())));
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_cartao_clicado(move |id| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.paginas.cartao = id.clamp(0, 4) as usize;
        modelos_desempenho::definir_desempenho(&ui, &mut est);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_inicializacao_clicado(move |indice| {
        estado_cb.borrow_mut().paginas.inicializacao_selecionada = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_inicializacao_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_inicializacao_duplo_clique(move |indice| {
        estado_cb.borrow_mut().paginas.inicializacao_selecionada = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_inicializacao_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_usuario_clicado(move |indice| {
        estado_cb.borrow_mut().paginas.usuario_selecionado = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_usuarios_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_servico_clicado(move |indice| {
        estado_cb.borrow_mut().paginas.servico_selecionado = indice;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_servicos_selecionado(indice);
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_tema_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.tema = valor.to_string();
        salvar_config(&mut est);
        let contraste = gt_platform::janela::alto_contraste_ativo();
        let escuro = crate::tema::escuro_pela_configuracao(&est.config.tema);
        crate::tema::aplicar(&ui, escuro, contraste);
        if let Some(alca) = crate::alca_da_janela(&ui) {
            let _ = gt_platform::janela::aplicar_modo_escuro_na_moldura(alca, escuro);
        }
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_pagina_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.pagina_inicial = valor.to_string();
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_velocidade_mudou(move |valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        est.config.velocidade_atualizacao = valor.to_string();
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_config_opcao_mudou(move |nome, valor| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        match nome.as_str() {
            "SempreVisivel" => {
                est.config.sempre_visivel = valor;
                ui.set_sempre_visivel(valor);
            }
            "MinimizarEmUso" => est.config.minimizar_em_uso = valor,
            "OcultarAoMinimizar" => est.config.ocultar_ao_minimizar = valor,
            "MostrarNomeCompletoDaConta" => est.config.mostrar_nome_completo_da_conta = valor,
            "MostrarHistoricoDeTodosOsProcessos" => est.config.mostrar_historico_todos = valor,
            "PerguntarAntesDoModoDeEficiencia" => est.config.perguntar_antes_eficiencia = valor,
            "SeguirSelecionado" => est.config.seguir_selecionado = valor,
            _ => {}
        }
        salvar_config(&mut est);
        aplicar_config_dados(&ui.global::<Dados>(), &est.config);
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_verificar_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        if est.paginas.atual_pendente || est.paginas.atual_baixando {
            return;
        }
        est.paginas.atual_pendente = true;
        let dados_ui = ui.global::<Dados>();
        dados_ui.set_atualizacao_status(texto("Verificando atualizações no GitHub..."));
        dados_ui.set_atualizacao_disponivel(false);
        est.paginas
            .atual_worker
            .pedir(PedidoAtualizacao::Verificar(env!("CARGO_PKG_VERSION").to_string()));
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_instalar_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        if est.paginas.atual_baixando {
            return;
        }
        let Some(info) = est.paginas.atual_info.clone() else {
            return;
        };
        let progresso = Arc::new(AtomicU32::new(0));
        est.paginas.atual_baixando = true;
        est.paginas.atual_progresso = Some(Arc::clone(&progresso));
        let dados_ui = ui.global::<Dados>();
        dados_ui.set_atualizacao_status(texto(format!(
            "Baixando a versão {}... 0%",
            info.versao
        )));
        est.paginas
            .atual_worker
            .pedir(PedidoAtualizacao::Baixar { info, progresso });
    });
}
