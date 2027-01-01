//! Trabalhador em segundo plano que so nasce no primeiro pedido.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

type Iniciador<Req, Resp> =
    Box<dyn FnOnce(Receiver<Req>, Sender<Resp>, Arc<AtomicBool>) + Send>;

/// Canal para pedir trabalho e receber respostas de um estado exclusivo da thread.
pub struct Trabalhador<Req, Resp> {
    envios: Sender<Req>,
    respostas: Receiver<Resp>,
    receptor: RefCell<Option<Receiver<Req>>>,
    respondedor: RefCell<Option<Sender<Resp>>>,
    iniciador: RefCell<Option<Iniciador<Req, Resp>>>,
    vivo: Arc<AtomicBool>,
    iniciado: AtomicBool,
}

impl<Req: Send + 'static, Resp: Send + 'static> Trabalhador<Req, Resp> {
    /// Guarda o trabalho para iniciar a thread no primeiro pedido.
    pub fn novo<S, C, F>(criar: C, mut processar: F) -> Self
    where
        S: 'static,
        C: FnOnce() -> S + Send + 'static,
        F: FnMut(&mut S, Req) -> Resp + Send + 'static,
    {
        let (envios, receptor) = channel::<Req>();
        let (respondedor, respostas) = channel::<Resp>();
        let vivo = Arc::new(AtomicBool::new(true));
        let iniciador: Iniciador<Req, Resp> =
            Box::new(move |receptor, respondedor, vivo_thread| {
                let vivo_falha = Arc::clone(&vivo_thread);
                let resultado = thread::Builder::new()
                    .name("gt-trabalhador".to_string())
                    .spawn(move || {
                        // Marca a thread como encerrada ao sair do escopo.
                        struct AvisoFim(Arc<AtomicBool>);
                        impl Drop for AvisoFim {
                            // Registra que a thread nao esta mais ativa.
                            fn drop(&mut self) {
                                self.0.store(false, Ordering::SeqCst);
                            }
                        }
                        let _aviso = AvisoFim(vivo_thread);
                        let mut estado = criar();
                        while let Ok(pedido) = receptor.recv() {
                            let resposta = processar(&mut estado, pedido);
                            if respondedor.send(resposta).is_err() {
                                break;
                            }
                        }
                    });
                if resultado.is_err() {
                    vivo_falha.store(false, Ordering::SeqCst);
                }
            });
        Self {
            envios,
            respostas,
            receptor: RefCell::new(Some(receptor)),
            respondedor: RefCell::new(Some(respondedor)),
            iniciador: RefCell::new(Some(iniciador)),
            vivo,
            iniciado: AtomicBool::new(false),
        }
    }

    /// Sobe a thread e o estado na primeira chamada, e envia o pedido.
    pub fn pedir(&self, pedido: Req) -> bool {
        self.garantir_inicio();
        self.envios.send(pedido).is_ok()
    }

    /// Pega uma resposta pronta, se houver.
    pub fn tentar_receber(&self) -> Option<Resp> {
        self.respostas.try_recv().ok()
    }

    /// Verdadeiro enquanto a thread do trabalhador continua ativa ou ainda vai nascer.
    pub fn vivo(&self) -> bool {
        self.vivo.load(Ordering::SeqCst)
    }

    /// Verdadeiro quando a thread e o estado ja foram criados.
    pub fn iniciado(&self) -> bool {
        self.iniciado.load(Ordering::SeqCst)
    }

    /// Cria a thread e entrega os canais uma unica vez.
    fn garantir_inicio(&self) {
        let Some(iniciador) = self.iniciador.borrow_mut().take() else {
            return;
        };
        let receptor = self.receptor.borrow_mut().take();
        let respondedor = self.respondedor.borrow_mut().take();
        if let (Some(receptor), Some(respondedor)) = (receptor, respondedor) {
            self.iniciado.store(true, Ordering::SeqCst);
            iniciador(receptor, respondedor, Arc::clone(&self.vivo));
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::time::Duration;

    /// Espera uma resposta do trabalhador dentro de um prazo curto.
    fn esperar<Resp: Send + 'static>(worker: &Trabalhador<u32, Resp>) -> Resp {
        for _ in 0..200 {
            if let Some(resposta) = worker.tentar_receber() {
                return resposta;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("sem resposta do trabalhador");
    }

    // A thread e o estado so nascem no primeiro pedido e os pedidos sao atendidos em ordem.
    #[test]
    fn nasce_no_primeiro_pedido_e_responde_em_ordem() {
        let criado = Arc::new(AtomicBool::new(false));
        let criado_thread = Arc::clone(&criado);
        let worker: Trabalhador<u32, u32> = Trabalhador::novo(
            move || {
                criado_thread.store(true, Ordering::SeqCst);
                10u32
            },
            |estado, pedido| *estado + pedido,
        );
        assert!(!criado.load(Ordering::SeqCst));
        assert!(!worker.iniciado());
        assert!(worker.vivo());
        assert!(worker.pedir(5));
        assert!(worker.iniciado());
        assert_eq!(esperar(&worker), 15);
        assert!(criado.load(Ordering::SeqCst));
        assert!(worker.pedir(7));
        assert_eq!(esperar(&worker), 17);
    }
}
