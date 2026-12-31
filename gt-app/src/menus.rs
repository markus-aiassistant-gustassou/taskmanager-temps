//! Montagem dos menus de contexto das paginas de listas.

use std::path::Path;

use gt_core::idioma::{self, base};
use gt_platform::acoes::{self, ClassePrioridade};
use slint::{ComponentHandle, SharedString};

use crate::dialogos::{abrir_menu, nome_processo, processo_por_pid};
use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::modelos_listas;
use crate::{Dados, LinhaMenu, MainWindow};

/// Converte um texto comum em texto compartilhado da interface.
fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Acumula itens e acoes correspondentes do menu sendo montado.
struct Montador {
    itens: Vec<LinhaMenu>,
    acoes: Vec<AcaoPendente>,
}

/// Linha de menu simples, habilitada ou nao.
fn linha(rotulo: &str, habilitado: bool, acao: AcaoPendente) -> (LinhaMenu, AcaoPendente) {
    (
        LinhaMenu {
            rotulo: texto(rotulo.to_string()),
            habilitado,
            separador: false,
            marcado: false,
        },
        acao,
    )
}

/// Linha de menu marcavel, com a marca atual.
fn linha_marcada(
    rotulo: &str,
    habilitado: bool,
    marcado: bool,
    acao: AcaoPendente,
) -> (LinhaMenu, AcaoPendente) {
    (
        LinhaMenu {
            rotulo: texto(rotulo.to_string()),
            habilitado,
            separador: false,
            marcado,
        },
        acao,
    )
}

/// Separador horizontal do menu.
fn separador() -> (LinhaMenu, AcaoPendente) {
    (
        LinhaMenu {
            rotulo: texto(""),
            habilitado: false,
            separador: true,
            marcado: false,
        },
        AcaoPendente::Nenhuma,
    )
}

impl Montador {
    /// Comeca um menu vazio.
    fn novo() -> Self {
        Self {
            itens: Vec::new(),
            acoes: Vec::new(),
        }
    }

    /// Acrescenta um par item e acao.
    fn empurrar(&mut self, par: (LinhaMenu, AcaoPendente)) {
        self.itens.push(par.0);
        self.acoes.push(par.1);
    }
}

/// Menu da pagina Processos para a linha clicada.
fn montar_processo(est: &EstadoApp, pid: u32) -> Montador {
    let mut menu = Montador::novo();
    let idioma = est.idioma;
    let Some(item) = processo_por_pid(est, pid) else {
        return menu;
    };
    let editavel = pid > 4;
    let com_caminho = !item.caminho.trim().is_empty();
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_VER_DETALHES),
        true,
        AcaoPendente::VerDetalhes(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ALTERNAR_PARA),
        item.janela_principal.unwrap_or(0) != 0,
        AcaoPendente::AlternarPara(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
        editavel,
        AcaoPendente::Finalizar(pid, false, true),
    ));
    menu.empurrar(separador());
    menu.empurrar(linha_marcada(
        idioma::texto(idioma, base::COLUNA_MEMORIA_GPU),
        true,
        est.paginas.mostrar_gpu_memoria,
        AcaoPendente::GpuMemoria(!est.paginas.mostrar_gpu_memoria),
    ));
    menu.empurrar(linha_marcada(
        idioma::texto(idioma, base::COLUNA_MOTOR_GPU),
        true,
        est.paginas.mostrar_gpu_motor,
        AcaoPendente::GpuMotor(!est.paginas.mostrar_gpu_motor),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_SELECIONAR_COLUNAS),
        true,
        AcaoPendente::SelecionarColunas,
    ));
    menu.empurrar(separador());
    menu.empurrar(linha_marcada(
        idioma::texto(idioma, base::ACAO_MODO_EFICIENCIA),
        editavel,
        item.modo_eficiencia,
        AcaoPendente::Eficiencia(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_DEPURAR),
        editavel,
        AcaoPendente::Depurar(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_CRIAR_DESPEJO),
        editavel,
        AcaoPendente::Despejo(pid),
    ));
    menu.empurrar(separador());
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_IR_DETALHES),
        true,
        AcaoPendente::VerDetalhes(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ABRIR_LOCAL),
        com_caminho,
        AcaoPendente::AbrirLocal(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PESQUISAR_ONLINE),
        true,
        AcaoPendente::Pesquisar(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PROPRIEDADES),
        com_caminho,
        AcaoPendente::Propriedades(pid),
    ));
    menu
}

