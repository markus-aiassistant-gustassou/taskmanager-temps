//! Monta as listas de processos, detalhes e o painel de informacoes do processo.

use gt_core::formatacao;
use gt_core::idioma::{self, base, telas};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::{linha, texto};
use crate::textos;
use crate::{Dados, LinhaDetalhe, LinhaProcesso, MainWindow};

const ALTURA_LINHA_PROCESSO: f32 = 28.0;

/// Calcula a rolagem que mantem o item escolhido dentro da janela visivel.
fn rolagem_para_manter_visivel(indice: usize, rolagem: f32, altura_lista: f32) -> f32 {
    let topo = indice as f32 * ALTURA_LINHA_PROCESSO;
    let base = topo + ALTURA_LINHA_PROCESSO;
    let alvo = if topo < rolagem {
        topo
    } else if base > rolagem + altura_lista {
        base - altura_lista
    } else {
        rolagem
    };
    alvo.max(0.0)
}

/// Mantem o item selecionado visivel na lista quando a opcao esta ligada.
fn seguir_selecao(ui: &MainWindow, est: &EstadoApp, indice: usize, detalhes: bool) {
    if !est.config.seguir_selecionado {
        return;
    }
    let dados = ui.global::<Dados>();
    let escala = ui.window().scale_factor().max(0.1);
    let altura_janela = ui.window().size().height as f32 / escala;
    let altura_lista = (altura_janela - if detalhes { 128.0 } else { 150.0 }).max(28.0);
    let rolagem = if detalhes {
        dados.get_rolagem_detalhes()
    } else {
        dados.get_rolagem_processos()
    };
    let alvo = rolagem_para_manter_visivel(indice, rolagem, altura_lista);
    if (alvo - rolagem).abs() > 0.5 {
        if detalhes {
            dados.set_rolagem_detalhes(alvo);
        } else {
            dados.set_rolagem_processos(alvo);
        }
    }
}

/// Atualiza a lista de processos e os totais do cabecalho.
pub fn definir_processos(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let busca = est.busca.clone();
    let mut filtrados: Vec<&gt_core::processo::ProcessoLeitura> = est
        .paginas
        .proc_ultima
        .iter()
        .filter(|item| textos::processo_corresponde_busca(item, &busca, idioma))
        .collect();
    filtrados.sort_by(|a, b| {
        b.memoria_bytes
            .cmp(&a.memoria_bytes)
            .then_with(|| a.nome_amigavel.to_lowercase().cmp(&b.nome_amigavel.to_lowercase()))
    });
    let linhas: Vec<LinhaProcesso> = filtrados
        .iter()
        .map(|item| {
            let nome = if item.nome_amigavel.is_empty() {
                textos::nome_especial(idioma, &item.nome_executavel)
            } else {
                textos::nome_especial(idioma, &item.nome_amigavel)
            };
            LinhaProcesso {
                pid: item.pid as i32,
                nome: texto(nome),
                status: texto(textos::status_processo(idioma, &item.status)),
                cpu: texto(item.cpu_texto(idioma)),
                memoria: texto(item.memoria_texto(idioma)),
                disco: texto(item.disco_texto(idioma)),
                rede: texto(item.rede_texto(idioma)),
                gpu_memoria: texto(item.gpu_memoria_texto(idioma)),
                gpu_motor: texto(item.gpu_motor_texto(idioma)),
            }
        })
        .collect();
    dados.set_processos(ModelRc::new(VecModel::from(linhas)));
    let totais = &est.paginas.proc_totais;
    let disco_total: f64 = est
        .paginas
        .proc_ultima
        .iter()
        .map(|item| item.disco_bytes_por_segundo)
        .sum();
    dados.set_processos_cpu_total(texto(formatacao::percentual_total(totais.cpu_percentual)));
    dados.set_processos_memoria_total(texto(formatacao::memoria_mb(
        totais.memoria_em_uso_bytes,
        idioma,
    )));
    dados.set_processos_disco_total(texto(formatacao::velocidade_mb_s(disco_total, idioma)));
    dados.set_processos_rede_total(texto(formatacao::velocidade_mbps(
        totais.rede_bytes_por_segundo,
        idioma,
    )));
    let estado = if est.paginas.proc_ultima.is_empty() {
        idioma::texto(idioma, telas::ESTADO_CARREGANDO_PROCESSOS)
    } else if filtrados.is_empty() {
        idioma::texto(idioma, telas::ESTADO_NENHUM_PROCESSO)
    } else {
        ""
    };
    dados.set_processos_estado(texto(estado));
    let selecionado = est.paginas.selecionado.filter(|identidade| {
        filtrados
            .iter()
            .any(|item| item.tem_identidade(identidade))
    });
    let indice_selecionado = selecionado.and_then(|identidade| {
        filtrados
            .iter()
            .position(|item| item.tem_identidade(&identidade))
    });
    if selecionado.is_none() {
        est.paginas.selecionado = None;
        dados.set_processo_selecionado(-1);
    } else if let Some(identidade) = selecionado {
        dados.set_processo_selecionado(identidade.pid as i32);
    }
    if let Some(indice) = indice_selecionado {
        seguir_selecao(ui, est, indice, false);
    }
}

