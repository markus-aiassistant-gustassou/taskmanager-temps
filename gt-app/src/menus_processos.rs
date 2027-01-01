//! Montagem dos menus de Processos e Detalhes.

use gt_core::idioma::{self, base};
use gt_core::processo::IdentidadeProcesso;
use gt_platform::acoes::{self, ClassePrioridade};

use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::menus::{linha, linha_marcada, separador, Montador};
use crate::modelos_selecao;

/// Menu da pagina Processos para a linha clicada.
pub(crate) fn montar_processo(est: &EstadoApp, identidade: IdentidadeProcesso) -> Montador {
    let mut menu = Montador::novo();
    let idioma = est.idioma;
    let pid = identidade.pid;
    let Some(item) = modelos_selecao::processo_por_identidade(est, Some(identidade)) else {
        return menu;
    };
    let editavel = pid > 4;
    let com_caminho = !item.caminho.trim().is_empty();
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_VER_DETALHES),
        true,
        AcaoPendente::VerDetalhes(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
        true,
        AcaoPendente::CopiarDetalhes(crate::copiar::texto_processo(&item, idioma)),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ALTERNAR_PARA),
        item.janela_principal.unwrap_or(0) != 0,
        AcaoPendente::AlternarPara(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
        editavel,
        AcaoPendente::Finalizar(identidade, false, true),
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
        AcaoPendente::Eficiencia(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_DEPURAR),
        editavel,
        AcaoPendente::Depurar(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_CRIAR_DESPEJO),
        editavel,
        AcaoPendente::Despejo(identidade),
    ));
    menu.empurrar(separador());
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_IR_DETALHES),
        true,
        AcaoPendente::VerDetalhes(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ABRIR_LOCAL),
        com_caminho,
        AcaoPendente::AbrirLocal(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PESQUISAR_ONLINE),
        true,
        AcaoPendente::Pesquisar(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PROPRIEDADES),
        com_caminho,
        AcaoPendente::Propriedades(identidade),
    ));
    menu
}

/// Menu da pagina Detalhes para a linha clicada.
pub(crate) fn montar_detalhe(est: &EstadoApp, identidade: IdentidadeProcesso) -> Montador {
    let mut menu = Montador::novo();
    let idioma = est.idioma;
    let pid = identidade.pid;
    let Some(item) = modelos_selecao::processo_por_identidade(est, Some(identidade)) else {
        return menu;
    };
    let editavel = pid > 4;
    let com_caminho = !item.caminho.trim().is_empty();
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_VER_DETALHES),
        true,
        AcaoPendente::VerDetalhes(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
        true,
        AcaoPendente::CopiarDetalhes(crate::copiar::texto_processo(&item, idioma)),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
        editavel,
        AcaoPendente::Finalizar(identidade, false, false),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_FINALIZAR_ARVORE),
        editavel,
        AcaoPendente::Finalizar(identidade, true, true),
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
            AcaoPendente::Prioridade(identidade, classe),
        ));
    }
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_DEFINIR_AFINIDADE),
        editavel,
        AcaoPendente::AbrirAfinidade(identidade),
    ));
    menu.empurrar(linha_marcada(
        idioma::texto(idioma, base::ACAO_MODO_EFICIENCIA),
        editavel,
        item.modo_eficiencia,
        AcaoPendente::Eficiencia(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_DEPURAR),
        editavel,
        AcaoPendente::Depurar(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_CRIAR_DESPEJO),
        editavel,
        AcaoPendente::Despejo(identidade),
    ));
    menu.empurrar(separador());
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ABRIR_LOCAL),
        com_caminho,
        AcaoPendente::AbrirLocal(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PESQUISAR_ONLINE),
        true,
        AcaoPendente::Pesquisar(identidade),
    ));
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_PROPRIEDADES),
        com_caminho,
        AcaoPendente::Propriedades(identidade),
    ));
    menu
}
