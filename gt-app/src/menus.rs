//! Montagem dos menus de contexto das paginas de listas.

use std::path::Path;

use gt_core::idioma::{self, base};
use gt_core::processo::IdentidadeProcesso;
use slint::{ComponentHandle, SharedString};

use crate::dialogos::{abrir_menu, nome_processo};
use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::menus_processos::{montar_detalhe, montar_processo};
use crate::modelos_listas;
use crate::modelos_selecao;
use crate::{Dados, LinhaMenu, MainWindow};

/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Acumula itens e acoes correspondentes do menu sendo montado.
pub(crate) struct Montador {
    itens: Vec<LinhaMenu>,
    acoes: Vec<AcaoPendente>,
}

/// Linha de menu simples, habilitada ou nao.
pub(crate) fn linha(rotulo: &str, habilitado: bool, acao: AcaoPendente) -> (LinhaMenu, AcaoPendente) {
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
pub(crate) fn linha_marcada(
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
pub(crate) fn separador() -> (LinhaMenu, AcaoPendente) {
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
    pub(crate) fn novo() -> Self {
        Self {
            itens: Vec::new(),
            acoes: Vec::new(),
        }
    }

    /// Acrescenta um par item e acao.
    pub(crate) fn empurrar(&mut self, par: (LinhaMenu, AcaoPendente)) {
        self.itens.push(par.0);
        self.acoes.push(par.1);
    }

    /// Itens empilhados, para conferencia em testes.
    #[cfg(test)]
    pub(crate) fn itens(&self) -> &[LinhaMenu] {
        &self.itens
    }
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
    if !est.modulos.ligado(gt_core::modulos::ModuloId::MenusDeContexto) {
        return;
    }
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let menu = match tipo {
        "processo" => {
            let pid = id.max(0) as u32;
            let Some(identidade) = modelos_selecao::identidade_por_pid(est, pid) else {
                return;
            };
            est.paginas.selecionado = Some(identidade);
            dados.set_processo_selecionado(pid as i32);
            montar_processo(est, identidade)
        }
        "detalhe" => {
            let pid = id.max(0) as u32;
            let Some(identidade) = modelos_selecao::identidade_por_pid(est, pid) else {
                return;
            };
            est.paginas.selecionado = Some(identidade);
            est.paginas.det_identidade = None;
            est.paginas.det_ultimo = None;
            dados.set_processo_selecionado(pid as i32);
            modelos_listas::definir_detalhes(ui, est);
            montar_detalhe(est, identidade)
        }
        "inicializacao" => {
            let mut menu = Montador::novo();
            if let Some(item) = crate::modelos_selecao::item_inicializacao_at(est, id) {
                est.paginas.inicializacao_selecionada = Some(item.chave.clone());
                dados.set_inicializacao_selecionado(id);
                let existe = !item.caminho.trim().is_empty() && Path::new(&item.caminho).exists();
                let texto_copia = crate::copiar::texto_inicializacao(&item, idioma);
                menu.empurrar(linha(
                    if item.habilitado {
                        idioma::texto(idioma, base::ACAO_DESABILITAR)
                    } else {
                        idioma::texto(idioma, base::ACAO_HABILITAR)
                    },
                    true,
                    AcaoPendente::IniAlternar(item.chave.clone()),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_PROPRIEDADES),
                    existe,
                    AcaoPendente::IniPropriedades(item.chave.clone()),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_ABRIR_LOCAL),
                    existe,
                    AcaoPendente::IniAbrirLocal(item.chave),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
                    true,
                    AcaoPendente::CopiarDetalhes(texto_copia),
                ));
            } else {
                est.paginas.inicializacao_selecionada = None;
                dados.set_inicializacao_selecionado(-1);
            }
            menu
        }
        "usuario" => {
            let mut menu = Montador::novo();
            if let Some(sessao) = crate::modelos_selecao::usuario_at(est, id) {
                let sessao_id = sessao.sessao_id.max(0) as u32;
                est.paginas.usuario_selecionado = Some(sessao_id);
                dados.set_usuarios_selecionado(id);
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_DESCONECTAR),
                    !sessao.atual && sessao.estado_codigo == 0,
                    AcaoPendente::UsuarioDesconectar(sessao_id),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_LOGOFF),
                    true,
                    AcaoPendente::UsuarioLogoff(sessao_id),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
                    true,
                    AcaoPendente::CopiarDetalhes(crate::copiar::texto_usuario(
                        &sessao, idioma,
                    )),
                ));
                menu.empurrar(separador());
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_GERENCIAR_CONTAS),
                    true,
                    AcaoPendente::AbrirGerenciarContas,
                ));
            } else {
                est.paginas.usuario_selecionado = None;
                dados.set_usuarios_selecionado(-1);
            }
            menu
        }
        "servico" => {
            let mut menu = Montador::novo();
            if let Some(servico) = crate::modelos_selecao::servico_at(est, id) {
                est.paginas.servico_selecionado = Some(servico.nome.clone());
                dados.set_servicos_selecionado(id);
                let exibicao = if servico.nome_exibicao.is_empty() {
                    servico.nome.clone()
                } else {
                    servico.nome_exibicao.clone()
                };
                let controle_livre = est.paginas.srv_controle_pendente.is_none();
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_INICIAR),
                    controle_livre && !servico.em_execucao,
                    AcaoPendente::ServicoControlar(
                        exibicao.clone(),
                        servico.nome.clone(),
                        "iniciar".to_string(),
                    ),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_PARAR),
                    controle_livre && servico.em_execucao,
                    AcaoPendente::ServicoControlar(
                        exibicao.clone(),
                        servico.nome.clone(),
                        "parar".to_string(),
                    ),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_REINICIAR),
                    controle_livre && servico.em_execucao,
                    AcaoPendente::ServicoControlar(
                        exibicao,
                        servico.nome.clone(),
                        "reiniciar".to_string(),
                    ),
                ));
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
                    true,
                    AcaoPendente::CopiarDetalhes(crate::copiar::texto_servico(
                        &servico, idioma,
                    )),
                ));
                menu.empurrar(separador());
                menu.empurrar(linha(
                    idioma::texto(idioma, base::ACAO_ABRIR_SERVICOS),
                    true,
                    AcaoPendente::AbrirServicosMsc,
                ));
            } else {
                est.paginas.servico_selecionado = None;
                dados.set_servicos_selecionado(-1);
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
pub(crate) fn nome_do_pid(est: &EstadoApp, identidade: IdentidadeProcesso) -> String {
    modelos_selecao::processo_por_identidade(est, Some(identidade))
        .map(|item| nome_processo(&item))
        .unwrap_or_else(|| identidade.pid.to_string())
}
