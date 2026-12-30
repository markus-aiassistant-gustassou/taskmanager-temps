using System.Diagnostics;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed class DiscoLeitura
{
    public string Chave { get; set; } = "";
    public string Modelo { get; set; } = "";
    public string Letra { get; set; } = "";
    public string Tipo { get; set; } = "";
    public string Interface { get; set; } = "";
    public long CapacidadeBytes { get; set; }
    public bool DiscoDoSistema { get; set; }
    public bool ArquivoDePagina { get; set; }
    public double AtividadePercentual { get; set; }
    public double LeituraBytesPorSegundo { get; set; }
    public double EscritaBytesPorSegundo { get; set; }
    public double TempoRespostaMs { get; set; }
    public double TemperaturaC { get; set; }
    public bool TemTemperatura { get; set; }
}

public sealed class AdaptadorRedeLeitura
{
    public string Nome { get; set; } = "";
    public string Descricao { get; set; } = "";
    public double EnvioBytesPorSegundo { get; set; }
    public double RecebimentoBytesPorSegundo { get; set; }
}

public sealed class DesempenhoLeitura
{
    public int Processos { get; set; }
    public int Threads { get; set; }
    public int Identificadores { get; set; }
    public double CpuPercentual { get; set; }
    public double CpuVelocidadeGhz { get; set; }
    public double MemoriaPercentual { get; set; }
    public long MemoriaEmUsoBytes { get; set; }
    public long MemoriaTotalBytes { get; set; }
    public long MemoriaDisponivelBytes { get; set; }
    public long MemoriaConfirmadaBytes { get; set; }
    public long MemoriaEmCacheBytes { get; set; }
    public long MemoriaReservadaPaginavel { get; set; }
    public long MemoriaReservadaNaoPaginavel { get; set; }
    public long MemoriaCompactadaBytes { get; set; }
    public double GpuPercentual { get; set; }
    public double GpuMotor3d { get; set; }
    public double GpuMotorCopy { get; set; }
    public double GpuMotorEncode { get; set; }
    public double GpuMotorDecode { get; set; }
    public long GpuDedicadaBytes { get; set; }
    public long GpuCompartilhadaBytes { get; set; }
    public string GpuNome { get; set; } = "";
    public long GpuDedicadaTotalBytes { get; set; }
    public double GpuTemperatura { get; set; }
    public bool GpuTemTemperatura { get; set; }
    public double CpuTemperatura { get; set; }
    public bool CpuTemTemperatura { get; set; }
    public List<DiscoLeitura> Discos { get; set; } = new();
    public List<AdaptadorRedeLeitura> Redes { get; set; } = new();
    public double RedeTotalBytesPorSegundo { get; set; }
    public double DiscoTotalPercentual { get; set; }
}

public sealed partial class DesempenhoSampler : IDisposable
{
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

