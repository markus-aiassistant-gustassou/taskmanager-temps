using System.Diagnostics;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class ProcessoSampler : IDisposable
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
        public bool NomeCompleto;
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
    private readonly ContadoresPdh _pdh = new();
    private Dictionary<int, List<string>> _servicos = new();
    private DateTime _ultimaLeituraServicos = DateTime.MinValue;
    private DateTime _ultimaAmostra = DateTime.MinValue;
    private bool _etwTentado;

    public bool RedeDisponivel => _etw?.Disponivel == true;

    // Diagnóstico de custo por etapa da última amostra (usado pela sonda --perfil).
    internal long DiagEtwMs;
    internal long DiagServicosMs;
    internal long DiagGpuMs;
    internal long DiagRetratoMs;
    internal long DiagJanelasMs;
    internal long DiagLoopMs;
    internal long DiagGetProcessesMs;
    internal long DiagTotaisMs;

    private static long MsDesde(long inicio)
    {
        return (Stopwatch.GetTimestamp() - inicio) * 1000 / Stopwatch.Frequency;
    }

    /// <summary>Encerra a sessão ETW de rede (janela minimizada/escondida); a próxima amostra a recria.</summary>
    public void PausarRede()
    {
        try { _etw?.Dispose(); } catch { }
        _etw = null;
        _etwTentado = false;
        _ultimaAmostra = DateTime.MinValue;
    }

    public (List<ProcessoLeitura> Itens, TotaisSistema Totais) Amostrar(bool nomeCompleto = false)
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
        long tEtapa = Stopwatch.GetTimestamp();
        var redePorPid = _etw?.LerBytesPorSegundo(segundosGlobal) ?? new Dictionary<int, double>();
        DiagEtwMs = MsDesde(tEtapa);

        tEtapa = Stopwatch.GetTimestamp();
        if ((agora - _ultimaLeituraServicos).TotalSeconds > 30)
        {
            _ultimaLeituraServicos = agora;
            try { _servicos = ProcessoNativo.ObterServicosPorPid(); } catch { _servicos = new(); }
        }
        DiagServicosMs = MsDesde(tEtapa);

        _pdh.Registrar("Processor", "% Processor Time");
        _pdh.Registrar("PhysicalDisk", "% Disk Time");
        _pdh.Registrar("Network Interface", "Bytes Total/sec");
        tEtapa = Stopwatch.GetTimestamp();
        var gpu = LerGpuPorPid();
        DiagGpuMs = MsDesde(tEtapa);

        tEtapa = Stopwatch.GetTimestamp();
        var retrato = RetratoProcessos.TentarLer();
        DiagRetratoMs = MsDesde(tEtapa);
        tEtapa = Stopwatch.GetTimestamp();
        Dictionary<int, IntPtr>? janelas = retrato is not null ? MapearJanelas() : null;
        DiagJanelasMs = MsDesde(tEtapa);

        var itens = new List<ProcessoLeitura>();
        var vistos = new HashSet<int>();
        int processadores = Math.Max(1, Environment.ProcessorCount);

        tEtapa = Stopwatch.GetTimestamp();
        Process[] processos;
        try { processos = Process.GetProcesses(); }
        catch { processos = Array.Empty<Process>(); }
        DiagGetProcessesMs = MsDesde(tEtapa);
        tEtapa = Stopwatch.GetTimestamp();

        foreach (var proc in processos)
        {
            using (proc)
            {
                int pid;
                try { pid = proc.Id; } catch { continue; }
                vistos.Add(pid);

                long inicioTicks = 0;
                long ticks = 0;
                ulong leitura = 0, escrita = 0;
                long memoria = 0, memoriaPrivada = 0;
                int threads = 0;
                int identificadores = 0;
                int sessao = 0;
                IntPtr janela = IntPtr.Zero;
                string tituloJanela = "";
                string status = "Em execução";
                RegistroRetrato? reg = null;
                bool usarRetrato = retrato is not null && retrato.TryGetValue(pid, out reg);
                if (usarRetrato)
                {
                    inicioTicks = reg!.InicioTicks;
                    ticks = reg.TicksCpu;
                    leitura = reg.LeituraBytes;
                    escrita = reg.EscritaBytes;
                    memoria = reg.MemoriaBytes;
                    memoriaPrivada = reg.MemoriaPrivadaBytes;
                    threads = reg.Threads;
                    identificadores = reg.Identificadores;
                    sessao = reg.SessaoId;
                    if (janelas is not null && janelas.TryGetValue(pid, out var mapJanela))
                    {
                        janela = mapJanela;
                        // Título da janela não é exibido pelo programa; buscá-lo
                        // a cada amostra trava a coleta em janela que não responde.
                        try { if (IsHungAppWindow(janela)) status = "Não respondendo"; } catch { }
                    }
                }
                else
                {
                    try { inicioTicks = proc.StartTime.ToFileTimeUtc(); } catch { }
                    try { ticks = proc.TotalProcessorTime.Ticks; } catch { }
                    ProcessoNativo.ObterIo(pid, out leitura, out escrita);
                }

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

                var info = ObterInfo(proc, pid, inicioTicks, nomeCompleto);
                string prioridadeTexto = "";
                bool eficiencia = false;
                if (usarRetrato)
                {
                    // Prioridade base do retrato: sem consultar cada processo.
                    int prioridadeBase = reg!.PrioridadeBase;
                    prioridadeTexto = prioridadeBase switch
                    {
                        <= 4 => "Baixa",
                        <= 6 => "Abaixo do normal",
                        <= 9 => "Normal",
                        <= 12 => "Acima do normal",
                        <= 23 => "Alta",
                        _ => "Tempo real",
                    };
                    eficiencia = prioridadeBase <= 4;
                }
                else
                {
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
                }

                if (!usarRetrato)
                {
                    try { if (!proc.Responding) status = "Não respondendo"; } catch { }
                    try { memoria = proc.WorkingSet64; } catch { }
                    try { memoriaPrivada = proc.PrivateMemorySize64; } catch { }
                    try { threads = proc.Threads.Count; } catch { }
                    try
                    {
                        janela = proc.MainWindowHandle;
                        if (janela != IntPtr.Zero) tituloJanela = proc.MainWindowTitle ?? "";
                    }
                    catch { }
                    try { sessao = proc.SessionId; } catch { }
                    identificadores = ProcessoNativo.ObterQuantidadeDeIdentificadores(pid);
                }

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
                    Identificadores = identificadores,
                    ModoEficiencia = eficiencia,
                    Inicio = inicioTicks > 0 ? DateTime.FromFileTimeUtc(inicioTicks) : default,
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

        DiagLoopMs = MsDesde(tEtapa);
        tEtapa = Stopwatch.GetTimestamp();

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
        DiagTotaisMs = MsDesde(tEtapa);
        return (itens, totais);
    }

    private static string NomeConta(int pid, bool completo)
    {
        var (dominio, nome) = ProcessoNativo.ObterConta(pid);
        return Calculos.NomeContaExibicao(dominio, nome, completo);
    }

    private Info ObterInfo(Process proc, int pid, long inicioTicks, bool nomeCompleto)
    {
        if (_info.TryGetValue(pid, out var cache) && cache.InicioTicks == inicioTicks && cache.NomeCompleto == nomeCompleto)
        {
            if (_servicos.TryGetValue(pid, out var listaServicos) && listaServicos.Count > 0)
            {
                cache.PrimeiroServico = listaServicos[0];
            }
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
            Usuario = NomeConta(pid, nomeCompleto),
            Arquitetura = ProcessoNativo.ObterArquitetura(pid),
            Editor = ProcessoNativo.ObterEditorArquivo(caminho),
            NomeExe = nomeExe,
            InicioTicks = inicioTicks,
            PrimeiroServico = primeiroServico,
            ParentPid = ProcessoNativo.ObterProcessoPai(pid),
            NomeCompleto = nomeCompleto,
        };
        _info[pid] = info;
        return info;
    }

}
