//! Caixas de dialogo sobrepostas e menu de contexto da janela.

use gt_core::idioma::{self, base, dialogo};
use gt_core::processo::{IdentidadeProcesso, ProcessoLeitura};
use gt_platform::{acoes, acoes_shell};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::acoes_paginas;
use crate::callbacks_atualizacao::salvar_config;
use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::modelos_listas;
use crate::modelos_selecao;
use crate::{Dados, LinhaCaixa, LinhaMenu, MainWindow};

/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Nome exibido do processo, com o executavel de reserva.
pub(crate) fn nome_processo(item: &ProcessoLeitura) -> String {
    if item.nome_amigavel.is_empty() {
        item.nome_executavel.clone()
    } else {
        item.nome_amigavel.clone()
    }
}

/// Fecha a caixa de dialogo e limpa a acao guardada.
pub fn fechar_dialogo(ui: &MainWindow, est: &mut EstadoApp) {
    est.paginas.dialogo_pendente = None;
    ui.global::<Dados>().set_dialogo_tipo(texto(""));
}

/// Abre uma confirmacao com Cancelar e o botao principal pedido.
pub fn abrir_confirmar(
    ui: &MainWindow,
    est: &mut EstadoApp,
    titulo: &str,
    mensagem: &str,
    texto_confirmar: &str,
    pendente: AcaoPendente,
) {
    let dados = ui.global::<Dados>();
    est.paginas.dialogo_pendente = Some(pendente);
    dados.set_dialogo_titulo(texto(titulo.to_string()));
    dados.set_dialogo_mensagem(texto(mensagem.to_string()));
    dados.set_dialogo_confirmar_texto(texto(texto_confirmar.to_string()));
    dados.set_dialogo_largura(480.0);
    dados.set_dialogo_tipo(texto("confirmar"));
}

/// Abre um aviso simples com botao OK.
pub fn abrir_aviso(ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str) {
    let dados = ui.global::<Dados>();
    est.paginas.dialogo_pendente = None;
    dados.set_dialogo_titulo(texto(titulo.to_string()));
    dados.set_dialogo_mensagem(texto(mensagem.to_string()));
    dados.set_dialogo_confirmar_texto(texto(idioma::texto(
        est.idioma,
        base::BASE_OK,
    )));
    dados.set_dialogo_largura(440.0);
    dados.set_dialogo_tipo(texto("aviso"));
}

/// Abre a caixa Criar nova tarefa com o historico da configuracao.
pub fn abrir_nova_tarefa(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    est.paginas.dialogo_pendente = None;
    dados.set_dialogo_titulo(texto(idioma::texto(
        est.idioma,
        dialogo::DIALOGO_CRIAR_NOVA_TAREFA,
    )));
    dados.set_dialogo_largura(520.0);
    dados.set_nova_tarefa_texto(texto(""));
    dados.set_nova_tarefa_admin(false);
    let historico: Vec<SharedString> = est
        .config
        .ultimas_tarefas
        .iter()
        .map(|t| texto(t.clone()))
        .collect();
    dados.set_nova_tarefa_historico(ModelRc::new(VecModel::from(historico)));
    dados.set_dialogo_tipo(texto("nova-tarefa"));
}

/// Troca as caixas marcaveis exibidas na caixa aberta.
fn definir_caixas(dados: &Dados, caixas: Vec<(String, bool)>) {
    let linhas: Vec<LinhaCaixa> = caixas
        .into_iter()
        .map(|(rotulo, marcado)| LinhaCaixa {
            rotulo: texto(rotulo),
            marcado,
        })
        .collect();
    dados.set_caixas(ModelRc::new(VecModel::from(linhas)));
}

/// Le as caixas marcaveis atuais da interface.
fn ler_caixas(dados: &Dados) -> Vec<bool> {
    let modelo = dados.get_caixas();
    let total = modelo.row_count();
    let mut marcadas = Vec::with_capacity(total);
    for indice in 0..total {
        marcadas.push(modelo.row_data(indice).map(|c| c.marcado).unwrap_or(false));
    }
    marcadas
}

