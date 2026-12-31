//! Acoes das paginas de servicos, usuarios e inicializacao.

use std::time::{Duration, Instant};

use gt_core::idioma::{self, acoes, base};
use gt_platform::{inicializacao, servicos, sessoes};

use crate::dialogos;
use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::MainWindow;

/// Controla o servico, confirmando parar e reiniciar como no C#.
pub(crate) fn servico_controlar(
    ui: &MainWindow,
    est: &mut EstadoApp,
    exibicao: String,
    nome: String,
    acao: String,
) {
    if acao == "parar" || acao == "reiniciar" {
        let idioma = est.idioma;
        let (chave, botao) = if acao == "parar" {
            (
                acoes::ACAO_CONFIRMAR_PARAR_SERVICO,
                base::ACAO_PARAR,
            )
        } else {
            (
                acoes::ACAO_CONFIRMAR_REINICIAR_SERVICO,
                base::ACAO_REINICIAR,
            )
        };
        let mensagem = idioma::formatar(idioma, chave, &[&exibicao, &nome]);
        dialogos::abrir_confirmar(
            ui,
            est,
            idioma::texto(idioma, base::PAGINA_SERVICOS),
            &mensagem,
            idioma::texto(idioma, botao),
            AcaoPendente::ServicoControlarConfirmado(nome, acao),
        );
        return;
    }
    crate::acoes_sistema::servico_controlar_agora(ui, est, nome, acao);
}

/// Controla o servico sem perguntar e pede a lista de novo.
pub(crate) fn servico_controlar_agora(
    ui: &MainWindow,
    est: &mut EstadoApp,
    nome: String,
    acao: String,
) {
    if !servicos::controlar_servico(&nome, &acao) {
        let idioma = est.idioma;
        dialogos::abrir_aviso(
            ui,
            est,
            idioma::texto(idioma, base::PAGINA_SERVICOS),
            idioma::texto(idioma, acoes::ACAO_SERVICO_ERRO_CONTROLAR),
        );
        return;
    }
    est.paginas.srv_proxima = Instant::now()
        + Duration::from_millis(est.config.intervalo_ms());
    if est.paginas.srv_pendente {
        est.paginas.srv_recarregar = true;
    } else {
        est.paginas.srv_pendente = true;
        if !est.paginas.srv_worker.pedir(()) {
            est.paginas.srv_pendente = false;
        }
    }
}

/// Desconecta ou faz logoff da sessao, confirmando antes como no C#.
pub(crate) fn usuario_acao(
    ui: &MainWindow,
    est: &mut EstadoApp,
    sessao_id: u32,
    desconectar: bool,
) {
    let Some(sessao) = crate::modelos_selecao::usuario_por_id(est, sessao_id) else {
        return;
    };
    let idioma = est.idioma;
    let titulo = idioma::texto(idioma, base::PAGINA_USUARIOS);
    let (mensagem, botao) = if desconectar {
        (
            idioma::formatar(
                idioma,
                acoes::ACAO_CONFIRMAR_DESCONECTAR,
                &[sessao.usuario.as_str()],
            ),
            base::ACAO_DESCONECTAR,
        )
    } else {
        let mut mensagem = idioma::formatar(
            idioma,
            acoes::ACAO_CONFIRMAR_LOGOFF,
            &[sessao.usuario.as_str()],
        );
        if sessao.atual {
            mensagem.push_str(idioma::texto(idioma, acoes::ACAO_SESSAO_ATUAL_AVISO));
        }
        (mensagem, base::ACAO_LOGOFF)
    };
    dialogos::abrir_confirmar(
        ui,
        est,
        titulo,
        &mensagem,
        idioma::texto(idioma, botao),
        AcaoPendente::UsuarioConfirmado(
            sessao_id,
            sessao.usuario_bruto.clone(),
            desconectar,
        ),
    );
}

/// Desconecta ou faz logoff depois da confirmacao, com aviso de falha.
pub(crate) fn usuario_confirmado(
    ui: &MainWindow,
    est: &mut EstadoApp,
    sessao_id: u32,
    usuario: String,
    desconectar: bool,
) {
    let ok = if desconectar {
        sessoes::desconectar(sessao_id, &usuario)
    } else {
        sessoes::fazer_logoff(sessao_id, &usuario)
    };
    if !ok {
        let idioma = est.idioma;
        let chave = if desconectar {
            acoes::ACAO_DESCONECTAR_ERRO
        } else {
            acoes::ACAO_LOGOFF_ERRO
        };
        let mensagem = idioma::texto(idioma, chave);
        dialogos::abrir_aviso(
            ui,
            est,
            idioma::texto(idioma, base::PAGINA_USUARIOS),
            mensagem,
        );
        return;
    }
    est.paginas.ses_proxima = Instant::now()
        + Duration::from_millis(est.config.intervalo_ms());
    if est.paginas.ses_pendente {
        est.paginas.ses_recarregar = true;
    } else {
        est.paginas.ses_pendente = true;
        if !est
            .paginas
            .ses_worker
            .pedir(est.config.mostrar_nome_completo_da_conta)
        {
            est.paginas.ses_pendente = false;
        }
    }
}

/// Alterna o item de inicializacao e pede a lista de novo.
pub(crate) fn inicializacao_alternar(ui: &MainWindow, est: &mut EstadoApp, chave: &str) {
    let Some(item) = crate::modelos_selecao::item_inicializacao_por_chave(est, chave) else {
        return;
    };
    if !inicializacao::alternar_inicializacao(&item) {
        let idioma = est.idioma;
        dialogos::abrir_aviso(
            ui,
            est,
            idioma::texto(idioma, base::PAGINA_INICIALIZACAO),
            idioma::texto(idioma, acoes::ACAO_INICIALIZACAO_ERRO),
        );
        return;
    }
    est.paginas.ini_carregada = false;
    if est.paginas.ini_pendente {
        est.paginas.ini_recarregar = true;
    } else {
        est.paginas.ini_pendente = true;
        if !est.paginas.ini_worker.pedir(()) {
            est.paginas.ini_pendente = false;
        }
    }
}
