using System.IO;

namespace GerenciadorTemperaturas.Services;

/// <summary>
/// Registra falhas inesperadas em diagnostico.log, dentro da pasta de
/// configurações do aplicativo. Nunca lança exceção e nada sai do computador.
/// </summary>
public static class Diagnostico
{
    private static readonly object Cadeado = new();
    private const long TamanhoMaximo = 1_000_000;

    private static string CaminhoArquivo => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "GerenciadorTemperaturas",
        "diagnostico.log");

    public static void Registrar(string contexto, Exception ex)
    {
        try
        {
            lock (Cadeado)
            {
                string caminho = CaminhoArquivo;
                string? pasta = Path.GetDirectoryName(caminho);
                if (!string.IsNullOrEmpty(pasta))
                {
                    Directory.CreateDirectory(pasta);
                }
                if (File.Exists(caminho) && new FileInfo(caminho).Length > TamanhoMaximo)
                {
                    string antigo = caminho + ".antigo";
                    try { File.Delete(antigo); } catch { }
                    File.Move(caminho, antigo);
                }
                string linha = $"{DateTime.Now:yyyy-MM-dd HH:mm:ss} [{contexto}] {ex.GetType().Name}: {ex.Message}{Environment.NewLine}";
                File.AppendAllText(caminho, linha);
            }
        }
        catch
        {
            // O diagnóstico nunca pode derrubar o aplicativo.
        }
    }
}