/// Atualiza a lista de detalhes e o painel lateral do processo escolhido.
pub fn definir_detalhes(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let busca = est.busca.clone();
    let mut filtrados: Vec<&gt_core::processo::ProcessoLeitura> = est
        .paginas
        .proc_ultima
        .iter()
        .filter(|item| textos::processo_corresponde_busca(item, &busca, idioma))
        .collect();
    filtrados.sort_by(|a, b| {
        a.nome_executavel
            .to_lowercase()
            .cmp(&b.nome_executavel.to_lowercase())
    });
    let linhas: Vec<LinhaDetalhe> = filtrados
        .iter()
        .map(|item| LinhaDetalhe {
            pid: item.pid as i32,
            pid_texto: texto(item.pid.to_string()),
            nome: texto(textos::nome_especial(idioma, &item.nome_executavel)),
            status: texto(textos::status_processo(idioma, &item.status)),
            usuario: texto(textos::usuario(idioma, &item.usuario)),
            cpu: texto(item.cpu_texto(idioma)),
            memoria: texto(item.memoria_privada_texto(idioma)),
            arquitetura: texto(item.arquitetura.clone()),
            descricao: texto(textos::descricao_especial(idioma, &item.descricao)),
        })
        .collect();
    let indice_selecionado = est.paginas.selecionado.and_then(|identidade| {
        filtrados
            .iter()
            .position(|item| item.tem_identidade(&identidade))
    });
    dados.set_detalhes(ModelRc::new(VecModel::from(linhas)));
    let selecionado_ainda_existe = est.paginas.selecionado.is_some_and(|identidade| {
        est.paginas
            .proc_ultima
            .iter()
            .any(|item| item.tem_identidade(&identidade))
    });
    if est.paginas.selecionado.is_some() && !selecionado_ainda_existe {
        est.paginas.selecionado = None;
        est.paginas.det_identidade = None;
        est.paginas.det_ultimo = None;
        dados.set_processo_selecionado(-1);
    }
    let estado = if est.paginas.proc_ultima.is_empty() {
        idioma::texto(idioma, telas::ESTADO_CARREGANDO_PROCESSOS)
    } else if filtrados.is_empty() {
        idioma::texto(idioma, telas::ESTADO_NENHUM_PROCESSO)
    } else {
        ""
    };
    dados.set_detalhes_estado(texto(estado));
    definir_info_detalhe(ui, est);
    if let Some(indice) = indice_selecionado {
        seguir_selecao(ui, est, indice, true);
    }
}