/// Abre a caixa de afinidade do processador do processo escolhido.
pub fn abrir_afinidade(ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso) {
    let Some(item) = modelos_selecao::processo_por_identidade(est, Some(identidade)) else {
        return;
    };
    let mascara = acoes::obter_afinidade_identidade(&identidade).unwrap_or(0);
    let quantidade = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let dados = ui.global::<Dados>();
    est.paginas.afinidade = Some(identidade);
    est.paginas.dialogo_pendente = None;
    let nome = nome_processo(&item);
    dados.set_dialogo_mensagem(texto(idioma::formatar(
        est.idioma,
        dialogo::DIALOGO_AFINIDADE_PERMITIDOS,
        &[&nome],
    )));
    dados.set_dialogo_largura(440.0);
    definir_caixas(
        &dados,
        (0..quantidade)
            .map(|i| (format!("CPU {i}"), mascara & (1usize << i) != 0))
            .collect(),
    );
    dados.set_dialogo_tipo(texto("afinidade"));
}

/// Abre a selecao de colunas de GPU da pagina Processos.
pub fn abrir_colunas(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    est.paginas.dialogo_pendente = None;
    dados.set_dialogo_titulo(texto(idioma::texto(
        est.idioma,
        dialogo::DIALOGO_SELECIONAR_COLUNAS,
    )));
    dados.set_dialogo_largura(360.0);
    definir_caixas(
        &dados,
        vec![
            (
                idioma::texto(est.idioma, base::COLUNA_MEMORIA_GPU).to_string(),
                est.paginas.mostrar_gpu_memoria,
            ),
            (
                idioma::texto(est.idioma, base::COLUNA_MOTOR_GPU).to_string(),
                est.paginas.mostrar_gpu_motor,
            ),
        ],
    );
    dados.set_dialogo_tipo(texto("colunas"));
}

/// Pergunta se deve instalar ou atualizar o driver PawnIO agora.
pub fn perguntar_pawnio(ui: &MainWindow, est: &mut EstadoApp) {
    let Some(leitura) = est.paginas.sen_ultima.as_ref() else {
        return;
    };
    if leitura.cpu_nao_suportada {
        return;
    }
    let precisa_atualizar = gt_platform::pawnio::precisa_instalar_pawnio(
        leitura.pawnio_instalado,
        &leitura.versao_pawnio,
    );
    let precisa_reparar = gt_platform::pawnio::precisa_reparar_pawnio(
        leitura.pawnio_instalado,
        leitura.pawnio_precisa_reparo,
    );
    if !precisa_atualizar && !precisa_reparar {
        return;
    }
    let (mensagem, botao) = if precisa_reparar {
        (
            idioma::texto(est.idioma, dialogo::DIALOGO_PAWNIO_REPARAR_MSG),
            idioma::texto(est.idioma, dialogo::DIALOGO_REINSTALAR),
        )
    } else if leitura.pawnio_instalado {
        (
            idioma::texto(est.idioma, dialogo::DIALOGO_PAWNIO_ATUALIZAR_MSG),
            idioma::texto(est.idioma, dialogo::DIALOGO_INSTALAR),
        )
    } else {
        (
            idioma::texto(est.idioma, dialogo::DIALOGO_PAWNIO_INSTALAR_MSG),
            idioma::texto(est.idioma, dialogo::DIALOGO_INSTALAR),
        )
    };
    abrir_confirmar(
        ui,
        est,
        "PawnIO",
        mensagem,
        botao,
        AcaoPendente::InstalarPawnio,
    );
}

/// Executa o botao principal da caixa aberta, como o OK do C#.
pub fn confirmar_dialogo(ui: &MainWindow, est: &mut EstadoApp) {
    let tipo = ui.global::<Dados>().get_dialogo_tipo().to_string();
    match tipo.as_str() {
        "confirmar" => {
            let pendente = est
                .paginas
                .dialogo_pendente
                .take()
                .unwrap_or(AcaoPendente::Nenhuma);
            ui.global::<Dados>().set_dialogo_tipo(texto(""));
            acoes_paginas::executar_acao(ui, est, pendente);
        }
        "nova-tarefa" => confirmar_nova_tarefa(ui, est),
        "afinidade" => confirmar_afinidade(ui, est),
        "colunas" => confirmar_colunas(ui, est),
        _ => fechar_dialogo(ui, est),
    }
}

/// Executa a nova tarefa digitada e guarda o comando no historico.
fn confirmar_nova_tarefa(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let comando = dados.get_nova_tarefa_texto().trim().to_string();
    let administrador = dados.get_nova_tarefa_admin();
    match acoes_shell::executar_nova_tarefa(&comando, administrador) {
        Ok(()) => {
            est.config
                .ultimas_tarefas
                .retain(|t| !t.eq_ignore_ascii_case(&comando));
            est.config.ultimas_tarefas.insert(0, comando);
            est.config.ultimas_tarefas.truncate(10);
            salvar_config(est);
            fechar_dialogo(ui, est);
        }
        Err(erro) => abrir_aviso(
            ui,
            est,
            idioma::texto(est.idioma, dialogo::DIALOGO_CRIAR_NOVA_TAREFA),
            &erro.mensagem(est.idioma),
        ),
    }
}

