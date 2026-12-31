//! Monta os modelos das paginas Historico, Inicializacao, Usuarios e Servicos.
use std::collections::HashMap;

use gt_core::formatacao;
use gt_core::idioma::{self, erros, telas};
use gt_core::tempo;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::textos;
use crate::{Dados, LinhaHistorico, LinhaInicializacao, LinhaServico, LinhaUsuario, MainWindow};

pub(crate) use crate::modelos_comum::contem;
pub use crate::modelos_processos::{definir_detalhes, definir_processos};

/// Atualiza o historico de aplicativos filtrado pela busca.
pub fn definir_historico(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let busca = est.busca.clone();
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
        .filter(|item| contem(&item.nome_exibicao, &busca) || contem(&item.nome, &busca))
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
    let data = tempo::unix_para_data_utc(leitura.desde_unix);
    let data_texto = formatacao::data(data.dia, data.mes, data.ano, idioma);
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
    let busca = est.busca.clone();
    let mut itens: Vec<&gt_core::paginas::ItemInicializacao> = est
        .paginas
        .ini_ultima
        .iter()
        .filter(|item| {
            contem(&item.nome, &busca)
                || contem(&item.fornecedor, &busca)
                || contem(&item.status, &busca)
                || contem(&item.origem, &busca)
                || contem(&textos::habilitado(idioma, &item.status), &busca)
                || contem(&textos::impacto_inicio(idioma, &item.impacto), &busca)
        })
        .collect();
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    let linhas: Vec<LinhaInicializacao> = itens
        .iter()
        .map(|item| LinhaInicializacao {
            nome: texto(item.nome.clone()),
            fornecedor: texto(item.fornecedor.clone()),
            status: texto(textos::habilitado(idioma, &item.status)),
            impacto: texto(textos::impacto_inicio(idioma, &item.impacto)),
        })
        .collect();
    dados.set_inicializacao(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.ini_pendente && est.paginas.ini_ultima.is_empty() {
        idioma::texto(idioma, telas::ESTADO_INI_CARREGANDO)
    } else if itens.is_empty() {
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
    let busca = est.busca.clone();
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
    let linhas: Vec<LinhaUsuario> = est
        .paginas
        .ses_ultima
        .iter()
        .filter(|sessao| {
            contem(&sessao.usuario, &busca)
                || contem(&sessao.status, &busca)
                || contem(&textos::status_sessao(idioma, &sessao.status), &busca)
        })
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
    let vazio = linhas.is_empty();
    dados.set_usuarios(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.ses_ultima.is_empty() {
        if est.paginas.ses_pendente {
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
    let busca = est.busca.clone();
    let mut itens: Vec<&gt_core::paginas::ItemServico> = est
        .paginas
        .srv_ultima
        .iter()
        .filter(|item| {
            contem(&item.nome, &busca)
                || contem(&item.descricao, &busca)
                || contem(&item.status, &busca)
                || contem(&item.tipo_inicio, &busca)
                || contem(&item.conta, &busca)
                || contem(&item.grupo, &busca)
                || contem(&textos::status_servico(idioma, &item.status), &busca)
                || contem(&textos::tipo_inicio(idioma, &item.tipo_inicio), &busca)
                || contem(&textos::conta(idioma, &item.conta), &busca)
        })
        .collect();
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    let linhas: Vec<LinhaServico> = itens
        .iter()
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
    dados.set_servicos(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.srv_ultima.is_empty() {
        if est.paginas.srv_pendente {
            idioma::texto(idioma, telas::ESTADO_SERVICOS_CARREGANDO)
        } else {
            idioma::texto(idioma, telas::ESTADO_SERVICOS_VAZIO)
        }
    } else if itens.is_empty() {
        idioma::texto(idioma, telas::ESTADO_SERVICOS_SEM_BUSCA)
    } else {
        ""
    };
    dados.set_servicos_estado(texto(estado));
}
