namespace GerenciadorTemperaturas.Core.Models;

public sealed class TotaisSistema
{
    public double CpuPercentual { get; set; }
    public long MemoriaTotalBytes { get; set; }
    public long MemoriaEmUsoBytes { get; set; }
    public double DiscoPercentual { get; set; }
    public double RedeBytesPorSegundo { get; set; }
    public int Processos { get; set; }
    public int Threads { get; set; }
    public int Identificadores { get; set; }
    public double GpuPercentual { get; set; }
    public long GpuMemoriaBytes { get; set; }
}
