using System.Globalization;
using System.Windows;
using System.Windows.Data;
using System.Windows.Media;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Conversores;

public sealed class MapaCalorConverter : IValueConverter
{
    public static double CpuTotal;
    public static long MemoriaMaxima;
    public static double DiscoTotalBps;
    public static double RedeTotalBps;
    public static long GpuMemoriaMaxima;

    private static readonly Dictionary<double, Brush> Cache = new();

    public static void LimparCache()
    {
        Cache.Clear();
    }

    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        double bruto = value switch
        {
            double d => d,
            long l => l,
            int i => i,
            float f => f,
            _ => 0,
        };
        string chave = parameter?.ToString() ?? "CPU";
        double fracao = chave switch
        {
            "Memoria" => Calculos.FracaoMapaDeCalor(bruto, MemoriaMaxima),
            "Disco" => Calculos.FracaoMapaDeCalor(bruto, DiscoTotalBps),
            "Rede" => Calculos.FracaoMapaDeCalor(bruto, RedeTotalBps),
            "GpuMemoria" => Calculos.FracaoMapaDeCalor(bruto, GpuMemoriaMaxima),
            "GpuMotor" => Calculos.FracaoMapaDeCalor(bruto, 100.0),
            _ => Calculos.FracaoMapaDeCalor(bruto, CpuTotal),
        };
        double passo = Math.Round(fracao * 25.0) / 25.0;
        if (Cache.TryGetValue(passo, out var pronta))
        {
            return pronta;
        }
        var baseBrush = Application.Current?.TryFindResource("HeatHigh") as SolidColorBrush;
        Color cor = baseBrush?.Color ?? Color.FromRgb(11, 92, 173);
        byte alpha = (byte)Math.Clamp(Math.Round(passo * 235.0), 0, 255);
        var brush = new SolidColorBrush(Color.FromArgb(alpha, cor.R, cor.G, cor.B));
        brush.Freeze();
        Cache[passo] = brush;
        return brush;
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
    {
        return Binding.DoNothing;
    }
}

public sealed class BoolParaLarguraConverter : IValueConverter
{
    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        double largura = 0;
        if (parameter is not null)
        {
            double.TryParse(parameter.ToString(), NumberStyles.Any, CultureInfo.InvariantCulture, out largura);
        }
        bool ligado = value is bool b && b;
        return new GridLength(ligado ? largura : 0);
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
    {
        return Binding.DoNothing;
    }
}

public sealed class FracaoParaLarguraConverter : IValueConverter
{
    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        double fracao = value is double d ? Math.Clamp(d, 0, 1) : 0;
        double total = 0;
        if (parameter is not null) double.TryParse(parameter.ToString(), NumberStyles.Any, CultureInfo.InvariantCulture, out total);
        return Math.Max(0, fracao * total);
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
    {
        return Binding.DoNothing;
    }
}

public sealed class AnguloExpansaoConverter : IValueConverter
{
    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        bool expandido = value is bool b && b;
        return expandido ? 90.0 : 0.0;
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
    {
        return Binding.DoNothing;
    }
}
