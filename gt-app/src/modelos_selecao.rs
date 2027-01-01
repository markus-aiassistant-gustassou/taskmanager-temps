//! Localiza itens exibidos, filtros unicos e selecoes estaveis das listas.

use std::collections::HashMap;

use gt_core::historico_aplicativos::{ItemHistoricoAplicativo, TipoAplicativoHistorico};
use gt_core::idioma::Idioma;
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::{IdentidadeProcesso, ProcessoLeitura};

use crate::estado::EstadoApp;
use crate::modelos_comum::contem;
use crate::ordenacao::{self, AgregadoUso};
use crate::textos;

/// Verdadeiro quando o item de inicializacao aparece com a busca e o idioma atuais.
pub(crate) fn inicializacao_visivel(
    item: &ItemInicializacao,
    busca: &str,
    idioma: Idioma,
) -> bool {
    if busca.trim().is_empty() {
        return true;
    }
    contem(&item.nome, busca)
        || contem(&item.fornecedor, busca)
        || contem(&item.status, busca)
        || contem(&item.origem, busca)
        || contem(&textos::habilitado(idioma, &item.status), busca)
        || contem(&textos::impacto_inicio(idioma, &item.impacto), busca)
}

/// Verdadeiro quando o servico aparece com a busca e o idioma atuais.
pub(crate) fn servico_visivel(item: &ItemServico, busca: &str, idioma: Idioma) -> bool {
    if busca.trim().is_empty() {
        return true;
    }
    contem(&item.nome, busca)
        || contem(&item.descricao, busca)
        || contem(&item.status, busca)
        || contem(&item.tipo_inicio, busca)
        || contem(&item.conta, busca)
        || contem(&item.grupo, busca)
        || contem(&textos::status_servico(idioma, &item.status), busca)
        || contem(&textos::tipo_inicio(idioma, &item.tipo_inicio), busca)
        || contem(&textos::conta(idioma, &item.conta), busca)
}

/// Verdadeiro quando a sessao aparece com a busca e o idioma atuais.
pub(crate) fn usuario_visivel(
    sessao: &SessaoUsuario,
    busca: &str,
    idioma: Idioma,
) -> bool {
    if busca.trim().is_empty() {
        return true;
    }
    contem(&sessao.usuario, busca)
        || contem(&sessao.status, busca)
        || contem(&textos::status_sessao(idioma, &sessao.status), busca)
}

/// Lista de inicializacao filtrada e ordenada como e exibida.
pub(crate) fn inicializacoes_exibidas(est: &EstadoApp) -> Vec<&ItemInicializacao> {
    let mut itens: Vec<&ItemInicializacao> = est
        .paginas
        .ini_ultima
        .iter()
        .filter(|item| inicializacao_visivel(item, &est.busca, est.idioma))
        .collect();
    ordenacao::ordenar_inicializacao(&mut itens, &est.paginas.ordenacao_inicializacao, est.idioma);
    itens
}

/// Lista de servicos filtrada e ordenada como e exibida.
pub(crate) fn servicos_exibidos(est: &EstadoApp) -> Vec<&ItemServico> {
    let mut itens: Vec<&ItemServico> = est
        .paginas
        .srv_ultima
        .iter()
        .filter(|item| servico_visivel(item, &est.busca, est.idioma))
        .collect();
    ordenacao::ordenar_servicos(&mut itens, &est.paginas.ordenacao_servicos, est.idioma);
    itens
}

/// Uso agregado dos processos por sessao, para a pagina Usuarios e sua ordenacao.
pub(crate) fn agregados_sessoes(est: &EstadoApp) -> HashMap<i32, AgregadoUso> {
    let mut mapa: HashMap<i32, AgregadoUso> = HashMap::new();
    for item in &est.paginas.proc_ultima {
        let entrada = mapa.entry(item.sessao_id as i32).or_default();
        entrada.quantidade += 1;
        entrada.cpu += item.cpu_percentual;
        entrada.memoria += item.memoria_bytes;
        entrada.disco += item.disco_bytes_por_segundo;
        entrada.rede += item.rede_bytes_por_segundo;
    }
    mapa
}

/// Lista de sessoes filtrada e ordenada como e exibida.
pub(crate) fn usuarios_exibidos(est: &EstadoApp) -> Vec<&SessaoUsuario> {
    let mut itens: Vec<&SessaoUsuario> = est
        .paginas
        .ses_ultima
        .iter()
        .filter(|sessao| usuario_visivel(sessao, &est.busca, est.idioma))
        .collect();
    let agregados = agregados_sessoes(est);
    ordenacao::ordenar_usuarios(&mut itens, &agregados, &est.paginas.ordenacao_usuarios, est.idioma);
    itens
}

/// Processos filtrados pela busca e ordenados como a pagina Processos exibe.
pub(crate) fn processos_exibidos<'a>(
    itens: &'a [ProcessoLeitura],
    busca: &str,
    idioma: Idioma,
    ordem: &ordenacao::OrdenacaoPagina,
) -> Vec<&'a ProcessoLeitura> {
    let mut filtrados: Vec<&ProcessoLeitura> = itens
        .iter()
        .filter(|item| textos::processo_corresponde_busca(item, busca, idioma))
        .collect();
    ordenacao::ordenar_processos(&mut filtrados, ordem, idioma);
    filtrados
}

