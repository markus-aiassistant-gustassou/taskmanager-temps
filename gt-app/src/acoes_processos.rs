//! Acoes de processo disparadas pelos menus, botoes e dialogos.

use gt_core::idioma::{self, acoes as textos_acoes, base, dominio};
use gt_core::processo::{IdentidadeProcesso, ProcessoLeitura};
use gt_platform::acoes::{self, ClassePrioridade};
use slint::ComponentHandle;

use crate::dialogos::{self, nome_processo};
use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::menus::nome_do_pid;
use crate::modelos_listas;
use crate::modelos_selecao;
use crate::{Dados, MainWindow};

/// Pede uma amostra nova na proxima rodada, mesmo com a janela ativa.
pub(crate) fn pedir_nova_amostra(est: &mut EstadoApp) {
    est.forcar = true;
}

/// Abre os detalhes do processo na pagina Detalhes, como o duplo clique.
pub(crate) fn processo_atual(est: &EstadoApp, identidade: IdentidadeProcesso) -> Option<ProcessoLeitura> {
    modelos_selecao::processo_por_identidade(est, Some(identidade))
}

/// Abre os detalhes da identidade escolhida.
pub(crate) fn ver_detalhes(ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso) {
    est.paginas.selecionado = Some(identidade);
    est.paginas.det_identidade = None;
    est.paginas.det_ultimo = None;
    est.pagina = 6;
    if ui.get_pausado() {
        ui.set_pausado(false);
        est.pausado = false;
    }
    ui.set_pagina_atual(6);
    let dados = ui.global::<Dados>();
    dados.set_processo_selecionado(identidade.pid as i32);
    dados.set_detalhe_selecionado(identidade.pid as i32);
    modelos_listas::definir_detalhes(ui, est);
}

/// Finaliza pedindo confirmacao quando o C# pedia.
pub(crate) fn finalizar(
    ui: &MainWindow,
    est: &mut EstadoApp,
    identidade: IdentidadeProcesso,
    arvore: bool,
    perguntar: bool,
) {
    let Some(item) = processo_atual(est, identidade) else {
        return;
    };
    let descendentes = acoes::obter_descendentes(&est.paginas.proc_ultima, item.pid);
    let precisa = perguntar
        && (item.janela_principal.unwrap_or(0) != 0 || !descendentes.is_empty());
    if precisa {
        let nome = nome_processo(&item);
        let idioma = est.idioma;
        let mensagem = if arvore && !descendentes.is_empty() {
            idioma::formatar(
                idioma,
                textos_acoes::ACAO_CONFIRMAR_FINALIZAR_ARVORE,
                &[&nome, &descendentes.len().to_string()],
            )
        } else {
            idioma::formatar(
                idioma,
                textos_acoes::ACAO_CONFIRMAR_FINALIZAR,
                &[&nome],
            )
        };
        dialogos::abrir_confirmar(
            ui,
            est,
            idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
            &mensagem,
            idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
            AcaoPendente::FinalizarConfirmado(identidade, arvore),
        );
        return;
    }
    finalizar_agora(est, identidade, arvore);
}

/// Finaliza sem perguntar e pede uma amostra nova.
pub(crate) fn finalizar_agora(est: &mut EstadoApp, identidade: IdentidadeProcesso, arvore: bool) {
    if crate::menus_processos::processo_editavel(&identidade) {
        acoes::finalizar(&identidade, arvore);
    }
    pedir_nova_amostra(est);
}

/// Alterna o modo de eficiencia, perguntando antes quando a config pede.
pub(crate) fn eficiencia(ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso) {
    let Some(item) = processo_atual(est, identidade) else {
        return;
    };
    if !item.modo_eficiencia && est.config.perguntar_antes_eficiencia {
        let nome = nome_processo(&item);
        let idioma = est.idioma;
        let mensagem = idioma::formatar(
            idioma,
            textos_acoes::ACAO_CONFIRMAR_EFICIENCIA,
            &[&nome],
        );
        let texto = idioma::texto(idioma, base::ACAO_MODO_EFICIENCIA);
        dialogos::abrir_confirmar(
            ui,
            est,
            texto,
            &mensagem,
            texto,
            AcaoPendente::EficienciaConfirmada(identidade),
        );
        return;
    }
    eficiencia_agora(est, identidade);
}

/// Alterna o modo de eficiencia sem perguntar.
pub(crate) fn eficiencia_agora(est: &mut EstadoApp, identidade: IdentidadeProcesso) {
    let Some(item) = processo_atual(est, identidade) else {
        return;
    };
    if acoes::alternar_modo_eficiencia(&item) {
        pedir_nova_amostra(est);
    }
}

/// Define a prioridade, confirmando antes somente no tempo real.
pub(crate) fn prioridade(
    ui: &MainWindow,
    est: &mut EstadoApp,
    identidade: IdentidadeProcesso,
    classe: ClassePrioridade,
) {
    if matches!(classe, ClassePrioridade::TempoReal) {
        let nome = nome_do_pid(est, identidade);
        let idioma = est.idioma;
        let mensagem = idioma::formatar(
            idioma,
            textos_acoes::ACAO_CONFIRMAR_PRIORIDADE_REAL,
            &[&nome],
        );
        dialogos::abrir_confirmar(
            ui,
            est,
            idioma::texto(idioma, textos_acoes::TITULO_DEFINIR_PRIORIDADE),
            &mensagem,
            idioma::texto(idioma, dominio::DOM_PRIORIDADE_TEMPO_REAL),
            AcaoPendente::PrioridadeConfirmada(identidade, classe),
        );
        return;
    }
    prioridade_agora(est, identidade, classe);
}

/// Define a prioridade sem perguntar.
pub(crate) fn prioridade_agora(
    est: &mut EstadoApp,
    identidade: IdentidadeProcesso,
    classe: ClassePrioridade,
) {
    if acoes::definir_prioridade(&identidade, classe) {
        pedir_nova_amostra(est);
    }
}

/// Cria o despejo de memoria e avisa onde ele foi salvo.
pub(crate) fn despejo(ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso) {
    let Some(item) = processo_atual(est, identidade) else {
        return;
    };
    let idioma = est.idioma;
    let titulo = idioma::texto(idioma, base::ACAO_CRIAR_DESPEJO);
    match acoes::criar_despejo_memoria(&item) {
        Some(caminho) => {
            let mensagem = idioma::formatar(
                idioma,
                textos_acoes::ACAO_DESPEJO_CRIADO,
                &[&caminho.display().to_string()],
            );
            dialogos::abrir_aviso(ui, est, titulo, &mensagem);
        }
        None => dialogos::abrir_aviso(
            ui,
            est,
            titulo,
            idioma::texto(idioma, textos_acoes::ACAO_DESPEJO_FALHA),
        ),
    }
}
