//! Execucao das acoes de pagina disparadas por menus, botoes e dialogos.

use std::path::Path;
use std::sync::atomic::AtomicU32;
use std::sync::Arc;

use gt_core::idioma::{self, acoes as textos_acoes, base};
use gt_platform::acoes;
use gt_platform::acoes_shell;
use slint::ComponentHandle;

use crate::acoes_processos::{
    despejo, eficiencia, eficiencia_agora, finalizar, finalizar_agora, prioridade,
    prioridade_agora, processo_atual, ver_detalhes,
};
use crate::dialogos;
use crate::estado::EstadoApp;
use crate::estado_paginas::{AcaoPendente, PedidoAtualizacao, StatusAtualizacao};
use crate::idioma_app;
use crate::modelos_listas;
use crate::modelos_selecao;
use crate::{Dados, MainWindow};

/// Inicia o download da atualizacao ja confirmada.
fn iniciar_download(ui: &MainWindow, est: &mut EstadoApp) {
    if est.paginas.atual_baixando {
        return;
    }
    let Some(info) = est.paginas.atual_info.clone() else {
        return;
    };
    let progresso = Arc::new(AtomicU32::new(0));
    est.paginas.atual_baixando = true;
    est.paginas.atual_progresso = Some(Arc::clone(&progresso));
    let dados = ui.global::<Dados>();
    dados.set_atualizacao_baixando(true);
    est.paginas.atualizacao_status = StatusAtualizacao::Baixando {
        versao: info.versao.clone(),
        porcentagem: 0,
    };
    idioma_app::aplicar_status(&dados, est.idioma, &est.paginas.atualizacao_status);
    est.paginas
        .atual_worker
        .pedir(PedidoAtualizacao::Baixar { info, progresso });
}

/// Executa a acao guardada de um menu, botao ou confirmacao.
pub fn executar_acao(ui: &MainWindow, est: &mut EstadoApp, acao: AcaoPendente) {
    match acao {
        AcaoPendente::Nenhuma => {}
        AcaoPendente::VerDetalhes(identidade) => ver_detalhes(ui, est, identidade),
        AcaoPendente::AlternarPara(identidade) => {
            if let Some(item) = processo_atual(est, identidade) {
                if let Some(janela) = item.janela_principal {
                    acoes_shell::alternar_para(janela);
                }
            }
        }
        AcaoPendente::Finalizar(identidade, arvore, perguntar) => {
            finalizar(ui, est, identidade, arvore, perguntar)
        }
        AcaoPendente::FinalizarConfirmado(identidade, arvore) => {
            finalizar_agora(est, identidade, arvore)
        }
        AcaoPendente::Eficiencia(identidade) => eficiencia(ui, est, identidade),
        AcaoPendente::EficienciaConfirmada(identidade) => eficiencia_agora(est, identidade),
        AcaoPendente::Prioridade(identidade, classe) => {
            prioridade(ui, est, identidade, classe)
        }
        AcaoPendente::PrioridadeConfirmada(identidade, classe) => {
            prioridade_agora(est, identidade, classe)
        }
        AcaoPendente::AbrirAfinidade(identidade) => {
            dialogos::abrir_afinidade(ui, est, identidade)
        }
        AcaoPendente::Depurar(identidade) => {
            if !acoes::depurar_processo(&identidade) {
                let idioma = est.idioma;
                dialogos::abrir_aviso(
                    ui,
                    est,
                    idioma::texto(idioma, base::ACAO_DEPURAR),
                    idioma::texto(idioma, textos_acoes::ACAO_DEPURAR_ERRO),
                );
            }
        }
        AcaoPendente::Despejo(identidade) => despejo(ui, est, identidade),
        AcaoPendente::AbrirLocal(identidade) => {
            if let Some(item) = processo_atual(est, identidade) {
                acoes_shell::abrir_local_do_arquivo(&item.caminho);
            }
        }
        AcaoPendente::Propriedades(identidade) => {
            if let Some(item) = processo_atual(est, identidade) {
                acoes_shell::abrir_propriedades(&item.caminho);
            }
        }
        AcaoPendente::Pesquisar(identidade) => {
            if let Some(item) = processo_atual(est, identidade) {
                acoes_shell::pesquisar_online(&item);
            }
        }
        AcaoPendente::GpuMemoria(valor) => {
            est.paginas.mostrar_gpu_memoria = valor;
            ui.global::<Dados>().set_mostrar_gpu_memoria(valor);
            modelos_listas::definir_processos(ui, est);
        }
        AcaoPendente::GpuMotor(valor) => {
            est.paginas.mostrar_gpu_motor = valor;
            ui.global::<Dados>().set_mostrar_gpu_motor(valor);
            modelos_listas::definir_processos(ui, est);
        }
        AcaoPendente::SelecionarColunas => dialogos::abrir_colunas(ui, est),
        AcaoPendente::IniAlternar(chave) => {
            crate::acoes_sistema::inicializacao_alternar(ui, est, &chave)
        }
        AcaoPendente::IniPropriedades(chave) => {
            if let Some(item) =
                crate::modelos_selecao::item_inicializacao_por_chave(est, &chave)
            {
                if !item.caminho.trim().is_empty() && Path::new(&item.caminho).exists() {
                    acoes_shell::abrir_propriedades(&item.caminho);
                }
            }
        }
        AcaoPendente::IniAbrirLocal(chave) => {
            if let Some(item) =
                crate::modelos_selecao::item_inicializacao_por_chave(est, &chave)
            {
                if !item.caminho.trim().is_empty() && Path::new(&item.caminho).exists() {
                    acoes_shell::abrir_local_do_arquivo(&item.caminho);
                }
            }
        }
        AcaoPendente::ServicoControlar(exibicao, nome, nome_acao) => {
            crate::acoes_sistema::servico_controlar(ui, est, exibicao, nome, nome_acao)
        }
        AcaoPendente::ServicoControlarConfirmado(nome, nome_acao) => {
            crate::acoes_sistema::servico_controlar_agora(ui, est, nome, nome_acao)
        }
        AcaoPendente::UsuarioDesconectar(id) => {
            crate::acoes_sistema::usuario_acao(ui, est, id, true)
        }
        AcaoPendente::UsuarioLogoff(id) => {
            crate::acoes_sistema::usuario_acao(ui, est, id, false)
        }
        AcaoPendente::UsuarioConfirmado(sessao_id, usuario, desconectar) => {
            crate::acoes_sistema::usuario_confirmado(ui, est, sessao_id, usuario, desconectar)
        }
        AcaoPendente::BaixarAtualizacao => iniciar_download(ui, est),
        AcaoPendente::InstalarPawnio => {
            if !est.paginas.pawn_pendente {
                est.paginas.pawn_pendente = true;
                est.paginas.pawn_worker.pedir(());
            }
        }
        AcaoPendente::AbrirServicosMsc => {
            acoes_shell::abrir_programa_sistema("services.msc");
        }
        AcaoPendente::AbrirGerenciarContas => {
            acoes_shell::abrir_programa_sistema("netplwiz.exe");
        }
    }
}

