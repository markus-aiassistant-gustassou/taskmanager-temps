//! Monta os modelos das paginas Historico, Inicializacao, Usuarios e Servicos.

use gt_core::formatacao;
use gt_core::historico_aplicativos::{ErroHistorico, HistoricoAplicativosLeitura};
use gt_core::idioma::{self, erros, telas, Idioma};
use gt_core::tempo;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::textos;
use crate::{Dados, LinhaHistorico, LinhaInicializacao, LinhaServico, LinhaUsuario, MainWindow};

pub use crate::modelos_processos::{definir_detalhes, definir_processos};

/// Texto de estado da lista de historico conforme a leitura, o erro e a busca.
pub(crate) fn texto_estado_historico(
    leitura: Option<&HistoricoAplicativosLeitura>,
    erro: Option<&ErroHistorico>,
    exibidos: usize,
    idioma: Idioma,
) -> String {
    let Some(leitura) = leitura else {
        return match erro {
            Some(ErroHistorico::Indisponivel(_)) => {
                idioma::texto(idioma, erros::ERRO_HISTORICO_INDISPONIVEL).to_string()
            }
            Some(ErroHistorico::Falha(_)) => {
                idioma::texto(idioma, erros::ERRO_HISTORICO_FALHA).to_string()
            }
            None => idioma::texto(idioma, telas::ESTADO_HISTORICO_LENDO).to_string(),
        };
    };
    if exibidos > 0 {
        return String::new();
    }
    if leitura.itens.is_empty() {
        idioma::texto(idioma, telas::ESTADO_HISTORICO_VAZIO).to_string()
    } else {
        idioma::texto(idioma, telas::ESTADO_HISTORICO_SEM_BUSCA).to_string()
    }
}

/// Atualiza o historico de aplicativos filtrado pela busca.
pub fn definir_historico(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let Some(leitura) = est.paginas.hist_ultima.as_ref() else {
        crate::modelos_estado::atualizar(&est.modelos.historico, Vec::new());
        est.paginas.historico_selecionado = None;
        dados.set_historico_selecionado(-1);
        dados.set_historico_resumo(texto(""));
        let estado =
            texto_estado_historico(None, est.paginas.hist_erro.as_ref(), 0, idioma);
        dados.set_historico_estado(texto(estado));
        return;
    };
    let itens = crate::modelos_selecao::historico_exibidos(est);
    let linhas: Vec<LinhaHistorico> = itens
        .iter()
        .map(|item| LinhaHistorico {
            nome: texto(if item.nome_exibicao.is_empty() {
                item.nome.clone()
            } else {
                item.nome_exibicao.clone()
            }),
            cpu: texto(formatacao::tempo_cpu(item.cpu_segundos)),
            rede: texto(formatacao::uso_mb(item.bytes_rede(), idioma)),
            notificacoes: texto(formatacao::uso_mb(item.bytes_notificacoes, idioma)),
        })
        .collect();
    let (dia, mes, ano) = gt_platform::tempo_local::data_local_de_unix(leitura.desde_unix)
        .unwrap_or_else(|| {
            let data = tempo::unix_para_data_utc(leitura.desde_unix);
            (data.dia, data.mes, data.ano)
        });
    let data_texto = formatacao::data(dia, mes, ano, idioma);
    let contagem = linhas.len().to_string();
    let chave = if linhas.len() == 1 {
        telas::HISTORICO_RESUMO_UM
    } else {
        telas::HISTORICO_RESUMO_VARIOS
    };
    let resumo = idioma::formatar(idioma, chave, &[data_texto.as_str(), contagem.as_str()]);
    let total_exibido = itens.len();
    crate::modelos_estado::atualizar(&est.modelos.historico, linhas);
    let indice_selecionado = est
        .paginas
        .historico_selecionado
        .as_deref()
        .map_or(-1, |chave| crate::modelos_selecao::indice_historico(est, chave));
    if indice_selecionado < 0 {
        est.paginas.historico_selecionado = None;
    }
    dados.set_historico_selecionado(indice_selecionado);
    dados.set_historico_resumo(texto(resumo));
    let estado = texto_estado_historico(Some(leitura), None, total_exibido, idioma);
    dados.set_historico_estado(texto(estado));
}

/// Texto de estado da lista de inicializacao conforme carga, base e filtro.
pub(crate) fn texto_estado_inicializacao(
    carregada: bool,
    base_vazia: bool,
    exibidos: usize,
    idioma: Idioma,
) -> String {
    if !carregada && base_vazia {
        return idioma::texto(idioma, telas::ESTADO_INI_CARREGANDO).to_string();
    }
    if base_vazia {
        return idioma::texto(idioma, telas::ESTADO_INI_VAZIO).to_string();
    }
    if exibidos == 0 {
        return idioma::texto(idioma, telas::ESTADO_INI_SEM_BUSCA).to_string();
    }
    String::new()
}

