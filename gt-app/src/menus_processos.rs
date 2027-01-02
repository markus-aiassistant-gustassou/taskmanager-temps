//! Montagem dos menus de Processos e Detalhes.

use gt_core::idioma::{self, base};
use gt_core::processo::IdentidadeProcesso;
use gt_platform::acoes::{self, ClassePrioridade};

use crate::estado::EstadoApp;
use crate::estado_paginas::AcaoPendente;
use crate::menus::{linha, linha_marcada, separador, Montador};
use crate::modelos_selecao;

/// Verdadeiro quando a identidade permite as acoes de edicao do processo.
pub(crate) fn processo_editavel(identidade: &IdentidadeProcesso) -> bool {
    identidade.pid > 4 && identidade.inicio_ticks != 0
}

/// Menu da pagina Processos para a linha clicada.
pub(crate) fn montar_processo(est: &EstadoApp, identidade: IdentidadeProcesso) -> Montador {
    let mut menu = Montador::novo();
    let idioma = est.idioma;
    let Some(item) = modelos_selecao::processo_por_identidade(est, Some(identidade)) else {
        return menu;
    };
    let editavel = processo_editavel(&identidade);
    let com_caminho = !item.caminho.trim().is_empty();
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_VER_DETALHES),
        true,
        AcaoPendente::VerDetalhes(identidade),
    ));
    if est.modulos.ligado(gt_core::modulos::ModuloId::CopiarLinhas) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
            true,
            AcaoPendente::CopiarDetalhes(crate::copiar::texto_processo(&item, idioma)),
        ));
    }
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_ALTERNAR_PARA),
        item.janela_principal.unwrap_or(0) != 0,
        AcaoPendente::AlternarPara(identidade),
    ));
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoFinalizarTarefa) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_FINALIZAR_TAREFA),
            editavel,
            AcaoPendente::Finalizar(identidade, false, true),
        ));
    }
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
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoModoEficiencia) {
        menu.empurrar(linha_marcada(
            idioma::texto(idioma, base::ACAO_MODO_EFICIENCIA),
            editavel,
            item.modo_eficiencia,
            AcaoPendente::Eficiencia(identidade),
        ));
    }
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
    if est.modulos.ligado(gt_core::modulos::ModuloId::PesquisarNaWeb) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_PESQUISAR_ONLINE),
            true,
            AcaoPendente::Pesquisar(identidade),
        ));
    }
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoPropriedades) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_PROPRIEDADES),
            com_caminho,
            AcaoPendente::Propriedades(identidade),
        ));
    }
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
    let editavel = processo_editavel(&identidade);
    let com_caminho = !item.caminho.trim().is_empty();
    menu.empurrar(linha(
        idioma::texto(idioma, base::ACAO_VER_DETALHES),
        true,
        AcaoPendente::VerDetalhes(identidade),
    ));
    if est.modulos.ligado(gt_core::modulos::ModuloId::CopiarLinhas) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_COPIAR_DETALHES),
            true,
            AcaoPendente::CopiarDetalhes(crate::copiar::texto_processo(&item, idioma)),
        ));
    }
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoFinalizarTarefa) {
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
    }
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
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoAfinidade) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_DEFINIR_AFINIDADE),
            editavel,
            AcaoPendente::AbrirAfinidade(identidade),
        ));
    }
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoModoEficiencia) {
        menu.empurrar(linha_marcada(
            idioma::texto(idioma, base::ACAO_MODO_EFICIENCIA),
            editavel,
            item.modo_eficiencia,
            AcaoPendente::Eficiencia(identidade),
        ));
    }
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
    if est.modulos.ligado(gt_core::modulos::ModuloId::PesquisarNaWeb) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_PESQUISAR_ONLINE),
            true,
            AcaoPendente::Pesquisar(identidade),
        ));
    }
    if est.modulos.ligado(gt_core::modulos::ModuloId::AcaoPropriedades) {
        menu.empurrar(linha(
            idioma::texto(idioma, base::ACAO_PROPRIEDADES),
            com_caminho,
            AcaoPendente::Propriedades(identidade),
        ));
    }
    menu
}

#[cfg(test)]
mod test {
    use super::*;
    use gt_core::configuracao::Configuracao;
    use gt_core::idioma::{base, Idioma};
    use gt_core::processo::ProcessoLeitura;

    // Estado de teste com um processo na amostra.
    fn estado_com_processo(pid: u32, inicio_ticks: i64) -> crate::estado::Estado {
        let estado =
            crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
        {
            let mut est = estado.borrow_mut();
            let mut item = ProcessoLeitura::default();
            item.pid = pid;
            item.inicio_ticks = inicio_ticks;
            item.nome_executavel = "teste.exe".to_string();
            item.nome_amigavel = "teste".to_string();
            est.paginas.proc_ultima.push(item);
        }
        estado
    }

    // Habilitacao do item do menu com o rotulo traduzido pedido.
    fn habilitado_menu(menu: &Montador, idioma: Idioma, chave: &str) -> Option<bool> {
        let rotulo = idioma::texto(idioma, chave);
        menu.itens()
            .iter()
            .find(|item| item.rotulo.as_str() == rotulo)
            .map(|item| item.habilitado)
    }

    // Sem inicio_ticks, as acoes de edicao ficam desabilitadas nos dois menus.
    #[test]
    fn menu_desabilita_finalizar_sem_inicio_ticks() {
        let sem_inicio = IdentidadeProcesso {
            pid: 100,
            inicio_ticks: 0,
        };
        assert!(!processo_editavel(&sem_inicio));
        let estado = estado_com_processo(100, 0);
        let est = estado.borrow();
        let processos = montar_processo(&est, sem_inicio);
        let detalhes = montar_detalhe(&est, sem_inicio);
        assert_eq!(
            habilitado_menu(&processos, Idioma::Portugues, base::ACAO_FINALIZAR_TAREFA),
            Some(false)
        );
        assert_eq!(
            habilitado_menu(&detalhes, Idioma::Portugues, base::ACAO_FINALIZAR_TAREFA),
            Some(false)
        );
        assert_eq!(
            habilitado_menu(&detalhes, Idioma::Portugues, base::ACAO_FINALIZAR_ARVORE),
            Some(false)
        );
    }

    // Com PID editavel e inicio_ticks, as acoes ficam habilitadas.
    #[test]
    fn menu_habilita_finalizar_com_identidade_completa() {
        let completa = IdentidadeProcesso {
            pid: 100,
            inicio_ticks: 123,
        };
        assert!(processo_editavel(&completa));
        assert!(!processo_editavel(&IdentidadeProcesso {
            pid: 4,
            inicio_ticks: 123,
        }));
        let estado = estado_com_processo(100, 123);
        let est = estado.borrow();
        let processos = montar_processo(&est, completa);
        let detalhes = montar_detalhe(&est, completa);
        assert_eq!(
            habilitado_menu(&processos, Idioma::Portugues, base::ACAO_FINALIZAR_TAREFA),
            Some(true)
        );
        assert_eq!(
            habilitado_menu(&detalhes, Idioma::Portugues, base::ACAO_FINALIZAR_TAREFA),
            Some(true)
        );
        assert_eq!(
            habilitado_menu(&detalhes, Idioma::Portugues, base::ACAO_FINALIZAR_ARVORE),
            Some(true)
        );
    }
}
