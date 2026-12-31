//! Trabalhador em segundo plano que cria o estado dentro da propria thread.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

/// Canal para pedir trabalho e receber respostas de um estado exclusivo da thread.
pub struct Trabalhador<Req, Resp> {
    envios: Sender<Req>,
    respostas: Receiver<Resp>,
}

impl<Req: Send + 'static, Resp: Send + 'static> Trabalhador<Req, Resp> {
    /// Sobe a thread, cria o estado com `criar` e processa cada pedido em ordem.
    pub fn novo<S, C, F>(criar: C, mut processar: F) -> Self
    where
        S: 'static,
        C: FnOnce() -> S + Send + 'static,
        F: FnMut(&mut S, Req) -> Resp + Send + 'static,
    {
        let (envios, recebidos) = channel::<Req>();
        let (respondedor, respostas) = channel::<Resp>();
        thread::spawn(move || {
            let mut estado = criar();
            while let Ok(pedido) = recebidos.recv() {
                let resposta = processar(&mut estado, pedido);
                if respondedor.send(resposta).is_err() {
                    break;
                }
            }
        });
        Self {
            envios,
            respostas,
        }
    }

    /// Envia um pedido; falso quando a thread ja terminou.
    pub fn pedir(&self, pedido: Req) -> bool {
        self.envios.send(pedido).is_ok()
    }

    /// Pega uma resposta pronta, se houver.
    pub fn tentar_receber(&self) -> Option<Resp> {
        self.respostas.try_recv().ok()
    }
}
