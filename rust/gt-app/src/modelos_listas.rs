//! Monta os modelos das paginas de listas a partir dos dados coletados.

use std::collections::HashMap;

use gt_core::formatacao;
use gt_core::tempo;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::estado::EstadoApp;
use crate::{
    Dados, LinhaDetalhe, LinhaHistorico, LinhaInicializacao, LinhaInfo, LinhaProcesso,
    LinhaServico, LinhaUsuario, MainWindow,
};

/// Converte um texto comum em texto compartilhado da interface.
fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Verdadeiro quando o valor contém a busca, ignorando maiúsculas e minúsculas.
pub(crate) fn contem(valor: &str, busca: &str) -> bool {
    busca.trim().is_empty() || valor.to_lowercase().contains(&busca.trim().to_lowercase())
}

/// Cria uma linha de rótulo e valor do painel de informações.
fn linha(rotulo: &str, valor: impl Into<String>) -> LinhaInfo {
    LinhaInfo {
        rotulo: texto(rotulo.to_string()),
        valor: texto(valor.into()),
    }
}

/// Atualiza a lista de processos e os totais do cabecalho.
pub fn definir_processos(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let busca = est.busca.clone();
    let mut filtrados: Vec<&gt_core::processo::ProcessoLeitura> = est
        .paginas
        .proc_ultima
        .iter()
        .filter(|item| item.corresponde_busca(&busca))
        .collect();
    filtrados.sort_by(|a, b| {
        b.memoria_bytes
            .cmp(&a.memoria_bytes)
            .then_with(|| a.nome_amigavel.to_lowercase().cmp(&b.nome_amigavel.to_lowercase()))
    });
    let linhas: Vec<LinhaProcesso> = filtrados
        .iter()
        .map(|item| LinhaProcesso {
            pid: item.pid as i32,
            nome: texto(if item.nome_amigavel.is_empty() {
                item.nome_executavel.clone()
            } else {
                item.nome_amigavel.clone()
            }),
            status: texto(item.status.clone()),
            cpu: texto(item.cpu_texto()),
            memoria: texto(item.memoria_texto()),
            disco: texto(item.disco_texto()),
            rede: texto(item.rede_texto()),
            gpu_memoria: texto(item.gpu_memoria_texto()),
            gpu_motor: texto(item.gpu_motor_texto()),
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
    dados.set_processos_memoria_total(texto(formatacao::memoria_mb(totais.memoria_em_uso_bytes)));
    dados.set_processos_disco_total(texto(formatacao::velocidade_mb_s(disco_total)));
    dados.set_processos_rede_total(texto(formatacao::velocidade_mbps(
        totais.rede_bytes_por_segundo,
    )));
    let estado = if est.paginas.proc_ultima.is_empty() {
        "Carregando processos..."
    } else if filtrados.is_empty() {
        "Nenhum processo encontrado."
    } else {
        ""
    };
    dados.set_processos_estado(texto(estado));
    if !est
        .paginas
        .proc_ultima
        .iter()
        .any(|item| item.pid == est.paginas.selecionado_pid)
    {
        est.paginas.selecionado_pid = 0;
        dados.set_processo_selecionado(0);
    }
}

/// Atualiza a lista de detalhes e o painel lateral do processo escolhido.
pub fn definir_detalhes(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let busca = est.busca.clone();
    let mut filtrados: Vec<&gt_core::processo::ProcessoLeitura> = est
        .paginas
        .proc_ultima
        .iter()
        .filter(|item| item.corresponde_busca(&busca))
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
            nome: texto(item.nome_executavel.clone()),
            status: texto(item.status.clone()),
            usuario: texto(item.usuario.clone()),
            cpu: texto(item.cpu_texto()),
            memoria: texto(item.memoria_privada_texto()),
            arquitetura: texto(item.arquitetura.clone()),
            descricao: texto(item.descricao.clone()),
        })
        .collect();
    dados.set_detalhes(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.proc_ultima.is_empty() {
        "Carregando processos..."
    } else if filtrados.is_empty() {
        "Nenhum processo encontrado."
    } else {
        ""
    };
    dados.set_detalhes_estado(texto(estado));
    definir_info_detalhe(ui, est);
}

/// Monta as informacoes do painel lateral do processo selecionado.
pub fn definir_info_detalhe(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let pid = est.paginas.selecionado_pid;
    dados.set_detalhe_selecionado(pid as i32);
    if pid == 0 {
        dados.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
        return;
    }
    let Some(item) = est.paginas.proc_ultima.iter().find(|p| p.pid == pid) else {
        dados.set_detalhe_info(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
        return;
    };
    let mut infos: Vec<LinhaInfo> = Vec::new();
    if let Some(detalhe) = est
        .paginas
        .det_ultimo
        .as_ref()
        .filter(|detalhe| detalhe.pid == pid)
    {
        infos.push(linha("Nome", detalhe.nome.clone()));
        infos.push(linha("Caminho", if detalhe.caminho.is_empty() { "—" } else { &detalhe.caminho }));
        infos.push(linha(
            "Linha de comando",
            if detalhe.linha_comando.is_empty() { "—" } else { &detalhe.linha_comando },
        ));
        let pai = if detalhe.pai_pid != 0 {
            format!("{} (PID {})", detalhe.pai_nome, detalhe.pai_pid)
        } else {
            "—".to_string()
        };
        infos.push(linha("Pai", pai));
        infos.push(linha(
            "Filhos",
            if detalhe.filhos.is_empty() { "—".to_string() } else { detalhe.filhos.join(", ") },
        ));
        infos.push(linha(
            "Serviços",
            if detalhe.servicos.is_empty() { "—".to_string() } else { detalhe.servicos.join(", ") },
        ));
        infos.push(linha("Editor", if detalhe.editor.is_empty() { "—" } else { &detalhe.editor }));
        infos.push(linha("Assinatura", if detalhe.assinatura_estado.is_empty() { "—" } else { &detalhe.assinatura_estado }));
        infos.push(linha("Publicador", if detalhe.publicador.is_empty() { "—" } else { &detalhe.publicador }));
    } else {
        infos.push(linha("Detalhes", "Lendo informações do processo..."));
    }
    infos.push(linha("PID", item.pid.to_string()));
    infos.push(linha("Status", item.status.clone()));
    infos.push(linha("Usuário", item.usuario.clone()));
    infos.push(linha("CPU", item.cpu_texto()));
    infos.push(linha("Memória", item.memoria_texto()));
    infos.push(linha("Memória privada", item.memoria_privada_texto()));
    infos.push(linha("Disco", item.disco_texto()));
    infos.push(linha("Rede", item.rede_texto()));
    infos.push(linha("Arquitetura", item.arquitetura.clone()));
    infos.push(linha("Prioridade", item.prioridade.clone()));
    infos.push(linha("Threads", item.threads.to_string()));
    infos.push(linha("Identificadores", item.identificadores.to_string()));
    infos.push(linha("Tempo de CPU", formatacao::tempo_cpu(item.tempo_cpu_segundos)));
    if !item.titulo_janela.is_empty() {
        infos.push(linha("Janela", item.titulo_janela.clone()));
    }
    dados.set_detalhe_info(ModelRc::new(VecModel::from(infos)));
}

/// Atualiza o historico de aplicativos filtrado pela busca.
pub fn definir_historico(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let busca = est.busca.clone();
    let Some(leitura) = est.paginas.hist_ultima.as_ref() else {
        dados.set_historico(ModelRc::new(VecModel::from(Vec::<LinhaHistorico>::new())));
        dados.set_historico_resumo(texto(""));
        dados.set_historico_estado(texto("Lendo o histórico de aplicativos..."));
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
            nome: texto(if item.nome_exibicao.is_empty() { item.nome.clone() } else { item.nome_exibicao.clone() }),
            cpu: texto(formatacao::tempo_cpu(item.cpu_segundos)),
            rede: texto(formatacao::uso_mb(item.bytes_rede())),
            notificacoes: texto(formatacao::uso_mb(item.bytes_notificacoes)),
        })
        .collect();
    let data = tempo::unix_para_data_utc(leitura.desde_unix);
    let resumo = format!(
        "Últimos 30 dias, desde {:02}/{:02}/{:04} · {} aplicativos",
        data.dia,
        data.mes,
        data.ano,
        linhas.len()
    );
    dados.set_historico(ModelRc::new(VecModel::from(linhas)));
    dados.set_historico_resumo(texto(resumo));
    let estado = if itens.is_empty() {
        if leitura.itens.is_empty() {
            "Nenhum aplicativo encontrado no período."
        } else {
            "Nenhum aplicativo corresponde à pesquisa."
        }
    } else {
        ""
    };
    dados.set_historico_estado(texto(estado));
}

/// Atualiza a lista de aplicativos de inicializacao filtrada pela busca.
pub fn definir_inicializacao(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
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
        })
        .collect();
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    let linhas: Vec<LinhaInicializacao> = itens
        .iter()
        .map(|item| LinhaInicializacao {
            nome: texto(item.nome.clone()),
            fornecedor: texto(item.fornecedor.clone()),
            status: texto(item.status.clone()),
            impacto: texto(item.impacto.clone()),
        })
        .collect();
    dados.set_inicializacao(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.ini_pendente && est.paginas.ini_ultima.is_empty() {
        "Carregando aplicativos de inicialização..."
    } else if itens.is_empty() {
        "Nenhum aplicativo de inicialização encontrado."
    } else {
        ""
    };
    dados.set_inicializacao_estado(texto(estado));
}