    [StructLayout(LayoutKind.Sequential)]
    private struct PERFORMANCE_INFORMATION
    {
        public uint cb;
        public nuint CommitTotal;
        public nuint CommitLimit;
        public nuint CommitPeak;
        public nuint PhysicalTotal;
        public nuint PhysicalAvailable;
        public nuint SystemCache;
        public nuint KernelTotal;
        public nuint KernelPaged;
        public nuint KernelNonpaged;
        public nuint PageSize;
        public uint HandleCount;
        public uint ProcessCount;
        public uint ThreadCount;
    }

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX buffer);

    [DllImport("psapi.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetPerformanceInfo(out PERFORMANCE_INFORMATION info, uint tamanho);

    private readonly Dictionary<string, PerformanceCounter> _contadores = new();
    private readonly Dictionary<string, double> _anteriorTempoDisco = new();
    private readonly Dictionary<string, PerformanceCounter> _gpuEngines = new();
    private readonly Dictionary<string, PerformanceCounter> _gpuMotores = new();
    private readonly ContadoresPdh _pdh = new();
    private double? _velMaxGhzCache;
    private DateTime _ultima = DateTime.MinValue;

    /// <summary>Leitor injetável de contadores usado só pelos testes.</summary>
    internal Func<string, string, string, double>? LeitorContadorTeste;


    public DesempenhoLeitura Amostrar()
    {
        _ultima = DateTime.UtcNow;
        var leitura = new DesempenhoLeitura();

        if (LeitorContadorTeste is null && _pdh.Disponivel)
        {
            _pdh.Registrar("Processor", "% Processor Time");
            _pdh.Registrar("PhysicalDisk", "Disk Read Bytes/sec");
            _pdh.Registrar("PhysicalDisk", "Disk Write Bytes/sec");
            _pdh.Registrar("PhysicalDisk", "% Disk Time");
            _pdh.Registrar("PhysicalDisk", "Avg. Disk sec/Transfer");
            _pdh.Registrar("Network Interface", "Bytes Sent/sec");
            _pdh.Registrar("Network Interface", "Bytes Received/sec");
            _pdh.Registrar("GPU Engine", "Utilization Percentage");
            _pdh.Registrar("GPU Process Memory", "Dedicated Usage");
            _pdh.Registrar("GPU Process Memory", "Shared Usage");
            _pdh.Coletar();
        }

        leitura.CpuPercentual = LerCpuTotal();

        var mem = new MEMORYSTATUSEX { Length = (uint)Marshal.SizeOf<MEMORYSTATUSEX>() };
        if (GlobalMemoryStatusEx(ref mem))
        {
            leitura.MemoriaTotalBytes = (long)mem.TotalPhys;
            leitura.MemoriaDisponivelBytes = (long)mem.AvailPhys;
            leitura.MemoriaEmUsoBytes = (long)(mem.TotalPhys - mem.AvailPhys);
            leitura.MemoriaPercentual = mem.TotalPhys > 0 ? (mem.TotalPhys - mem.AvailPhys) * 100.0 / mem.TotalPhys : 0;
        }
        var pi = new PERFORMANCE_INFORMATION { cb = (uint)Marshal.SizeOf<PERFORMANCE_INFORMATION>() };
        if (GetPerformanceInfo(out pi, pi.cb))
        {
            leitura.MemoriaConfirmadaBytes = (long)pi.CommitTotal * (long)pi.PageSize;
            leitura.MemoriaEmCacheBytes = (long)pi.SystemCache * (long)pi.PageSize;
            leitura.MemoriaReservadaNaoPaginavel = (long)pi.KernelNonpaged * (long)pi.PageSize;
            leitura.MemoriaReservadaPaginavel = (long)(pi.KernelPaged > pi.KernelNonpaged ? pi.KernelPaged - pi.KernelNonpaged : 0) * (long)pi.PageSize;
            leitura.Processos = (int)pi.ProcessCount;
            leitura.Threads = (int)pi.ThreadCount;
            leitura.Identificadores = (int)pi.HandleCount;
        }
        else
        {
            leitura.MemoriaConfirmadaBytes = (long)(leitura.MemoriaTotalBytes * 0.75);
        }
        leitura.CpuVelocidadeGhz = LerVelocidadeCpuGhz();

        double somaDisco = 0;
        foreach (var disco in LerDiscos())
        {
            leitura.Discos.Add(disco);
            somaDisco += disco.AtividadePercentual;
        }
        leitura.DiscoTotalPercentual = Math.Min(100, somaDisco);

        foreach (var rede in LerRedes())
        {
            leitura.Redes.Add(rede);
            leitura.RedeTotalBytesPorSegundo += rede.EnvioBytesPorSegundo + rede.RecebimentoBytesPorSegundo;
        }

        LerGpu(leitura);
        return leitura;
    }

    private double LerCpuTotal()
    {
        if (LeitorContadorTeste is null && _pdh.Disponivel)
        {
            return Math.Clamp(_pdh.Ler("Processor", "% Processor Time", "_Total"), 0, 100);
        }
        try
        {
            if (!_contadores.TryGetValue("cpu", out var c))
            {
                c = new PerformanceCounter("Processor", "% Processor Time", "_Total", true);
                _contadores["cpu"] = c;
                c.NextValue();
            }
            return Math.Clamp(c.NextValue(), 0, 100);
        }
        catch { return 0; }
    }

    [DllImport("kernel32.dll", EntryPoint = "GetActiveProcessorCount")]
    private static extern uint GetActiveProcessorCount(ushort grupo);

    [DllImport("powrprof.dll", EntryPoint = "CallNtPowerInformation")]
    private static extern uint CallNtPowerInformation(int nivel, IntPtr entrada, uint tamanhoEntrada, IntPtr saida, uint tamanhoSaida);

    /// <summary>
    /// Velocidade atual pela informação de energia do processador
    /// (PROCESSOR_POWER_INFORMATION, nível 11), sem WMI por segundo.
    /// </summary>
    private unsafe double LerVelocidadeCpuGhz()
    {
        try
        {
            int quantidade = Math.Max(1, (int)GetActiveProcessorCount(0xffff));
            var info = new uint[6 * quantidade];
            fixed (uint* dados = info)
            {
                if (CallNtPowerInformation(11, IntPtr.Zero, 0, (IntPtr)dados, (uint)(info.Length * sizeof(uint))) == 0)
                {
                    uint maiorAtual = 0;
                    for (int i = 2; i < info.Length; i += 6)
                    {
                        maiorAtual = Math.Max(maiorAtual, info[i]);
                    }
                    if (maiorAtual > 0) return maiorAtual / 1000.0;
                }
            }
        }
        catch { }

        // Reserva: velocidade máxima do registro, lida uma vez só.
        if (_velMaxGhzCache is null)
        {
            try
            {
                using var chave = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
                if (chave?.GetValue("~MHz") is int mhz && mhz > 0)
                {
                    _velMaxGhzCache = mhz / 1000.0;
                }
            }
            catch { }
        }
        return _velMaxGhzCache ?? 0;
    }

}
