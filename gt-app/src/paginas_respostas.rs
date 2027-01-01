//! Respostas dos trabalhadores e reconstrucao dos modelos visiveis.

use std::time::Instant;

use gt_core::idioma;
use gt_platform::diagnostico;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::estado_paginas::{EtapaProc, RespostaProcessos};
use crate::modelos_desempenho;
use crate::modelos_desempenho_cartoes;
use crate::modelos_listas;
use crate::modelos_temperaturas;
use crate::{Dados, MainWindow};

/// Limpa pendencias de trabalhadores que encerraram por erro.
pub(crate) fn limpar_pendencias_mortas(est: &mut EstadoApp) {
    let mut registrados: Vec<&str> = Vec::new();
    let p = &mut est.paginas;
    if p.proc_pendente && !p.proc_worker.vivo() {
        p.proc_pendente = false;
        registrados.push("Processos");
    }
    if p.des_pendente && !p.des_worker.vivo() {
        p.des_pendente = false;
        registrados.push("Desempenho");
    }
    if p.sen_pendente && !p.sen_worker.vivo() {
        p.sen_pendente = false;
        registrados.push("Sensores");
    }
    if p.hist_pendente && !p.hist_worker.vivo() {
        p.hist_pendente = false;
        registrados.push("Historico");
    }
    if p.ini_pendente && !p.ini_worker.vivo() {
        p.ini_pendente = false;
        p.ini_recarregar = false;
        registrados.push("Inicializacao");
    }
    if p.srv_pendente && !p.srv_worker.vivo() {
        p.srv_pendente = false;
        p.srv_recarregar = false;
        registrados.push("Servicos");
    }
    if p.srv_controle_pendente.is_some() && !p.srv_controle_worker.vivo() {
        p.srv_controle_pendente = None;
        registrados.push("Servicos");
    }
    if p.ses_pendente && !p.ses_worker.vivo() {
        p.ses_pendente = false;
        p.ses_recarregar = false;
        registrados.push("Sessoes");
    }
    if p.det_pendente && !p.det_worker.vivo() {
        p.det_pendente = false;
        p.det_identidade = None;
        registrados.push("Detalhes");
    }
    for contexto in registrados {
        diagnostico::registrar(contexto, "O trabalhador em segundo plano encerrou inesperadamente.");
    }
}

/// Aplica a resposta do trabalhador de processos na tela atual.
pub(crate) fn receber_processos(ui: &MainWindow, est: &mut EstadoApp) {
    let etapa_antes = est.paginas.proc_etapa;
    let mut recebeu = false;
    while let Some(resposta) = est.paginas.proc_worker.tentar_receber() {
        if let RespostaProcessos::Amostra(itens, totais) = resposta {
            est.paginas.proc_pendente = false;
            est.paginas.proc_ultima = itens;
            est.paginas.proc_totais = totais;
            recebeu = true;
        }
    }
    if !recebeu {
        return;
    }
    if etapa_antes == EtapaProc::RapidaPendente {
        est.paginas.proc_etapa = EtapaProc::Enriquecendo;
        crate::marcas::marcar("primeira_rapida_aplicada");
        if est.ativa && !est.pausado {
            let agora = Instant::now();
            crate::precarga::pedir_processos(est, agora, true, false, false);
        }
    } else if etapa_antes == EtapaProc::Enriquecendo {
        est.paginas.proc_etapa = EtapaProc::Completa;
        crate::marcas::marcar("complemento_aplicado");
    }
    match est.pagina {
        0 => modelos_listas::definir_processos(ui, est),
        5 => modelos_listas::definir_usuarios(ui, est),
        6 => modelos_listas::definir_detalhes(ui, est),
        _ => {}
    }
}

/// Aplica a resposta do trabalhador de desempenho e registra a amostra.
pub(crate) fn receber_desempenho(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some((leitura, info)) = est.paginas.des_worker.tentar_receber() {
        est.paginas.des_pendente = false;
        est.paginas.des_ultima = Some(leitura);
        est.paginas.des_info = Some(info);
        modelos_desempenho::registrar_amostra(est);
        recebeu = true;
    }
    if recebeu {
        crate::idioma_app::atualizar_dica_bandeja(est);
    }
    if recebeu && est.pagina == 1 {
        modelos_desempenho_cartoes::definir_desempenho(ui, est);
    }
}