/// Atualiza a lista de sessoes de usuario com uso agregado dos processos.
pub fn definir_usuarios(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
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
        .filter(|sessao| contem(&sessao.usuario, &busca) || contem(&sessao.status, &busca))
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
                status: texto(sessao.status.clone()),
                cpu: texto(formatacao::percentual_total(cpu)),
                memoria: texto(formatacao::memoria_mb(memoria)),
                disco: texto(formatacao::velocidade_mb_s(disco)),
                rede: texto(formatacao::velocidade_mbps(rede)),
            }
        })
        .collect();
    let vazio = linhas.is_empty();
    dados.set_usuarios(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.ses_ultima.is_empty() {
        if est.paginas.ses_pendente {
            "Carregando sessões de usuário..."
        } else {
            "Nenhuma sessão de usuário encontrada."
        }
    } else if vazio {
        "Nenhuma sessão corresponde à pesquisa."
    } else {
        ""
    };
    dados.set_usuarios_estado(texto(estado));
}

/// Atualiza a lista de servicos do Windows filtrada pela busca.
pub fn definir_servicos(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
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
        })
        .collect();
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    let linhas: Vec<LinhaServico> = itens
        .iter()
        .map(|item| LinhaServico {
            nome: texto(item.nome.clone()),
            pid: texto(if item.pid > 0 { item.pid.to_string() } else { String::new() }),
            descricao: texto(item.descricao.clone()),
            status: texto(item.status.clone()),
            tipo_inicio: texto(item.tipo_inicio.clone()),
            conta: texto(item.conta.clone()),
            grupo: texto(item.grupo.clone()),
        })
        .collect();
    dados.set_servicos(ModelRc::new(VecModel::from(linhas)));
    let estado = if est.paginas.srv_ultima.is_empty() {
        if est.paginas.srv_pendente {
            "Carregando serviços do Windows..."
        } else {
            "Nenhum serviço encontrado."
        }
    } else if itens.is_empty() {
        "Nenhum serviço corresponde à pesquisa."
    } else {
        ""
    };
    dados.set_servicos_estado(texto(estado));
}
