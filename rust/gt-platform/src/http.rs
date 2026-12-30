//! Cliente HTTP minimo para a atualizacao, sobre ureq com TLS nativo.

use std::io::Read;
use std::time::Duration;

/// Resposta HTTP aberta para leitura em fluxo.
pub(crate) struct RespostaHttp {
    /// Codigo HTTP devolvido pelo servidor.
    pub status: u16,
    /// Tamanho declarado pelo servidor, quando houver.
    pub tamanho: Option<u64>,
    /// Fluxo do corpo da resposta.
    pub corpo: Box<dyn Read + Send + Sync + 'static>,
}

/// Falha de rede ou status HTTP fora da faixa de sucesso.
#[derive(Debug)]
pub(crate) enum ErroHttp {
    /// O servidor respondeu com um codigo fora de 2xx.
    Status(u16),
    /// Falha de conexao, TLS ou leitura.
    Transporte,
}

/// Agente com limite total, de conexao e de leitura em segundos.
pub(crate) fn agente(segundos_total: u64, segundos_leitura: u64) -> ureq::Agent {
    let construtor = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout(Duration::from_secs(segundos_total))
        .timeout_read(Duration::from_secs(segundos_leitura));
    match ureq::native_tls::TlsConnector::new() {
        Ok(conector) => construtor
            .tls_connector(std::sync::Arc::new(conector))
            .build(),
        Err(_) => construtor.build(),
    }
}

/// Faz um GET e devolve a resposta sem consumir o corpo.
pub(crate) fn obter(
    url: &str,
    cabecalhos: &[(&str, &str)],
    agente: &ureq::Agent,
) -> Result<RespostaHttp, ErroHttp> {
    let mut pedido = agente.get(url);
    for (nome, valor) in cabecalhos {
        pedido = pedido.set(nome, valor);
    }
    match pedido.call() {
        Ok(resposta) => Ok(RespostaHttp {
            status: resposta.status(),
            tamanho: resposta
                .header("Content-Length")
                .and_then(|v| v.trim().parse::<u64>().ok()),
            corpo: resposta.into_reader(),
        }),
        Err(ureq::Error::Status(codigo, _)) => Err(ErroHttp::Status(codigo)),
        Err(ureq::Error::Transport(falha)) => {
            if std::env::var_os("GT_DEBUG_HTTP").is_some() {
                eprintln!("[http] {url}: {falha}");
            }
            Err(ErroHttp::Transporte)
        }
    }
}
