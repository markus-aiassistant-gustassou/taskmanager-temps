//! Ciclo de coleta das paginas: prazos, pedidos e recebimento das respostas.

use std::time::{Duration, Instant};

use gt_platform::diagnostico;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::estado::EstadoApp;
use crate::estado_paginas::PedidoSensores;
use crate::modelos_desempenho;
use crate::modelos_desempenho_cartoes;
use crate::modelos_listas;
use crate::modelos_temperaturas;
use crate::{Dados, MainWindow};
/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Copia os valores da configuração para o modelo da página Configurações.
pub(crate) fn aplicar_config_dados(dados: &Dados, config: &gt_core::configuracao::Configuracao) {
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
    receber_pawnio(ui, est);
    crate::callbacks::receber_atualizacao(ui, est);
    crate::notas::receber(ui, est);
    let agora = Instant::now();
    let pagina = est.pagina;
    let mut reiniciar = false;
    if pagina != est.paginas.ultima_pagina {
        est.paginas.ultima_pagina = pagina;
        reiniciar = true;
        match pagina {
            0 => modelos_listas::definir_processos(ui, est),
            1 => modelos_desempenho_cartoes::definir_desempenho(ui, est),
            2 => modelos_temperaturas::definir_temperaturas(ui, est),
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
                    est.paginas
                        .sen_worker
                        .pedir(PedidoSensores::Ler(pagina != 2));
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
    crate::acoes_paginas::atualizar_botoes(ui, est);
}

/// Aplica a resposta do trabalhador de processos na tela atual.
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

/// Aplica a resposta do trabalhador de desempenho e registra a amostra.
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
        modelos_desempenho_cartoes::definir_desempenho(ui, est);
    }
}

/// Aplica a resposta do trabalhador de sensores na tela atual.
fn receber_sensores(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(leitura) = est.paginas.sen_worker.tentar_receber() {
        est.paginas.sen_pendente = false;
        est.paginas.sen_ultima = Some(leitura);
        recebeu = true;
    }
    if recebeu {
        match est.pagina {
            2 => modelos_temperaturas::definir_temperaturas(ui, est),
            1 => modelos_desempenho_cartoes::definir_desempenho(ui, est),
            _ => {}
        }
        if est.pagina == 2
            && !est.paginas.pawn_perguntado
            && !est.paginas.pawn_pendente
            && ui.global::<Dados>().get_dialogo_tipo().is_empty()
        {
            est.paginas.pawn_perguntado = true;
            crate::dialogos::perguntar_pawnio(ui, est);
        }
    }
}

/// Aplica o resultado da instalacao do PawnIO e pede nova leitura.
fn receber_pawnio(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.pawn_worker.tentar_receber() {
        est.paginas.pawn_pendente = false;
        match resultado {
            Ok(codigo) => {
                let instalado = est
                    .paginas
                    .sen_ultima
                    .as_ref()
                    .map(|leitura| leitura.pawnio_instalado)
                    .unwrap_or(false);
                if codigo != 0 && !instalado {
                    crate::dialogos::abrir_aviso(
                        ui,
                        est,
                        "PawnIO",
                        "A instalação do PawnIO não terminou como esperado. Tente de novo pelo botão Instalar ou Reinstalar PawnIO, ou pelo winget install namazso.PawnIO.",
                    );
                }
            }
            Err(erro) => {
                diagnostico::registrar("PawnIO.Instalar", &erro);
                crate::dialogos::abrir_aviso(ui, est, "PawnIO", &erro);
            }
        }
        est.paginas.sen_proxima = Instant::now();
        if !est.paginas.sen_pendente {
            est.paginas.sen_worker.pedir(PedidoSensores::Recarregar);
            est.paginas.sen_pendente = true;
        }
    }
}

/// Aplica a resposta do trabalhador de histórico SRUM.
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

/// Aplica a resposta do trabalhador de inicialização.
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

/// Aplica a resposta do trabalhador de serviços.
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

/// Aplica a resposta do trabalhador de sessões na página Usuários.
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

/// Aplica a resposta do trabalhador de detalhes do processo escolhido.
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
