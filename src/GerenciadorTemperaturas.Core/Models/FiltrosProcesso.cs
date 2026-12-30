namespace GerenciadorTemperaturas.Core.Models;

/// <summary>Filtros rápidos sobre a amostra já lida, sem custo novo de coleta.</summary>
internal static class FiltrosProcesso
{
    public const string SemResposta = "semresposta";
    public const string Rede = "rede";
    public const string Gpu = "gpu";
    public const string Disco = "disco";
    public const string SemEditor = "semeditor";

    public static bool Passa(ProcessoLeitura item, IReadOnlyCollection<string>? filtros)
    {
        if (filtros is null || filtros.Count == 0) return true;
        foreach (string filtro in filtros)
        {
            bool ok = filtro switch
            {
                SemResposta => item.Status == "Não respondendo",
                Rede => item.RedeBytesPorSegundo > 0,
                Gpu => item.GpuMemoriaBytes > 0 || item.GpuMotorPercentual > 0,
                Disco => item.DiscoBytesPorSegundo > 0,
                SemEditor => string.IsNullOrWhiteSpace(item.Editor),
                _ => true,
            };
            if (!ok) return false;
        }
        return true;
    }
}