/// Aplica a resposta do trabalhador de sensores na tela atual.
pub(crate) fn receber_sensores(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(leitura) = est.paginas.sen_worker.tentar_receber() {
        est.paginas.sen_pendente = false;
        est.paginas.sen_completa = !est.paginas.sen_restrita;
        est.paginas.sen_ultima = Some(leitura);
        recebeu = true;
    }
    if recebeu {
        crate::idioma_app::atualizar_dica_bandeja(est);
        crate::idioma_app::verificar_alerta_bandeja(est);
        match est.pagina {
            2 => modelos_temperaturas::definir_temperaturas(ui, est),
            1 => modelos_desempenho_cartoes::definir_desempenho(ui, est),
            _ => {}
        }
        if est.pagina == 2
            && !est.paginas.pawn_perguntado
            && !est.paginas.pawn_pendente
            && ui.global::<Dados>().get_dialogo_tipo().is_empty()
        {
            est.paginas.pawn_perguntado = true;
            crate::dialogos::perguntar_pawnio(ui, est);
        }
    }
}

/// Aplica o resultado da instalacao do PawnIO e pede nova leitura.
pub(crate) fn receber_pawnio(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.pawn_worker.tentar_receber() {
        est.paginas.pawn_pendente = false;
        match resultado {
            Ok(codigo) => {
                let instalado = est
                    .paginas
                    .sen_ultima
                    .as_ref()
                    .map(|leitura| leitura.pawnio_instalado)
                    .unwrap_or(false);
                if codigo != 0 && !instalado {
                    let mensagem = idioma::texto(
                        est.idioma,
                        gt_core::idioma::erros::ERRO_PAWNIO_INSTALACAO_INESPERADA,
                    );
                    crate::dialogos::abrir_aviso(ui, est, "PawnIO", mensagem);
                }
            }
            Err(erro) => {
                diagnostico::registrar("PawnIO.Instalar", &erro.to_string());
                let mensagem = erro.mensagem(est.idioma);
                crate::dialogos::abrir_aviso(ui, est, "PawnIO", &mensagem);
            }
        }
        agendar_recarga_sensores(est, Instant::now());
    }
}

/// Agenda a reabertura dos drivers para a proxima leitura, mesmo se houver uma em andamento.
fn agendar_recarga_sensores(est: &mut EstadoApp, agora: Instant) {
    est.paginas.sen_recarregar = true;
    est.paginas.sen_restrita = false;
    est.paginas.sen_proxima = agora;
}

/// Aplica a resposta do trabalhador de histórico SRUM.
pub(crate) fn receber_historico(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.hist_worker.tentar_receber() {
        est.paginas.hist_pendente = false;
        est.paginas.hist_carregado = true;
        match resultado {
            Ok(leitura) => {
                est.paginas.hist_erro = None;
                est.paginas.hist_ultima = Some(leitura);
            }
            Err(erro) => {
                diagnostico::registrar("Historico", &erro.to_string());
                est.paginas.hist_erro = Some(erro);
                est.paginas.hist_ultima = None;
            }
        }
        if est.pagina == 3 {
            modelos_listas::definir_historico(ui, est);
        }
    }
}

/// Aplica a resposta do trabalhador de inicialização.
pub(crate) fn receber_inicializacao(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(itens) = est.paginas.ini_worker.tentar_receber() {
        est.paginas.ini_pendente = false;
        if est.paginas.ini_recarregar {
            est.paginas.ini_recarregar = false;
            est.paginas.ini_carregada = false;
            est.paginas.ini_pendente = true;
            if !est.paginas.ini_worker.pedir(()) {
                est.paginas.ini_pendente = false;
            }
            continue;
        }
        est.paginas.ini_ultima = itens;
        est.paginas.ini_carregada = true;
        if est.pagina == 4 {
            modelos_listas::definir_inicializacao(ui, est);
        }
    }
}

