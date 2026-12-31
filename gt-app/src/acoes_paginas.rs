//! Execucao das acoes de pagina disparadas por menus, botoes e dialogos.

use std::path::Path;
use std::sync::atomic::AtomicU32;
use std::sync::Arc;

use gt_platform::acoes::{self, ClassePrioridade};
use gt_platform::acoes_shell;
use gt_core::idioma::{self, acoes as textos_acoes, base, dominio};
use slint::ComponentHandle;

use crate::dialogos::{self, nome_processo, processo_por_pid};
use crate::estado::EstadoApp;
use crate::estado_paginas::{AcaoPendente, PedidoAtualizacao, StatusAtualizacao};
use crate::idioma_app;
use crate::menus::nome_do_pid;
use crate::modelos_listas;
use crate::{Dados, MainWindow};

/// Pede uma amostra nova na proxima rodada, mesmo com a janela ativa.
fn pedir_nova_amostra(est: &mut EstadoApp) {
    est.forcar = true;
}

/// Abre os detalhes do processo na pagina Detalhes, como o duplo clique.
fn ver_detalhes(ui: &MainWindow, est: &mut EstadoApp, pid: u32) {
    est.paginas.selecionado_pid = pid;
    est.paginas.det_pid = 0;
    est.paginas.det_ultimo = None;
    est.pagina = 6;
    if ui.get_pausado() {
        ui.set_pausado(false);
        est.pausado = false;
    }
    ui.set_pagina_atual(6);
    let dados = ui.global::<Dados>();
    dados.set_processo_selecionado(pid as i32);
    dados.set_detalhe_selecionado(pid as i32);
    modelos_listas::definir_detalhes(ui, est);
}

/// Finaliza pedindo confirmacao quando o C# pedia.
fn finalizar(ui: &MainWindow, est: &mut EstadoApp, pid: u32, arvore: bool, perguntar: bool) {
    let Some(item) = processo_por_pid(est, pid) else {
        return;
    };
    let descendentes = acoes::obter_descendentes(&est.paginas.proc_ultima, pid);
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
            AcaoPendente::FinalizarConfirmado(pid, arvore),
        );
        return;
    }
    finalizar_agora(est, pid, arvore);
}

/// Finaliza sem perguntar e pede uma amostra nova.
fn finalizar_agora(est: &mut EstadoApp, pid: u32, arvore: bool) {
    if pid > 4 {
        acoes::finalizar(pid, arvore);
    }
    pedir_nova_amostra(est);
}

/// Alterna o modo de eficiencia, perguntando antes quando a config pede.
fn eficiencia(ui: &MainWindow, est: &mut EstadoApp, pid: u32) {
    let Some(item) = processo_por_pid(est, pid) else {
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
            AcaoPendente::EficienciaConfirmada(pid),
        );
        return;
    }
    eficiencia_agora(est, pid);
}

/// Alterna o modo de eficiencia sem perguntar.
fn eficiencia_agora(est: &mut EstadoApp, pid: u32) {
    let Some(item) = processo_por_pid(est, pid) else {
        return;
    };
    if acoes::alternar_modo_eficiencia(&item) {
        pedir_nova_amostra(est);
    }
}

/// Define a prioridade, confirmando antes somente no tempo real.
fn prioridade(
    ui: &MainWindow,
    est: &mut EstadoApp,
    pid: u32,
    classe: ClassePrioridade,
) {
    if matches!(classe, ClassePrioridade::TempoReal) {
        let nome = nome_do_pid(est, pid);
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
            AcaoPendente::PrioridadeConfirmada(pid, classe),
        );
        return;
    }
    prioridade_agora(est, pid, classe);
}

/// Define a prioridade sem perguntar.
fn prioridade_agora(est: &mut EstadoApp, pid: u32, classe: ClassePrioridade) {
    if acoes::definir_prioridade(pid, classe) {
        pedir_nova_amostra(est);
    }
}

