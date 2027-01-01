//! Ciclo de coleta das paginas: prazos, pedidos e recebimento das respostas.

use std::time::{Duration, Instant};

use gt_core::idioma;
use slint::{ComponentHandle, SharedString};

use crate::estado::EstadoApp;
use crate::estado_paginas::{PedidoProcessos, PedidoSensores};
use crate::modelos_desempenho_cartoes;
use crate::modelos_listas;
use crate::modelos_temperaturas;
use crate::paginas_respostas::{
    limpar_pendencias_mortas, receber_desempenho, receber_detalhes, receber_historico,
    receber_inicializacao, receber_pawnio, receber_processos, receber_sensores, receber_servicos,
    receber_sessoes,
};
use crate::{Dados, MainWindow};
/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Copia os valores da configuração para o modelo da página Configurações.
pub(crate) fn aplicar_config_dados(dados: &Dados, config: &gt_core::configuracao::Configuracao) {
    dados.set_config_tema(texto(config.tema.clone()));
    dados.set_config_idioma(texto(idioma::normalizar_preferencia(&config.idioma)));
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

/// Dispara uma primeira leitura de todas as fontes em segundo plano.
fn precarregar_abas(est: &mut EstadoApp, agora: Instant, intervalo: Duration) {
    let nome_completo = est.config.mostrar_nome_completo_da_conta;
    let paginas = &mut est.paginas;
    if !paginas.proc_pendente && paginas.proc_worker.vivo() {
        paginas.proc_pendente = true;
        paginas.rede_pausada = false;
        paginas.proc_proxima = agora + intervalo;
        if !paginas
            .proc_worker
            .pedir(PedidoProcessos::Amostrar(nome_completo))
        {
            paginas.proc_pendente = false;
        }
    }
    if !paginas.des_pendente && paginas.des_worker.vivo() {
        paginas.des_pendente = true;
        paginas.des_proxima = agora + intervalo;
        paginas.des_worker.pedir(());
    }
    if !paginas.sen_pendente && paginas.sen_worker.vivo() {
        paginas.sen_pendente = true;
        paginas.sen_proxima = agora + intervalo;
        paginas.sen_worker.pedir(PedidoSensores::Ler(false));
    }
    if !paginas.hist_pendente && paginas.hist_worker.vivo() {
        paginas.hist_pendente = true;
        paginas.hist_proxima = agora + Duration::from_secs(60);
        paginas.hist_worker.pedir(());
    }
    if !paginas.ini_pendente && paginas.ini_worker.vivo() {
        paginas.ini_pendente = true;
        paginas.ini_worker.pedir(());
    }
    if !paginas.srv_pendente && paginas.srv_worker.vivo() {
        paginas.srv_pendente = true;
        paginas.srv_proxima = agora + intervalo;
        paginas.srv_worker.pedir(());
    }
    if !paginas.ses_pendente && paginas.ses_worker.vivo() {
        paginas.ses_pendente = true;
        paginas.ses_proxima = agora + intervalo;
        paginas.ses_worker.pedir(nome_completo);
    }
}

/// Preenche os textos iniciais da pagina de configuracoes.
pub fn iniciar(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    crate::idioma_app::aplicar_textos_gerais(ui, est);
    aplicar_config_dados(&dados, &est.config);
}

/// Processa respostas, prazos e pedidos de coleta.
pub fn ciclo(ui: &MainWindow, est: &mut EstadoApp) {
    limpar_pendencias_mortas(est);
    receber_processos(ui, est);
    receber_desempenho(ui, est);
    receber_sensores(ui, est);
    receber_historico(ui, est);
    receber_inicializacao(ui, est);
    receber_servicos(ui, est);
    receber_sessoes(ui, est);
    receber_detalhes(ui, est);
    receber_pawnio(ui, est);
    crate::callbacks_atualizacao::receber_atualizacao(ui, est);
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
                if est.paginas.hist_erro {
                    est.paginas.hist_carregado = false;
                }
                modelos_listas::definir_historico(ui, est);
            }
            4 => modelos_listas::definir_inicializacao(ui, est),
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
    let intervalo = Duration::from_millis(est.config.intervalo_ms());
    if pode && !est.paginas.precarga_feita {
        est.paginas.precarga_feita = true;
        precarregar_abas(est, agora, intervalo);
    }
    if pode {
        match pagina {
            0 | 5 | 6 => {
                if !est.paginas.proc_pendente
                    && est.paginas.proc_worker.vivo()
                    && agora >= est.paginas.proc_proxima
                {
                    est.paginas.proc_pendente = true;
                    est.paginas.rede_pausada = false;
                    est.paginas.proc_proxima = agora + intervalo;
                    if !est.paginas.proc_worker.pedir(PedidoProcessos::Amostrar(
                        est.config.mostrar_nome_completo_da_conta,
                    )) {
                        est.paginas.proc_pendente = false;
                    }
                }
                if pagina == 5
                    && !est.paginas.ses_pendente
                    && est.paginas.ses_worker.vivo()
                    && agora >= est.paginas.ses_proxima
                {
                    est.paginas.ses_pendente = true;
                    est.paginas.ses_proxima = agora + intervalo;
                    est.paginas
                        .ses_worker
                        .pedir(est.config.mostrar_nome_completo_da_conta);
                }
            }
            1 | 2 => {
                if !est.paginas.des_pendente
                    && est.paginas.des_worker.vivo()
                    && agora >= est.paginas.des_proxima
                {
                    est.paginas.des_pendente = true;
                    est.paginas.des_proxima = agora + intervalo;
                    est.paginas.des_worker.pedir(());
                }
                if !est.paginas.sen_pendente
                    && est.paginas.sen_worker.vivo()
                    && agora >= est.paginas.sen_proxima
                {
                    est.paginas.sen_pendente = true;
                    est.paginas.sen_proxima = agora + intervalo;
                    est.paginas
                        .sen_worker
                        .pedir(PedidoSensores::Ler(pagina != 2));
                }
            }
            3 => {
                if !est.paginas.hist_pendente
                    && est.paginas.hist_worker.vivo()
                    && (!est.paginas.hist_carregado || agora >= est.paginas.hist_proxima)
                {
                    est.paginas.hist_pendente = true;
                    est.paginas.hist_erro = false;
                    est.paginas.hist_proxima = agora + Duration::from_secs(60);
                    est.paginas.hist_worker.pedir(());
                }
            }
            4 => {
                if !est.paginas.ini_pendente
                    && est.paginas.ini_worker.vivo()
                    && !est.paginas.ini_carregada
                {
                    est.paginas.ini_pendente = true;
                    est.paginas.ini_worker.pedir(());
                }
            }
            7 => {
                if !est.paginas.srv_pendente
                    && est.paginas.srv_worker.vivo()
                    && agora >= est.paginas.srv_proxima
                {
                    est.paginas.srv_pendente = true;
                    est.paginas.srv_proxima = agora + intervalo;
                    est.paginas.srv_worker.pedir(());
                }
            }
            _ => {}
        }
    }
    let quer_rede = est.ativa && !est.pausado && matches!(pagina, 0 | 5 | 6);
    if !quer_rede && !est.paginas.rede_pausada {
        est.paginas.rede_pausada = true;
        if !est.paginas.proc_worker.pedir(PedidoProcessos::PausarRede) {
            est.paginas.rede_pausada = false;
        }
    }
    if est.ativa
        && pagina == 6
        && !est.paginas.det_pendente
        && est.paginas.det_worker.vivo()
        && est.paginas.selecionado.is_some()
        && est.paginas.det_identidade != est.paginas.selecionado
    {
        if let Some(identidade) = est.paginas.selecionado {
            let encontrado = est
                .paginas
                .proc_ultima
                .iter()
                .find(|p| p.tem_identidade(&identidade))
                .map(|p| (p.pid, p.inicio_ticks));
            if let Some((pid, inicio_ticks)) = encontrado {
                est.paginas.det_pendente = true;
                est.paginas.det_identidade = Some(identidade);
                let pedido = (pid, inicio_ticks, est.paginas.proc_ultima.clone());
                if !est.paginas.det_worker.pedir(pedido) {
                    est.paginas.det_pendente = false;
                    est.paginas.det_identidade = None;
                }
            }
        }
    }
    est.forcar = false;
    crate::acoes_paginas::atualizar_botoes(ui, est);
}