/// Aplica a resposta do trabalhador de serviços.
pub(crate) fn receber_servicos(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(itens) = est.paginas.srv_worker.tentar_receber() {
        est.paginas.srv_pendente = false;
        if est.paginas.srv_recarregar {
            est.paginas.srv_recarregar = false;
            est.paginas.srv_pendente = true;
            if !est.paginas.srv_worker.pedir(()) {
                est.paginas.srv_pendente = false;
            }
            continue;
        }
        est.paginas.srv_ultima = itens;
        est.paginas.srv_carregada = true;
        recebeu = true;
    }
    if recebeu && est.pagina == 7 {
        modelos_listas::definir_servicos(ui, est);
    }
}

/// Aplica a resposta do controle de servico e mostra o aviso em falha.
pub(crate) fn receber_controle_servico(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(sucesso) = est.paginas.srv_controle_worker.tentar_receber() {
        if !crate::acoes_sistema::aplicar_resposta_controle(est, sucesso) {
            let idioma = est.idioma;
            crate::dialogos::abrir_aviso(
                ui,
                est,
                idioma::texto(idioma, gt_core::idioma::base::PAGINA_SERVICOS),
                idioma::texto(idioma, gt_core::idioma::acoes::ACAO_SERVICO_ERRO_CONTROLAR),
            );
        }
    }
}

/// Aplica a resposta do trabalhador de sessões na página Usuários.
pub(crate) fn receber_sessoes(ui: &MainWindow, est: &mut EstadoApp) {
    let mut recebeu = false;
    while let Some(itens) = est.paginas.ses_worker.tentar_receber() {
        est.paginas.ses_pendente = false;
        if est.paginas.ses_recarregar {
            est.paginas.ses_recarregar = false;
            est.paginas.ses_pendente = true;
            if !est.paginas.ses_worker.pedir(est.config.mostrar_nome_completo_da_conta) {
                est.paginas.ses_pendente = false;
            }
            continue;
        }
        est.paginas.ses_ultima = itens;
        est.paginas.ses_carregada = true;
        recebeu = true;
    }
    if recebeu && est.pagina == 5 {
        modelos_listas::definir_usuarios(ui, est);
    }
}

/// Aplica a resposta do trabalhador de detalhes do processo escolhido.
pub(crate) fn receber_detalhes(ui: &MainWindow, est: &mut EstadoApp) {
    while let Some(resultado) = est.paginas.det_worker.tentar_receber() {
        est.paginas.det_pendente = false;
        if let Some(detalhe) = &resultado {
            if est.paginas.selecionado.is_some_and(|identidade| {
                identidade.pid == detalhe.pid
                    && identidade.inicio_ticks == detalhe.inicio_ticks
            }) {
                est.paginas.det_ultimo = Some(detalhe.clone());
            }
        } else if est.paginas.det_identidade == est.paginas.selecionado {
            est.paginas.det_ultimo = None;
        }
        if est.pagina == 6 {
            modelos_listas::definir_detalhes(ui, est);
        }
    }
}

/// Reconstroi os modelos visiveis depois de mudar a busca.
pub fn ao_buscar(ui: &MainWindow, est: &mut EstadoApp) {
    match est.pagina {
        0 => modelos_listas::definir_processos(ui, est),
        3 => modelos_listas::definir_historico(ui, est),
        4 => modelos_listas::definir_inicializacao(ui, est),
        5 => modelos_listas::definir_usuarios(ui, est),
        6 => modelos_listas::definir_detalhes(ui, est),
        7 => modelos_listas::definir_servicos(ui, est),
        _ => {}
    }
}

#[cfg(test)]
mod test {
    use super::agendar_recarga_sensores;
    use gt_core::configuracao::Configuracao;
    use gt_core::idioma::Idioma;
    use std::time::Instant;

    // O resultado do PawnIO agenda a recarga mesmo com uma leitura ja pendente.
    #[test]
    fn instalar_pawnio_agenda_recarga_mesmo_com_leitura_pendente() {
        let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
        let mut est = estado.borrow_mut();
        est.paginas.sen_pendente = true;
        let agora = Instant::now();
        agendar_recarga_sensores(&mut est, agora);
        assert!(est.paginas.sen_recarregar);
        assert!(!est.paginas.sen_restrita);
        assert_eq!(est.paginas.sen_proxima, agora);
    }
}