/// Aplica a mascara de afinidade marcada, recusando mascara vazia.
fn confirmar_afinidade(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let marcadas = ler_caixas(&dados);
    let mut mascara = 0usize;
    for (indice, marcada) in marcadas.iter().enumerate() {
        if *marcada {
            mascara |= 1usize << indice;
        }
    }
    if mascara == 0 {
        abrir_aviso(
            ui,
            est,
            idioma::texto(est.idioma, dialogo::DIALOGO_AFINIDADE_VAZIO_TITULO),
            idioma::texto(est.idioma, dialogo::DIALOGO_AFINIDADE_VAZIO_MSG),
        );
        return;
    }
    let Some(identidade) = est.paginas.afinidade.take() else {
        fechar_dialogo(ui, est);
        return;
    };
    let _ = acoes::definir_afinidade(&identidade, mascara);
    fechar_dialogo(ui, est);
    est.forcar = true;
}

/// Aplica as colunas de GPU marcadas na pagina Processos.
fn confirmar_colunas(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let marcadas = ler_caixas(&dados);
    est.paginas.mostrar_gpu_memoria = marcadas.first().copied().unwrap_or(false);
    est.paginas.mostrar_gpu_motor = marcadas.get(1).copied().unwrap_or(false);
    dados.set_mostrar_gpu_memoria(est.paginas.mostrar_gpu_memoria);
    dados.set_mostrar_gpu_motor(est.paginas.mostrar_gpu_motor);
    fechar_dialogo(ui, est);
    est.forcar = true;
    modelos_listas::definir_processos(ui, est);
}

/// Alterna a caixa marcavel escondida atras de um clique.
pub fn caixa_clicada(ui: &MainWindow, est: &mut EstadoApp, indice: i32) {
    let _ = est;
    let dados = ui.global::<Dados>();
    let modelo = dados.get_caixas();
    let total = modelo.row_count();
    let mut linhas: Vec<LinhaCaixa> = Vec::with_capacity(total);
    for i in 0..total {
        if let Some(mut caixa) = modelo.row_data(i) {
            if i as i32 == indice {
                caixa.marcado = !caixa.marcado;
            }
            linhas.push(caixa);
        }
    }
    dados.set_caixas(ModelRc::new(VecModel::from(linhas)));
}

/// Abre o menu de contexto na posicao pedida, sem sair da janela.
pub fn abrir_menu(
    ui: &MainWindow,
    est: &mut EstadoApp,
    x: f32,
    y: f32,
    itens: Vec<LinhaMenu>,
    acoes: Vec<AcaoPendente>,
) {
    let dados = ui.global::<Dados>();
    let mut altura = 8.0f32;
    for (indice, item) in itens.iter().enumerate() {
        if indice > 0 {
            altura += 2.0;
        }
        altura += if item.separador { 9.0 } else { 28.0 };
    }
    let escala = ui.window().scale_factor();
    let tamanho = ui.window().size();
    let largura_janela = ((tamanho.width as f32) / escala).max(280.0);
    let altura_janela = ((tamanho.height as f32) / escala).max(altura + 8.0);
    let x = x.clamp(0.0, (largura_janela - 280.0).max(0.0));
    let y = y.clamp(0.0, (altura_janela - altura - 4.0).max(0.0));
    est.paginas.menu_acoes = acoes;
    dados.set_menu_altura(altura);
    dados.set_menu_x(x);
    dados.set_menu_y(y);
    dados.set_menu_itens(ModelRc::new(VecModel::from(itens)));
    dados.set_menu_visivel(true);
}

/// Fecha o menu de contexto e limpa as acoes guardadas.
pub fn fechar_menu(ui: &MainWindow, est: &mut EstadoApp) {
    est.paginas.menu_acoes.clear();
    ui.global::<Dados>().set_menu_visivel(false);
}

/// Executa o item clicado do menu de contexto.
pub fn menu_item_clicado(ui: &MainWindow, est: &mut EstadoApp, indice: i32) {
    let acao = est
        .paginas
        .menu_acoes
        .get(indice.max(0) as usize)
        .cloned()
        .unwrap_or(AcaoPendente::Nenhuma);
    fechar_menu(ui, est);
    acoes_paginas::executar_acao(ui, est, acao);
}
