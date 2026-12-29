using System.Diagnostics;
using System.IO;
using System.Reflection;

namespace GerenciadorTemperaturas.Services;

/// <summary>
/// Instala o driver PawnIO a partir do instalador oficial embutido no
/// executável nas builds de release, no mesmo padrão do LibreHardwareMonitor:
/// extrai o recurso para um arquivo temporário e o executa. O instalador é
/// o PawnIO_setup.exe oficial (namazso/PawnIO.Setup), GPLv2 com exceção de
/// ligação via IOCTL; fontes em https://github.com/namazso/PawnIO.
/// </summary>
public static class PawnIoInstalador
{
    private const string NomeRecurso = "PawnIO_setup.exe";

    public static bool TemInstaladorEmbutido =>
        Assembly.GetExecutingAssembly().GetManifestResourceNames().Contains(NomeRecurso);

    /// <summary>Extrai o instalador embutido, executa até terminar e devolve o código de saída.</summary>
    public static int Instalar()
    {
        var assembly = Assembly.GetExecutingAssembly();
        using var recurso = assembly.GetManifestResourceStream(NomeRecurso)
            ?? throw new InvalidOperationException(
                "Esta compilação não tem o instalador do PawnIO embutido. Instale pelo winget com: winget install namazso.PawnIO");

        string caminho = Path.Combine(Path.GetTempPath(), $"PawnIO_setup_{Guid.NewGuid():N}.exe");
        bool criado = false;
        try
        {
            using (var destino = new FileStream(caminho, FileMode.CreateNew, FileAccess.Write))
            {
                criado = true;
                recurso.CopyTo(destino);
            }

            using var processo = Process.Start(new ProcessStartInfo(caminho, "-install") { UseShellExecute = true })
                ?? throw new InvalidOperationException("Não foi possível iniciar o instalador do PawnIO.");
            processo.WaitForExit();
            return processo.ExitCode;
        }
        finally
        {
            if (criado)
            {
                try { File.Delete(caminho); } catch { }
            }
        }
    }
}
