//! Erros e resultado de inicializacao da sessao com o driver HAWK.

/// Erros de comunicacao com o driver HAWK.
#[derive(Debug, thiserror::Error)]
pub enum ErroHawk {
    /// O dispositivo do driver nao abriu.
    #[error("nao foi possivel abrir o dispositivo HAWK (erro {0})")]
    SemDriver(i32),
    /// Uma chamada de controle ao driver falhou.
    #[error("a chamada {funcao} ao HAWK falhou (erro {codigo})")]
    FalhaIoctl {
        /// Nome da chamada feita.
        funcao: String,
        /// Codigo de erro do Windows.
        codigo: i32,
    },
    /// O driver respondeu com pacote menor ou versao diferente do esperado.
    #[error("resposta invalida de {funcao}: esperado {requerido} bytes, retornado {retornado}")]
    RespostaInvalida {
        /// Nome da chamada feita.
        funcao: String,
        /// Tamanho minimo esperado.
        requerido: u32,
        /// Bytes retornados pelo driver.
        retornado: u32,
    },
    /// A inicializacao da sessao foi recusada pelo driver.
    #[error("inicializacao HAWK recusada (estado {estado}, status {status})")]
    InicializacaoRecusada {
        /// Estado devolvido pelo driver.
        estado: u32,
        /// Status nativo devolvido pelo driver.
        status: i32,
    },
    /// Uma etapa do gerenciador de servicos falhou.
    #[error("servico HAWK: etapa {etapa} falhou (erro {codigo})")]
    ServicoFalhou {
        /// Etapa executada.
        etapa: String,
        /// Codigo de erro do Windows.
        codigo: i32,
    },
    /// O arquivo do driver nao existe no caminho esperado.
    #[error("arquivo do driver HAWK nao encontrado: {0}")]
    ArquivoAusente(String),
}

/// Resultado da inicializacao da sessao (DriverInitializationResult).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ResultadoInicializacao {
    /// Tamanho da estrutura devolvida.
    pub tamanho: u32,
    /// Versao da estrutura.
    pub versao: u32,
    /// Estado da inicializacao.
    pub estado: u32,
    /// Ultima etapa concluida ou com falha.
    pub etapa: u32,
    /// Status nativo.
    pub status: i32,
    /// Numero de tentativas completas.
    pub tentativa: u32,
}
