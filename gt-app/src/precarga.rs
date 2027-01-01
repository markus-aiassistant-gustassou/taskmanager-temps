//! Primeira coleta da pagina inicial e fila de pre-carga das demais abas.

use std::time::{Duration, Instant};

use crate::estado::EstadoApp;
use crate::estado_paginas::{EtapaProc, PedidoProcessos, PedidoSensores};
use crate::marcas;

/// Quantos passos tem a fila de pre-carga.
const TOTAL_PASSOS: usize = 7;

/// Segundos de abertura antes de a fila disparar Servicos e Historico.
const ESPERA_SERVICOS_HISTORICO_MS: u64 = 2500;

/// Verdadeiro quando o passo da fila pode disparar neste instante da abertura.
pub(crate) fn passo_liberado(passo: usize, desde_inicio: Duration) -> bool {
    if passo == 3 || passo == 6 {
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
pub(crate) fn pedir_sensores(est: &mut EstadoApp, agora: Instant, restrito: bool) -> bool {
    if est.paginas.sen_pendente || !est.paginas.sen_worker.vivo() {
        return false;
    }
    let recarregar = est.paginas.sen_recarregar;
    let pedido = if recarregar {
        PedidoSensores::Recarregar
    } else {
        PedidoSensores::Ler(restrito)
    };
    if !est
        .paginas
        .sen_worker
        .pedir(pedido)
    {
        return false;
    }
    est.paginas.sen_pendente = true;
    est.paginas.sen_restrita = !recarregar && restrito;
    est.paginas.sen_recarregar = false;
    est.paginas.sen_proxima = agora + intervalo(est);
    true
}

/// Pede uma amostra de desempenho.
pub(crate) fn pedir_desempenho(est: &mut EstadoApp, agora: Instant) -> bool {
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
    if est.paginas.hist_pendente || !est.paginas.hist_worker.vivo() {
        return false;
    }
    if !est.paginas.hist_worker.pedir(()) {
        return false;
    }
    est.paginas.hist_pendente = true;
    est.paginas.hist_erro = false;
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
            pedir_sensores(est, agora, true);
        }
        2 => {
            pedir_sensores(est, agora, false);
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
            if !passo_liberado(3, desde_inicio) {
                avancar = false;
            } else if !est.paginas.srv_carregada && !est.paginas.srv_pendente {
                pedir_servicos(est, agora);
            }
        }
        4 => {
            if est.paginas.sen_completa {
                // Ja existe leitura completa.
            } else if est.paginas.sen_pendente {
                if est.paginas.sen_restrita {
                    avancar = false;
                }
            } else {
                pedir_sensores(est, agora, false);
            }
        }
        5 => {
            if est.paginas.des_ultima.is_none() && !est.paginas.des_pendente {
                pedir_desempenho(est, agora);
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
mod test {
    use super::{passo_liberado, pedir_sensores};
    use crate::estado_paginas::PedidoSensores;
    use crate::trabalhadores::Trabalhador;
    use gt_core::configuracao::Configuracao;
    use gt_core::idioma::Idioma;
    use gt_core::sensores::SensoresLeitura;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    /// Servicos e Historico so liberam depois de 2,5 s de abertura.
    #[test]
    fn passos_servicos_e_historico_esperam_2_5_segundos() {
        assert!(!passo_liberado(3, Duration::from_millis(500)));
        assert!(passo_liberado(3, Duration::from_millis(2500)));
        assert!(!passo_liberado(6, Duration::from_millis(2499)));
        assert!(passo_liberado(6, Duration::from_millis(3000)));
    }

    /// Os demais passos da fila liberam desde o instante zero.
    #[test]
    fn demais_passos_liberados_desde_o_inicio() {
        for passo in [0, 1, 2, 4, 5] {
            assert!(passo_liberado(passo, Duration::ZERO));
        }
    }

    // Recarga pendente vence o pedido restrito da pagina e reabre os drivers.
    #[test]
    fn recarga_pendente_pede_recarregar() {
        let (envio, recebimento) = mpsc::channel();
        let fake: Trabalhador<PedidoSensores, SensoresLeitura> = Trabalhador::novo(
            || (),
            move |_, pedido| {
                let _ = envio.send(pedido);
                SensoresLeitura::default()
            },
        );
        let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
        let mut est = estado.borrow_mut();
        est.paginas.sen_worker = fake;
        est.paginas.sen_pendente = false;
        est.paginas.sen_recarregar = true;
        est.paginas.sen_restrita = true;
        let agora = Instant::now();
        est.paginas.sen_proxima = agora;

        assert!(pedir_sensores(&mut est, agora, true));
        let pedido = recebimento
            .recv_timeout(Duration::from_secs(2))
            .expect("trabalhador falso recebeu");
        assert!(matches!(pedido, PedidoSensores::Recarregar));
        assert!(est.paginas.sen_pendente);
        assert!(!est.paginas.sen_recarregar);
        assert!(!est.paginas.sen_restrita);
    }
}
