//! Primeira coleta da pagina inicial e fila de pre-carga das demais abas.

use std::time::{Duration, Instant};

use gt_core::modulos::ModuloId;
use gt_core::politica::ModoSensores;

use crate::estado::EstadoApp;
use crate::estado_paginas::{EtapaProc, PedidoProcessos, PedidoSensores};
use crate::marcas;

/// Modo completo de sensores com os grupos efetivos do retrato.
pub(crate) fn modo_completo(est: &EstadoApp) -> ModoSensores {
    ModoSensores::Completo(
        gt_core::politica::para(
            gt_core::politica::PaginaColeta::Temperaturas,
            true,
            false,
            &est.modulos,
        )
        .grupos_sensores,
    )
}

/// Verdadeiro quando alguma lista de processos pode coletar.
fn nucleo_ligado(est: &EstadoApp) -> bool {
    est.modulos.ligado(ModuloId::PaginaProcessos)
        || est.modulos.ligado(ModuloId::PaginaDetalhes)
}

/// Quantos passos tem a fila de pre-carga.
const TOTAL_PASSOS: usize = 7;

/// Segundos de abertura antes de a fila disparar Servicos e Historico.
const ESPERA_SERVICOS_HISTORICO_MS: u64 = 2500;

/// Verdadeiro quando o passo da fila pode disparar neste instante da abertura.
pub(crate) fn passo_liberado(passo: usize, desde_inicio: Duration) -> bool {
    if passo == 5 || passo == 6 {
        desde_inicio >= Duration::from_millis(ESPERA_SERVICOS_HISTORICO_MS)
    } else {
        true
    }
}

/// Intervalo configurado de atualizacao, em duracao.
fn intervalo(est: &EstadoApp) -> Duration {
    Duration::from_millis(est.config.intervalo_ms())
}

/// Diz se as colunas de GPU da pagina Processos estao ligadas.
pub(crate) fn incluir_gpu(est: &EstadoApp) -> bool {
    est.paginas.mostrar_gpu_memoria || est.paginas.mostrar_gpu_motor
}

/// Pede uma amostra de processos, se nao houver pedido em andamento.
pub(crate) fn pedir_processos(
    est: &mut EstadoApp,
    agora: Instant,
    completa: bool,
    gpu: bool,
    pdh: bool,
) -> bool {
    if !nucleo_ligado(est) {
        return false;
    }
    if est.paginas.proc_pendente || !est.paginas.proc_worker.vivo() {
        return false;
    }
    let pedido = PedidoProcessos::Amostrar {
        nome_completo: est.config.mostrar_nome_completo_da_conta,
        incluir_gpu: gpu,
        incluir_pdh: pdh,
        completa,
    };
    if !est.paginas.proc_worker.pedir(pedido) {
        return false;
    }
    est.paginas.proc_pendente = true;
    est.paginas.rede_pausada = false;
    est.paginas.proc_proxima = agora + intervalo(est);
    est.paginas.proc_etapa = if !completa {
        EtapaProc::RapidaPendente
    } else if !pdh {
        EtapaProc::Enriquecendo
    } else {
        EtapaProc::Completa
    };
    true
}

/// Pede uma leitura de sensores, reabrindo os drivers quando ha recarga pendente.
pub(crate) fn pedir_sensores(est: &mut EstadoApp, agora: Instant, modo: ModoSensores) -> bool {
    let pagina = if modo.restrito() {
        ModuloId::PaginaDesempenho
    } else {
        ModuloId::PaginaTemperaturas
    };
    if !est.modulos.ligado(pagina) {
        return false;
    }
    if est.paginas.sen_pendente || !est.paginas.sen_worker.vivo() {
        return false;
    }
    let recarregar = est.paginas.sen_recarregar;
    let pedido = if recarregar {
        PedidoSensores::Recarregar(modo)
    } else {
        PedidoSensores::Ler(modo)
    };
    if !est
        .paginas
        .sen_worker
        .pedir(pedido)
    {
        return false;
    }
    est.paginas.sen_pendente = true;
    est.paginas.sen_restrita = !recarregar && modo.restrito();
    est.paginas.sen_recarregar = false;
    est.paginas.sen_proxima = agora + intervalo(est);
    true
}

/// Pede uma amostra de desempenho.
pub(crate) fn pedir_desempenho(est: &mut EstadoApp, agora: Instant) -> bool {
    if !est.modulos.ligado(ModuloId::PaginaDesempenho) {
        return false;
    }
    if est.paginas.des_pendente || !est.paginas.des_worker.vivo() {
        return false;
    }
    if !est.paginas.des_worker.pedir(()) {
        return false;
    }
    est.paginas.des_pendente = true;
    est.paginas.des_proxima = agora + intervalo(est);
    true
}

/// Pede a lista de inicializacao.
pub(crate) fn pedir_inicializacao(est: &mut EstadoApp, _agora: Instant) -> bool {
    if !est.modulos.ligado(ModuloId::PaginaInicializacao) {
        return false;
    }
    if est.paginas.ini_pendente || !est.paginas.ini_worker.vivo() {
        return false;
    }
    if !est.paginas.ini_worker.pedir(()) {
        return false;
    }
    est.paginas.ini_pendente = true;
    true
}

/// Pede a lista de servicos.
pub(crate) fn pedir_servicos(est: &mut EstadoApp, agora: Instant) -> bool {
    if !est.modulos.ligado(ModuloId::PaginaServicos) {
        return false;
    }
    if est.paginas.srv_pendente || !est.paginas.srv_worker.vivo() {
        return false;
    }
    if !est.paginas.srv_worker.pedir(()) {
        return false;
    }
    est.paginas.srv_pendente = true;
    est.paginas.srv_proxima = agora + intervalo(est);
    true
}

