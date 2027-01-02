//! Callbacks de ordenação pelo cabeçalho e de navegação por teclado das listas.

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::modelos_selecao;
use crate::teclas;
use crate::{Dados, MainWindow};

// Direção inicial das colunas numéricas; as demais começam crescentes.
fn direcao_padrao(coluna: &str) -> bool {
    matches!(
        coluna,
        "cpu" | "memoria" | "disco" | "rede" | "gpu_memoria" | "gpu_motor" | "notificacoes"
    )
}

// Publica no modelo as colunas ativas e as direções de cada lista, para as setas.
fn publicar_ordens(dados: &Dados, est: &EstadoApp) {
    let paginas = &est.paginas;
    dados.set_ord_processos_coluna(paginas.ordenacao_processos.coluna.clone().into());
    dados.set_ord_processos_desc(paginas.ordenacao_processos.decrescente);
    dados.set_ord_detalhes_coluna(paginas.ordenacao_detalhes.coluna.clone().into());
    dados.set_ord_detalhes_desc(paginas.ordenacao_detalhes.decrescente);
    dados.set_ord_historico_coluna(paginas.ordenacao_historico.coluna.clone().into());
    dados.set_ord_historico_desc(paginas.ordenacao_historico.decrescente);
    dados.set_ord_inicializacao_coluna(paginas.ordenacao_inicializacao.coluna.clone().into());
    dados.set_ord_inicializacao_desc(paginas.ordenacao_inicializacao.decrescente);
    dados.set_ord_usuarios_coluna(paginas.ordenacao_usuarios.coluna.clone().into());
    dados.set_ord_usuarios_desc(paginas.ordenacao_usuarios.decrescente);
    dados.set_ord_servicos_coluna(paginas.ordenacao_servicos.coluna.clone().into());
    dados.set_ord_servicos_desc(paginas.ordenacao_servicos.decrescente);
}

// Alterna a ordenação da página pedida e reconstrói a lista na tela.
fn aplicar_ordem(ui: &MainWindow, est: &mut EstadoApp, pagina: &str, coluna: &str) {
    let padrao = direcao_padrao(coluna);
    match pagina {
        "processos" => {
            est.paginas.ordenacao_processos.alternar(coluna, padrao);
            crate::modelos_listas::definir_processos(ui, est);
        }
        "detalhes" => {
            est.paginas.ordenacao_detalhes.alternar(coluna, padrao);
            crate::modelos_listas::definir_detalhes(ui, est);
        }
        "historico" => {
            est.paginas.ordenacao_historico.alternar(coluna, padrao);
            crate::modelos_listas::definir_historico(ui, est);
        }
        "inicializacao" => {
            est.paginas.ordenacao_inicializacao.alternar(coluna, padrao);
            crate::modelos_listas::definir_inicializacao(ui, est);
        }
        "usuarios" => {
            est.paginas.ordenacao_usuarios.alternar(coluna, padrao);
            crate::modelos_listas::definir_usuarios(ui, est);
        }
        "servicos" => {
            est.paginas.ordenacao_servicos.alternar(coluna, padrao);
            crate::modelos_listas::definir_servicos(ui, est);
        }
        _ => {}
    }
    publicar_ordens(&ui.global::<Dados>(), est);
}

// Altura visível aproximada de uma lista, para rolar até o item escolhido.
fn altura_lista(ui: &MainWindow) -> f32 {
    let escala = ui.window().scale_factor().max(0.1);
    let altura_janela = ui.window().size().height as f32 / escala;
    (altura_janela - 150.0).max(28.0)
}

// Rola a lista da página atual até deixar o índice escolhido visível.
fn rolar_para(ui: &MainWindow, est: &EstadoApp, indice: usize) {
    use crate::modelos_processos::rolagem_para_manter_visivel;
    let dados = ui.global::<Dados>();
    let altura = altura_lista(ui);
    match est.pagina {
        0 => {
            let rolagem = dados.get_rolagem_processos();
            dados.set_rolagem_processos(rolagem_para_manter_visivel(indice, rolagem, altura));
        }
        3 => {
            let rolagem = dados.get_rolagem_historico();
            dados.set_rolagem_historico(rolagem_para_manter_visivel(indice, rolagem, altura));
        }
        4 => {
            let rolagem = dados.get_rolagem_inicializacao();
            dados.set_rolagem_inicializacao(rolagem_para_manter_visivel(indice, rolagem, altura));
        }
        5 => {
            let rolagem = dados.get_rolagem_usuarios();
            dados.set_rolagem_usuarios(rolagem_para_manter_visivel(indice, rolagem, altura));
        }
        6 => {
            let rolagem = dados.get_rolagem_detalhes();
            dados.set_rolagem_detalhes(rolagem_para_manter_visivel(indice, rolagem, altura));
        }
        7 => {
            let rolagem = dados.get_rolagem_servicos();
            dados.set_rolagem_servicos(rolagem_para_manter_visivel(indice, rolagem, altura));
        }
        _ => {}
    }
}