/// Cria o despejo de memoria e avisa onde ele foi salvo.
fn despejo(ui: &MainWindow, est: &mut EstadoApp, pid: u32) {
    let Some(item) = processo_por_pid(est, pid) else {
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
        AcaoPendente::VerDetalhes(pid) => ver_detalhes(ui, est, pid),
        AcaoPendente::AlternarPara(pid) => {
            if let Some(item) = processo_por_pid(est, pid) {
                if let Some(janela) = item.janela_principal {
                    acoes_shell::alternar_para(janela);
                }
            }
        }
        AcaoPendente::Finalizar(pid, arvore, perguntar) => {
            finalizar(ui, est, pid, arvore, perguntar)
        }
        AcaoPendente::FinalizarConfirmado(pid, arvore) => finalizar_agora(est, pid, arvore),
        AcaoPendente::Eficiencia(pid) => eficiencia(ui, est, pid),
        AcaoPendente::EficienciaConfirmada(pid) => eficiencia_agora(est, pid),
        AcaoPendente::Prioridade(pid, classe) => prioridade(ui, est, pid, classe),
        AcaoPendente::PrioridadeConfirmada(pid, classe) => prioridade_agora(est, pid, classe),
        AcaoPendente::AbrirAfinidade(pid) => dialogos::abrir_afinidade(ui, est, pid),
        AcaoPendente::Depurar(pid) => {
            if !acoes_shell::depurar(pid) {
                let idioma = est.idioma;
                dialogos::abrir_aviso(
                    ui,
                    est,
                    idioma::texto(idioma, base::ACAO_DEPURAR),
                    idioma::texto(idioma, textos_acoes::ACAO_DEPURAR_ERRO),
                );
            }
        }
        AcaoPendente::Despejo(pid) => despejo(ui, est, pid),
        AcaoPendente::AbrirLocal(pid) => {
            if let Some(item) = processo_por_pid(est, pid) {
                acoes_shell::abrir_local_do_arquivo(&item.caminho);
            }
        }
        AcaoPendente::Propriedades(pid) => {
            if let Some(item) = processo_por_pid(est, pid) {
                acoes_shell::abrir_propriedades(&item.caminho);
            }
        }
        AcaoPendente::Pesquisar(pid) => {
            if let Some(item) = processo_por_pid(est, pid) {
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
        AcaoPendente::IniAlternar(indice) => crate::acoes_sistema::inicializacao_alternar(ui, est, indice),
        AcaoPendente::IniPropriedades(indice) => {
            if let Some(item) = crate::modelos_selecao::item_inicializacao_at(est, indice) {
                if !item.caminho.trim().is_empty() && Path::new(&item.caminho).exists() {
                    acoes_shell::abrir_propriedades(&item.caminho);
                }
            }
        }
        AcaoPendente::IniAbrirLocal(indice) => {
            if let Some(item) = crate::modelos_selecao::item_inicializacao_at(est, indice) {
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
        AcaoPendente::UsuarioDesconectar(indice) => crate::acoes_sistema::usuario_acao(ui, est, indice, true),
        AcaoPendente::UsuarioLogoff(indice) => crate::acoes_sistema::usuario_acao(ui, est, indice, false),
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
    let pid = est.paginas.selecionado_pid;
    let processo_hab = pid > 4 && processo_por_pid(est, pid).is_some();
    dados.set_acao_finalizar_hab(processo_hab);
    dados.set_acao_eficiencia_hab(processo_hab);
    let ini = crate::modelos_selecao::item_inicializacao_at(est, est.paginas.inicializacao_selecionada);
    dados.set_acao_hab_inicio_hab(ini.as_ref().map(|i| !i.habilitado).unwrap_or(false));
    dados.set_acao_desab_inicio_hab(ini.as_ref().map(|i| i.habilitado).unwrap_or(false));
    dados.set_acao_prop_inicio_hab(
        ini.as_ref()
            .map(|i| !i.caminho.trim().is_empty() && Path::new(&i.caminho).exists())
            .unwrap_or(false),
    );
    let usuario = crate::modelos_selecao::usuario_at(est, est.paginas.usuario_selecionado);
    dados.set_acao_desconectar_hab(
        usuario
            .as_ref()
            .map(|u| !u.atual && u.estado_codigo == 0)
            .unwrap_or(false),
    );
    dados.set_acao_logoff_hab(usuario.is_some());
    let servico = crate::modelos_selecao::servico_at(est, est.paginas.servico_selecionado);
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
            let pid = est.paginas.selecionado_pid;
            executar_acao(ui, est, AcaoPendente::Finalizar(pid, false, true));
        }
        "eficiencia" => {
            let pid = est.paginas.selecionado_pid;
            executar_acao(ui, est, AcaoPendente::Eficiencia(pid));
        }
        "inicio-habilitar" | "inicio-desabilitar" => {
            let indice = est.paginas.inicializacao_selecionada;
            executar_acao(ui, est, AcaoPendente::IniAlternar(indice));
        }
        "inicio-propriedades" => {
            let indice = est.paginas.inicializacao_selecionada;
            executar_acao(ui, est, AcaoPendente::IniPropriedades(indice));
        }
        "desconectar" => {
            let indice = est.paginas.usuario_selecionado;
            executar_acao(ui, est, AcaoPendente::UsuarioDesconectar(indice));
        }
        "logoff" => {
            let indice = est.paginas.usuario_selecionado;
            executar_acao(ui, est, AcaoPendente::UsuarioLogoff(indice));
        }
        "servico-iniciar" | "servico-parar" | "servico-reiniciar" => {
            let indice = est.paginas.servico_selecionado;
            if let Some(servico) = crate::modelos_selecao::servico_at(est, indice) {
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
