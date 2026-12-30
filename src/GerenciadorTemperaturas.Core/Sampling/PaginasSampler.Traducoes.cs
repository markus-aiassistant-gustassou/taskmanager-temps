using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

public static partial class PaginasSampler
{
    internal static string TraduzirTipoInicio(int inicio, int atraso)
    {
        return inicio switch
        {
            0 => "Inicialização",
            1 => "Sistema",
            2 => atraso == 1 ? "Automático (atraso)" : "Automático",
            3 => "Manual",
            4 => "Desabilitado",
            _ => "Desconhecido",
        };
    }

    internal static string TraduzirConta(string? conta)
    {
        if (string.IsNullOrWhiteSpace(conta)) return "";
        string limpa = conta.Trim();
        if (string.Equals(limpa, "LocalSystem", StringComparison.OrdinalIgnoreCase)) return "Sistema local";
        if (string.Equals(limpa, @"NT AUTHORITY\LocalService", StringComparison.OrdinalIgnoreCase)) return "Serviço local";
        if (string.Equals(limpa, @"NT AUTHORITY\NetworkService", StringComparison.OrdinalIgnoreCase)) return "Serviço de rede";
        if (limpa.StartsWith(@".\", StringComparison.Ordinal)) return limpa[2..];
        return limpa;
    }

    internal static string TraduzirEstadoSessao(uint codigo)
    {
        return SessoesWindows.TraduzirEstado(codigo);
    }

}