// Move a seleção de processo para o próximo ou o anterior da lista exibida.
fn mover_processo(ui: &MainWindow, est: &mut EstadoApp, descer: bool, detalhes: bool) {
    let alvo = {
        let itens = if detalhes {
            modelos_selecao::detalhes_exibidos(
                &est.paginas.proc_ultima,
                &est.busca,
                est.idioma,
                &est.paginas.ordenacao_detalhes,
            )
        } else {
            modelos_selecao::processos_exibidos(
                &est.paginas.proc_ultima,
                &est.busca,
                est.idioma,
                &est.paginas.ordenacao_processos,
            )
        };
        let atual = est
            .paginas
            .selecionado
            .and_then(|identidade| {
                itens.iter().position(|item| item.tem_identidade(&identidade))
            })
            .map_or(-1, |indice| indice as i32);
        let proximo = teclas::proximo_indice(atual, itens.len(), descer);
        if proximo >= 0 {
            Some((itens[proximo as usize].identidade(), proximo as usize))
        } else {
            None
        }
    };
    let Some((identidade, indice)) = alvo else {
        return;
    };
    est.paginas.selecionado = Some(identidade);
    let dados = ui.global::<Dados>();
    dados.set_processo_selecionado(identidade.pid as i32);
    if detalhes {
        est.paginas.det_identidade = None;
        est.paginas.det_ultimo = None;
        dados.set_detalhe_selecionado(identidade.pid as i32);
        crate::modelos_listas::definir_detalhes(ui, est);
    } else {
        crate::modelos_listas::definir_processos(ui, est);
    }
    rolar_para(ui, est, indice);
}

// Move a seleção das páginas baseadas em índice ou chave estável.
fn mover_indice(ui: &MainWindow, est: &mut EstadoApp, descer: bool) {
    match est.pagina {
        3 => {
            let alvo = {
                let itens = modelos_selecao::historico_exibidos(est);
                let atual = est
                    .paginas
                    .historico_selecionado
                    .as_deref()
                    .map_or(-1, |chave| modelos_selecao::indice_historico(est, chave));
                let proximo = teclas::proximo_indice(atual, itens.len(), descer);
                if proximo >= 0 {
                    Some((itens[proximo as usize].chave.clone(), proximo as usize))
                } else {
                    None
                }
            };
            if let Some((chave, indice)) = alvo {
                est.paginas.historico_selecionado = Some(chave);
                crate::modelos_listas::definir_historico(ui, est);
                rolar_para(ui, est, indice);
            }
        }
        4 => {
            let alvo = {
                let itens = modelos_selecao::inicializacoes_exibidas(est);
                let atual = est
                    .paginas
                    .inicializacao_selecionada
                    .as_deref()
                    .and_then(|chave| itens.iter().position(|item| item.chave == chave))
                    .map_or(-1, |indice| indice as i32);
                let proximo = teclas::proximo_indice(atual, itens.len(), descer);
                if proximo >= 0 {
                    Some((itens[proximo as usize].chave.clone(), proximo as usize))
                } else {
                    None
                }
            };
            if let Some((chave, indice)) = alvo {
                est.paginas.inicializacao_selecionada = Some(chave);
                crate::modelos_listas::definir_inicializacao(ui, est);
                rolar_para(ui, est, indice);
            }
        }
        5 => {
            let alvo = {
                let itens = modelos_selecao::usuarios_exibidos(est);
                let atual = est.paginas.usuario_selecionado.map_or(-1, |id| {
                    modelos_selecao::indice_usuario(est, id)
                });
                let proximo = teclas::proximo_indice(atual, itens.len(), descer);
                if proximo >= 0 {
                    Some((
                        itens[proximo as usize].sessao_id.max(0) as u32,
                        proximo as usize,
                    ))
                } else {
                    None
                }
            };
            if let Some((id, indice)) = alvo {
                est.paginas.usuario_selecionado = Some(id);
                crate::modelos_listas::definir_usuarios(ui, est);
                rolar_para(ui, est, indice);
            }
        }
        7 => {
            let alvo = {
                let itens = modelos_selecao::servicos_exibidos(est);
                let atual = est
                    .paginas
                    .servico_selecionado
                    .as_deref()
                    .and_then(|nome| itens.iter().position(|item| item.nome == nome))
                    .map_or(-1, |indice| indice as i32);
                let proximo = teclas::proximo_indice(atual, itens.len(), descer);
                if proximo >= 0 {
                    Some((itens[proximo as usize].nome.clone(), proximo as usize))
                } else {
                    None
                }
            };
            if let Some((nome, indice)) = alvo {
                est.paginas.servico_selecionado = Some(nome);
                crate::modelos_listas::definir_servicos(ui, est);
                rolar_para(ui, est, indice);
            }
        }
        _ => {}
    }
}

