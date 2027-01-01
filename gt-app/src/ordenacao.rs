//! Ordenação das listas das páginas pelo cabeçalho clicado.

use std::collections::HashMap;

use gt_core::historico_aplicativos::ItemHistoricoAplicativo;
use gt_core::idioma::Idioma;
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::ProcessoLeitura;

use crate::textos;

/// Coluna e direção escolhidas numa página.
#[derive(Debug, Clone, PartialEq)]
pub struct OrdenacaoPagina {
    /// Nome da coluna ativa, como cpu ou memoria.
    pub coluna: String,
    /// Verdadeiro quando a ordem é da maior para a menor.
    pub decrescente: bool,
}

impl OrdenacaoPagina {
    /// Ordem inicial de uma página, igual ao comportamento sem clique no cabeçalho.
    pub fn padrao(coluna: &str, decrescente: bool) -> Self {
        Self {
            coluna: coluna.to_string(),
            decrescente,
        }
    }

    /// Alterna para a coluna clicada, invertendo a direção quando ela já é a ativa.
    pub fn alternar(&mut self, coluna: &str, padrao_decrescente: bool) {
        let (nova_coluna, nova_decrescente) =
            proxima_ordem(&self.coluna, self.decrescente, coluna, padrao_decrescente);
        self.coluna = nova_coluna;
        self.decrescente = nova_decrescente;
    }
}

/// Próxima coluna e direção ao clicar num cabeçalho.
pub fn proxima_ordem(
    atual: &str,
    atual_decrescente: bool,
    clicada: &str,
    padrao_decrescente: bool,
) -> (String, bool) {
    if atual == clicada {
        (clicada.to_string(), !atual_decrescente)
    } else {
        (clicada.to_string(), padrao_decrescente)
    }
}

/// Uso somado de uma sessão de usuário, para ordenar a página Usuários.
#[derive(Debug, Clone, Copy, Default)]
pub struct AgregadoUso {
    /// Quantidade de processos da sessão.
    pub quantidade: i32,
    /// Soma do percentual de CPU dos processos da sessão.
    pub cpu: f64,
    /// Soma da memória dos processos da sessão.
    pub memoria: i64,
    /// Soma do disco dos processos da sessão.
    pub disco: f64,
    /// Soma da rede dos processos da sessão.
    pub rede: f64,
}

// Nome de comparação de um processo, amigável com reserva para o executável.
fn nome_processo(item: &ProcessoLeitura) -> String {
    if item.nome_amigavel.is_empty() {
        item.nome_executavel.to_lowercase()
    } else {
        item.nome_amigavel.to_lowercase()
    }
}

// Aplica a direção escolhida à comparação principal da coluna.
fn aplicar_direcao(principal: std::cmp::Ordering, decrescente: bool) -> std::cmp::Ordering {
    if decrescente {
        principal.reverse()
    } else {
        principal
    }
}

/// Ordena os processos exibidos pela coluna escolhida.
pub fn ordenar_processos(
    itens: &mut [&ProcessoLeitura],
    ordem: &OrdenacaoPagina,
    idioma: Idioma,
) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "status" => textos::status_processo(idioma, &a.status)
                .cmp(&textos::status_processo(idioma, &b.status)),
            "cpu" => a.cpu_percentual.total_cmp(&b.cpu_percentual),
            "memoria" => a.memoria_bytes.cmp(&b.memoria_bytes),
            "disco" => a.disco_bytes_por_segundo.total_cmp(&b.disco_bytes_por_segundo),
            "rede" => a.rede_bytes_por_segundo.total_cmp(&b.rede_bytes_por_segundo),
            "gpu_memoria" => a.gpu_memoria_bytes.cmp(&b.gpu_memoria_bytes),
            "gpu_motor" => a.gpu_motor_percentual.total_cmp(&b.gpu_motor_percentual),
            _ => nome_processo(a).cmp(&nome_processo(b)),
        };
        aplicar_direcao(principal, ordem.decrescente).then_with(|| nome_processo(a).cmp(&nome_processo(b)))
    });
}

// Nome de comparação de um processo na página Detalhes, já traduzido como a tela mostra.
fn nome_detalhe(item: &ProcessoLeitura, idioma: Idioma) -> String {
    textos::nome_especial(idioma, &item.nome_executavel).to_lowercase()
}

// Descrição de comparação de um processo na página Detalhes, já traduzida.
fn descricao_detalhe(item: &ProcessoLeitura, idioma: Idioma) -> String {
    textos::descricao_especial(idioma, &item.descricao).to_lowercase()
}

