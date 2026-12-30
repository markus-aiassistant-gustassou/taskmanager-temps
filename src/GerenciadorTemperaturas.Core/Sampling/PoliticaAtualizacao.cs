namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>Páginas do programa para fins de coleta (espelho do enum da janela).</summary>
internal enum PaginaColeta
{
    Processos,
    Desempenho,
    Temperaturas,
    Historico,
    Inicializacao,
    Usuarios,
    Detalhes,
    Servicos,
    Configuracoes,
}

/// <summary>O que pode ser coletado na página visível.</summary>
internal readonly struct PoliticaColeta
{
    public bool Processos { get; init; }
    public bool Desempenho { get; init; }
    public bool SensoresCpuGpu { get; init; }
    public bool SensoresCompletos { get; init; }
    public bool Usuarios { get; init; }
    public bool InicializacaoUmaVez { get; init; }
    public bool ServicosPeriodico { get; init; }
    public bool HistoricoPeriodico { get; init; }
}

/// <summary>
/// Única regra de coleta: janela escondida ou minimizada não coleta nada;
/// cada página visível coleta somente o que mostra.
/// </summary>
internal static class PoliticaAtualizacao
{
    public static PoliticaColeta Para(PaginaColeta pagina, bool janelaVisivel)
    {
        return Para(pagina, janelaVisivel, pausado: false);
    }

    public static PoliticaColeta Para(PaginaColeta pagina, bool janelaVisivel, bool pausado)
    {
        if (!janelaVisivel || pausado)
        {
            return default;
        }
        return pagina switch
        {
            PaginaColeta.Processos => new PoliticaColeta { Processos = true },
            PaginaColeta.Detalhes => new PoliticaColeta { Processos = true },
            PaginaColeta.Usuarios => new PoliticaColeta { Processos = true, Usuarios = true },
            PaginaColeta.Desempenho => new PoliticaColeta { Desempenho = true, SensoresCpuGpu = true },
            PaginaColeta.Temperaturas => new PoliticaColeta { SensoresCompletos = true },
            PaginaColeta.Inicializacao => new PoliticaColeta { InicializacaoUmaVez = true },
            PaginaColeta.Servicos => new PoliticaColeta { ServicosPeriodico = true },
            PaginaColeta.Historico => new PoliticaColeta { HistoricoPeriodico = true },
            _ => default,
        };
    }
}
