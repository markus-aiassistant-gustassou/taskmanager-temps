using System.Diagnostics;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class ProcessoSampler : IDisposable
{
    private Dictionary<int, (long Memoria, double Motor)> LerGpuPorPid()
    {
        var resultado = new Dictionary<int, (long Memoria, double Motor)>();
        try
        {
            var catMem = new PerformanceCounterCategory("GPU Process Memory");
            var nomesMem = catMem.GetInstanceNames();
            foreach (var nome in nomesMem)
            {
                if (!TryParsePid(nome, out int pid)) continue;
                try
                {
                    var contador = ObterContador(_gpuMemoria, "GPU Process Memory", "Local Usage", nome);
                    long valor = (long)contador.NextValue();
                    if (valor > 0)
                    {
                        var atual = resultado.GetValueOrDefault(pid);
                        resultado[pid] = (atual.Memoria + valor, atual.Motor);
                    }
                }
                catch { RemoverContador(_gpuMemoria, nome); }
            }
            LimparAusentes(_gpuMemoria, nomesMem);
        }
        catch { }

        try
        {
            var cat = new PerformanceCounterCategory("GPU Engine");
            var nomes = cat.GetInstanceNames();
            foreach (var nome in nomes)
            {
                if (!TryParsePid(nome, out int pid)) continue;
                try
                {
                    var contador = ObterContador(_gpuEngine, "GPU Engine", "Utilization Percentage", nome);
                    double valor = contador.NextValue();
                    if (valor > 0.01)
                    {
                        var atual = resultado.GetValueOrDefault(pid);
                        resultado[pid] = (atual.Memoria, atual.Motor + valor);
                    }
                }
                catch { RemoverContador(_gpuEngine, nome); }
            }
            LimparAusentes(_gpuEngine, nomes);
        }
        catch { }
        return resultado;
    }

    private double LerRedeTotal(List<ProcessoLeitura> itens)
    {
        try
        {
            var cat = new PerformanceCounterCategory("Network Interface");
            var nomes = cat.GetInstanceNames();
            double soma = 0;
            foreach (var nome in nomes)
            {
                try
                {
                    var contador = ObterContador(_rede, "Network Interface", "Bytes Total/sec", nome);
                    soma += contador.NextValue();
                }
                catch { RemoverContador(_rede, nome); }
            }
            LimparAusentes(_rede, nomes);
            if (soma > 0) return soma;
        }
        catch { }
        return itens.Sum(i => i.RedeBytesPorSegundo);
    }

    private static PerformanceCounter ObterContador(Dictionary<string, PerformanceCounter> mapa, string categoria, string contador, string instancia)
    {
        if (!mapa.TryGetValue(instancia, out var existente))
        {
            existente = new PerformanceCounter(categoria, contador, instancia, true);
            mapa[instancia] = existente;
        }
        return existente;
    }

    private static void RemoverContador(Dictionary<string, PerformanceCounter> mapa, string instancia)
    {
        if (mapa.TryGetValue(instancia, out var c))
        {
            try { c.Dispose(); } catch { }
            mapa.Remove(instancia);
        }
    }

    private static void LimparAusentes(Dictionary<string, PerformanceCounter> mapa, string[] nomes)
    {
        var conjunto = new HashSet<string>(nomes);
        foreach (string chave in mapa.Keys.Where(k => !conjunto.Contains(k)).ToList())
        {
            RemoverContador(mapa, chave);
        }
    }

    private static bool TryParsePid(string instancia, out int pid)
    {
        pid = 0;
        var partes = instancia.Split('_');
        return partes.Length > 1 && partes[0] == "pid" && int.TryParse(partes[1], out pid);
    }

    private static double LerValor(ref PerformanceCounter? campo, string categoria, string contador, string instancia)
    {
        try
        {
            campo ??= new PerformanceCounter(categoria, contador, instancia, true);
            return campo.NextValue();
        }
        catch
        {
            return 0;
        }
    }

    public void Dispose()
    {
        _etw?.Dispose();
        _etw = null;
        foreach (var mapa in new[] { _gpuEngine, _gpuMemoria, _rede })
        {
            foreach (var c in mapa.Values) { try { c.Dispose(); } catch { } }
            mapa.Clear();
        }
        try { _cpuTotal?.Dispose(); } catch { }
        try { _discoPercentual?.Dispose(); } catch { }
    }
}
