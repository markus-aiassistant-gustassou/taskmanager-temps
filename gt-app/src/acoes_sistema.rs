//! Acoes das paginas de servicos, usuarios e inicializacao.

use std::time::{Duration, Instant};

use gt_core::idioma::{self, acoes, base};
use gt_platform::{inicializacao, sessoes};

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
    if est.paginas.srv_controle_pendente.is_some() {
        return;
    }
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

/// Despacha o controle do servico ao trabalhador, sem esperar a resposta.
fn despachar_controle_servico(est: &mut EstadoApp, nome: String, acao: String) -> bool {
    let modulo = match acao.as_str() {
        "iniciar" => gt_core::modulos::ModuloId::ServicoIniciar,
        "parar" => gt_core::modulos::ModuloId::ServicoParar,
        "reiniciar" => gt_core::modulos::ModuloId::ServicoReiniciar,
        _ => return false,
    };
    if !est.modulos.ligado(modulo) {
        return false;
    }
    if est.paginas.srv_controle_pendente.is_some() {
        return false;
    }
    let pedido = (nome, acao);
    if !est.paginas.srv_controle_worker.pedir(pedido.clone()) {
        return false;
    }
    est.paginas.srv_controle_pendente = Some(pedido);
    true
}

/// Controla o servico sem perguntar; a resposta chega pelo ciclo da pagina.
pub(crate) fn servico_controlar_agora(
    ui: &MainWindow,
    est: &mut EstadoApp,
    nome: String,
    acao: String,
) {
    if despachar_controle_servico(est, nome, acao) {
        crate::acoes_paginas::atualizar_botoes(ui, est);
    }
}

/// Aplica a resposta do controle: limpa a pendencia e recarrega a lista no sucesso.
pub(crate) fn aplicar_resposta_controle(est: &mut EstadoApp, sucesso: bool) -> bool {
    est.paginas.srv_controle_pendente = None;
    if sucesso {
        est.paginas.srv_proxima =
            Instant::now() + Duration::from_millis(est.config.intervalo_ms());
        if est.paginas.srv_pendente {
            est.paginas.srv_recarregar = true;
        } else {
            est.paginas.srv_pendente = true;
            if !est.paginas.srv_worker.pedir(()) {
                est.paginas.srv_pendente = false;
            }
        }
    }
    sucesso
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

#[cfg(test)]
mod test {
    use super::{aplicar_resposta_controle, despachar_controle_servico};
    use crate::trabalhadores::Trabalhador;
    use gt_core::configuracao::Configuracao;
    use gt_core::idioma::Idioma;
    use std::sync::mpsc;
    use std::time::Duration;

    // Despacho marca pendente, envia ao trabalhador e evita pedido duplicado.
    #[test]
    fn despacha_controle_sem_esperar_resposta() {
        let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
        let mut est = estado.borrow_mut();
        let (tx, rx) = mpsc::channel::<(String, String)>();
        est.paginas.srv_controle_worker = Trabalhador::novo(
            || (),
            move |_, pedido: (String, String)| {
                let _ = tx.send(pedido);
                true
            },
        );
        assert!(despachar_controle_servico(
            &mut est,
            "servico-teste".to_string(),
            "iniciar".to_string()
        ));
        assert_eq!(
            est.paginas.srv_controle_pendente,
            Some(("servico-teste".to_string(), "iniciar".to_string()))
        );
        assert!(!despachar_controle_servico(
            &mut est,
            "servico-teste".to_string(),
            "parar".to_string()
        ));
        assert_eq!(
            est.paginas.srv_controle_pendente,
            Some(("servico-teste".to_string(), "iniciar".to_string()))
        );
        let pedido = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("pedido recebido pelo trabalhador");
        assert_eq!(
            pedido,
            ("servico-teste".to_string(), "iniciar".to_string())
        );
    }

    // A resposta de sucesso limpa a pendencia e pede a lista de servicos de novo.
    #[test]
    fn resposta_do_controle_limpa_pendente_e_recarrega_lista() {
        let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
        let mut est = estado.borrow_mut();
        let (tx, rx) = mpsc::channel::<()>();
        est.paginas.srv_worker = Trabalhador::novo(
            || (),
            move |_, _: ()| {
                let _ = tx.send(());
                Vec::new()
            },
        );
        est.paginas.srv_controle_pendente =
            Some(("servico-teste".to_string(), "parar".to_string()));
        assert!(aplicar_resposta_controle(&mut est, true));
        assert!(est.paginas.srv_controle_pendente.is_none());
        assert!(est.paginas.srv_pendente);
        assert!(!est.paginas.srv_recarregar);
        rx.recv_timeout(Duration::from_secs(2))
            .expect("pedido de lista de servicos");
    }

    // A resposta de falha limpa a pendencia sem pedir a lista.
    #[test]
    fn resposta_de_falha_limpa_pendente_sem_recarregar() {
        let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
        let mut est = estado.borrow_mut();
        est.paginas.srv_controle_pendente =
            Some(("servico-teste".to_string(), "parar".to_string()));
        assert!(!aplicar_resposta_controle(&mut est, false));
        assert!(est.paginas.srv_controle_pendente.is_none());
        assert!(!est.paginas.srv_pendente);
        assert!(!est.paginas.srv_recarregar);
    }
}
