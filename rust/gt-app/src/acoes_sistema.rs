//! Acoes das paginas de servicos, usuarios e inicializacao.

use std::time::Instant;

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
        let verbo = if acao == "parar" { "Parar" } else { "Reiniciar" };
        dialogos::abrir_confirmar(
            ui,
            est,
            "Serviços",
            &format!("{verbo} o serviço {exibicao} ({nome})?"),
            verbo,
            AcaoPendente::ServicoControlarConfirmado(nome, acao),
        );
        return;
    }
    crate::acoes_sistema::servico_controlar_agora(ui, est, nome, acao);
}

/// Controla o servico sem perguntar e pede a lista de novo.
pub(crate) fn servico_controlar_agora(ui: &MainWindow, est: &mut EstadoApp, nome: String, acao: String) {
    if !servicos::controlar_servico(&nome, &acao) {
        dialogos::abrir_aviso(
            ui,
            est,
            "Serviços",
            "Não foi possível controlar este serviço. Alguns serviços protegidos do Windows só aceitam a ação pelos Serviços.",
        );
        return;
    }
    est.paginas.srv_proxima = Instant::now();
}

/// Desconecta ou faz logoff da sessao, confirmando antes como no C#.
pub(crate) fn usuario_acao(ui: &MainWindow, est: &mut EstadoApp, indice: i32, desconectar: bool) {
    let Some(sessao) = crate::modelos_selecao::usuario_at(est, indice) else {
        return;
    };
    let titulo = "Usuários";
    let (mensagem, botao) = if desconectar {
        (
            format!(
                "Desconectar {}? Os programas abertos nessa sessão continuarão abertos em segundo plano.",
                sessao.usuario
            ),
            "Desconectar",
        )
    } else {
        let aviso_atual = if sessao.atual {
            " Esta é a sua sessão atual: todos os programas abertos serão fechados e o próprio taskmanager-temps também será encerrado."
        } else {
            ""
        };
        (
            format!(
                "Fazer logoff de {}? Todos os programas abertos nessa sessão serão fechados sem salvar.{aviso_atual}",
                sessao.usuario
            ),
            "Fazer logoff",
        )
    };
    dialogos::abrir_confirmar(
        ui,
        est,
        titulo,
        &mensagem,
        botao,
        AcaoPendente::UsuarioConfirmado(
            sessao.sessao_id.max(0) as u32,
            sessao.usuario.clone(),
            desconectar,
        ),
    );
}

/// Desconecta ou faz logoff depois da confirmacao, com aviso de falha.
pub(crate) fn usuario_confirmado(ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, usuario: String, desconectar: bool) {
    let ok = if desconectar {
        sessoes::desconectar(sessao_id, &usuario)
    } else {
        sessoes::fazer_logoff(sessao_id, &usuario)
    };
    if !ok {
        let mensagem = if desconectar {
            "Não foi possível desconectar essa sessão. Ela pode ter mudado de usuário ou o Windows negou o acesso."
        } else {
            "Não foi possível fazer logoff dessa sessão. Ela pode ter mudado de usuário ou o Windows negou o acesso."
        };
        dialogos::abrir_aviso(ui, est, "Usuários", mensagem);
        return;
    }
    est.paginas.ses_proxima = Instant::now();
}

/// Alterna o item de inicializacao e pede a lista de novo.
pub(crate) fn inicializacao_alternar(ui: &MainWindow, est: &mut EstadoApp, indice: i32) {
    let Some(item) = crate::modelos_selecao::item_inicializacao_at(est, indice) else {
        return;
    };
    if !inicializacao::alternar_inicializacao(&item) {
        dialogos::abrir_aviso(
            ui,
            est,
            "Aplicativos de inicialização",
            "Não foi possível alterar a inicialização deste item.",
        );
        return;
    }
    est.paginas.ini_carregada = false;
    if !est.paginas.ini_pendente {
        est.paginas.ini_pendente = true;
        est.paginas.ini_worker.pedir(());
    }
}
