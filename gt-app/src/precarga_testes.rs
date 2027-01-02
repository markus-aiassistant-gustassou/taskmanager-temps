//! Testes da fila de pré-carga.

use super::*;
use crate::estado_paginas::{EtapaProc, PedidoSensores};
use crate::trabalhadores::Trabalhador;
use gt_core::configuracao::Configuracao;
use gt_core::desempenho::DesempenhoLeitura;
use gt_core::historico_aplicativos::{ErroHistorico, HistoricoAplicativosLeitura};
use gt_core::idioma::Idioma;
use gt_core::paginas::ItemServico;
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Servicos e Historico so liberam depois de 2,5 s de abertura.
#[test]
fn passos_servicos_e_historico_esperam_2_5_segundos() {
    assert!(!passo_liberado(5, Duration::from_millis(500)));
    assert!(passo_liberado(5, Duration::from_millis(2500)));
    assert!(!passo_liberado(6, Duration::from_millis(2499)));
    assert!(passo_liberado(6, Duration::from_millis(3000)));
}

/// Os demais passos da fila liberam desde o instante zero.
#[test]
fn demais_passos_liberados_desde_o_inicio() {
    for passo in [0, 1, 2, 3, 4] {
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

    assert!(pedir_sensores(&mut est, agora, ModoSensores::Restrito));
    let pedido = recebimento
        .recv_timeout(Duration::from_secs(2))
        .expect("trabalhador falso recebeu");
    assert!(matches!(pedido, PedidoSensores::Recarregar(_)));
    assert!(est.paginas.sen_pendente);
    assert!(!est.paginas.sen_recarregar);
    assert!(!est.paginas.sen_restrita);
}

/// Espera ate `total` mensagens dos trabalhadores falsos dentro de 2 s.
fn receber_mensagens(
    rx: &mpsc::Receiver<&'static str>,
    total: usize,
) -> Vec<&'static str> {
    let mut mensagens = Vec::new();
    while mensagens.len() < total {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(mensagem) => mensagens.push(mensagem),
            Err(_) => break,
        }
    }
    mensagens
}

// Antes de 2,5 s, sensores e desempenho disparam; servicos e historico esperam.
#[test]
fn sensores_e_desempenho_nao_esperam_servicos_e_historico() {
    let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
    let mut est = estado.borrow_mut();
    let (tx, rx) = mpsc::channel::<&'static str>();
    est.paginas.sen_worker = Trabalhador::novo(
        || (),
        {
            let tx = tx.clone();
            move |_, _: PedidoSensores| -> SensoresLeitura {
                let _ = tx.send("sensores");
                SensoresLeitura::default()
            }
        },
    );
    est.paginas.des_worker = Trabalhador::novo(
        || (),
        {
            let tx = tx.clone();
            move |_, _: ()| -> (DesempenhoLeitura, InfoSistema) {
                let _ = tx.send("desempenho");
                (DesempenhoLeitura::default(), InfoSistema::default())
            }
        },
    );
    est.paginas.srv_worker = Trabalhador::novo(
        || (),
        {
            let tx = tx.clone();
            move |_, _: ()| -> Vec<ItemServico> {
                let _ = tx.send("servicos");
                Vec::new()
            }
        },
    );
    est.paginas.hist_worker = Trabalhador::novo(
        || (),
        {
            let tx = tx.clone();
            move |_, _: ()| -> Result<HistoricoAplicativosLeitura, ErroHistorico> {
                let _ = tx.send("historico");
                Ok(HistoricoAplicativosLeitura::default())
            }
        },
    );
    // Os passos 0 a 2 nao pedem nada: processos, inicializacao e sessoes ja estao prontos.
    est.paginas.proc_etapa = EtapaProc::Completa;
    est.paginas.ini_carregada = true;
    est.paginas.ses_carregada = true;
    let inicio = Instant::now();
    est.paginas.precarga_liberada = true;
    est.paginas.precarga_passo = 0;
    est.paginas.precarga_proxima = inicio;
    est.paginas.precarga_inicio = inicio;
    for passo in 0..5 {
        avancar_precarga(&mut est, inicio + Duration::from_millis(passo * 60));
    }
    assert_eq!(est.paginas.precarga_passo, 5);
    let antes = receber_mensagens(&rx, 2);
    assert!(antes.contains(&"sensores"), "antes={antes:?}");
    assert!(antes.contains(&"desempenho"), "antes={antes:?}");
    assert!(!antes.contains(&"servicos"), "antes={antes:?}");
    assert!(!antes.contains(&"historico"), "antes={antes:?}");

    let depois = inicio + Duration::from_millis(2600);
    avancar_precarga(&mut est, depois);
    avancar_precarga(&mut est, depois + Duration::from_millis(100));
    assert_eq!(est.paginas.precarga_passo, TOTAL_PASSOS);
    let restantes = receber_mensagens(&rx, 2);
    assert!(restantes.contains(&"servicos"), "depois={restantes:?}");
    assert!(restantes.contains(&"historico"), "depois={restantes:?}");
}
