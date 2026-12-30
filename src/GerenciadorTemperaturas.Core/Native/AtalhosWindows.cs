using System.Reflection;
using System.Runtime.InteropServices;

namespace GerenciadorTemperaturas.Core.Native;

/// <summary>Resolve o destino de um atalho `.lnk` pelo objeto COM WScript.Shell.</summary>
internal static class AtalhosWindows
{
    public static string? ObterDestinoAtalho(string caminhoAtalho)
    {
        object? shell = null;
        object? atalho = null;
        try
        {
            Type? tipoShell = Type.GetTypeFromProgID("WScript.Shell");
            if (tipoShell is null) return null;
            shell = Activator.CreateInstance(tipoShell);
            if (shell is null) return null;
            atalho = shell.GetType().InvokeMember(
                "CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { caminhoAtalho });
            if (atalho is null) return null;
            object? alvo = atalho.GetType().InvokeMember(
                "TargetPath", BindingFlags.GetProperty, null, atalho, null);
            string? texto = alvo as string;
            return string.IsNullOrWhiteSpace(texto) ? null : texto;
        }
        catch
        {
            return null;
        }
        finally
        {
            if (atalho is not null)
            {
                try { Marshal.FinalReleaseComObject(atalho); } catch { }
            }
            if (shell is not null)
            {
                try { Marshal.FinalReleaseComObject(shell); } catch { }
            }
        }
    }
}
