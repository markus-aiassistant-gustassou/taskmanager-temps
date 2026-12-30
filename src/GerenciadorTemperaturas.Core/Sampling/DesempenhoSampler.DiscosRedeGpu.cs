using System.Diagnostics;
using System.Management;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class DesempenhoSampler : IDisposable
{
    private List<DiscoLeitura> LerDiscos(double segundos)
    {
        var resultado = new List<DiscoLeitura>();
        try
        {
            var infos = new List<(int Indice, string Modelo, string Tipo, long Bytes)>();
            try
            {
                using var searcher = new ManagementObjectSearcher("SELECT Model, Size, InterfaceType, Index, MediaType FROM Win32_DiskDrive");
                foreach (ManagementObject item in searcher.Get())
                {
                    infos.Add((Convert.ToInt32(item["Index"] ?? 0),
                        (item["Model"] ?? "").ToString()!.Trim(),
                        (item["InterfaceType"] ?? "").ToString()!,
                        item["Size"] is null ? 0 : Convert.ToInt64(item["Size"])));
                }
            }
            catch { }
            var letras = ObterLetrasPorDisco();

            var categoria = new PerformanceCounterCategory("PhysicalDisk");
            foreach (string instancia in categoria.GetInstanceNames())
            {
                if (instancia.StartsWith("_Total", StringComparison.OrdinalIgnoreCase)) continue;
                int indice = -1;
                string[] partesInst = instancia.Trim().Split(' ', StringSplitOptions.RemoveEmptyEntries);
                foreach (string parte in partesInst)
                {
                    if (int.TryParse(parte, out int n)) { indice = n; break; }
                }
                var info = infos.FirstOrDefault(i => i.Indice == indice);
                string modelo = string.IsNullOrEmpty(info.Modelo) ? "Disco " + indice : info.Modelo;
                long leitura = (long)LerContador(_contadores, "PhysicalDisk", "Disk Read Bytes/sec", instancia);
                long escrita = (long)LerContador(_contadores, "PhysicalDisk", "Disk Write Bytes/sec", instancia);
                double leituraBps = Math.Max(0, leitura);
                double escritaBps = Math.Max(0, escrita);
                if (_anteriorDisco.TryGetValue(instancia, out var ant))
                {
                    leituraBps = Math.Max(0, leitura - ant.Leitura) / segundos;
                    escritaBps = Math.Max(0, escrita - ant.Escrita) / segundos;
                }
                _anteriorDisco[instancia] = (leitura, escrita);
                double atividade = LerContador(_contadores, "PhysicalDisk", "% Disk Time", instancia);
                double resposta = LerContador(_contadores, "PhysicalDisk", "Avg. Disk sec/Transfer", instancia) * 1000.0;
                string letra = partesInst.Length > 1 && partesInst[1].EndsWith(":") ? partesInst[1] : "";
                if (letra.Length == 0 && letras.TryGetValue(indice, out var l)) letra = l;
                bool sistema = letra.StartsWith("C:", StringComparison.OrdinalIgnoreCase) || (letra.Length == 0 && indice == 0);
                resultado.Add(new DiscoLeitura
                {
                    Chave = "disco:" + instancia,
                    Modelo = modelo,
                    Letra = letra,
                    Tipo = DescreverTipoDisco(info.Tipo, modelo),
                    Interface = info.Tipo,
                    CapacidadeBytes = info.Bytes,
                    DiscoDoSistema = sistema,
                    ArquivoDePagina = sistema,
                    AtividadePercentual = Math.Clamp(atividade, 0, 100),
                    LeituraBytesPorSegundo = leituraBps,
                    EscritaBytesPorSegundo = escritaBps,
                    TempoRespostaMs = Math.Max(0, resposta),
                });
            }
        }
        catch { }
        return resultado.OrderBy(d => d.Chave).ToList();
    }

    private static Dictionary<int, string> ObterLetrasPorDisco()
    {
        var map = new Dictionary<int, string>();
        try
        {
            using var searcher = new ManagementObjectSearcher("SELECT * FROM Win32_LogicalDisk WHERE DriveType=3");
            foreach (ManagementObject item in searcher.Get())
            {
                string id = (item["DeviceID"] ?? "").ToString()!;
                if (id.Length < 2) continue;
                try
                {
                    using var part = new ManagementObjectSearcher(
                        $"ASSOCIATORS OF {{Win32_LogicalDisk.DeviceID='{id}'}} WHERE AssocClass=Win32_LogicalDiskToPartition");
                    foreach (ManagementObject p in part.Get())
                    {
                        try
                        {
                            using var drive = new ManagementObjectSearcher(
                                $"ASSOCIATORS OF {{Win32_DiskPartition.DeviceID='{p["DeviceID"]}'}} WHERE AssocClass=Win32_DiskDriveToDiskPartition");
                            foreach (ManagementObject d in drive.Get())
                            {
                                int indice = Convert.ToInt32(d["Index"] ?? -1);
                                if (indice >= 0)
                                {
                                    map[indice] = map.TryGetValue(indice, out var atual) ? atual + " " + id : id;
                                }
                            }
                        }
                        catch { }
                    }
                }
                catch { }
            }
        }
        catch { }
        return map;
    }

    private static string DescreverTipoDisco(string interfaceType, string modelo)
    {
        string media = "";
        try
        {
            using var searcher = new ManagementObjectSearcher("SELECT MediaType, Model FROM Win32_DiskDrive");
            foreach (ManagementObject item in searcher.Get())
            {
                if (string.Equals((item["Model"] ?? "").ToString()!.Trim(), modelo, StringComparison.OrdinalIgnoreCase))
                {
                    media = (item["MediaType"] ?? "").ToString() ?? "";
                    break;
                }
            }
        }
        catch { }
        bool nvme = modelo.Contains("NVMe", StringComparison.OrdinalIgnoreCase) || interfaceType.Contains("NVMe", StringComparison.OrdinalIgnoreCase);
        if (nvme) return "SSD (NVMe)";
        if (media.Contains("SSD", StringComparison.OrdinalIgnoreCase) || media.Contains("Solid", StringComparison.OrdinalIgnoreCase)) return "SSD (SATA)";
        return "SSD";
    }

    private List<AdaptadorRedeLeitura> LerRedes(double segundos)
    {
        var resultado = new List<AdaptadorRedeLeitura>();
        try
        {
            var categoria = new PerformanceCounterCategory("Network Interface");
            foreach (string instancia in categoria.GetInstanceNames())
            {
                long envio = (long)LerContador(_contadores, "Network Interface", "Bytes Sent/sec", instancia);
                long receb = (long)LerContador(_contadores, "Network Interface", "Bytes Received/sec", instancia);
                double envioBps = envio;
                double recebBps = receb;
                if (_anteriorRede.TryGetValue(instancia, out var ant))
                {
                    envioBps = Math.Max(0, envio - ant.Envio) / segundos;
                    recebBps = Math.Max(0, receb - ant.Recebimento) / segundos;
                }
                _anteriorRede[instancia] = (envio, receb);
                resultado.Add(new AdaptadorRedeLeitura
                {
                    Nome = instancia,
                    Descricao = instancia,
                    EnvioBytesPorSegundo = envioBps,
                    RecebimentoBytesPorSegundo = recebBps,
                });
            }
        }
        catch { }
        return resultado;
    }

    private void LerGpu(DesempenhoLeitura leitura)
    {
        try
        {
            double total = 0;
            double motor3d = 0, copy = 0, encode = 0, decode = 0;
            var categoria = new PerformanceCounterCategory("GPU Engine");
            var instancias = categoria.GetInstanceNames();
            foreach (string inst in instancias)
            {
                if (!_gpuEngines.TryGetValue(inst, out var contador))
                {
                    try
                    {
                        contador = new PerformanceCounter("GPU Engine", "Utilization Percentage", inst, true);
                        _gpuEngines[inst] = contador;
                        contador.NextValue();
                        continue;
                    }
                    catch { continue; }
                }
                double valor;
                try { valor = contador.NextValue(); }
                catch { continue; }
                if (valor <= 0) continue;
                total += valor;
                string motor = inst.ToLowerInvariant();
                if (motor.Contains("3d")) motor3d += valor;
                else if (motor.Contains("copy")) copy += valor;
                else if (motor.Contains("encode")) encode += valor;
                else if (motor.Contains("decode")) decode += valor;
            }
            leitura.GpuPercentual = Math.Clamp(total, 0, 100);
            leitura.GpuMotor3d = Math.Clamp(motor3d, 0, 100);
            leitura.GpuMotorCopy = Math.Clamp(copy, 0, 100);
            leitura.GpuMotorEncode = Math.Clamp(encode, 0, 100);
            leitura.GpuMotorDecode = Math.Clamp(decode, 0, 100);

            long dedicada = 0, compartilhada = 0;
            try
            {
                var catMem = new PerformanceCounterCategory("GPU Process Memory");
                foreach (string inst in catMem.GetInstanceNames())
                {
                    if (!inst.StartsWith("pid_", StringComparison.OrdinalIgnoreCase)) continue;
                    long ded = (long)LerContador(_contadores, "GPU Process Memory", "Dedicated Usage", inst);
                    long comp = (long)LerContador(_contadores, "GPU Process Memory", "Shared Usage", inst);
                    dedicada += Math.Max(0, ded);
                    compartilhada += Math.Max(0, comp);
                }
            }
            catch { }
            leitura.GpuDedicadaBytes = dedicada;
            leitura.GpuCompartilhadaBytes = compartilhada;
        }
        catch { }

        try
        {
            var saida = ExecutarNvidiaSmi("--query-gpu=name,temperature.gpu,memory.used,memory.total,utilization.gpu,power.draw --format=csv,noheader,nounits");
            if (saida is not null)
            {
                var partes = saida.Split(',').Select(p => p.Trim()).ToArray();
                if (partes.Length >= 6)
                {
                    leitura.GpuNome = partes[0];
                    if (double.TryParse(partes[3], System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double usado))
                    {
                        leitura.GpuDedicadaBytes = (long)(usado * 1024 * 1024);
                    }
                    if (double.TryParse(partes[4], System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double total))
                    {
                        leitura.GpuDedicadaTotalBytes = (long)(total * 1024 * 1024);
                    }
                    if (double.TryParse(partes[1], System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double temp))
                    {
                        leitura.GpuTemperatura = temp;
                        leitura.GpuTemTemperatura = temp > 0;
                    }
                }
            }
        }
        catch { }
    }

    private static string? ExecutarNvidiaSmi(string argumentos)
    {
        try
        {
            string caminho = Path.Combine(Environment.SystemDirectory, "nvidia-smi.exe");
            if (!File.Exists(caminho))
            {
                caminho = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "NVIDIA Corporation", "NVSMI", "nvidia-smi.exe");
            }
            if (!File.Exists(caminho)) return null;
            var ps = new ProcessStartInfo(caminho, argumentos)
            {
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
                CreateNoWindow = true,
            };
            using var proc = Process.Start(ps);
            if (proc is null) return null;
            string texto = proc.StandardOutput.ReadToEnd();
            proc.WaitForExit(1500);
            return texto.Trim();
        }
        catch { return null; }
    }

    private static double LerContador(Dictionary<string, PerformanceCounter> cache, string categoria, string contador, string instancia)
    {
        string chave = categoria + "|" + contador + "|" + instancia;
        try
        {
            if (!cache.TryGetValue(chave, out var c))
            {
                c = new PerformanceCounter(categoria, contador, instancia, true);
                cache[chave] = c;
                c.NextValue();
                return 0;
            }
            return c.NextValue();
        }
        catch
        {
            if (cache.TryGetValue(chave, out var antigo))
            {
                try { antigo.Dispose(); } catch { }
                cache.Remove(chave);
            }
            return 0;
        }
    }

    public void Dispose()
    {
        foreach (var par in _contadores.Concat(_gpuEngines).Concat(_gpuMotores))
        {
            try { par.Value.Dispose(); } catch { }
        }
        _contadores.Clear();
        _gpuEngines.Clear();
        _gpuMotores.Clear();
    }
}
