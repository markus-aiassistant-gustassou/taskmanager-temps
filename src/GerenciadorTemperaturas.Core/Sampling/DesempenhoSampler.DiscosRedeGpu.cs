using System.Diagnostics;
using System.Management;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class DesempenhoSampler : IDisposable
{
    private List<(int Indice, string Modelo, string Tipo, string Media, long Bytes)>? _discosInfoCache;
    private Dictionary<int, string>? _discosLetrasCache;
    private Dictionary<int, (string Media, string Bus)>? _discosMsftCache;
    private DateTime _discosInfoEm = DateTime.MinValue;
    private string _discosAssinatura = "";
    private DateTime _ultimaNvidiaSmi = DateTime.MinValue;
    private string _gpuNomeCache = "";
    private double _gpuUsadoCacheMb;
    private double _gpuTotalCacheMb;
    private double _gpuTempCache;
    private bool _gpuTempCacheOk;

    /// <summary>Instâncias da categoria: pelo PDH em bloco, ou pela enumeração antiga.</summary>
    private string[] InstanciasDe(string categoria)
    {
        if (LeitorContadorTeste is null && _pdh.Disponivel)
        {
            return _pdh.Instancias(categoria).ToArray();
        }
        try
        {
            return new PerformanceCounterCategory(categoria).GetInstanceNames();
        }
        catch
        {
            return Array.Empty<string>();
        }
    }
    private List<DiscoLeitura> LerDiscos()
    {
        var resultado = new List<DiscoLeitura>();
        try
        {
            string[] instanciasDisco = InstanciasDe("PhysicalDisk");
            string assinatura = string.Join("\n", instanciasDisco);
            bool reconstruirInfo = _discosInfoCache is null
                || assinatura != _discosAssinatura
                || (DateTime.UtcNow - _discosInfoEm) >= TimeSpan.FromSeconds(60);
            if (reconstruirInfo)
            {
                _discosInfoCache = LerInfosDiscosWmi();
                _discosLetrasCache = ObterLetrasPorDisco();
                _discosMsftCache = ObterTiposMsft();
                _discosInfoEm = DateTime.UtcNow;
                _discosAssinatura = assinatura;
            }
            var infos = _discosInfoCache!;
            var letras = _discosLetrasCache!;
            var msft = _discosMsftCache!;

            foreach (string instancia in instanciasDisco)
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
                // Estes contadores já devolvem taxa por segundo pronta.
                double leituraBps = Math.Max(0, LerContador(_contadores, "PhysicalDisk", "Disk Read Bytes/sec", instancia));
                double escritaBps = Math.Max(0, LerContador(_contadores, "PhysicalDisk", "Disk Write Bytes/sec", instancia));
                double atividade = LerContador(_contadores, "PhysicalDisk", "% Disk Time", instancia);
                double resposta = LerContador(_contadores, "PhysicalDisk", "Avg. Disk sec/Transfer", instancia) * 1000.0;
                string letra = partesInst.Length > 1 && partesInst[1].EndsWith(":") ? partesInst[1] : "";
                if (letra.Length == 0 && letras.TryGetValue(indice, out var l)) letra = l;
                bool sistema = letra.StartsWith("C:", StringComparison.OrdinalIgnoreCase) || (letra.Length == 0 && indice == 0);
                msft.TryGetValue(indice, out var tipoMsft);
                string mediaMsft = tipoMsft.Media ?? "";
                string busMsft = tipoMsft.Bus ?? "";
                resultado.Add(new DiscoLeitura
                {
                    Chave = "disco:" + instancia,
                    Modelo = modelo,
                    Letra = letra,
                    Tipo = TipoDiscoDe(mediaMsft.Length > 0 ? mediaMsft : info.Media, busMsft.Length > 0 ? busMsft : info.Tipo, modelo),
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
    private static List<(int Indice, string Modelo, string Tipo, string Media, long Bytes)> LerInfosDiscosWmi()
    {
        var infos = new List<(int Indice, string Modelo, string Tipo, string Media, long Bytes)>();
        try
        {
            using var searcher = new ManagementObjectSearcher("SELECT Model, Size, InterfaceType, Index, MediaType FROM Win32_DiskDrive");
            foreach (ManagementObject item in searcher.Get())
            {
                infos.Add((Convert.ToInt32(item["Index"] ?? 0),
                    (item["Model"] ?? "").ToString()!.Trim(),
                    (item["InterfaceType"] ?? "").ToString()!,
                    (item["MediaType"] ?? "").ToString()!,
                    item["Size"] is null ? 0 : Convert.ToInt64(item["Size"])));
            }
        }
        catch { }
        return infos;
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
    private static Dictionary<int, (string Media, string Bus)> ObterTiposMsft()
    {
        var mapa = new Dictionary<int, (string Media, string Bus)>();
        try
        {
            var escopo = new ManagementScope(@"root\Microsoft\Windows\Storage");
            using var searcher = new ManagementObjectSearcher(escopo,
                new ObjectQuery("SELECT Index, MediaType, BusType FROM MSFT_PhysicalDisk"));
            foreach (ManagementObject item in searcher.Get())
            {
                int indice = Convert.ToInt32(item["Index"] ?? -1);
                if (indice >= 0)
                {
                    mapa[indice] = ((item["MediaType"] ?? "").ToString()!, (item["BusType"] ?? "").ToString()!);
                }
            }
        }
        catch { }
        return mapa;
    }
    private List<AdaptadorRedeLeitura> LerRedes()
    {
        var resultado = new List<AdaptadorRedeLeitura>();
        try
        {
            foreach (string instancia in InstanciasDe("Network Interface"))
            {
                // Estes contadores já devolvem taxa por segundo pronta.
                double envioBps = Math.Max(0, LerContador(_contadores, "Network Interface", "Bytes Sent/sec", instancia));
                double recebBps = Math.Max(0, LerContador(_contadores, "Network Interface", "Bytes Received/sec", instancia));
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
            if (LeitorContadorTeste is null && _pdh.Disponivel)
            {
                foreach (string inst in _pdh.Instancias("GPU Engine"))
                {
                    double valor = _pdh.Ler("GPU Engine", "Utilization Percentage", inst);
                    if (valor <= 0) continue;
                    total += valor;
                    if (ContemIgnoreCase(inst, "3d")) motor3d += valor;
                    else if (ContemIgnoreCase(inst, "copy")) copy += valor;
                    else if (ContemIgnoreCase(inst, "encode")) encode += valor;
                    else if (ContemIgnoreCase(inst, "decode")) decode += valor;
                }
            }
            else
            {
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
                    if (ContemIgnoreCase(inst, "3d")) motor3d += valor;
                    else if (ContemIgnoreCase(inst, "copy")) copy += valor;
                    else if (ContemIgnoreCase(inst, "encode")) encode += valor;
                    else if (ContemIgnoreCase(inst, "decode")) decode += valor;
                }
            }
            leitura.GpuPercentual = Math.Clamp(total, 0, 100);
            leitura.GpuMotor3d = Math.Clamp(motor3d, 0, 100);
            leitura.GpuMotorCopy = Math.Clamp(copy, 0, 100);
            leitura.GpuMotorEncode = Math.Clamp(encode, 0, 100);
            leitura.GpuMotorDecode = Math.Clamp(decode, 0, 100);

            long dedicada = 0, compartilhada = 0;
            try
            {
                foreach (string inst in InstanciasDe("GPU Process Memory"))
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
            if ((DateTime.UtcNow - _ultimaNvidiaSmi) >= TimeSpan.FromSeconds(5))
            {
                _ultimaNvidiaSmi = DateTime.UtcNow;
                var saida = ExecutarNvidiaSmi("--query-gpu=name,temperature.gpu,memory.used,memory.total,utilization.gpu,power.draw --format=csv,noheader,nounits");
                if (saida is not null)
                {
                    var partes = saida.Split(',').Select(p => p.Trim()).ToArray();
                    if (partes.Length >= 6)
                    {
                        _gpuNomeCache = partes[0];
                        if (double.TryParse(partes[3], System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double usado))
                        {
                            _gpuUsadoCacheMb = usado;
                        }
                        if (double.TryParse(partes[4], System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double totalMb))
                        {
                            _gpuTotalCacheMb = totalMb;
                        }
                        if (double.TryParse(partes[1], System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out double temp))
                        {
                            _gpuTempCache = temp;
                            _gpuTempCacheOk = temp > 0;
                        }
                    }
                }
            }
            if (_gpuNomeCache.Length > 0) leitura.GpuNome = _gpuNomeCache;
            if (_gpuUsadoCacheMb > 0) leitura.GpuDedicadaBytes = (long)(_gpuUsadoCacheMb * 1024 * 1024);
            if (_gpuTotalCacheMb > 0) leitura.GpuDedicadaTotalBytes = (long)(_gpuTotalCacheMb * 1024 * 1024);
            if (_gpuTempCacheOk)
            {
                leitura.GpuTemperatura = _gpuTempCache;
                leitura.GpuTemTemperatura = true;
            }
        }
        catch { }
    }

    private static bool ContemIgnoreCase(string texto, string parte)
    {
        return texto.IndexOf(parte, StringComparison.OrdinalIgnoreCase) >= 0;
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
            return ProcessoExterno.Executar(caminho, argumentos, 1500);
        }
        catch { return null; }
    }

    /// <summary>Tipo do disco a partir da mídia/barramento reais; desconhecido quando não há informação.</summary>
    internal static string TipoDiscoDe(string? mediaType, string? busType, string? modelo)
    {
        string media = (mediaType ?? "").Trim();
        string bus = (busType ?? "").Trim();
        string mod = (modelo ?? "").Trim();
        if (bus.Contains("NVMe", StringComparison.OrdinalIgnoreCase)
            || mod.Contains("NVMe", StringComparison.OrdinalIgnoreCase))
        {
            return "SSD (NVMe)";
        }
        if (media.Contains("SSD", StringComparison.OrdinalIgnoreCase)
            || media.Contains("SCM", StringComparison.OrdinalIgnoreCase))
        {
            return "SSD";
        }
        if (media.Contains("HDD", StringComparison.OrdinalIgnoreCase))
        {
            return "HDD";
        }
        return "Desconhecido";
    }

    private double LerContador(Dictionary<string, PerformanceCounter> cache, string categoria, string contador, string instancia)
    {
        if (LeitorContadorTeste is not null)
        {
            return LeitorContadorTeste(categoria, contador, instancia);
        }
        if (_pdh.Disponivel)
        {
            _pdh.Registrar(categoria, contador);
            return _pdh.Ler(categoria, contador, instancia);
        }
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
        _pdh.Dispose();
        foreach (var par in _contadores.Concat(_gpuEngines).Concat(_gpuMotores))
        {
            try { par.Value.Dispose(); } catch { }
        }
        _contadores.Clear();
        _gpuEngines.Clear();
        _gpuMotores.Clear();
    }
}
