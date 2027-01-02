//! Aplicação imediata de módulos: retrato, propriedades e redirecionamento.
//!
//! O retrato é recalculado somente quando a configuração muda. A tela lê
//! as propriedades espelhadas em Dados; nada aqui roda por tick.

use std::time::Instant;

use gt_core::modulos::{nucleo_ok, pagina_reserva, ModuloId};
use slint::ComponentHandle;

use crate::estado::{indice_pagina, EstadoApp};
use crate::{Dados, MainWindow};

/// Nomes salvos das páginas por índice interno estável.
const NOMES_PAGINAS: [&str; 8] = [
    "Processos",
    "Desempenho",
    "Temperaturas",
    "Historico",
    "Inicializacao",
    "Usuarios",
    "Detalhes",
    "Servicos",
];

/// Empurra o retrato atual para as propriedades da tela.
pub(crate) fn publicar(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    let m = &est.modulos;
    dados.set_mostrar_pagina_processos(m.ligado(ModuloId::PaginaProcessos));
    dados.set_mostrar_pagina_desempenho(m.ligado(ModuloId::PaginaDesempenho));
    dados.set_mostrar_pagina_temperaturas(m.ligado(ModuloId::PaginaTemperaturas));
    dados.set_mostrar_pagina_historico(m.ligado(ModuloId::PaginaHistorico));
    dados.set_mostrar_pagina_inicializacao(m.ligado(ModuloId::PaginaInicializacao));
    dados.set_mostrar_pagina_usuarios(m.ligado(ModuloId::PaginaUsuarios));
    dados.set_mostrar_pagina_detalhes(m.ligado(ModuloId::PaginaDetalhes));
    dados.set_mostrar_pagina_servicos(m.ligado(ModuloId::PaginaServicos));
    dados.set_mostrar_busca_global(m.ligado(ModuloId::BuscaGlobal));
    dados.set_mostrar_recolher_barra(m.ligado(ModuloId::BarraLateralRecolhivel));
    dados.set_mostrar_acao_nova_tarefa(m.ligado(ModuloId::AcaoNovaTarefa));
}

/// Recalcula o retrato, ajusta o diagnóstico, publica na tela, derruba a
/// bandeja desligada e redireciona a página atual se ela foi desligada.
pub(crate) fn recarregar(ui: &MainWindow, est: &mut EstadoApp) {
    est.modulos = est.config.modulos_efetivos();
    gt_platform::diagnostico::definir_ativo(est.modulos.ligado(ModuloId::DiagnosticoLog));
    publicar(ui, est);
    if !est.modulos.ligado(ModuloId::BuscaGlobal) && !est.busca.is_empty() {
        est.busca.clear();
        ui.set_busca(slint::SharedString::default());
        crate::paginas_respostas::ao_buscar(ui, est);
    }
    if !est.modulos.ligado(ModuloId::Bandeja) {
        if est.oculto_bandeja {
            crate::janela_app::restaurar_da_bandeja(ui, est);
        }
        est.bandeja = None;
    }
    if est.pagina < NOMES_PAGINAS.len() {
        let nome = NOMES_PAGINAS[est.pagina];
        let destino = indice_pagina(&pagina_reserva(&est.modulos, nome));
        if destino != est.pagina {
            est.pagina = destino;
            ui.set_pagina_atual(destino as i32);
        }
    }
    est.paginas.reiniciar_prazos(Instant::now());
}

/// Grava a chave crua de um módulo e aplica na hora. Recusa desligar a
/// última lista de processos; devolve verdadeiro quando aplicou.
pub(crate) fn aplicar(ui: &MainWindow, est: &mut EstadoApp, id: ModuloId, ligado: bool) -> bool {
    let mut mapa = est.config.modulos.clone();
    mapa.insert(id.chave().to_string(), ligado);
    if !nucleo_ok(&mapa) {
        return false;
    }
    est.config.definir_modulo(id, ligado);
    crate::callbacks_atualizacao::salvar_config(est);
    recarregar(ui, est);
    true
}

#[cfg(test)]
mod test {
    use super::*;

    /// Desligar as duas listas é recusado na simulação antes de gravar.
    #[test]
    fn nucleo_duplo_recusado() {
        let mut mapa = std::collections::BTreeMap::new();
        mapa.insert(ModuloId::PaginaProcessos.chave().to_string(), false);
        assert!(nucleo_ok(&mapa));
        mapa.insert(ModuloId::PaginaDetalhes.chave().to_string(), false);
        assert!(!nucleo_ok(&mapa));
    }
}