/// Atualiza a lista de aplicativos de inicializacao filtrada pela busca.
pub fn definir_inicializacao(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let linhas: Vec<LinhaInicializacao> = crate::modelos_selecao::inicializacoes_exibidas(est)
        .into_iter()
        .map(|item| LinhaInicializacao {
            nome: texto(item.nome.clone()),
            fornecedor: texto(item.fornecedor.clone()),
            status: texto(textos::habilitado(idioma, &item.status)),
            impacto: texto(textos::impacto_inicio(idioma, &item.impacto)),
        })
        .collect();
    let total_exibido = linhas.len();
    let indice = est
        .paginas
        .inicializacao_selecionada
        .as_deref()
        .map(|chave| crate::modelos_selecao::indice_inicializacao(est, chave))
        .unwrap_or(-1);
    if indice < 0 {
        est.paginas.inicializacao_selecionada = None;
    }
    dados.set_inicializacao_selecionado(indice);
    crate::modelos_estado::atualizar(&est.modelos.inicializacao, linhas);
    let estado = texto_estado_inicializacao(
        est.paginas.ini_carregada,
        est.paginas.ini_ultima.is_empty(),
        total_exibido,
        idioma,
    );
    dados.set_inicializacao_estado(texto(estado));
}

/// Atualiza a lista de sessoes de usuario com uso agregado dos processos.
pub fn definir_usuarios(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let agregados = crate::modelos_selecao::agregados_sessoes(est);
    let linhas: Vec<LinhaUsuario> = crate::modelos_selecao::usuarios_exibidos(est)
        .into_iter()
        .map(|sessao| {
            let agregado = agregados
                .get(&sessao.sessao_id)
                .copied()
                .unwrap_or_default();
            let quantidade = agregado.quantidade;
            let cpu = agregado.cpu;
            let memoria = agregado.memoria;
            let disco = agregado.disco;
            let rede = agregado.rede;
            LinhaUsuario {
                usuario: texto(if quantidade > 0 {
                    format!("{} ({})", sessao.usuario, quantidade)
                } else {
                    sessao.usuario.clone()
                }),
                status: texto(textos::status_sessao(idioma, &sessao.status)),
                cpu: texto(formatacao::percentual_total(cpu)),
                memoria: texto(formatacao::memoria_mb(memoria, idioma)),
                disco: texto(formatacao::velocidade_mb_s(disco, idioma)),
                rede: texto(formatacao::velocidade_mbps(rede, idioma)),
            }
        })
        .collect();
    let indice = est
        .paginas
        .usuario_selecionado
        .map(|id| crate::modelos_selecao::indice_usuario(est, id))
        .unwrap_or(-1);
    if indice < 0 {
        est.paginas.usuario_selecionado = None;
    }
    dados.set_usuarios_selecionado(indice);
    let vazio = linhas.is_empty();
    crate::modelos_estado::atualizar(&est.modelos.usuarios, linhas);
    let estado = if est.paginas.ses_ultima.is_empty() {
        if !est.paginas.ses_carregada {
            idioma::texto(idioma, telas::ESTADO_USUARIOS_CARREGANDO)
        } else {
            idioma::texto(idioma, telas::ESTADO_USUARIOS_VAZIO)
        }
    } else if vazio {
        idioma::texto(idioma, telas::ESTADO_USUARIOS_SEM_BUSCA)
    } else {
        ""
    };
    dados.set_usuarios_estado(texto(estado));
}

/// Atualiza a lista de servicos do Windows filtrada pela busca.
pub fn definir_servicos(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let linhas: Vec<LinhaServico> = crate::modelos_selecao::servicos_exibidos(est)
        .into_iter()
        .map(|item| LinhaServico {
            nome: texto(item.nome.clone()),
            pid: texto(if item.pid > 0 {
                item.pid.to_string()
            } else {
                String::new()
            }),
            descricao: texto(item.descricao.clone()),
            status: texto(textos::status_servico(idioma, &item.status)),
            tipo_inicio: texto(textos::tipo_inicio(idioma, &item.tipo_inicio)),
            conta: texto(textos::conta(idioma, &item.conta)),
            grupo: texto(item.grupo.clone()),
        })
        .collect();
    let total_exibido = linhas.len();
    let indice = est
        .paginas
        .servico_selecionado
        .as_deref()
        .map(|nome| crate::modelos_selecao::indice_servico(est, nome))
        .unwrap_or(-1);
    if indice < 0 {
        est.paginas.servico_selecionado = None;
    }
    dados.set_servicos_selecionado(indice);
    crate::modelos_estado::atualizar(&est.modelos.servicos, linhas);
    let estado = if est.paginas.srv_ultima.is_empty() {
        if !est.paginas.srv_carregada {
            idioma::texto(idioma, telas::ESTADO_SERVICOS_CARREGANDO)
        } else {
            idioma::texto(idioma, telas::ESTADO_SERVICOS_VAZIO)
        }
    } else if total_exibido == 0 {
        idioma::texto(idioma, telas::ESTADO_SERVICOS_SEM_BUSCA)
    } else {
        ""
    };
    dados.set_servicos_estado(texto(estado));
}

#[cfg(test)]
#[path = "modelos_listas_testes.rs"]
mod test;
