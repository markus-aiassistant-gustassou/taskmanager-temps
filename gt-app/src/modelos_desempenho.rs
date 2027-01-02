//! Ponto de entrada da pagina Desempenho: historico, cartoes e painel.

use gt_core::idioma::{self, telas};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::modelos_desempenho_cartoes;
use crate::modelos_desempenho_detalhe;
use crate::{CartaoDesempenho, Dados, GraficoDesempenho, LinhaInfo, MainWindow, SegmentoMemoria};

/// Registra a leitura atual nas series de 60 segundos da pagina.
pub(crate) fn registrar_amostra(est: &mut EstadoApp) {
    let Some(leitura) = est.paginas.des_ultima.clone() else {
        return;
    };
    let sensores = est.paginas.sen_ultima.clone();
    let agora = est.paginas.historico.agora();
    est.paginas
        .historico
        .registrar(&leitura, sensores.as_ref(), agora);
}

/// Deixa os modelos vazios com o aviso de leitura.
fn limpar(dados: &Dados, idioma: idioma::Idioma) {
    dados.set_cartoes(ModelRc::new(VecModel::from(Vec::<CartaoDesempenho>::new())));
    dados.set_desempenho_titulo(texto(""));
    dados.set_desempenho_subtitulo(texto(""));
    dados.set_desempenho_cor(0);
    dados.set_desempenho_principal(GraficoDesempenho::default());
    dados.set_desempenho_graficos(ModelRc::new(VecModel::from(Vec::<GraficoDesempenho>::new())));
    dados.set_desempenho_mini_titulo(texto(""));
    dados.set_desempenho_mini(ModelRc::new(VecModel::from(Vec::<GraficoDesempenho>::new())));
    dados.set_desempenho_estatisticas(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
    dados.set_desempenho_info(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
    dados.set_desempenho_composicao(ModelRc::new(VecModel::from(Vec::<SegmentoMemoria>::new())));
    dados.set_desempenho_estado(texto(idioma::texto(idioma, telas::ESTADO_DESEMPENHO_LENDO)));
}

/// Monta cartoes e painel do recurso escolhido.
pub(crate) fn definir_desempenho(ui: &MainWindow, est: &mut EstadoApp) {
    let idioma = est.idioma;
    if est.paginas.des_ultima.is_none() {
        let dados = ui.global::<Dados>();
        limpar(&dados, idioma);
        return;
    }
    let selecionado = modelos_desempenho_cartoes::ajustar_selecao(est);
    let cartoes = modelos_desempenho_cartoes::montar_cartoes(est, &selecionado);
    {
        let dados = ui.global::<Dados>();
        dados.set_cartoes(ModelRc::new(VecModel::from(cartoes)));
        dados.set_desempenho_estado(texto(""));
    }
    modelos_desempenho_detalhe::definir_detalhe(ui, est, &selecionado);
}
