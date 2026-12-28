using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.Services;

public static class AcoesProcesso
{
    [DllImport("user32.dll")]
    private static extern bool ShowWindow(IntPtr handle, int comando);

    [DllImport("user32.dll")]
    private static extern bool SetForegroundWindow(IntPtr handle);

    [DllImport("user32.dll")]
    private static extern IntPtr SetActiveWindow(IntPtr handle);

    [DllImport("user32.dll")]
    private static extern bool BringWindowToForeground(IntPtr handle);

    [DllImport("dbghelp.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool MiniDumpWriteDump(
        IntPtr processo, uint pid, Stream arquivo, uint tipoDespejo,
        IntPtr excecao, IntPtr definicoes, IntPtr infoUsuario);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private sealed class SHELLEXECUTEINFO
    {
        public int cbSize = Marshal.SizeOf<SHELLEXECUTEINFO>();
        public uint fMask;
        public IntPtr hwnd;
        [MarshalAs(UnmanagedType.LPWStr)] public string lpVerb = "";
        [MarshalAs(UnmanagedType.LPWStr)] public string? lpFile;
        [MarshalAs(UnmanagedType.LPWStr)] public string? lpParameters;
        [MarshalAs(UnmanagedType.LPWStr)] public string? lpDirectory;
        public int nShow;
        public IntPtr hInstApp;
        public IntPtr lpIDList;
        [MarshalAs(UnmanagedType.LPWStr)] public string? lpClass;
        public IntPtr hkeyClass;
        public uint dwHotKey;
        public IntPtr hIcon;
        public IntPtr hProcess;
    }

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool ShellExecuteEx(ref SHELLEXECUTEINFO info);

    public static Process? Abrir(int pid)
    {
        try { return Process.GetProcessById(pid); }
        catch { return null; }
    }

    public static bool Finalizar(int pid, bool arvoreCompleta)
    {
        using var proc = Abrir(pid);
        if (proc is null) return false;
        try
        {
            if (arvoreCompleta) proc.Kill(true);
            else proc.Kill(false);
            return true;
        }
        catch { return false; }
    }

    public static List<int> ObterDescendentes(IReadOnlyList<ProcessoLeitura> todos, int pidRaiz)
    {
        var filhosPorPai = todos
            .Where(p => p.Pid != p.ParentPid)
            .GroupBy(p => p.ParentPid)
            .ToDictionary(g => g.Key, g => g.Select(p => p.Pid).ToList());
        var resultado = new List<int>();
        var fila = new Queue<int>();
        fila.Enqueue(pidRaiz);
        var vistos = new HashSet<int> { pidRaiz };
        while (fila.Count > 0)
        {
            int atual = fila.Dequeue();
            if (!filhosPorPai.TryGetValue(atual, out var filhos)) continue;
            foreach (int filho in filhos)
            {
                if (vistos.Add(filho))
                {
                    resultado.Add(filho);
                    fila.Enqueue(filho);
                }
            }
        }
        return resultado;
    }

    public static bool DefinirPrioridade(int pid, ProcessPriorityClass classe)
    {
        using var proc = Abrir(pid);
        if (proc is null) return false;
        try { proc.PriorityClass = classe; return true; }
        catch { return false; }
    }

    public static ProcessPriorityClass? ObterPrioridade(int pid)
    {
        using var proc = Abrir(pid);
        if (proc is null) return null;
        try { return proc.PriorityClass; }
        catch { return null; }
    }

    public static IntPtr? ObterAfinidade(int pid)
    {
        using var proc = Abrir(pid);
        if (proc is null) return null;
        try { return proc.ProcessorAffinity; }
        catch { return null; }
    }

    public static bool DefinirAfinidade(int pid, IntPtr mascara)
    {
        using var proc = Abrir(pid);
        if (proc is null) return false;
        try { proc.ProcessorAffinity = mascara; return true; }
        catch { return false; }
    }

    public static bool AlternarModoEficiencia(ProcessoLeitura item)
    {
        var nova = item.ModoEficiencia ? ProcessPriorityClass.Normal : ProcessPriorityClass.Idle;
        return DefinirPrioridade(item.Pid, nova);
    }

    public static string? CriarDespejoDeMemoria(ProcessoLeitura item)
    {
        using var proc = Abrir(item.Pid);
        if (proc is null) return null;
        string nomeSeguro = string.Join("_", item.NomeExecutavel.Split(Path.GetInvalidFileNameChars(), StringSplitOptions.RemoveEmptyEntries));
        if (string.IsNullOrWhiteSpace(nomeSeguro)) nomeSeguro = "processo";
        string pasta = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
        string caminho = Path.Combine(pasta, $"{nomeSeguro}_{item.Pid}_{DateTime.Now:yyyyMMdd-HHmmss}.dmp");
        try
        {
            using var fluxo = new FileStream(caminho, FileMode.Create, FileAccess.Write, FileShare.None);
            // FullMemory com dados de identificadores e encadeamentos, em linhas gerais.
            const uint despejoCompleto = 0x00000002 | 0x00000200 | 0x00001000;
            bool ok = MiniDumpWriteDump(proc.Handle, (uint)item.Pid, fluxo, despejoCompleto, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
            return ok ? caminho : null;
        }
        catch { return null; }
    }

    public static bool AbrirLocalDoArquivo(string caminho)
    {
        if (string.IsNullOrWhiteSpace(caminho) || !File.Exists(caminho)) return false;
        try
        {
            Process.Start(new ProcessStartInfo("explorer.exe", $"/select,\"{caminho}\"") { UseShellExecute = true });
            return true;
        }
        catch { return false; }
    }

    public static bool AbrirPropriedades(string caminho)
    {
        if (string.IsNullOrWhiteSpace(caminho)) return false;
        var info = new SHELLEXECUTEINFO
        {
            lpVerb = "properties",
            lpFile = caminho,
            nShow = 1,
        };
        return ShellExecuteEx(ref info);
    }

    public static bool PesquisarOnline(ProcessoLeitura item)
    {
        string consulta = $"{item.NomeAmigavel} {item.NomeExecutavel}".Trim();
        try
        {
            Process.Start(new ProcessStartInfo($"https://www.bing.com/search?q={Uri.EscapeDataString(consulta)}") { UseShellExecute = true });
            return true;
        }
        catch { return false; }
    }

    public static Dictionary<int, string> GruposPorPid { get; set; } = new();

    public static bool AlternarPara(IntPtr janela)
    {
        if (janela == IntPtr.Zero) return false;
        try
        {
            ShowWindow(janela, 9);
            BringWindowToForeground(janela);
            SetActiveWindow(janela);
            return SetForegroundWindow(janela);
        }
        catch { return false; }
    }

    public static (bool Ok, string? Erro) ExecutarNovaTarefa(string comando, bool comoAdministrador)
    {
        comando = (comando ?? "").Trim();
        if (comando.Length == 0) return (false, "Digite o nome de um programa, pasta ou documento.");
        var partes = DividirComando(comando);
        if (partes.Count == 0) return (false, "Comando vazio.");
        string arquivo = partes[0];
        string argumentos = string.Join(" ", partes.Skip(1).Select(QuotarSePrecisar));
        var inicio = new ProcessStartInfo
        {
            FileName = arquivo,
            Arguments = argumentos,
            UseShellExecute = true,
            WorkingDirectory = ObterPastaDeTrabalho(arquivo),
        };
        if (comoAdministrador)
        {
            inicio.Verb = "runas";
        }
        try
        {
            Process.Start(inicio);
            return (true, null);
        }
        catch (Win32Exception ex)
        {
            return (false, ex.NativeErrorCode == 1223 ? "A elevação foi cancelada." : $"Não foi possível abrir '{arquivo}'. Verifique o nome e tente de novo.");
        }
        catch
        {
            return (false, $"Não foi possível abrir '{arquivo}'. Verifique o nome e tente de novo.");
        }
    }

    private static string ObterPastaDeTrabalho(string arquivo)
    {
        try
        {
            string? pasta = Path.GetDirectoryName(Path.GetFullPath(arquivo));
            if (!string.IsNullOrWhiteSpace(pasta) && Directory.Exists(pasta)) return pasta;
        }
        catch { }
        return Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
    }

    public static List<string> DividirComando(string comando)
    {
        var partes = new List<string>();
        var atual = new StringBuilder();
        bool dentroDeAspas = false;
        bool temToken = false;
        for (int i = 0; i < comando.Length; i++)
        {
            char c = comando[i];
            if (c == '"')
            {
                dentroDeAspas = !dentroDeAspas;
                temToken = true;
                continue;
            }
            if (!dentroDeAspas && char.IsWhiteSpace(c))
            {
                if (temToken || atual.Length > 0)
                {
                    partes.Add(atual.ToString());
                    atual.Clear();
                    temToken = false;
                }
                continue;
            }
            atual.Append(c);
            temToken = true;
        }
        if (temToken || atual.Length > 0)
        {
            partes.Add(atual.ToString());
        }
        return partes;
    }

    private static string QuotarSePrecisar(string texto)
    {
        if (texto.Length == 0) return "\"\"";
        return texto.Any(char.IsWhiteSpace) ? "\"" + texto.Replace("\"", "\\\"") + "\"" : texto;
    }
}
