using System.Drawing;
using System.IO;
using System.Windows.Media.Imaging;

namespace GerenciadorTemperaturas.Services;

public static class IconeProvider
{
    private static readonly Dictionary<string, BitmapSource?> Cache = new(StringComparer.OrdinalIgnoreCase);

    public static BitmapSource? Obter(string? caminho)
    {
        if (string.IsNullOrWhiteSpace(caminho) || !File.Exists(caminho))
        {
            return null;
        }
        if (Cache.TryGetValue(caminho, out var cache))
        {
            return cache;
        }
        BitmapSource? imagem = null;
        try
        {
            using var icone = System.Drawing.Icon.ExtractAssociatedIcon(caminho);
            if (icone is not null)
            {
                using var bitmap = icone.ToBitmap();
                using var ms = new MemoryStream();
                bitmap.Save(ms, System.Drawing.Imaging.ImageFormat.Png);
                ms.Position = 0;
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.StreamSource = ms;
                bmp.EndInit();
                bmp.Freeze();
                imagem = bmp;
            }
        }
        catch
        {
            imagem = null;
        }
        Cache[caminho] = imagem;
        return imagem;
    }
}