// Copia o item selecionado da página atual para a área de transferência.
fn copiar_selecionado(ui: &MainWindow, est: &mut EstadoApp) {
    if !est.modulos.ligado(gt_core::modulos::ModuloId::CopiarLinhas) {
        return;
    }
    let idioma = est.idioma;
    let texto = match est.pagina {
        0 | 6 => est
            .paginas
            .selecionado
            .and_then(|identidade| modelos_selecao::processo_por_identidade(est, Some(identidade)))
            .map(|item| crate::copiar::texto_processo(&item, idioma)),
        3 => est
            .paginas
            .historico_selecionado
            .as_deref()
            .and_then(|chave| {
                modelos_selecao::historico_exibidos(est)
                    .into_iter()
                    .find(|item| item.chave == chave)
                    .cloned()
            })
            .map(|item| crate::copiar::texto_historico(&item, idioma)),
        4 => est
            .paginas
            .inicializacao_selecionada
            .as_deref()
            .and_then(|chave| modelos_selecao::item_inicializacao_por_chave(est, chave))
            .map(|item| crate::copiar::texto_inicializacao(&item, idioma)),
        5 => est
            .paginas
            .usuario_selecionado
            .and_then(|id| modelos_selecao::usuario_por_id(est, id))
            .map(|sessao| crate::copiar::texto_usuario(&sessao, idioma)),
        7 => modelos_selecao::servico_selecionado(est)
            .map(|servico| crate::copiar::texto_servico(&servico, idioma)),
        _ => None,
    };
    if let Some(texto) = texto {
        let copiou = gt_platform::area_transferencia::copiar_texto(&texto);
        crate::copiar::definir_estado_copia(&ui.global::<Dados>(), est.pagina, idioma, copiou);
    }
}

/// Trata uma tecla de lista vinda da interface: subir, descer, abrir, finalizar ou copiar.
pub fn tratar_tecla(ui: &MainWindow, est: &mut EstadoApp, acao: &str) {
    match acao {
        "descer" | "subir" => {
            let descer = acao == "descer";
            match est.pagina {
                0 => mover_processo(ui, est, descer, false),
                6 => mover_processo(ui, est, descer, true),
                3 | 4 | 5 | 7 => mover_indice(ui, est, descer),
                _ => {}
            }
        }
        "abrir" => {
            if est.pagina == 0 {
                if let Some(identidade) = est.paginas.selecionado {
                    crate::acoes_processos::ver_detalhes(ui, est, identidade);
                }
            }
        }
        "finalizar" => {
            if est.pagina == 0 || est.pagina == 6 {
                crate::acoes_paginas::acao_cabecalho(ui, est, "finalizar");
            }
        }
        "copiar" => copiar_selecionado(ui, est),
        _ => {}
    }
}

/// Liga ordenação pelo cabeçalho, teclado das listas, clique no histórico e redimensionamento das colunas.
pub fn registrar(ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();
    let estado_digito = Rc::clone(estado);
    dados.on_pagina_do_digito(move |texto| {
        let est = estado_digito.borrow();
        if !est.modulos.ligado(gt_core::modulos::ModuloId::AtalhosTeclado) {
            return -1;
        }
        let Some(pagina) = teclas::pagina_do_digito(texto.as_str()) else {
            return -1;
        };
        let modulo = [
            gt_core::modulos::ModuloId::PaginaProcessos,
            gt_core::modulos::ModuloId::PaginaDesempenho,
            gt_core::modulos::ModuloId::PaginaTemperaturas,
            gt_core::modulos::ModuloId::PaginaHistorico,
            gt_core::modulos::ModuloId::PaginaInicializacao,
            gt_core::modulos::ModuloId::PaginaUsuarios,
            gt_core::modulos::ModuloId::PaginaDetalhes,
            gt_core::modulos::ModuloId::PaginaServicos,
        ]
        .get(pagina)
        .copied();
        match modulo {
            Some(id) if !est.modulos.ligado(id) => -1,
            _ => pagina as i32,
        }
    });
    publicar_ordens(&dados, &estado.borrow());

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_ordenar_cabecalho(move |pagina, coluna| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        aplicar_ordem(&ui, &mut est, pagina.as_str(), coluna.as_str());
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_tecla_lista(move |acao| {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        tratar_tecla(&ui, &mut est, acao.as_str());
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_historico_clicado(move |indice| {
        let mut est = estado_cb.borrow_mut();
        let chave = if indice >= 0 {
            modelos_selecao::historico_exibidos(&est)
                .get(indice as usize)
                .map(|item| item.chave.clone())
        } else {
            None
        };
        let valido = chave.is_some();
        est.paginas.historico_selecionado = chave;
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>()
                .set_historico_selecionado(if valido { indice } else { -1 });
        }
    });

    let ui_fraca = ui.as_weak();
    let estado_cb = Rc::clone(estado);
    dados.on_exportar_historico(move || {
        let Some(ui) = ui_fraca.upgrade() else {
            return;
        };
        let mut est = estado_cb.borrow_mut();
        if !est.modulos.ligado(gt_core::modulos::ModuloId::ExportarHistoricoCsv)
            || !est.modulos.ligado(gt_core::modulos::ModuloId::AcaoExportarCsv)
        {
            return;
        }
        crate::exportar_csv::executar(&ui, &mut est);
    });

    crate::colunas::registrar(&dados, estado);
}
