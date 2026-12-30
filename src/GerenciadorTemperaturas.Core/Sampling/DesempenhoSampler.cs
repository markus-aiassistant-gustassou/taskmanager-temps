using System.Diagnostics;
using System.Management;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;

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
    private DateTime _ultima = DateTime.MinValue;

    /// <summary>Leitor injetável de contadores usado só pelos testes.</summary>
    internal Func<string, string, string, double>? LeitorContadorTeste;


    public DesempenhoLeitura Amostrar()
    {
        _ultima = DateTime.UtcNow;
        var leitura = new DesempenhoLeitura();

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

    private static double LerVelocidadeCpuGhz()
    {
        try
        {
            double? melhor = null;
            using var searcher = new ManagementObjectSearcher("SELECT CurrentClockSpeed FROM Win32_Processor");
            foreach (ManagementObject item in searcher.Get())
            {
                if (item["CurrentClockSpeed"] is uint atual && atual > 0)
                {
                    double ghz = atual / 1000.0;
                    if (melhor is null || ghz > melhor) melhor = ghz;
                }
            }
            return melhor ?? 0;
        }
        catch { return 0; }
    }

}
