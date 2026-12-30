using System.Diagnostics;
using System.Runtime.InteropServices;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>
/// Contadores de desempenho do Windows (PDH) em uma única consulta:
/// uma coleta por amostra para todas as categorias, em vez de um
/// PerformanceCounter por instância consultado separadamente.
/// </summary>
internal sealed class ContadoresPdh : IDisposable
{
    [StructLayout(LayoutKind.Sequential)]
    private struct PDH_FMT_COUNTERVALUE
    {
        public uint Status;
        public double Valor;
    }

    [DllImport("pdh.dll", CharSet = CharSet.Unicode)]
    private static extern uint PdhOpenQueryW(string? fonteDados, IntPtr reservado, out IntPtr consulta);

    [DllImport("pdh.dll", CharSet = CharSet.Unicode)]
    private static extern uint PdhAddEnglishCounterW(IntPtr consulta, string caminho, IntPtr reservado, out IntPtr contador);

    [DllImport("pdh.dll")]
    private static extern uint PdhCollectQueryData(IntPtr consulta);

    [DllImport("pdh.dll")]
    private static extern uint PdhGetFormattedCounterValue(IntPtr contador, uint formato, out uint status, out PDH_FMT_COUNTERVALUE valor);

    [DllImport("pdh.dll")]
    private static extern uint PdhRemoveCounter(IntPtr contador);

    [DllImport("pdh.dll")]
    private static extern uint PdhCloseQuery(IntPtr consulta);

    private const uint FormatoDouble = 0x00000200;
    private static readonly TimeSpan IntervaloExpansao = TimeSpan.FromSeconds(5);
    private static readonly string[] SemInstancias = Array.Empty<string>();

    private IntPtr _consulta;
    private readonly Dictionary<string, (string Categoria, string Contador)> _desejados = new(StringComparer.Ordinal);
    private readonly Dictionary<string, IntPtr> _contadores = new(StringComparer.Ordinal);
    private readonly Dictionary<string, HashSet<string>> _instancias = new(StringComparer.Ordinal);
    private readonly Dictionary<string, DateTime> _ultimaExpansao = new(StringComparer.Ordinal);

    public ContadoresPdh()
    {
        try
        {
            Disponivel = PdhOpenQueryW(null, IntPtr.Zero, out _consulta) == 0 && _consulta != IntPtr.Zero;
        }
        catch
        {
            Disponivel = false;
        }
    }

    public bool Disponivel { get; private set; }

    public void Registrar(string categoria, string contador)
    {
        _desejados[categoria + "|" + contador] = (categoria, contador);
    }

    public bool Coletar()
    {
        if (!Disponivel) return false;
        try
        {
            AtualizarInstanciasSePreciso();
            return PdhCollectQueryData(_consulta) == 0;
        }
        catch
        {
            Disponivel = false;
            return false;
        }
    }

    /// <summary>Instâncias conhecidas da categoria na última expansão (a cada 5 s).</summary>
    public IReadOnlyCollection<string> Instancias(string categoria)
    {
        return _instancias.TryGetValue(categoria, out var conjunto) ? conjunto : SemInstancias;
    }

    public double Ler(string categoria, string contador, string instancia)
    {
        if (!_contadores.TryGetValue(categoria + "|" + contador + "|" + instancia, out var contadorHandle))
        {
            return 0;
        }
        try
        {
            if (PdhGetFormattedCounterValue(contadorHandle, FormatoDouble, out uint status, out var valor) != 0) return 0;
            if (status != 0 || double.IsNaN(valor.Valor) || double.IsInfinity(valor.Valor)) return 0;
            return valor.Valor;
        }
        catch
        {
            return 0;
        }
    }

    /// <summary>PID de um nome de instância de GPU ("pid_1234_luid_...").</summary>
    public static bool TentarPid(string instancia, out int pid)
    {
        pid = 0;
        if (string.IsNullOrEmpty(instancia) || !instancia.StartsWith("pid_", StringComparison.Ordinal)) return false;
        var resto = instancia.AsSpan(4);
        int fim = resto.IndexOf('_');
        if (fim <= 0) return false;
        return int.TryParse(resto[..fim], out pid);
    }

    private void AtualizarInstanciasSePreciso()
    {
        var categorias = new HashSet<string>(StringComparer.Ordinal);
        foreach (var par in _desejados.Values) categorias.Add(par.Categoria);

        foreach (string categoria in categorias)
        {
            bool precisa = !_instancias.ContainsKey(categoria)
                || (DateTime.UtcNow - _ultimaExpansao.GetValueOrDefault(categoria, DateTime.MinValue)) >= IntervaloExpansao;
            if (!precisa) continue;

            string[] nomes;
            try
            {
                nomes = new PerformanceCounterCategory(categoria).GetInstanceNames();
            }
            catch
            {
                nomes = Array.Empty<string>();
            }
            _ultimaExpansao[categoria] = DateTime.UtcNow;
            var novoConjunto = new HashSet<string>(nomes, StringComparer.Ordinal);

            if (_instancias.TryGetValue(categoria, out var atual) && atual.SetEquals(novoConjunto))
            {
                continue;
            }

            // Remove os contadores das instâncias que sumiram.
            var remover = new List<string>();
            foreach (var par in _contadores)
            {
                int sep1 = par.Key.IndexOf('|');
                int sep2 = par.Key.IndexOf('|', sep1 + 1);
                string catPar = par.Key[..sep1];
                string instPar = par.Key[(sep2 + 1)..];
                if (catPar == categoria && !novoConjunto.Contains(instPar)) remover.Add(par.Key);
            }
            foreach (string chave in remover)
            {
                try { PdhRemoveCounter(_contadores[chave]); } catch { }
                _contadores.Remove(chave);
            }

            // Adiciona os contadores das instâncias novas (ou que faltavam).
            foreach (var (catPar, contador) in _desejados.Values)
            {
                if (catPar != categoria) continue;
                foreach (string instancia in nomes)
                {
                    string chave = categoria + "|" + contador + "|" + instancia;
                    if (_contadores.ContainsKey(chave)) continue;
                    string caminho = "\\" + categoria + "(" + instancia + ")\\" + contador;
                    try
                    {
                        if (PdhAddEnglishCounterW(_consulta, caminho, IntPtr.Zero, out var handle) == 0 && handle != IntPtr.Zero)
                        {
                            _contadores[chave] = handle;
                        }
                    }
                    catch { }
                }
            }
            _instancias[categoria] = novoConjunto;
        }
    }

    public void Dispose()
    {
        if (_consulta != IntPtr.Zero)
        {
            try { PdhCloseQuery(_consulta); } catch { }
            _consulta = IntPtr.Zero;
        }
        Disponivel = false;
        _contadores.Clear();
    }
}