/// Pede a lista de sessoes de usuario.
pub(crate) fn pedir_sessoes(est: &mut EstadoApp, agora: Instant) -> bool {
    if !est.modulos.ligado(ModuloId::PaginaUsuarios) {
        return false;
    }
    if est.paginas.ses_pendente || !est.paginas.ses_worker.vivo() {
        return false;
    }
    if !est
        .paginas
        .ses_worker
        .pedir(est.config.mostrar_nome_completo_da_conta)
    {
        return false;
    }
    est.paginas.ses_pendente = true;
    est.paginas.ses_proxima = agora + intervalo(est);
    true
}

/// Pede o historico de aplicativos do SRUM.
pub(crate) fn pedir_historico(est: &mut EstadoApp, agora: Instant) -> bool {
    if !est.modulos.ligado(ModuloId::PaginaHistorico) {
        return false;
    }
    if est.paginas.hist_pendente || !est.paginas.hist_worker.vivo() {
        return false;
    }
    if !est.paginas.hist_worker.pedir(()) {
        return false;
    }
    est.paginas.hist_pendente = true;
    est.paginas.hist_erro = None;
    est.paginas.hist_proxima = agora + Duration::from_secs(60);
    true
}

/// Dispara os pedidos da pagina inicial, antes de a janela aparecer.
pub fn preparar_inicio(est: &mut EstadoApp) {
    marcas::marcar("pedido_inicial");
    let agora = Instant::now();
    match est.pagina {
        0 | 6 => {
            pedir_processos(est, agora, false, false, false);
        }
        5 => {
            pedir_processos(est, agora, false, false, false);
            pedir_sessoes(est, agora);
        }
        1 => {
            pedir_desempenho(est, agora);
            pedir_sensores(est, agora, ModoSensores::Restrito);
        }
        2 => {
            let modo = modo_completo(est);
            pedir_sensores(est, agora, modo);
        }
        3 => {
            pedir_historico(est, agora);
        }
        4 => {
            pedir_inicializacao(est, agora);
        }
        7 => {
            pedir_servicos(est, agora);
        }
        _ => {}
    }
    est.paginas.precarga_liberada = false;
    est.paginas.precarga_passo = 0;
    est.paginas.precarga_proxima = agora;
    est.paginas.precarga_inicio = agora;
}

/// Verdadeiro quando a pagina inicial ja tem dados para mostrar.
fn pagina_pronta(est: &EstadoApp) -> bool {
    match est.pagina {
        0 | 6 => !est.paginas.proc_ultima.is_empty(),
        1 => est.paginas.des_ultima.is_some(),
        2 => est.paginas.sen_ultima.is_some(),
        3 => est.paginas.hist_carregado,
        4 => est.paginas.ini_carregada,
        5 => est.paginas.ses_carregada,
        7 => est.paginas.srv_carregada,
        _ => true,
    }
}

/// Libera a fila de pre-carga depois que a primeira pagina mostrou conteudo.
pub(crate) fn verificar_primeiro_conteudo(est: &mut EstadoApp) {
    if est.paginas.precarga_liberada || !pagina_pronta(est) {
        return;
    }
    est.paginas.precarga_liberada = true;
    est.paginas.precarga_proxima = Instant::now();
    marcas::marcar("primeiro_conteudo");
}

/// Avanca um passo da fila, quando chega a vez e a janela esta ativa.
pub(crate) fn avancar_precarga(est: &mut EstadoApp, agora: Instant) {
    if !est.modulos.ligado(ModuloId::PrecargaAutomatica) {
        return;
    }
    if !est.paginas.precarga_liberada || est.paginas.precarga_passo >= TOTAL_PASSOS {
        return;
    }
    if agora < est.paginas.precarga_proxima {
        return;
    }
    let passo = est.paginas.precarga_passo;
    let mut avancar = true;
    let desde_inicio = agora.duration_since(est.paginas.precarga_inicio);
    match passo {
        0 => {
            if est.paginas.proc_etapa == EtapaProc::NaoIniciada {
                pedir_processos(est, agora, false, false, false);
            }
        }
        1 => {
            if !est.paginas.ini_carregada && !est.paginas.ini_pendente {
                pedir_inicializacao(est, agora);
            }
        }
        2 => {
            if !est.paginas.ses_carregada && !est.paginas.ses_pendente {
                pedir_sessoes(est, agora);
            }
        }
        3 => {
            if est.paginas.sen_completa {
                // Ja existe leitura completa.
            } else if est.paginas.sen_pendente {
                if est.paginas.sen_restrita {
                    avancar = false;
                }
            } else {
                let modo = modo_completo(est);
                pedir_sensores(est, agora, modo);
            }
        }
        4 => {
            if est.paginas.des_ultima.is_none() && !est.paginas.des_pendente {
                pedir_desempenho(est, agora);
            }
        }
        5 => {
            if !passo_liberado(5, desde_inicio) {
                avancar = false;
            } else if !est.paginas.srv_carregada && !est.paginas.srv_pendente {
                pedir_servicos(est, agora);
            }
        }
        6 => {
            if !passo_liberado(6, desde_inicio) {
                avancar = false;
            } else if !est.paginas.hist_carregado && !est.paginas.hist_pendente {
                pedir_historico(est, agora);
            }
        }
        _ => {}
    }
    if avancar {
        est.paginas.precarga_passo += 1;
        est.paginas.precarga_proxima = agora + Duration::from_millis(60);
    }
}

#[cfg(test)]
#[path = "precarga_testes.rs"]
mod test;
