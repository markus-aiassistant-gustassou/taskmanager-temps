using System.Diagnostics;
using System.Management;
using GerenciadorTemperaturas.Core.Models;
using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.PawnIo;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class SensorSampler : IDisposable
{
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

    private void PreencherFallback(SensoresLeitura leitura, bool somenteCpuEGpu)
    {
        bool precisaNvidia = !leitura.GpuTemTemperatura || leitura.ClockGpuMhz is null || leitura.PotenciaGpuW is null;
        if (precisaNvidia && DateTime.UtcNow - _ultimaNvidia > TimeSpan.FromSeconds(5))
        {
            _ultimaNvidia = DateTime.UtcNow;
            try { AtualizarCacheNvidia(); }
            catch { }
        }
        if (!leitura.GpuTemTemperatura && _nvidiaCache.TryGetValue("temp", out var nv) && nv.Valor > 0)
        {
            leitura.TemperaturaGpu = nv.Valor;
            leitura.GpuTemTemperatura = true;
            AtualizarMinMax("nvidia-smi/temp", nv.Valor);
            leitura.PlacaDeVideo.Add(new LeituraSensor
            {
                Id = "nvidia-smi/temp",
                Grupo = GrupoSensor.PlacaDeVideo,
                Nome = "GPU Core",
                Hardware = "NVIDIA",
                Valor = nv.Valor,
                Unidade = "°C",
                Minimo = _minimos["nvidia-smi/temp"],
                Maximo = _maximos["nvidia-smi/temp"],
                UltimaLeitura = DateTime.Now,
                Fonte = "nvidia-smi",
            });
        }
        if (leitura.ClockGpuMhz is null && _nvidiaCache.TryGetValue("clock", out var ck) && ck.Valor > 0) leitura.ClockGpuMhz = ck.Valor;
        if (leitura.ClockMemoriaGpuMhz is null && _nvidiaCache.TryGetValue("mem", out var mk) && mk.Valor > 0) leitura.ClockMemoriaGpuMhz = mk.Valor;
        if (leitura.PotenciaGpuW is null && _nvidiaCache.TryGetValue("power", out var pw) && pw.Valor > 0) leitura.PotenciaGpuW = pw.Valor;
    }

    private static string? CaminhoNvidiaSmi()
    {
        string caminho = Path.Combine(Environment.SystemDirectory, "nvidia-smi.exe");
        if (File.Exists(caminho)) return caminho;
        caminho = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "NVIDIA Corporation", "NVSMI", "nvidia-smi.exe");
        return File.Exists(caminho) ? caminho : null;
    }

    /// <summary>Uma chamada só ao nvidia-smi para temperatura, clocks e potência.</summary>
    private void AtualizarCacheNvidia()
    {
        string? caminho = CaminhoNvidiaSmi();
        if (caminho is null) return;
        string? texto = ProcessoExterno.Executar(caminho,
            "--query-gpu=temperature.gpu,clocks.gr,clocks.mem,power.draw --format=csv,noheader,nounits", 1500);
        if (texto is null) return;
        int quebra = texto.IndexOf('\n');
        if (quebra >= 0) texto = texto[..quebra];
        string[] partes = texto.Split(',');
        string[] chaves = { "temp", "clock", "mem", "power" };
        for (int i = 0; i < chaves.Length && i < partes.Length; i++)
        {
            double valor = double.TryParse(partes[i].Trim().Replace(",", "."), System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double lido) ? lido : 0;
            _nvidiaCache[chaves[i]] = (DateTime.UtcNow, valor);
        }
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
