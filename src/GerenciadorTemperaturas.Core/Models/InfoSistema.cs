namespace GerenciadorTemperaturas.Core.Models;

public sealed class InfoSistema
{
    public string NomeCpu { get; set; } = "";
    public string NomeGpu { get; set; } = "";
    public string PlacaMae { get; set; } = "";
    public int NucleosFisicos { get; set; }
    public int ProcessadoresLogicos { get; set; }
    public double VelocidadeBaseGhz { get; set; }
    public double VelocidadeAtualGhz { get; set; }
    public string CacheL1 { get; set; } = "";
    public string CacheL2 { get; set; } = "";
    public string CacheL3 { get; set; } = "";
    public string Virtualizacao { get; set; } = "";
    public long MemoriaTotalBytes { get; set; }
    public long MemoriaDisponivelBytes { get; set; }
    public long MemoriaConfirmadaBytes { get; set; }
    public long MemoriaEmCacheBytes { get; set; }
    public long MemoriaReservadaPaginavel { get; set; }
    public long MemoriaReservadaNaoPaginavel { get; set; }
    public double MemoriaVelocidadeMts { get; set; }
    public int MemoriaSlotsUsados { get; set; }
    public int MemoriaSlotsTotais { get; set; }
    public string MemoriaFormato { get; set; } = "";
    public long MemoriaReservadaHardware { get; set; }
    public string GpuDriverVersao { get; set; } = "";
    public string GpuDriverData { get; set; } = "";
    public string GpuDirectX { get; set; } = "";
    public string GpuLocalFisico { get; set; } = "";
    public long GpuMemoriaReservadaHardware { get; set; }
    public long GpuMemoriaDedicadaTotal { get; set; }
    public long GpuMemoriaCompartilhadaTotal { get; set; }
    public string WindowsVersao { get; set; } = "";
    public DateTime InicioSistema { get; set; }
}
