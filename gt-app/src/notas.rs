//! Notas de atualizacao: janela de historico e recebimento das releases.

use std::cell::RefCell;
use std::rc::Rc;

use gt_core::atualizacao::{formatar_notas, InfoAtualizacao};
use gt_core::idioma::{self, config, dialogo, erros};
use gt_platform::diagnostico;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::paginas::texto;
use crate::{Dados, MainWindow, NotaAtualizacao};

/// Registra o callback que abre a janela de notas de atualizacao.
pub fn registrar(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    ui.global::<Dados>().on_abrir_notas_atualizacao(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        abrir(&ui, &mut est);
    });
}

/// Mostra o erro de carga e limpa a lista.
fn falhar(dados: &Dados, mensagem: &str) {
    dados.set_notas_carregando(false);
    dados.set_notas_erro(texto(mensagem.to_string()));
    dados.set_notas_atualizacao(ModelRc::new(VecModel::from(Vec::<NotaAtualizacao>::new())));
}

/// Abre a janela e busca as releases quando nao ha pedido em andamento.
fn abrir(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    est.paginas.dialogo_pendente = None;
    dados.set_dialogo_titulo(texto(idioma::texto(est.idioma, config::CONFIG_NOTAS)));
    dados.set_dialogo_largura(640.0);
    dados.set_dialogo_tipo(texto("notas"));
    if est.paginas.notas_pendente {
        dados.set_notas_carregando(true);
        return;
    }
    est.paginas.notas_pendente = true;
    dados.set_notas_carregando(true);
    dados.set_notas_erro(texto(""));
    dados.set_notas_atualizacao(ModelRc::new(VecModel::from(Vec::<NotaAtualizacao>::new())));
    if !est.paginas.notas_worker.pedir(()) {
        est.paginas.notas_pendente = false;
        falhar(
            &dados,
            idioma::texto(est.idioma, erros::ERRO_NOTAS_FALHA),
        );
    }
}

/// Converte as releases recebidas no modelo exibido pela janela.
fn modelo_das_notas(releases: &[InfoAtualizacao], idioma: gt_core::idioma::Idioma) -> ModelRc<NotaAtualizacao> {
    let notas: Vec<NotaAtualizacao> = releases
        .iter()
        .map(|info| {
            let formatadas = formatar_notas(&info.notas);
            let conteudo = if formatadas.is_empty() {
                idioma::texto(idioma, dialogo::NOTAS_SEM_NOTAS).to_string()
            } else {
                formatadas
            };
            NotaAtualizacao {
                versao: texto(info.versao.clone()),
                texto: texto(conteudo),
            }
        })
        .collect();
    ModelRc::new(VecModel::from(notas))
}

/// Aplica a resposta do trabalhador de notas, se houver.
pub fn receber(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.notas_worker.tentar_receber() {
        est.paginas.notas_pendente = false;
        let dados = ui.global::<Dados>();
        match resultado {
            Ok(releases) => {
                dados.set_notas_carregando(false);
                dados.set_notas_erro(texto(""));
                dados.set_notas_atualizacao(modelo_das_notas(&releases, est.idioma));
            }
            Err(erro) => {
                diagnostico::registrar("Atualizacao.Notas", &erro.to_string());
                let mensagem = erro.mensagem(est.idioma);
                falhar(&dados, &mensagem);
            }
        }
    }
}
