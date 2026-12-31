//! Localiza o item escolhido na posicao da lista filtrada exibida.

use crate::estado::EstadoApp;
use crate::modelos_listas::contem;

/// Item de inicializacao na posicao da lista filtrada e ordenada exibida.
pub(crate) fn item_inicializacao_at(
    est: &EstadoApp,
    indice: i32,
) -> Option<gt_core::paginas::ItemInicializacao> {
    if indice < 0 {
        return None;
    }
    let busca = &est.busca;
    let mut itens: Vec<&gt_core::paginas::ItemInicializacao> = est
        .paginas
        .ini_ultima
        .iter()
        .filter(|item| {
            contem(&item.nome, busca)
                || contem(&item.fornecedor, busca)
                || contem(&item.status, busca)
                || contem(&item.origem, busca)
        })
        .collect();
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    itens.get(indice as usize).map(|item| (*item).clone())
}

/// Servico na posicao da lista filtrada e ordenada exibida.
pub(crate) fn servico_at(est: &EstadoApp, indice: i32) -> Option<gt_core::paginas::ItemServico> {
    if indice < 0 {
        return None;
    }
    let busca = &est.busca;
    let mut itens: Vec<&gt_core::paginas::ItemServico> = est
        .paginas
        .srv_ultima
        .iter()
        .filter(|item| {
            contem(&item.nome, busca)
                || contem(&item.descricao, busca)
                || contem(&item.status, busca)
                || contem(&item.tipo_inicio, busca)
                || contem(&item.conta, busca)
                || contem(&item.grupo, busca)
        })
        .collect();
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    itens.get(indice as usize).map(|item| (*item).clone())
}

/// Sessao na posicao da lista filtrada exibida, na mesma ordem da coleta.
pub(crate) fn usuario_at(est: &EstadoApp, indice: i32) -> Option<gt_core::paginas::SessaoUsuario> {
    if indice < 0 {
        return None;
    }
    let busca = &est.busca;
    let itens: Vec<&gt_core::paginas::SessaoUsuario> = est
        .paginas
        .ses_ultima
        .iter()
        .filter(|sessao| contem(&sessao.usuario, busca) || contem(&sessao.status, busca))
        .collect();
    itens.get(indice as usize).map(|sessao| (*sessao).clone())
}
