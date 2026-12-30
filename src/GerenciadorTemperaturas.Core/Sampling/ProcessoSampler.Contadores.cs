using System.Diagnostics;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class ProcessoSampler : IDisposable
{
    private Dictionary<int, (long Memoria, double Motor)> LerGpuPorPid()
    {
        var resultado = new Dictionary<int, (long Memoria, double Motor)>();
        if (_pdh.Disponivel)
        {
            _pdh.Registrar("GPU Process Memory", "Local Usage");
            _pdh.Registrar("GPU Engine", "Utilization Percentage");
            _pdh.Coletar();
            foreach (string nome in _pdh.Instancias("GPU Process Memory"))
            {
                if (!ContadoresPdh.TentarPid(nome, out int pid)) continue;
                long valor = (long)_pdh.Ler("GPU Process Memory", "Local Usage", nome);
                if (valor > 0)
                {
                    var atual = resultado.GetValueOrDefault(pid);
                    resultado[pid] = (atual.Memoria + valor, atual.Motor);
                }
            }
            foreach (string nome in _pdh.Instancias("GPU Engine"))
            {
                if (!ContadoresPdh.TentarPid(nome, out int pid)) continue;
                double valor = _pdh.Ler("GPU Engine", "Utilization Percentage", nome);
                if (valor > 0.01)
                {
                    var atual = resultado.GetValueOrDefault(pid);
                    resultado[pid] = (atual.Memoria, atual.Motor + valor);
                }
            }
            return resultado;
        }

        // Reserva: contadores individuais, como antes.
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
        if (_pdh.Disponivel)
        {
            double somaPdh = 0;
            foreach (string nome in _pdh.Instancias("Network Interface"))
            {
                somaPdh += _pdh.Ler("Network Interface", "Bytes Total/sec", nome);
            }
            if (somaPdh > 0) return somaPdh;
            return itens.Sum(i => i.RedeBytesPorSegundo);
        }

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
        return ContadoresPdh.TentarPid(instancia, out pid);
    }

    private double LerValor(ref PerformanceCounter? campo, string categoria, string contador, string instancia)
    {
        if (_pdh.Disponivel)
        {
            _pdh.Registrar(categoria, contador);
            return _pdh.Ler(categoria, contador, instancia);
        }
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
        _pdh.Dispose();
        foreach (var mapa in new[] { _gpuEngine, _gpuMemoria, _rede })
        {
            foreach (var c in mapa.Values) { try { c.Dispose(); } catch { } }
            mapa.Clear();
        }
        try { _cpuTotal?.Dispose(); } catch { }
        try { _discoPercentual?.Dispose(); } catch { }
    }
}
