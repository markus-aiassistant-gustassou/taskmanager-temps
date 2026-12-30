using System.Management;
using System.Runtime.InteropServices;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Core.Sampling;

public static class InfoSistemaSampler
{
    [DllImport("kernel32.dll")]
    private static extern ulong GetTickCount64();

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetLogicalProcessorInformation(byte[] buffer, ref uint retorno);

    private static string LerCacheL1()
    {
        try
        {
            uint tamanho = 0;
            GetLogicalProcessorInformation(Array.Empty<byte>(), ref tamanho);
            if (tamanho == 0) return "—";
            var buffer = new byte[tamanho];
            if (!GetLogicalProcessorInformation(buffer, ref tamanho)) return "—";
            var vistos = new HashSet<(ulong Mascara, uint Tamanho, byte Tipo)>();
            ulong total = 0;
            int desloc = 0;
            // Registro fixo de 32 bytes no x64: mascara(8) relacao(4) padding(4) e Cache{nivel(1) associatividade(1) linha(2) tamanho(4) tipo(4)}.
            const int tamanhoRegistro = 32;
            while (desloc + tamanhoRegistro <= buffer.Length)
            {
                int relacao = BitConverter.ToInt32(buffer, desloc + 8);
                byte nivel = buffer[desloc + 16];
                uint tamanhoCache = BitConverter.ToUInt32(buffer, desloc + 20);
                byte tipoCache = buffer[desloc + 24];
                if (relacao == 2 && nivel == 1 && tamanhoCache > 0)
                {
                    ulong mascara = BitConverter.ToUInt64(buffer, desloc);
                    if (vistos.Add((mascara, tamanhoCache, tipoCache)))
                    {
                        total += tamanhoCache;
                    }
                }
                desloc += tamanhoRegistro;
            }
            if (total == 0) return "—";
            double kb = total / 1024.0;
            return kb >= 1024
                ? (kb / 1024.0).ToString("0.0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " MB"
                : ((long)Math.Round(kb)).ToString() + " KB";
        }
        catch { return "—"; }
    }

    private static int LerSlotsTotais()
    {
        try
        {
            using var s = new ManagementObjectSearcher("SELECT MemoryDevices FROM Win32_PhysicalMemoryArray");
            foreach (ManagementObject item in s.Get())
            {
                if (item["MemoryDevices"] is not null) return Convert.ToInt32(item["MemoryDevices"]);
            }
        }
        catch { }
        return 0;
    }

    public static InfoSistema Ler()
    {
        var info = new InfoSistema();
        try
        {
            info.InicioSistema = DateTime.Now.AddMilliseconds(-(long)GetTickCount64());
        }
        catch { }

        try
        {
            using var s = new ManagementObjectSearcher("SELECT Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed, L2CacheSize, L3CacheSize, VirtualizationFirmwareEnabled FROM Win32_Processor");
            foreach (ManagementObject item in s.Get())
            {
                info.NomeCpu = (item["Name"] ?? "").ToString()!.Trim();
                info.NucleosFisicos = Convert.ToInt32(item["NumberOfCores"] ?? 0);
                info.ProcessadoresLogicos = Convert.ToInt32(item["NumberOfLogicalProcessors"] ?? 0);
                if (item["MaxClockSpeed"] is not null) info.VelocidadeBaseGhz = Convert.ToDouble(item["MaxClockSpeed"]) / 1000.0;
                long l2 = item["L2CacheSize"] is null ? 0 : Convert.ToInt64(item["L2CacheSize"]);
                long l3 = item["L3CacheSize"] is null ? 0 : Convert.ToInt64(item["L3CacheSize"]);
                info.CacheL2 = l2 >= 1024 ? (l2 / 1024.0).ToString("0.0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " MB" : l2 + " KB";
                info.CacheL3 = l3 >= 1024 ? (l3 / 1024.0).ToString("0.0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " MB" : l3 + " KB";
                info.CacheL1 = LerCacheL1();
                bool virt = item["VirtualizationFirmwareEnabled"] is bool b && b;
                info.Virtualizacao = virt ? "Habilitado" : "Desabilitado";
                break;
            }
        }
        catch { }

        try
        {
            using var s = new ManagementObjectSearcher("SELECT Name FROM Win32_VideoController");
            foreach (ManagementObject item in s.Get())
            {
                string nome = (item["Name"] ?? "").ToString()!.Trim();
                if (nome.Length > 0 && !nome.Contains("Basic Display", StringComparison.OrdinalIgnoreCase))
                {
                    info.NomeGpu = nome;
                    break;
                }
            }
        }
        catch { }

        try
        {
            using var s = new ManagementObjectSearcher("SELECT Product, Manufacturer FROM Win32_BaseBoard");
            foreach (ManagementObject item in s.Get())
            {
                info.PlacaMae = ((item["Manufacturer"] ?? "").ToString() + " " + (item["Product"] ?? "").ToString()).Trim();
                break;
            }
        }
        catch { }

        try
        {
            using var s = new ManagementObjectSearcher("SELECT Capacity, Speed, ConfiguredClockSpeed, FormFactor, SMBIOSMemoryType, DeviceLocator FROM Win32_PhysicalMemory");
            int total = 0, usados = 0;
            double maiorVel = 0;
            string formato = "";
            foreach (ManagementObject item in s.Get())
            {
                total++;
                if (item["Capacity"] is not null && Convert.ToInt64(item["Capacity"]) > 0) usados++;
                double vel = item["ConfiguredClockSpeed"] is not null ? Convert.ToDouble(item["ConfiguredClockSpeed"]) : 0;
                if (vel > maiorVel) maiorVel = vel;
                int ff = item["FormFactor"] is null ? 0 : Convert.ToInt32(item["FormFactor"]);
                formato = ff == 8 ? "DIMM" : ff == 12 ? "SODIMM" : formato;
            }
            info.MemoriaSlotsUsados = usados;
            info.MemoriaSlotsTotais = LerSlotsTotais();
            info.MemoriaVelocidadeMts = maiorVel;
            info.MemoriaFormato = formato;
        }
        catch { }

        try
        {
            using var s = new ManagementObjectSearcher("SELECT BuildNumber, Caption FROM Win32_OperatingSystem");
            foreach (ManagementObject item in s.Get())
            {
                info.WindowsVersao = (item["Caption"] ?? "").ToString()!.Trim() + " build " + (item["BuildNumber"] ?? "").ToString();
                break;
            }
        }
        catch { }
        return info;
    }
}
