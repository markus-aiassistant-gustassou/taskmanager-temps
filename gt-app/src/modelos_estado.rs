//! Modelos persistentes das listas grandes, atualizados sem recriar tudo.

use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::{
    Dados, LinhaDetalhe, LinhaHistorico, LinhaInicializacao, LinhaProcesso, LinhaServico,
    LinhaUsuario, MainWindow,
};

/// Modelos guardados durante toda a vida do aplicativo.
pub struct ModelosListas {
    pub processos: Rc<VecModel<LinhaProcesso>>,
    pub detalhes: Rc<VecModel<LinhaDetalhe>>,
    pub historico: Rc<VecModel<LinhaHistorico>>,
    pub inicializacao: Rc<VecModel<LinhaInicializacao>>,
    pub usuarios: Rc<VecModel<LinhaUsuario>>,
    pub servicos: Rc<VecModel<LinhaServico>>,
}

impl ModelosListas {
    /// Cria todos os modelos vazios.
    pub fn novo() -> Self {
        Self {
            processos: Rc::new(VecModel::from(Vec::<LinhaProcesso>::new())),
            detalhes: Rc::new(VecModel::from(Vec::<LinhaDetalhe>::new())),
            historico: Rc::new(VecModel::from(Vec::<LinhaHistorico>::new())),
            inicializacao: Rc::new(VecModel::from(Vec::<LinhaInicializacao>::new())),
            usuarios: Rc::new(VecModel::from(Vec::<LinhaUsuario>::new())),
            servicos: Rc::new(VecModel::from(Vec::<LinhaServico>::new())),
        }
    }
}

/// Entrega os modelos persistentes para a interface uma unica vez.
pub fn publicar_inicial(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    dados.set_processos(ModelRc::from(Rc::clone(&est.modelos.processos)));
    dados.set_detalhes(ModelRc::from(Rc::clone(&est.modelos.detalhes)));
    dados.set_historico(ModelRc::from(Rc::clone(&est.modelos.historico)));
    dados.set_inicializacao(ModelRc::from(Rc::clone(&est.modelos.inicializacao)));
    dados.set_usuarios(ModelRc::from(Rc::clone(&est.modelos.usuarios)));
    dados.set_servicos(ModelRc::from(Rc::clone(&est.modelos.servicos)));
}

/// Atualiza um modelo: troca so as linhas mudadas ou todo o vetor se o tamanho mudar.
pub fn atualizar<T>(modelo: &Rc<VecModel<T>>, novos: Vec<T>)
where
    T: Clone + PartialEq + 'static,
{
    if modelo.row_count() == novos.len() {
        for (indice, novo) in novos.into_iter().enumerate() {
            let igual = modelo.row_data(indice).is_some_and(|atual| atual == novo);
            if !igual {
                modelo.set_row_data(indice, novo);
            }
        }
    } else {
        modelo.set_vec(novos);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Com o mesmo tamanho, so as linhas diferentes sao trocadas.
    #[test]
    fn atualiza_linhas_sem_trocar_o_tamanho() {
        let modelo = Rc::new(VecModel::from(vec![1, 2, 3]));
        atualizar(&modelo, vec![1, 5, 3]);
        assert_eq!(modelo.row_count(), 3);
        assert_eq!(modelo.row_data(1), Some(5));
        atualizar(&modelo, vec![9, 8, 7, 6]);
        assert_eq!(modelo.row_count(), 4);
        assert_eq!(modelo.row_data(3), Some(6));
    }
}
