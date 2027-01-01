//! Estado e acoes da secao Configuracoes avancadas.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gt_core::idioma::{self, config as textos, Idioma};
use gt_platform::substituto_taskmgr::{self, EstadoSubstituicao};
use gt_platform::{abertura_sem_admin, diagnostico};
use slint::{ComponentHandle, SharedString};

use crate::callbacks_atualizacao::salvar_config;
use crate::estado::EstadoApp;
use crate::{Dados, MainWindow};

/// Converte um texto comum em texto compartilhado da interface.
fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Estado, rotulo do botao e disponibilidade da substituicao do Gerenciador de Tarefas.
fn estado_substituicao(idioma: Idioma, exe: Option<&Path>) -> (String, String, bool) {
    let ativar = idioma::texto(idioma, textos::CONFIG_AVANCADO_SUBSTITUIR_BOTAO_ATIVAR).to_string();
    let desativar =
        idioma::texto(idioma, textos::CONFIG_AVANCADO_SUBSTITUIR_BOTAO_DESATIVAR).to_string();
    let substituir =
        idioma::texto(idioma, textos::CONFIG_AVANCADO_SUBSTITUIR_BOTAO_SUBSTITUIR).to_string();
    let Some(exe) = exe else {
        let mensagem = idioma::formatar(
            idioma,
            textos::CONFIG_AVANCADO_SUBSTITUIR_ERRO,
            &["nao foi possivel descobrir o caminho do aplicativo"],
        );
        return (mensagem, ativar, false);
    };
    match substituto_taskmgr::estado(exe) {
        Ok(EstadoSubstituicao::Ativa) => (
            idioma::texto(idioma, textos::CONFIG_AVANCADO_SUBSTITUIR_ATIVA).to_string(),
            desativar,
            true,
        ),
        Ok(EstadoSubstituicao::Inativa) => (
            idioma::texto(idioma, textos::CONFIG_AVANCADO_SUBSTITUIR_INATIVA).to_string(),
            ativar,
            true,
        ),
        Ok(EstadoSubstituicao::OutroPrograma(caminho)) => (
            idioma::formatar(
                idioma,
                textos::CONFIG_AVANCADO_SUBSTITUIR_OUTRO,
                &[&caminho],
            ),
            substituir,
            true,
        ),
        Err(erro) => (
            idioma::formatar(
                idioma,
                textos::CONFIG_AVANCADO_SUBSTITUIR_ERRO,
                &[&erro.to_string()],
            ),
            ativar,
            true,
        ),
    }
}

/// Estado, rotulo do botao e disponibilidade da abertura sem pedido de administrador.
fn estado_abertura(
    idioma: Idioma,
    exe: Option<&Path>,
    preferencia: bool,
) -> (String, String, bool) {
    let ativar = idioma::texto(idioma, textos::CONFIG_AVANCADO_ABERTURA_BOTAO_ATIVAR).to_string();
    let desativar =
        idioma::texto(idioma, textos::CONFIG_AVANCADO_ABERTURA_BOTAO_DESATIVAR).to_string();
    let Some(exe) = exe else {
        let mensagem = idioma::formatar(
            idioma,
            textos::CONFIG_AVANCADO_ABERTURA_ERRO,
            &["nao foi possivel descobrir o caminho do aplicativo"],
        );
        return (mensagem, ativar, false);
    };
    if !abertura_sem_admin::disponivel(exe) {
        return (
            idioma::texto(idioma, textos::CONFIG_AVANCADO_ABERTURA_PORTATIL).to_string(),
            ativar,
            false,
        );
    }
    let ativa = abertura_sem_admin::tarefa_ativa(exe);
    if preferencia && ativa {
        (
            idioma::texto(idioma, textos::CONFIG_AVANCADO_ABERTURA_ATIVA).to_string(),
            desativar,
            true,
        )
    } else if preferencia {
        (
            idioma::texto(idioma, textos::CONFIG_AVANCADO_ABERTURA_SEM_TAREFA).to_string(),
            ativar,
            true,
        )
    } else {
        (
            idioma::texto(idioma, textos::CONFIG_AVANCADO_ABERTURA_INATIVA).to_string(),
            ativar,
            true,
        )
    }
}

/// Atualiza os dois cartoes da secao Configuracoes avancadas.
pub fn atualizar(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let exe = std::env::current_exe().ok();
    let (estado_sub, botao_sub, hab_sub) = estado_substituicao(idioma, exe.as_deref());
    dados.set_avancado_substituicao_estado(texto(estado_sub));
    dados.set_avancado_substituicao_botao(texto(botao_sub));
    dados.set_avancado_substituicao_habilitado(hab_sub);
    let (estado_ab, botao_ab, hab_ab) =
        estado_abertura(idioma, exe.as_deref(), est.config.abrir_sem_pedir_admin);
    dados.set_avancado_abertura_estado(texto(estado_ab));
    dados.set_avancado_abertura_botao(texto(botao_ab));
    dados.set_avancado_abertura_habilitado(hab_ab);
}

/// Registra os callbacks dos botoes da secao Configuracoes avancadas.
pub fn registrar(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    ui.global::<Dados>().on_avancado_substituicao_alternar(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let Some(exe) = std::env::current_exe().ok() else {
            return;
        };
        let est = estado_cb.borrow_mut();
        let idioma = est.idioma;
        let resultado = match substituto_taskmgr::estado(&exe) {
            Ok(EstadoSubstituicao::Ativa) => {
                substituto_taskmgr::desativar(&exe).map(|_| ())
            }
            _ => substituto_taskmgr::ativar(&exe),
        };
        match resultado {
            Ok(()) => atualizar(&ui, &est),
            Err(erro) => {
                diagnostico::registrar("SubstituicaoGerenciador", &erro.to_string());
                let mensagem = idioma::formatar(
                    idioma,
                    textos::CONFIG_AVANCADO_SUBSTITUIR_ERRO,
                    &[&erro.to_string()],
                );
                ui.global::<Dados>()
                    .set_avancado_substituicao_estado(texto(mensagem));
            }
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    ui.global::<Dados>().on_avancado_abertura_alternar(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let Some(exe) = std::env::current_exe().ok() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        let idioma = est.idioma;
        if !abertura_sem_admin::disponivel(&exe) {
            atualizar(&ui, &est);
            return;
        }
        let ativa = abertura_sem_admin::tarefa_ativa(&exe);
        let desativar = est.config.abrir_sem_pedir_admin && ativa;
        let resultado = if desativar {
            abertura_sem_admin::remover_tarefa()
        } else {
            abertura_sem_admin::criar_tarefa(&exe)
        };
        match resultado {
            Ok(()) => {
                est.config.abrir_sem_pedir_admin = !desativar;
                salvar_config(&mut est);
                atualizar(&ui, &est);
            }
            Err(erro) => {
                diagnostico::registrar("Abertura.Tarefa", &erro.to_string());
                let mensagem = idioma::formatar(
                    idioma,
                    textos::CONFIG_AVANCADO_ABERTURA_ERRO,
                    &[&erro.to_string()],
                );
                ui.global::<Dados>()
                    .set_avancado_abertura_estado(texto(mensagem));
            }
        }
    });
}
