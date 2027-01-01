//! Tipos e agregacao do historico de aplicativos lido do SRUM.

/// Periodo padrao do historico, em segundos: 30 dias.
pub const PERIODO_SEGUNDOS: i64 = 30 * 86_400;

/// Tipo de aplicativo no banco SRUM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoAplicativoHistorico {
    /// Programa executavel.
    Programa,
    /// Servico do Windows.
    Servico,
    /// Pacote de aplicativo.
    Pacote,
}

/// Uso de um aplicativo em um registro do SRUM, antes da agregacao.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistroUsoSrum {
    /// Instante do registro em segundos desde a epoca Unix (UTC).
    pub momento_unix: i64,
    /// Tipo do aplicativo.
    pub tipo: TipoAplicativoHistorico,
    /// Nome bruto do provedor, caminho NT para programas.
    pub nome_app: String,
    /// SID do usuario quando conhecido.
    pub sid: Option<String>,
    /// Ciclos de CPU no intervalo.
    pub ciclos: u64,
    /// Bytes enviados.
    pub bytes_enviados: u64,
    /// Bytes recebidos.
    pub bytes_recebidos: u64,
    /// Bytes de notificacoes.
    pub bytes_notificacoes: u64,
}

/// Uso de um aplicativo somado em todo o periodo.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemHistoricoAplicativo {
    /// Chave estavel do aplicativo.
    pub chave: String,
    /// Nome curto derivado do registro.
    pub nome: String,
    /// Nome amigavel exibido, quando resolvido.
    pub nome_exibicao: String,
    /// Tipo do aplicativo.
    pub tipo: TipoAplicativoHistorico,
    /// Caminho DOS da imagem quando resolvido e existente.
    pub caminho_imagem: String,
    /// Tempo de CPU em segundos.
    pub cpu_segundos: f64,
    /// Bytes enviados no periodo.
    pub bytes_enviados: u64,
    /// Bytes recebidos no periodo.
    pub bytes_recebidos: u64,
    /// Bytes de notificacoes no periodo.
    pub bytes_notificacoes: u64,
}

impl ItemHistoricoAplicativo {
    /// Total de rede enviada e recebida.
    pub fn bytes_rede(&self) -> u64 {
        self.bytes_enviados.saturating_add(self.bytes_recebidos)
    }
}

/// Resultado completo da leitura do historico.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HistoricoAplicativosLeitura {
    /// Inicio do periodo em segundos Unix (UTC).
    pub desde_unix: i64,
    /// Verdadeiro quando contas de sistema foram incluidas.
    pub inclui_contas_sistema: bool,
    /// Itens somados por aplicativo.
    pub itens: Vec<ItemHistoricoAplicativo>,
}

/// Erro de leitura do historico, com a mensagem para diagnostico.
#[derive(Debug, thiserror::Error)]
pub enum ErroHistorico {
    /// Leitura indisponivel neste Windows (srumapi.dll ou funcao ausente).
    #[error("{0}")]
    Indisponivel(String),
    /// Falha ao consultar o SRUM neste Windows.
    #[error("{0}")]
    Falha(String),
}

#[cfg(test)]
mod test {
    use super::*;

    // Total de rede soma enviado e recebido com saturacao.
    #[test]
    fn bytes_rede_soma() {
        let item = ItemHistoricoAplicativo {
            chave: String::new(),
            nome: String::new(),
            nome_exibicao: String::new(),
            tipo: TipoAplicativoHistorico::Programa,
            caminho_imagem: String::new(),
            cpu_segundos: 0.0,
            bytes_enviados: 1000,
            bytes_recebidos: 5000,
            bytes_notificacoes: 0,
        };
        assert_eq!(item.bytes_rede(), 6000);
    }
}