/// Processos filtrados pela busca e ordenados como a pagina Detalhes exibe.
pub(crate) fn detalhes_exibidos<'a>(
    itens: &'a [ProcessoLeitura],
    busca: &str,
    idioma: Idioma,
    ordem: &ordenacao::OrdenacaoPagina,
) -> Vec<&'a ProcessoLeitura> {
    let mut filtrados: Vec<&ProcessoLeitura> = itens
        .iter()
        .filter(|item| textos::processo_corresponde_busca(item, busca, idioma))
        .collect();
    ordenacao::ordenar_detalhes(&mut filtrados, ordem, idioma);
    filtrados
}

/// Verdadeiro quando o historico aparece com o filtro e a busca atuais.
pub(crate) fn historico_visivel(
    item: &ItemHistoricoAplicativo,
    mostrar_todos: bool,
    busca: &str,
) -> bool {
    (mostrar_todos || item.tipo == TipoAplicativoHistorico::Pacote)
        && (contem(&item.nome_exibicao, busca) || contem(&item.nome, busca))
}

/// Historico filtrado pela busca e ordenado como a pagina Historico exibe.
pub(crate) fn historico_exibidos(est: &EstadoApp) -> Vec<&ItemHistoricoAplicativo> {
    let Some(leitura) = est.paginas.hist_ultima.as_ref() else {
        return Vec::new();
    };
    let mut itens: Vec<&ItemHistoricoAplicativo> = leitura
        .itens
        .iter()
        .filter(|item| {
            historico_visivel(item, est.config.mostrar_historico_todos, &est.busca)
        })
        .collect();
    ordenacao::ordenar_historico(&mut itens, &est.paginas.ordenacao_historico);
    itens
}

/// Indice exibido do historico com a chave estavel informada.
pub(crate) fn indice_historico(est: &EstadoApp, chave: &str) -> i32 {
    historico_exibidos(est)
        .iter()
        .position(|item| item.chave == chave)
        .map_or(-1, |indice| indice as i32)
}

/// Item de inicializacao na posicao da lista filtrada e ordenada exibida.
pub(crate) fn item_inicializacao_at(
    est: &EstadoApp,
    indice: i32,
) -> Option<gt_core::paginas::ItemInicializacao> {
    if indice < 0 {
        return None;
    }
    inicializacoes_exibidas(est)
        .get(indice as usize)
        .map(|item| (*item).clone())
}

/// Servico na posicao da lista filtrada e ordenada exibida.
pub(crate) fn servico_at(est: &EstadoApp, indice: i32) -> Option<gt_core::paginas::ItemServico> {
    if indice < 0 {
        return None;
    }
    servicos_exibidos(est)
        .get(indice as usize)
        .map(|item| (*item).clone())
}

/// Sessao na posicao da lista filtrada exibida, na mesma ordem da coleta.
pub(crate) fn usuario_at(est: &EstadoApp, indice: i32) -> Option<gt_core::paginas::SessaoUsuario> {
    if indice < 0 {
        return None;
    }
    usuarios_exibidos(est)
        .get(indice as usize)
        .map(|sessao| (*sessao).clone())
}

/// Indice exibido do item de inicializacao com a chave informada.
pub(crate) fn indice_inicializacao(est: &EstadoApp, chave: &str) -> i32 {
    inicializacoes_exibidas(est)
        .iter()
        .position(|item| item.chave == chave)
        .map_or(-1, |indice| indice as i32)
}

/// Indice exibido do servico com o nome interno informado.
pub(crate) fn indice_servico(est: &EstadoApp, nome: &str) -> i32 {
    servicos_exibidos(est)
        .iter()
        .position(|item| item.nome == nome)
        .map_or(-1, |indice| indice as i32)
}

/// Indice exibido da sessao com o identificador informado.
pub(crate) fn indice_usuario(est: &EstadoApp, sessao_id: u32) -> i32 {
    usuarios_exibidos(est)
        .iter()
        .position(|sessao| sessao.sessao_id == sessao_id as i32)
        .map_or(-1, |indice| indice as i32)
}

/// Item de inicializacao pela chave estavel.
pub(crate) fn item_inicializacao_por_chave(
    est: &EstadoApp,
    chave: &str,
) -> Option<ItemInicializacao> {
    est.paginas
        .ini_ultima
        .iter()
        .find(|item| item.chave == chave)
        .cloned()
}

/// Servico escolhido pelo nome interno estavel.
pub(crate) fn servico_selecionado(est: &EstadoApp) -> Option<ItemServico> {
    let nome = est.paginas.servico_selecionado.as_deref()?;
    servico_por_nome(est, nome)
}

/// Servico pelo nome interno estavel.
pub(crate) fn servico_por_nome(est: &EstadoApp, nome: &str) -> Option<ItemServico> {
    est.paginas
        .srv_ultima
        .iter()
        .find(|item| item.nome == nome)
        .cloned()
}

/// Sessao pelo identificador estavel.
pub(crate) fn usuario_por_id(est: &EstadoApp, id: u32) -> Option<SessaoUsuario> {
    est.paginas
        .ses_ultima
        .iter()
        .find(|sessao| sessao.sessao_id == id as i32)
        .cloned()
}

/// Processo da amostra atual que ainda pertence a identidade escolhida.
pub(crate) fn processo_por_identidade(
    est: &EstadoApp,
    identidade: Option<IdentidadeProcesso>,
) -> Option<ProcessoLeitura> {
    let identidade = identidade?;
    est.paginas
        .proc_ultima
        .iter()
        .find(|item| item.tem_identidade(&identidade))
        .cloned()
}

/// Identidade atual de um PID na ultima amostra, para acoes de interface.
pub(crate) fn identidade_por_pid(est: &EstadoApp, pid: u32) -> Option<IdentidadeProcesso> {
    est.paginas
        .proc_ultima
        .iter()
        .find(|item| item.pid == pid)
        .map(ProcessoLeitura::identidade)
}
