using System.Diagnostics;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>Executa um processo externo curto respeitando o tempo limite.</summary>
public static class ProcessoExterno
{
    /// <summary>Devolve a saída padrão aparada, ou null em erro ou estouro de tempo.</summary>
    public static string? Executar(string caminho, string argumentos, int tempoLimiteMs)
    {
        try
        {
            var ps = new ProcessStartInfo(caminho, argumentos)
            {
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
                CreateNoWindow = true,
            };
            using var proc = Process.Start(ps);
            if (proc is null)
            {
                return null;
            }
            var saida = proc.StandardOutput.ReadToEndAsync();
            var erro = proc.StandardError.ReadToEndAsync();
            if (!proc.WaitForExit(tempoLimiteMs))
            {
                try { proc.Kill(entireProcessTree: true); } catch { }
                try { proc.WaitForExit(2000); } catch { }
                return null;
            }
            try
            {
                return saida.Wait(1000) ? saida.Result.Trim() : null;
            }
            catch
            {
                return null;
            }
        }
        catch
        {
            return null;
        }
    }
}