/// Menu da pagina Detalhes para a linha clicada.
fn montar_detalhe(est: &EstadoApp, pid: u32) -> Montador {
    let mut menu = Montador::novo();
    let idioma = est.idioma;
    let Some(item) = processo_por_pid(est, pid) else {
        return menu;
    };
    let editavel = pid > 4;
    let com_caminho = !item.caminho.trim().is_empty();
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_VER_DETALHES),
        true,
        AcaoPendente::VerDetalhes(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
        editavel,
        AcaoPendente::Finalizar(pid, false, false),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_FINALIZAR_ARVORE),
        editavel,
        AcaoPendente::Finalizar(pid, true, true),
    ));
    menu.empurrar(separador());
    let prioridade_atual = acoes::obter_prioridade(pid);
    for (rotulo, classe) in [
        ("Baixa", ClassePrioridade::Baixa),
        ("Abaixo do normal", ClassePrioridade::AbaixoDoNormal),
        ("Normal", ClassePrioridade::Normal),
        ("Acima do normal", ClassePrioridade::AcimaDoNormal),
        ("Alta", ClassePrioridade::Alta),
        ("Tempo real", ClassePrioridade::TempoReal),
    ] {
        menu.empurrar(linha_marcada(
            &crate::textos::prioridade(idioma, rotulo),
            editavel,
            prioridade_atual == Some(classe),
            AcaoPendente::Prioridade(pid, classe),
        ));
    }
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_DEFINIR_AFINIDADE),
        editavel,
        AcaoPendente::AbrirAfinidade(pid),
    ));
    menu.empurrar(linha_marcada(
        idioma::texto(idioma, base::ACAO_MODO_EFICIENCIA),
        editavel,
        item.modo_eficiencia,
        AcaoPendente::Eficiencia(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_DEPURAR),
        editavel,
        AcaoPendente::Depurar(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_CRIAR_DESPEJO),
        editavel,
        AcaoPendente::Despejo(pid),
    ));
    menu.empurrar(separador());
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ABRIR_LOCAL),
        com_caminho,
        AcaoPendente::AbrirLocal(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PESQUISAR_ONLINE),
        true,
        AcaoPendente::Pesquisar(pid),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PROPRIEDADES),
        com_caminho,
        AcaoPendente::Propriedades(pid),
    ));
    menu
}

/// Abre o menu de contexto da pagina pedida na posicao do clique direito.
pub fn abrir_menu_contexto(
    ui: &MainWindow,
    est: &mut EstadoApp,
    tipo: &str,
    id: i32,
    x: f32,
    y: f32,
) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let menu = match tipo {
        "processo" => {
            let pid = id.max(0) as u32;
            est.paginas.selecionado_pid = pid;
            dados.set_processo_selecionado(pid as i32);
            montar_processo(est, pid)
        }
        "detalhe" => {
            let pid = id.max(0) as u32;
            est.paginas.selecionado_pid = pid;
            est.paginas.det_pid = 0;
            est.paginas.det_ultimo = None;
            modelos_listas::definir_detalhes(ui, est);
            montar_detalhe(est, pid)
        }
        "inicializacao" => {
            est.paginas.inicializacao_selecionada = id;
            dados.set_inicializacao_selecionado(id);
            let mut menu = Montador::novo();
            if let Some(item) = crate::modelos_selecao::item_inicializacao_at(est, id) {
                let existe = !item.caminho.trim().is_empty() && Path::new(&item.caminho).exists();
                menu.empurrar(linha(
                    if item.habilitado {
                        idioma::texto(idioma, base::ACAO_DESABILITAR)
                    } else {
                        idioma::texto(idioma, base::ACAO_HABILITAR)
                    },
                    true,
                    AcaoPendente::IniAlternar(id),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_PROPRIEDADES),
                    existe,
                    AcaoPendente::IniPropriedades(id),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_ABRIR_LOCAL),
                    existe,
                    AcaoPendente::IniAbrirLocal(id),
                ));
            }
            menu
        }
        "usuario" => {
            est.paginas.usuario_selecionado = id;
            dados.set_usuarios_selecionado(id);
            let mut menu = Montador::novo();
            if let Some(sessao) = crate::modelos_selecao::usuario_at(est, id) {
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_DESCONECTAR),
                    !sessao.atual && sessao.estado_codigo == 0,
                    AcaoPendente::UsuarioDesconectar(id),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_LOGOFF),
                    true,
                    AcaoPendente::UsuarioLogoff(id),
                ));
                menu.empurrar(separador());
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_GERENCIAR_CONTAS),
                    true,
                    AcaoPendente::AbrirGerenciarContas,
                ));
            }
            menu
        }
        "servico" => {
            est.paginas.servico_selecionado = id;
            dados.set_servicos_selecionado(id);
            let mut menu = Montador::novo();
            if let Some(servico) = crate::modelos_selecao::servico_at(est, id) {
                let exibicao = if servico.nome_exibicao.is_empty() {
                    servico.nome.clone()
                } else {
                    servico.nome_exibicao.clone()
                };
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_INICIAR),
                    !servico.em_execucao,
                    AcaoPendente::ServicoControlar(
                        exibicao.clone(),
                        servico.nome.clone(),
                        "iniciar".to_string(),
                    ),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_PARAR),
                    servico.em_execucao,
                    AcaoPendente::ServicoControlar(
                        exibicao.clone(),
                        servico.nome.clone(),
                        "parar".to_string(),
                    ),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_REINICIAR),
                    servico.em_execucao,
                    AcaoPendente::ServicoControlar(
                        exibicao,
                        servico.nome.clone(),
                        "reiniciar".to_string(),
                    ),
                ));
                menu.empurrar(separador());
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_ABRIR_SERVICOS),
                    true,
                    AcaoPendente::AbrirServicosMsc,
                ));
            }
            menu
        }
        _ => Montador::novo(),
    };
    if !menu.itens.is_empty() {
        abrir_menu(ui, est, x, y, menu.itens, menu.acoes);
    }
}

/// Nome do processo escolhido, para textos de confirmacao.
pub(crate) fn nome_do_pid(est: &EstadoApp, pid: u32) -> String {
    processo_por_pid(est, pid)
        .map(|item| nome_processo(&item))
        .unwrap_or_else(|| pid.to_string())
}