/// Atualiza a habilitacao dos botoes de acao do cabecalho.
pub fn atualizar_botoes(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let processo_hab = modelos_selecao::processo_por_identidade(est, est.paginas.selecionado)
        .is_some_and(|item| item.pid > 4 && item.inicio_ticks != 0);
    dados.set_acao_finalizar_hab(processo_hab);
    dados.set_acao_eficiencia_hab(processo_hab);
    let ini = crate::modelos_selecao::item_inicializacao_selecionado(est);
    dados.set_acao_hab_inicio_hab(ini.as_ref().map(|i| !i.habilitado).unwrap_or(false));
    dados.set_acao_desab_inicio_hab(ini.as_ref().map(|i| i.habilitado).unwrap_or(false));
    dados.set_acao_prop_inicio_hab(
        ini.as_ref()
            .map(|i| !i.caminho.trim().is_empty() && Path::new(&i.caminho).exists())
            .unwrap_or(false),
    );
    let usuario = crate::modelos_selecao::usuario_selecionado(est);
    dados.set_acao_desconectar_hab(
        usuario
            .as_ref()
            .map(|u| !u.atual && u.estado_codigo == 0)
            .unwrap_or(false),
    );
    dados.set_acao_logoff_hab(usuario.is_some());
    let servico = crate::modelos_selecao::servico_selecionado(est);
    dados.set_acao_iniciar_srv_hab(servico.as_ref().map(|s| !s.em_execucao).unwrap_or(false));
    dados.set_acao_parar_srv_hab(servico.as_ref().map(|s| s.em_execucao).unwrap_or(false));
    dados.set_acao_reiniciar_srv_hab(
        servico.as_ref().map(|s| s.em_execucao).unwrap_or(false),
    );
}

/// Despacha o clique de um botao de acao do cabecalho pelo nome.
pub fn acao_cabecalho(ui: &MainWindow, est: &mut EstadoApp, nome: &str) {
    match nome {
        "finalizar" => {
            let Some(identidade) = est.paginas.selecionado else {
                return;
            };
            executar_acao(ui, est, AcaoPendente::Finalizar(identidade, false, true));
        }
        "eficiencia" => {
            let Some(identidade) = est.paginas.selecionado else {
                return;
            };
            executar_acao(ui, est, AcaoPendente::Eficiencia(identidade));
        }
        "inicio-habilitar" | "inicio-desabilitar" => {
            let Some(chave) = est.paginas.inicializacao_selecionada.clone() else {
                return;
            };
            executar_acao(ui, est, AcaoPendente::IniAlternar(chave));
        }
        "inicio-propriedades" => {
            let Some(chave) = est.paginas.inicializacao_selecionada.clone() else {
                return;
            };
            executar_acao(ui, est, AcaoPendente::IniPropriedades(chave));
        }
        "desconectar" => {
            let Some(id) = est.paginas.usuario_selecionado else {
                return;
            };
            executar_acao(ui, est, AcaoPendente::UsuarioDesconectar(id));
        }
        "logoff" => {
            let Some(id) = est.paginas.usuario_selecionado else {
                return;
            };
            executar_acao(ui, est, AcaoPendente::UsuarioLogoff(id));
        }
        "servico-iniciar" | "servico-parar" | "servico-reiniciar" => {
            if let Some(servico) = crate::modelos_selecao::servico_selecionado(est) {
                let exibicao = if servico.nome_exibicao.is_empty() {
                    servico.nome.clone()
                } else {
                    servico.nome_exibicao.clone()
                };
                let acao = nome.trim_start_matches("servico-").to_string();
                executar_acao(
                    ui,
                    est,
                    AcaoPendente::ServicoControlar(exibicao, servico.nome.clone(), acao),
                );
            }
        }
        _ => {}
    }
}