/// Monta as informacoes do painel lateral do processo selecionado.
pub fn definir_info_detalhe(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let Some(identidade) = est.paginas.selecionado else {
        dados.set_detalhe_selecionado(-1);
        dados.set_detalhe_titulo(texto(idioma::texto(idioma, telas::DETALHE_TITULO_INICIAL)));
        dados.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<crate::LinhaInfo>::new())));
        return;
    };
    let Some(item) = est
        .paginas
        .proc_ultima
        .iter()
        .find(|p| p.tem_identidade(&identidade))
    else {
        est.paginas.selecionado = None;
        est.paginas.det_identidade = None;
        est.paginas.det_ultimo = None;
        dados.set_detalhe_selecionado(-1);
        dados.set_processo_selecionado(-1);
        dados.set_detalhe_titulo(texto(idioma::texto(idioma, telas::DETALHE_TITULO_INICIAL)));
        dados.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<crate::LinhaInfo>::new())));
        return;
    };
    let pid = item.pid;
    dados.set_detalhe_selecionado(pid as i32);
    let titulo = if item.nome_amigavel.is_empty() {
        textos::nome_especial(idioma, &item.nome_executavel)
    } else {
        textos::nome_especial(idioma, &item.nome_amigavel)
    };
    dados.set_detalhe_titulo(texto(titulo));
    let mut infos: Vec<crate::LinhaInfo> = Vec::new();
    if let Some(detalhe) = est
        .paginas
        .det_ultimo
        .as_ref()
        .filter(|detalhe| {
            detalhe.pid == identidade.pid
                && detalhe.inicio_ticks == identidade.inicio_ticks
        })
    {
        infos.push(linha(
            idioma::texto(idioma, base::COLUNA_NOME),
            textos::nome_especial(idioma, &detalhe.nome),
        ));
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_CAMINHO),
            if detalhe.caminho.is_empty() {
                "—"
            } else {
                &detalhe.caminho
            },
        ));
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_LINHA_COMANDO),
            if detalhe.linha_comando.is_empty() {
                "—"
            } else {
                &detalhe.linha_comando
            },
        ));
        let pai = if detalhe.pai_pid != 0 {
            idioma::formatar(
                idioma,
                telas::NOME_COM_PID,
                &[detalhe.pai_nome.as_str(), &detalhe.pai_pid.to_string()],
            )
        } else {
            "—".to_string()
        };
        infos.push(linha(idioma::texto(idioma, telas::INFO_PAI), pai));
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_FILHOS),
            if detalhe.filhos.is_empty() {
                "—".to_string()
            } else {
                detalhe.filhos.join(", ")
            },
        ));
        infos.push(linha(
            idioma::texto(idioma, base::PAGINA_SERVICOS),
            if detalhe.servicos.is_empty() {
                "—".to_string()
            } else {
                detalhe.servicos.join(", ")
            },
        ));
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_EDITOR),
            if detalhe.editor.is_empty() {
                "—"
            } else {
                &detalhe.editor
            },
        ));
        let assinatura = if detalhe.assinatura_estado.is_empty() {
            "—".to_string()
        } else {
            textos::assinatura(idioma, &detalhe.assinatura_estado)
        };
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_ASSINATURA),
            assinatura,
        ));
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_PUBLICADOR),
            if detalhe.publicador.is_empty() {
                "—"
            } else {
                &detalhe.publicador
            },
        ));
    } else {
        infos.push(linha(
            idioma::texto(idioma, base::PAGINA_DETALHES),
            idioma::texto(idioma, telas::ESTADO_LENDO_INFO_PROCESSO),
        ));
    }
    infos.push(linha("PID", item.pid.to_string()));
    infos.push(linha(
        idioma::texto(idioma, base::COLUNA_STATUS),
        textos::status_processo(idioma, &item.status),
    ));
    infos.push(linha(
        idioma::texto(idioma, base::COLUNA_USUARIO),
        textos::usuario(idioma, &item.usuario),
    ));
    infos.push(linha("CPU", item.cpu_texto(idioma)));
    infos.push(linha(
        idioma::texto(idioma, base::COLUNA_MEMORIA),
        item.memoria_texto(idioma),
    ));
    infos.push(linha(
        idioma::texto(idioma, telas::INFO_MEMORIA_PRIVADA),
        item.memoria_privada_texto(idioma),
    ));
    infos.push(linha(
        idioma::texto(idioma, base::COLUNA_DISCO),
        item.disco_texto(idioma),
    ));
    infos.push(linha(
        idioma::texto(idioma, base::COLUNA_REDE),
        item.rede_texto(idioma),
    ));
    infos.push(linha(
        idioma::texto(idioma, telas::INFO_ARQUITETURA),
        item.arquitetura.clone(),
    ));
    infos.push(linha(
        idioma::texto(idioma, telas::INFO_PRIORIDADE),
        textos::prioridade(idioma, &item.prioridade),
    ));
    infos.push(linha(
        idioma::texto(idioma, telas::INFO_THREADS),
        item.threads.to_string(),
    ));
    infos.push(linha(
        idioma::texto(idioma, telas::INFO_IDENTIFICADORES),
        item.identificadores.to_string(),
    ));
    infos.push(linha(
        idioma::texto(idioma, base::COLUNA_TEMPO_CPU),
        formatacao::tempo_cpu(item.tempo_cpu_segundos),
    ));
    if !item.titulo_janela.is_empty() {
        infos.push(linha(
            idioma::texto(idioma, telas::INFO_JANELA),
            item.titulo_janela.clone(),
        ));
    }
    dados.set_detalhe_info(ModelRc::new(VecModel::from(infos)));
}

#[cfg(test)]
#[path = "modelos_processos_testes.rs"]
mod test;
