using System.Diagnostics;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed class ProcessoSampler : IDisposable
{
    private sealed class Estado
    {
        public long Ticks;
        public ulong Leitura;
        public ulong Escrita;
        public DateTime Hora;
        public long InicioTicks;
    }

    private sealed class Info
    {
        public string Caminho = "";
        public string Descricao = "";
        public string Amigavel = "";
        public string Usuario = "";
        public string Arquitetura = "";
        public string Editor = "";
        public string NomeExe = "";
        public long InicioTicks;
        public string? PrimeiroServico;
        public int ParentPid;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct MEMORYSTATUSEX
    {
        public uint Length;
        public uint MemoryLoad;
        public ulong TotalPhys;
        public ulong AvailPhys;
        public ulong TotalPageFile;
        public ulong AvailPageFile;
        public ulong TotalVirtual;
        public ulong AvailVirtual;
        public ulong AvailExtendedVirtual;
    }

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX buffer);

    private readonly Dictionary<int, Estado> _anterior = new();
    private readonly Dictionary<int, Info> _info = new();
    private readonly Dictionary<string, PerformanceCounter> _gpuEngine = new();
    private readonly Dictionary<string, PerformanceCounter> _gpuMemoria = new();
    private readonly Dictionary<string, PerformanceCounter> _rede = new();
    private PerformanceCounter? _cpuTotal;
    private PerformanceCounter? _discoPercentual;
    private RedePorProcessoEtw? _etw;
    private Dictionary<int, List<string>> _servicos = new();
    private DateTime _ultimaLeituraServicos = DateTime.MinValue;
    private DateTime _ultimaAmostra = DateTime.MinValue;
    private bool _etwTentado;

    public bool RedeDisponivel => _etw?.Disponivel == true;

    public (List<ProcessoLeitura> Itens, TotaisSistema Totais) Amostrar()
    {
        DateTime agora = DateTime.UtcNow;
        double segundosGlobal = _ultimaAmostra == DateTime.MinValue
            ? 1.0
            : Math.Max(0.05, (agora - _ultimaAmostra).TotalSeconds);
        _ultimaAmostra = agora;

        if (!_etwTentado)
        {
            _etwTentado = true;
            try { _etw = new RedePorProcessoEtw(); } catch { _etw = null; }
        }
        var redePorPid = _etw?.LerBytesPorSegundo(segundosGlobal) ?? new Dictionary<int, double>();

        if ((agora - _ultimaLeituraServicos).TotalSeconds > 30)
        {
            _ultimaLeituraServicos = agora;
            try { _servicos = ProcessoNativo.ObterServicosPorPid(); } catch { _servicos = new(); }
        }

        var gpu = LerGpuPorPid();
        var itens = new List<ProcessoLeitura>();
        var vistos = new HashSet<int>();
        int processadores = Math.Max(1, Environment.ProcessorCount);

        Process[] processos;
        try { processos = Process.GetProcesses(); }
        catch { processos = Array.Empty<Process>(); }

        foreach (var proc in processos)
        {
            using (proc)
            {
                int pid;
                try { pid = proc.Id; } catch { continue; }
                vistos.Add(pid);

                long inicioTicks = 0;
                try { inicioTicks = proc.StartTime.ToFileTimeUtc(); } catch { }
                long ticks = 0;
                try { ticks = proc.TotalProcessorTime.Ticks; } catch { }
                ulong leitura = 0, escrita = 0;
                ProcessoNativo.ObterIo(pid, out leitura, out escrita);

                double cpu = 0;
                double disco = 0;
                double tempoCpu = ticks / (double)TimeSpan.TicksPerSecond;
                if (_anterior.TryGetValue(pid, out var antes) && antes.InicioTicks == inicioTicks)
                {
                    double decorrido = (agora - antes.Hora).TotalSeconds;
                    if (decorrido > 0.02)
                    {
                        cpu = Calculos.PercentualCpu(ticks - antes.Ticks, decorrido, processadores);
                        ulong delta = (leitura >= antes.Leitura ? leitura - antes.Leitura : 0)
                                    + (escrita >= antes.Escrita ? escrita - antes.Escrita : 0);
                        disco = Calculos.TaxaBytesPorSegundo(delta, decorrido);
                    }
                }
                _anterior[pid] = new Estado { Ticks = ticks, Leitura = leitura, Escrita = escrita, Hora = agora, InicioTicks = inicioTicks };

                var info = ObterInfo(proc, pid, inicioTicks);
                string prioridadeTexto = "";
                bool eficiencia = false;
                try
                {
                    var classe = proc.PriorityClass;
                    prioridadeTexto = classe switch
                    {
                        ProcessPriorityClass.Idle => "Baixa",
                        ProcessPriorityClass.BelowNormal => "Abaixo do normal",
                        ProcessPriorityClass.Normal => "Normal",
                        ProcessPriorityClass.AboveNormal => "Acima do normal",
                        ProcessPriorityClass.High => "Alta",
                        ProcessPriorityClass.RealTime => "Tempo real",
                        _ => "Normal",
                    };
                    eficiencia = classe == ProcessPriorityClass.Idle;
                }
                catch { }

                string status = "Em execução";
                try { if (!proc.Responding) status = "Não respondendo"; } catch { }

                long memoria = 0, memoriaPrivada = 0;
                try { memoria = proc.WorkingSet64; } catch { }
                try { memoriaPrivada = proc.PrivateMemorySize64; } catch { }
                int threads = 0;
                try { threads = proc.Threads.Count; } catch { }
                IntPtr janela = IntPtr.Zero;
                string tituloJanela = "";
                try
                {
                    janela = proc.MainWindowHandle;
                    if (janela != IntPtr.Zero) tituloJanela = proc.MainWindowTitle ?? "";
                }
                catch { }
                int sessao = 0;
                try { sessao = proc.SessionId; } catch { }

                var item = new ProcessoLeitura
                {
                    Pid = pid,
                    ParentPid = info.ParentPid,
                    NomeExecutavel = info.NomeExe,
                    NomeAmigavel = info.Amigavel,
                    Caminho = info.Caminho,
                    Descricao = info.Descricao,
                    Editor = info.Editor,
                    Usuario = info.Usuario,
                    SessaoId = sessao,
                    Status = status,
                    Arquitetura = info.Arquitetura,
                    Prioridade = prioridadeTexto,
                    CpuPercentual = pid == 0 ? 0 : cpu,
                    MemoriaBytes = memoria,
                    MemoriaPrivadaBytes = memoriaPrivada,
                    DiscoBytesPorSegundo = disco,
                    RedeBytesPorSegundo = redePorPid.TryGetValue(pid, out var bps) ? bps : 0,
                    Threads = threads,
                    Identificadores = ProcessoNativo.ObterQuantidadeDeIdentificadores(pid),
                    ModoEficiencia = eficiencia,
                    TempoCpuSegundos = tempoCpu,
                    JanelaPrincipal = janela,
                    TituloJanela = tituloJanela,
                };
                item.GpuMemoriaBytes = gpu.TryGetValue(pid, out var g1) ? g1.Memoria : 0;
                item.GpuMotorPercentual = gpu.TryGetValue(pid, out var g2) ? Math.Min(100.0, g2.Motor) : 0;

                if (pid == 0)
                {
                    item.NomeExecutavel = "Interrupções do Sistema";
                    item.NomeAmigavel = "NT Kernel & System";
                    item.Descricao = "Chamadas de procedimento deferidas e rotinas de serviço interrompidas";
                    item.Usuario = "SISTEMA";
                    item.Arquitetura = "x64";
                    item.Status = "Em execução";
                }
                else if (pid == 4)
                {
                    item.NomeExecutavel = "ntoskrnl.exe";
                    item.NomeAmigavel = "NT Kernel & System";
                    item.Descricao = "NT Kernel & System";
                    item.Usuario = "SISTEMA";
                    item.Arquitetura = "x64";
                }
                item.Grupo = Calculos.NomeDoGrupo(pid, item.NomeExecutavel, item.NomeAmigavel, info.PrimeiroServico);
                itens.Add(item);
            }
        }

        foreach (int pid in _anterior.Keys.Where(k => !vistos.Contains(k)).ToList())
        {
            _anterior.Remove(pid);
            _info.Remove(pid);
        }

        var totais = new TotaisSistema
        {
            CpuPercentual = LerValor(ref _cpuTotal, "Processor", "% Processor Time", "_Total"),
            DiscoPercentual = LerValor(ref _discoPercentual, "PhysicalDisk", "% Disk Time", "_Total"),
            Processos = itens.Count,
            Threads = itens.Sum(i => i.Threads),
            Identificadores = itens.Sum(i => i.Identificadores),
            RedeBytesPorSegundo = LerRedeTotal(itens),
            GpuPercentual = Math.Min(100.0, gpu.Values.Sum(v => v.Motor)),
            GpuMemoriaBytes = gpu.Values.Sum(v => v.Memoria),
        };
        var mem = new MEMORYSTATUSEX { Length = (uint)Marshal.SizeOf<MEMORYSTATUSEX>() };
        if (GlobalMemoryStatusEx(ref mem))
        {
            totais.MemoriaTotalBytes = (long)mem.TotalPhys;
            totais.MemoriaEmUsoBytes = (long)(mem.TotalPhys - mem.AvailPhys);
        }
        return (itens, totais);
    }

    private Info ObterInfo(Process proc, int pid, long inicioTicks)
    {
        if (_info.TryGetValue(pid, out var cache) && cache.InicioTicks == inicioTicks)
        {
            return cache;
        }
        string caminho = ProcessoNativo.ObterCaminhoImagem(pid) ?? "";
        if (caminho.Length == 0)
        {
            try { caminho = proc.MainModule?.FileName ?? ""; } catch { }
        }
        if (caminho.StartsWith("\\Device\\", StringComparison.OrdinalIgnoreCase) || caminho.StartsWith("\\??\\", StringComparison.Ordinal))
        {
            // Caminho de dispositivo sem letra: mantém só para exibição futura.
        }
        string descricao = ProcessoNativo.ObterDescricaoArquivo(caminho);
        string nomeProc = "";
        try { nomeProc = proc.ProcessName ?? ""; } catch { }
        string amigavel = !string.IsNullOrWhiteSpace(descricao) ? descricao : nomeProc;
        string nomeExe = !string.IsNullOrWhiteSpace(caminho)
            ? Path.GetFileName(caminho)
            : (nomeProc.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) ? nomeProc : nomeProc + ".exe");
        string? primeiroServico = null;
        if (_servicos.TryGetValue(pid, out var lista) && lista.Count > 0)
        {
            primeiroServico = lista[0];
        }
        var info = new Info
        {
            Caminho = caminho,
            Descricao = descricao,
            Amigavel = amigavel,
            Usuario = ProcessoNativo.ObterUsuario(pid),
            Arquitetura = ProcessoNativo.ObterArquitetura(pid),
            Editor = ProcessoNativo.ObterEditorArquivo(caminho),
            NomeExe = nomeExe,
            InicioTicks = inicioTicks,
            PrimeiroServico = primeiroServico,
            ParentPid = ProcessoNativo.ObterProcessoPai(pid),
        };
        _info[pid] = info;
        return info;
    }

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