/// Ordena os detalhes exibidos pela coluna escolhida.
pub fn ordenar_detalhes(itens: &mut [&ProcessoLeitura], ordem: &OrdenacaoPagina, idioma: Idioma) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "pid" => a.pid.cmp(&b.pid),
            "status" => textos::status_processo(idioma, &a.status)
                .cmp(&textos::status_processo(idioma, &b.status)),
            "usuario" => textos::usuario(idioma, &a.usuario).cmp(&textos::usuario(idioma, &b.usuario)),
            "cpu" => a.cpu_percentual.total_cmp(&b.cpu_percentual),
            "memoria" => a.memoria_privada_bytes.cmp(&b.memoria_privada_bytes),
            "arquitetura" => a.arquitetura.cmp(&b.arquitetura),
            "descricao" => descricao_detalhe(a, idioma).cmp(&descricao_detalhe(b, idioma)),
            _ => nome_detalhe(a, idioma).cmp(&nome_detalhe(b, idioma)),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| nome_detalhe(a, idioma).cmp(&nome_detalhe(b, idioma)))
            .then_with(|| {
                a.nome_executavel.to_lowercase().cmp(&b.nome_executavel.to_lowercase())
            })
    });
}

// Nome de comparação de um aplicativo do histórico.
fn nome_historico(item: &ItemHistoricoAplicativo) -> String {
    if item.nome_exibicao.is_empty() {
        item.nome.to_lowercase()
    } else {
        item.nome_exibicao.to_lowercase()
    }
}

/// Ordena o histórico exibido pela coluna escolhida.
pub fn ordenar_historico(itens: &mut [&ItemHistoricoAplicativo], ordem: &OrdenacaoPagina) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "cpu" => a.cpu_segundos.total_cmp(&b.cpu_segundos),
            "rede" => a.bytes_rede().cmp(&b.bytes_rede()),
            "notificacoes" => a.bytes_notificacoes.cmp(&b.bytes_notificacoes),
            _ => nome_historico(a).cmp(&nome_historico(b)),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| nome_historico(a).cmp(&nome_historico(b)))
    });
}

/// Ordena a inicialização exibida pela coluna escolhida.
pub fn ordenar_inicializacao(
    itens: &mut [&ItemInicializacao],
    ordem: &OrdenacaoPagina,
    idioma: Idioma,
) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "fornecedor" => a.fornecedor.to_lowercase().cmp(&b.fornecedor.to_lowercase()),
            "status" => textos::habilitado(idioma, &a.status).cmp(&textos::habilitado(idioma, &b.status)),
            "impacto" => textos::impacto_inicio(idioma, &a.impacto)
                .cmp(&textos::impacto_inicio(idioma, &b.impacto)),
            _ => a.nome.to_lowercase().cmp(&b.nome.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()))
    });
}

/// Ordena os serviços exibidos pela coluna escolhida.
pub fn ordenar_servicos(itens: &mut [&ItemServico], ordem: &OrdenacaoPagina, idioma: Idioma) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "pid" => a.pid.cmp(&b.pid),
            "descricao" => a.descricao.to_lowercase().cmp(&b.descricao.to_lowercase()),
            "status" => textos::status_servico(idioma, &a.status)
                .cmp(&textos::status_servico(idioma, &b.status)),
            "tipo_inicio" => textos::tipo_inicio(idioma, &a.tipo_inicio)
                .cmp(&textos::tipo_inicio(idioma, &b.tipo_inicio)),
            "conta" => textos::conta(idioma, &a.conta).cmp(&textos::conta(idioma, &b.conta)),
            "grupo" => a.grupo.to_lowercase().cmp(&b.grupo.to_lowercase()),
            _ => a.nome.to_lowercase().cmp(&b.nome.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()))
    });
}

/// Ordena as sessões exibidas pelo uso agregado da sessão.
pub fn ordenar_usuarios(
    itens: &mut [&SessaoUsuario],
    agregados: &HashMap<i32, AgregadoUso>,
    ordem: &OrdenacaoPagina,
    idioma: Idioma,
) {
    if ordem.coluna.is_empty() {
        return;
    }
    let uso = |sessao: &SessaoUsuario| agregados.get(&sessao.sessao_id).copied().unwrap_or_default();
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "status" => textos::status_sessao(idioma, &a.status)
                .cmp(&textos::status_sessao(idioma, &b.status)),
            "cpu" => uso(a).cpu.total_cmp(&uso(b).cpu),
            "memoria" => uso(a).memoria.cmp(&uso(b).memoria),
            "disco" => uso(a).disco.total_cmp(&uso(b).disco),
            "rede" => uso(a).rede.total_cmp(&uso(b).rede),
            _ => a.usuario.to_lowercase().cmp(&b.usuario.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.usuario.to_lowercase().cmp(&b.usuario.to_lowercase()))
    });
}

#[cfg(test)]
#[path = "ordenacao_testes.rs"]
mod test;
