using System.Diagnostics;
using System.Management;
using GerenciadorTemperaturas.Core.Models;
using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.PawnIo;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed class SensorSampler : IDisposable
{
    private readonly object _cadeado = new();
    private readonly Dictionary<string, double> _minimos = new();
    private readonly Dictionary<string, double> _maximos = new();
    private Computer? _computador;
    private bool _aberto;
    private string _mensagemErro = "";
    private readonly Dictionary<string, (DateTime Hora, double Valor)> _nvidiaCache = new();
    private DateTime _ultimaNvidia = DateTime.MinValue;
    private DtsIntel? _dts;
    private bool? _ehIntel;

    public void Abrir()
    {
        lock (_cadeado)
        {
            if (_aberto) return;
            try
            {
                _computador = new Computer
                {
                    IsCpuEnabled = true,
                    IsGpuEnabled = true,
                    IsMotherboardEnabled = true,
                    IsControllerEnabled = true,
                    IsStorageEnabled = true,
                    IsMemoryEnabled = true,
                    IsNetworkEnabled = false,
                    IsBatteryEnabled = false,
                    IsPsuEnabled = false,
                    IsPowerMonitorEnabled = false,
                };
                _computador.Open();
                _aberto = true;
                _mensagemErro = "";
            }
            catch (Exception ex)
            {
                _mensagemErro = ex.Message;
                _aberto = false;
            }
        }
    }

    public SensoresLeitura Ler()
    {
        var leitura = new SensoresLeitura { UltimaAtualizacao = DateTime.Now };
        lock (_cadeado)
        {
            if (!_aberto)
            {
                Abrir();
            }
            DetectarPawnIo(leitura);
            if (!_aberto || _computador is null)
            {
                leitura.DriverDisponivel = false;
                leitura.PidValido = ServicoPawnIoEmExecucao();
                leitura.Mensagem = leitura.PawnIoInstalado
                    ? "Não foi possível abrir a leitura de hardware: " + _mensagemErro
                    : "A leitura de processador e placa mãe precisa do driver PawnIO. Instale-o e abra o aplicativo como administrador.";
                PreencherFallback(leitura);
                return leitura;
            }

            leitura.DriverDisponivel = true;
            leitura.PidValido = ServicoPawnIoEmExecucao();
            try
            {
                foreach (var hardware in _computador.Hardware)
                {
                    AtualizarHardware(hardware, null, leitura);
                }
            }
            catch (Exception ex)
            {
                leitura.Mensagem = "Alguma leitura falhou: " + ex.Message;
            }
            if (!leitura.CpuTemTemperatura && leitura.PawnIoInstalado && EhIntel())
            {
                TentarReservaDts(leitura);
            }
        }
        PreencherFallback(leitura);
        return leitura;
    }

    private bool ServicoPawnIoEmExecucao()
    {
        try
        {
            using var s = new ManagementObjectSearcher("SELECT State FROM Win32_SystemDriver WHERE Name='PawnIO'");
            foreach (ManagementObject item in s.Get())
            {
                return string.Equals((item["State"] ?? "").ToString(), "Running", StringComparison.OrdinalIgnoreCase);
            }
        }
        catch { }
        return false;
    }

    /// <summary>True quando o PawnIO está ausente ou abaixo da versão 2.0.</summary>
    public static bool PrecisaInstalarPawnIo(bool instalado, string versao)
    {
        if (!instalado) return true;
        return Version.TryParse(versao, out var v) && v < new Version(2, 0, 0, 0);
    }

    /// <summary>Fecha computador e reserva DTS; a próxima leitura reabre tudo.</summary>
    public void Recarregar()
    {
        lock (_cadeado)
        {
            try { _dts?.Dispose(); } catch { }
            _dts = null;
            try { _computador?.Close(); } catch { }
            _computador = null;
            _aberto = false;
            _mensagemErro = "";
        }
    }

    private static void DetectarPawnIo(SensoresLeitura leitura)
    {
        try
        {
            leitura.PawnIoInstalado = PawnIo.IsInstalled;
            leitura.VersaoPawnIo = PawnIo.Version?.ToString() ?? "";
        }
        catch { }
    }

    private bool EhIntel()
    {
        if (_ehIntel.HasValue) return _ehIntel.Value;
        bool intel = false;
        try
        {
            using var key = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
            intel = string.Equals(key?.GetValue("VendorIdentifier") as string, "GenuineIntel", StringComparison.OrdinalIgnoreCase);
        }
        catch { }
        _ehIntel = intel;
        return intel;
    }

    private void TentarReservaDts(SensoresLeitura leitura)
    {
        try
        {
            _dts ??= new DtsIntel();
            if (_dts.TentarLerPacote(out double temp))
            {
                const string id = "dts/package";
                AtualizarMinMax(id, temp);
                leitura.TemperaturaCpu = temp;
                leitura.CpuTemTemperatura = true;
                leitura.Processador.Add(new LeituraSensor
                {
                    Id = id,
                    Grupo = GrupoSensor.Processador,
                    Nome = "CPU Package",
                    Hardware = "Intel (DTS via PawnIO)",
                    Valor = temp,
                    Unidade = "°C",
                    Minimo = _minimos[id],
                    Maximo = _maximos[id],
                    UltimaLeitura = DateTime.Now,
                    Fonte = "PawnIO DTS",
                });
            }
        }
        catch { }
    }

    private void AtualizarHardware(IHardware hardware, IHardware? pai, SensoresLeitura leitura)
    {
        try { hardware.Update(); } catch { }
        foreach (var filho in hardware.SubHardware)
        {
            try { filho.Update(); } catch { }
            ColetarSensores(filho, hardware, leitura, true);
            foreach (var neto in filho.SubHardware)
            {
                try { neto.Update(); } catch { }
                ColetarSensores(neto, hardware, leitura, true);
            }
        }
        ColetarSensores(hardware, pai, leitura, false);
    }

    private void ColetarSensores(IHardware hardware, IHardware? pai, SensoresLeitura leitura, bool sub)
    {
        foreach (var sensor in hardware.Sensors)
        {
            if (sensor.Value is not float bruto || float.IsNaN(bruto)) continue;
            double valor = bruto;
            switch (sensor.SensorType)
            {
                case SensorType.Temperature:
                    if (valor <= 0 || valor > 105) continue;
                    if (hardware.HardwareType == HardwareType.Storage &&
                        (sensor.Name.Contains("Warning", StringComparison.OrdinalIgnoreCase) ||
                         sensor.Name.Contains("Critical", StringComparison.OrdinalIgnoreCase)))
                    {
                        continue;
                    }
                    AdicionarTemperatura(hardware, pai, sensor.Name, valor, leitura);
                    break;
                case SensorType.Fan:
                    AdicionarVentoinha(hardware, pai, sensor.Name, valor, leitura, sensor);
                    break;
                case SensorType.Clock when hardware.HardwareType == HardwareType.Cpu && sensor.Name.Contains("Bus", StringComparison.OrdinalIgnoreCase) == false:
                    if (sensor.Name.Contains("Core", StringComparison.OrdinalIgnoreCase) && valor > 100)
                    {
                        leitura.FrequenciaCpuGhz = Math.Max(leitura.FrequenciaCpuGhz ?? 0, valor / 1000.0);
                    }
                    break;
                case SensorType.Power when hardware.HardwareType == HardwareType.Cpu:
                    if (sensor.Name.Contains("Package", StringComparison.OrdinalIgnoreCase))
                    {
                        leitura.PotenciaCpuW = valor;
                    }
                    break;
                case SensorType.Power when hardware.HardwareType == HardwareType.GpuNvidia || hardware.HardwareType == HardwareType.GpuAmd || hardware.HardwareType == HardwareType.GpuIntel:
                    if (sensor.Name.Contains("Package", StringComparison.OrdinalIgnoreCase) || sensor.Name.Equals("GPU Power", StringComparison.OrdinalIgnoreCase))
                    {
                        leitura.PotenciaGpuW = valor;
                    }
                    break;
                case SensorType.Clock when hardware.HardwareType is HardwareType.GpuNvidia or HardwareType.GpuAmd or HardwareType.GpuIntel:
                    if (sensor.Name.Contains("Core", StringComparison.OrdinalIgnoreCase) && leitura.ClockGpuMhz is null)
                    {
                        leitura.ClockGpuMhz = valor;
                    }
                    else if (sensor.Name.Contains("Memory", StringComparison.OrdinalIgnoreCase) && leitura.ClockMemoriaGpuMhz is null)
                    {
                        leitura.ClockMemoriaGpuMhz = valor;
                    }
                    break;
            }
        }
    }

    private void AdicionarTemperatura(IHardware hardware, IHardware? pai, string nome, double valor, SensoresLeitura leitura)
    {
        string hardwareNome = hardware.Name;
        string numero = LimparNome(hardwareNome);
        string id = hardware.Identifier.ToString() + "/" + nome;
        AtualizarMinMax(id, valor);
        var item = new LeituraSensor
        {
            Id = id,
            Nome = nome,
            Hardware = numero,
            SubHardware = pai?.Name,
            Valor = valor,
            Unidade = "°C",
            Minimo = _minimos[id],
            Maximo = _maximos[id],
            UltimaLeitura = DateTime.Now,
        };
        switch (hardware.HardwareType)
        {
            case HardwareType.Cpu:
                item.Grupo = GrupoSensor.Processador;
                leitura.Processador.Add(item);
                if (nome.Contains("Package", StringComparison.OrdinalIgnoreCase))
                {
                    leitura.TemperaturaCpu = valor;
                    leitura.CpuTemTemperatura = true;
                }
                else if (!leitura.CpuTemTemperatura && nome.Contains("Core Max", StringComparison.OrdinalIgnoreCase))
                {
                    leitura.TemperaturaCpu = valor;
                    leitura.CpuTemTemperatura = true;
                }
                break;
            case HardwareType.GpuNvidia:
            case HardwareType.GpuAmd:
            case HardwareType.GpuIntel:
                item.Grupo = GrupoSensor.PlacaDeVideo;
                item.Hardware = LimparNome(hardware.Name);
                leitura.PlacaDeVideo.Add(item);
                if (nome.Contains("Core", StringComparison.OrdinalIgnoreCase) && !nome.Contains("Hot", StringComparison.OrdinalIgnoreCase))
                {
                    if (!leitura.GpuTemTemperatura || valor < leitura.TemperaturaGpu)
                    {
                        leitura.TemperaturaGpu = valor;
                    }
                    leitura.GpuTemTemperatura = true;
                }
                break;
            case HardwareType.Motherboard:
                item.Grupo = GrupoSensor.Processador;
                item.Nome = "Temp. " + numero + " - " + nome;
                item.Hardware = "Placa mãe " + numero;
                leitura.PlacaMae.Add(item);
                break;
            case HardwareType.SuperIO:
                item.Grupo = GrupoSensor.PlacaMae;
                item.Hardware = (pai?.Name ?? "Placa mãe") + " · " + hardware.Name;
                leitura.PlacaMae.Add(item);
                break;
            case HardwareType.Storage:
                item.Grupo = GrupoSensor.Armazenamento;
                item.Hardware = LimparNome(hardware.Name);
                item.Nome = nome.Equals("Composite Temperature", StringComparison.OrdinalIgnoreCase) ? "Temperatura do disco" : nome;
                leitura.Armazenamento.Add(item);
                break;
            default:
                item.Grupo = GrupoSensor.Outro;
                leitura.Outros.Add(item);
                break;
        }
    }

    private void AdicionarVentoinha(IHardware hardware, IHardware? pai, string nome, double valor, SensoresLeitura leitura, ISensor sensor)
    {
        if (!nome.Contains("Fan", StringComparison.OrdinalIgnoreCase) && !nome.Contains("Ventoinha", StringComparison.OrdinalIgnoreCase)) return;
        if (valor < 100) return;
        string id = "rpm:" + sensor.Identifier;
        AtualizarMinMax(id, valor);
        leitura.Ventoinhas.Add(new LeituraSensor
        {
            Id = id,
            Grupo = GrupoSensor.Ventoinha,
            Nome = nome.Replace("Fan #", "Ventoinha "),
            Hardware = (pai?.Name ?? hardware.Name) + " · " + hardware.Name,
            Valor = valor,
            Unidade = "RPM",
            Minimo = _minimos[id],
            Maximo = _maximos[id],
            UltimaLeitura = DateTime.Now,
        });
    }

    private void AtualizarMinMax(string id, double valor)
    {
        if (!_minimos.TryGetValue(id, out double min) || valor < min) _minimos[id] = valor;
        if (!_maximos.TryGetValue(id, out double max) || valor > max) _maximos[id] = valor;
    }

    private static string LimparNome(string nome)
    {
        return nome.Replace("  ", " ").Trim();
    }

    private void PreencherFallback(SensoresLeitura leitura)
    {
        if (DateTime.UtcNow - _ultimaNvidia > TimeSpan.FromSeconds(1))
        {
            _ultimaNvidia = DateTime.UtcNow;
            try
            {
                var temp = LerNvidiaSmi("temperature.gpu");
                var clock = LerNvidiaSmi("clocks.gr");
                var memClock = LerNvidiaSmi("clocks.mem");
                var power = LerNvidiaSmi("power.draw");
                _nvidiaCache["temp"] = (DateTime.UtcNow, temp ?? 0);
                _nvidiaCache["clock"] = (DateTime.UtcNow, clock ?? 0);
                _nvidiaCache["mem"] = (DateTime.UtcNow, memClock ?? 0);
                _nvidiaCache["power"] = (DateTime.UtcNow, power ?? 0);
            }
            catch { }
        }
        if (!leitura.GpuTemTemperatura && _nvidiaCache.TryGetValue("temp", out var nv) && nv.Valor > 0)
        {
            leitura.TemperaturaGpu = nv.Valor;
            leitura.GpuTemTemperatura = true;
            leitura.PlacaDeVideo.Add(new LeituraSensor
            {
                Id = "nvidia-smi/temp",
                Grupo = GrupoSensor.PlacaDeVideo,
                Nome = "GPU Core",
                Hardware = "NVIDIA",
                Valor = nv.Valor,
                Unidade = "°C",
                Minimo = nv.Valor,
                Maximo = nv.Valor,
                UltimaLeitura = DateTime.Now,
                Fonte = "nvidia-smi",
            });
        }
        if (leitura.ClockGpuMhz is null && _nvidiaCache.TryGetValue("clock", out var ck) && ck.Valor > 0) leitura.ClockGpuMhz = ck.Valor;
        if (leitura.ClockMemoriaGpuMhz is null && _nvidiaCache.TryGetValue("mem", out var mk) && mk.Valor > 0) leitura.ClockMemoriaGpuMhz = mk.Valor;
        if (leitura.PotenciaGpuW is null && _nvidiaCache.TryGetValue("power", out var pw) && pw.Valor > 0) leitura.PotenciaGpuW = pw.Valor;
    }

    private static double? LerNvidiaSmi(string campo)
    {
        try
        {
            string caminho = Path.Combine(Environment.SystemDirectory, "nvidia-smi.exe");
            if (!File.Exists(caminho))
            {
                caminho = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "NVIDIA Corporation", "NVSMI", "nvidia-smi.exe");
            }
            if (!File.Exists(caminho)) return null;
            var ps = new ProcessStartInfo(caminho, $"--query-gpu={campo} --format=csv,noheader,nounits")
            {
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
                CreateNoWindow = true,
            };
            using var proc = Process.Start(ps);
            if (proc is null) return null;
            string texto = proc.StandardOutput.ReadToEnd().Trim();
            proc.WaitForExit(1000);
            int quebra = texto.IndexOf('\n');
            if (quebra >= 0) texto = texto[..quebra];
            return double.TryParse(texto.Replace(",", "."), System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double valor) ? valor : null;
        }
        catch { return null; }
    }

    public void Dispose()
    {
        lock (_cadeado)
        {
            try { _dts?.Dispose(); } catch { }
            _dts = null;
            try { _computador?.Close(); } catch { }
            _computador = null;
            _aberto = false;
        }
    }
}
