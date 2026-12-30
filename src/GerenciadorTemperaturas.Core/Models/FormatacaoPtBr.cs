using System.Globalization;

namespace GerenciadorTemperaturas.Core.Models;

public static class FormatacaoPtBr
{
    private static readonly CultureInfo Pt = CultureInfo.GetCultureInfo("pt-BR");

    public static string PercentualTotal(double valor)
    {
        return Math.Round(valor, 0).ToString("0", Pt) + "%";
    }

    public static string PercentualProcesso(double valor)
    {
        double arred = Math.Round(valor, 1, MidpointRounding.AwayFromZero);
        if (arred <= 0.0)
        {
            return "0%";
        }
        return arred.ToString("0.0", Pt) + "%";
    }

    public static string MemoriaMB(long bytes)
    {
        if (bytes <= 0)
        {
            return "0 MB";
        }
        double mb = bytes / 1048576.0;
        if (mb < 1024)
        {
            return mb.ToString("0.0", Pt) + " MB";
        }
        return mb.ToString("#,0.0", Pt) + " MB";
    }

    public static string MemoriaDetalhes(long bytes)
    {
        long kb = (long)Math.Round(bytes / 1024.0, 0, MidpointRounding.AwayFromZero);
        if (kb <= 0)
        {
            return "0 K";
        }
        return kb.ToString("#,0", Pt) + " K";
    }

    public static string VelocidadeMBs(double bytesPorSegundo)
    {
        double mb = bytesPorSegundo / 1048576.0;
        double arred = Math.Round(mb, 1, MidpointRounding.AwayFromZero);
        if (arred <= 0.0)
        {
            return "0 MB/s";
        }
        return arred.ToString("0.0", Pt) + " MB/s";
    }

    public static string VelocidadeMbps(double bytesPorSegundo)
    {
        double mbps = bytesPorSegundo * 8.0 / 1000000.0;
        double arred = Math.Round(mbps, 1, MidpointRounding.AwayFromZero);
        if (arred <= 0.0)
        {
            return "0 Mbps";
        }
        return arred.ToString("0.0", Pt) + " Mbps";
    }

    public static string Inteiro(long valor)
    {
        return valor.ToString("#,0", Pt);
    }

    public static string TempoCpu(double segundos)
    {
        if (segundos <= 0)
        {
            return "0:00:00";
        }
        long inteiro = segundos < 1 ? 1 : (long)segundos;
        long horas = inteiro / 3600;
        long minutos = inteiro / 60 % 60;
        long resto = inteiro % 60;
        return FormattableString.Invariant($"{horas}:{minutos:00}:{resto:00}");
    }

    public static string UsoMB(ulong bytes)
    {
        if (bytes == 0)
        {
            return "0 MB";
        }
        double mb = bytes / 1048576.0;
        if (mb < 1024)
        {
            return mb.ToString("0.0", Pt) + " MB";
        }
        return mb.ToString("#,0.0", Pt) + " MB";
    }
}
