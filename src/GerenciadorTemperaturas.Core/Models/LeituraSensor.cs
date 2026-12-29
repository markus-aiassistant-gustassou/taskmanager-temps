namespace GerenciadorTemperaturas.Core.Models;

public enum GrupoSensor
{
    Processador,
    PlacaMae,
    PlacaDeVideo,
    Armazenamento,
    Ventoinha,
    Outro,
}

public sealed class LeituraSensor
{
    public string Id { get; set; } = "";
    public GrupoSensor Grupo { get; set; }
    public string Nome { get; set; } = "";
    public string Hardware { get; set; } = "";
    public string? SubHardware { get; set; }
    public double Valor { get; set; }
    public string Unidade { get; set; } = "°C";
    public double? Minimo { get; set; }
    public double? Maximo { get; set; }
    public DateTime UltimaLeitura { get; set; }
    public string Fonte { get; set; } = "LibreHardwareMonitor";
    public bool Disponivel { get; set; } = true;
    public string Observacao { get; set; } = "";
}

public sealed class SensoresLeitura
{
    public List<LeituraSensor> Processador { get; set; } = new();
    public List<LeituraSensor> PlacaMae { get; set; } = new();
    public List<LeituraSensor> PlacaDeVideo { get; set; } = new();
    public List<LeituraSensor> Armazenamento { get; set; } = new();
    public List<LeituraSensor> Ventoinhas { get; set; } = new();
    public List<LeituraSensor> Outros { get; set; } = new();
    public bool DriverDisponivel { get; set; }
    public bool PidValido { get; set; }
    public bool PawnIoInstalado { get; set; }
    public string VersaoPawnIo { get; set; } = "";
    public string Mensagem { get; set; } = "";
    public double TemperaturaCpu { get; set; }
    public bool CpuTemTemperatura { get; set; }
    public double TemperaturaGpu { get; set; }
    public bool GpuTemTemperatura { get; set; }
    public double? FrequenciaCpuGhz { get; set; }
    public double? PotenciaCpuW { get; set; }
    public double? PotenciaGpuW { get; set; }
    public double? ClockGpuMhz { get; set; }
    public double? ClockMemoriaGpuMhz { get; set; }
    public DateTime UltimaAtualizacao { get; set; }
}
