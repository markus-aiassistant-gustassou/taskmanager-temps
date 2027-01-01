//! Monta os modelos das paginas Historico, Inicializacao, Usuarios e Servicos.
use std::collections::HashMap;

use gt_core::formatacao;
use gt_core::historico_aplicativos::{ItemHistoricoAplicativo, TipoAplicativoHistorico};
use gt_core::idioma::{self, erros, telas};
use gt_core::tempo;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::textos;
use crate::{Dados, LinhaHistorico, LinhaInicializacao, LinhaServico, LinhaUsuario, MainWindow};

pub(crate) use crate::modelos_comum::contem;
pub use crate::modelos_processos::{definir_detalhes, definir_processos};

/// Verdadeiro quando o historico aparece com o filtro e a busca atuais.
fn historico_visivel(
    item: &ItemHistoricoAplicativo,
    mostrar_todos: bool,
    busca: &str,
) -> bool {
    (mostrar_todos || item.tipo == TipoAplicativoHistorico::Pacote)
        && (contem(&item.nome_exibicao, busca) || contem(&item.nome, busca))
}

/// Atualiza o historico de aplicativos filtrado pela busca.
pub fn definir_historico(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let busca = est.busca.clone();
    let mostrar_todos = est.config.mostrar_historico_todos;
    let Some(leitura) = est.paginas.hist_ultima.as_ref() else {
        dados.set_historico(ModelRc::new(VecModel::from(Vec::<LinhaHistorico>::new())));
        dados.set_historico_resumo(texto(""));
        let estado = if est.paginas.hist_erro {
            idioma::texto(idioma, erros::ERRO_HISTORICO_INDISPONIVEL)
        } else {
            idioma::texto(idioma, telas::ESTADO_HISTORICO_LENDO)
        };
        dados.set_historico_estado(texto(estado));
        return;
    };
    let mut itens: Vec<&gt_core::historico_aplicativos::ItemHistoricoAplicativo> = leitura
        .itens
        .iter()
        .filter(|item| historico_visivel(item, mostrar_todos, &busca))
        .collect();
    itens.sort_by(|a, b| b.cpu_segundos.total_cmp(&a.cpu_segundos));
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
    dados.set_historico(ModelRc::new(VecModel::from(linhas)));
    dados.set_historico_resumo(texto(resumo));
    let estado = if itens.is_empty() {
        if leitura.itens.is_empty() {
            idioma::texto(idioma, telas::ESTADO_HISTORICO_VAZIO)
        } else {
            idioma::texto(idioma, telas::ESTADO_HISTORICO_SEM_BUSCA)
        }
    } else {
        ""
    };
    dados.set_historico_estado(texto(estado));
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
    dados.set_inicializacao(ModelRc::new(VecModel::from(linhas)));
    let estado = if !est.paginas.ini_carregada && est.paginas.ini_ultima.is_empty() {
        idioma::texto(idioma, telas::ESTADO_INI_CARREGANDO)
    } else if total_exibido == 0 {
        idioma::texto(idioma, telas::ESTADO_INI_VAZIO)
    } else {
        ""
    };
    dados.set_inicializacao_estado(texto(estado));
}

/// Atualiza a lista de sessoes de usuario com uso agregado dos processos.
pub fn definir_usuarios(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let mut agregados: HashMap<i32, (i32, f64, i64, f64, f64)> = HashMap::new();
    for item in &est.paginas.proc_ultima {
        let entrada = agregados
            .entry(item.sessao_id as i32)
            .or_insert((0, 0.0, 0, 0.0, 0.0));
        entrada.0 += 1;
        entrada.1 += item.cpu_percentual;
        entrada.2 += item.memoria_bytes;
        entrada.3 += item.disco_bytes_por_segundo;
        entrada.4 += item.rede_bytes_por_segundo;
    }
    let linhas: Vec<LinhaUsuario> = crate::modelos_selecao::usuarios_exibidos(est)
        .into_iter()
        .map(|sessao| {
            let (quantidade, cpu, memoria, disco, rede) = agregados
                .get(&sessao.sessao_id)
                .copied()
                .unwrap_or((0, 0.0, 0, 0.0, 0.0));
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
    dados.set_usuarios(ModelRc::new(VecModel::from(linhas)));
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
    dados.set_servicos(ModelRc::new(VecModel::from(linhas)));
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
