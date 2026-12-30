using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

namespace GerenciadorTemperaturas.Core.Native;

public static partial class ProcessoNativo
{
    private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
    private const uint TOKEN_QUERY = 0x0008;
    private const int StatusInfo = 0;
    // ProcessBasicInformation é classe 0; a contagem de identificadores é a classe 20.
    private const int QuantidadeIdentificadores = 20;

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern IntPtr OpenProcess(uint acesso, bool herdar, int pid);

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CloseHandle(IntPtr handle);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern uint QueryDosDevice(string nomeDispositivo, StringBuilder buffer, uint tamanho);

    [DllImport("ntdll.dll")]
    private static extern int NtQueryInformationProcess(
        IntPtr handle, int classe, byte[] buffer, int tamanhoBuffer, out int tamanhoRetorno);

    [DllImport("ntdll.dll")]
    private static extern int NtQueryInformationProcess(
        IntPtr handle, int classe, out int valor, int tamanho, out int tamanhoRetorno);

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool IsWow64Process2(IntPtr handle, out ushort machineProcesso, out ushort machineNativa);

    [DllImport("advapi32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool OpenProcessToken(IntPtr handle, uint acessoDesejado, out IntPtr token);

    [DllImport("advapi32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetTokenInformation(
        IntPtr token, int classe, byte[]? buffer, int tamanhoBuffer, out int tamanhoRetorno);

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LookupAccountSid(string? sistema, IntPtr sid, StringBuilder nome, ref uint tamanhoNome, StringBuilder dominio, ref uint tamanhoDominio, out int usoSid);


    public static string? ObterCaminhoImagem(int pid)
    {
        if (pid <= 4)
        {
            return null;
        }
        IntPtr handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (handle == IntPtr.Zero)
        {
            return null;
        }
        try
        {
            var buffer = new byte[1032];
            int status = NtQueryInformationProcess(handle, 27, buffer, buffer.Length, out int retorno);
            if (status != 0 || retorno < 16)
            {
                return null;
            }
            ushort comprimento = BitConverter.ToUInt16(buffer, 0);
            IntPtr ponteiroTexto = new(BitConverter.ToInt64(buffer, 8));
            if (ponteiroTexto == IntPtr.Zero || comprimento < 2 || comprimento > 1024)
            {
                return null;
            }
            string caminhoDispositivo = Marshal.PtrToStringUni(ponteiroTexto, comprimento / 2) ?? "";
            if (caminhoDispositivo.Length == 0)
            {
                return null;
            }
            return ConverterCaminhoDeDispositivo(caminhoDispositivo);
        }
        catch
        {
            return null;
        }
        finally
        {
            CloseHandle(handle);
        }
    }

    private static string ConverterCaminhoDeDispositivo(string caminhoDispositivo)
    {
        if (caminhoDispositivo.StartsWith(@"\??\", StringComparison.Ordinal))
        {
            caminhoDispositivo = caminhoDispositivo[4..];
        }
        if (caminhoDispositivo.Length >= 2 && caminhoDispositivo[1] == ':')
        {
            return caminhoDispositivo;
        }
        string melhorLetra = "";
        string melhorDispositivo = "";
        for (char letra = 'C'; letra <= 'Z'; letra++)
        {
            string nome = letra + ":";
            var sb = new StringBuilder(512);
            uint tamanho = QueryDosDevice(nome, sb, (uint)sb.Capacity);
            if (tamanho == 0)
            {
                continue;
            }
            string dispositivo = sb.ToString();
            if (caminhoDispositivo.StartsWith(dispositivo, StringComparison.OrdinalIgnoreCase)
                && dispositivo.Length > melhorDispositivo.Length)
            {
                melhorDispositivo = dispositivo;
                melhorLetra = nome;
            }
        }
        if (melhorDispositivo.Length > 0)
        {
            return melhorLetra + caminhoDispositivo[melhorDispositivo.Length..];
        }
        return caminhoDispositivo;
    }

    /// <summary>Domínio e nome crus da conta do processo (sem tradução).</summary>
    public static (string Dominio, string Nome) ObterConta(int pid)
    {
        if (pid == 0 || pid == 4)
        {
            return ("NT AUTHORITY", "SYSTEM");
        }
        IntPtr handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (handle == IntPtr.Zero)
        {
            return ("", "");
        }
        IntPtr token = IntPtr.Zero;
        try
        {
            if (!OpenProcessToken(handle, TOKEN_QUERY, out token))
            {
                return ("", "");
            }
            // A primeira chamada falha de propósito: ela só informa o tamanho necessário.
            GetTokenInformation(token, 1, null, 0, out int tamanho);
            if (tamanho <= 0)
            {
                return ("", "");
            }
            var buffer = new byte[tamanho];
            if (!GetTokenInformation(token, 1, buffer, tamanho, out _))
            {
                return ("", "");
            }
            IntPtr ponteiroSid = new(BitConverter.ToInt64(buffer, 0));
            if (ponteiroSid == IntPtr.Zero)
            {
                return ("", "");
            }
            uint tamanhoNome = 256;
            uint tamanhoDominio = 256;
            var nome = new StringBuilder(256);
            var dominio = new StringBuilder(256);
            if (!LookupAccountSid(null, ponteiroSid, nome, ref tamanhoNome, dominio, ref tamanhoDominio, out _))
            {
                return ("", "");
            }
            return (dominio.ToString(), nome.ToString());
        }
        catch
        {
            return ("", "");
        }
        finally
        {
            if (token != IntPtr.Zero)
            {
                CloseHandle(token);
            }
            CloseHandle(handle);
        }
    }

    public static string ObterUsuario(int pid)
    {
        var (dominio, nome) = ObterConta(pid);
        return TraduzirUsuario(dominio, nome);
    }

    public static string TraduzirUsuario(string dominio, string nome)
    {
        string dom = (dominio ?? "").Trim();
        string usu = (nome ?? "").Trim();
        if (string.Equals(dom, "NT AUTHORITY", StringComparison.OrdinalIgnoreCase))
        {
            if (string.Equals(usu, "SYSTEM", StringComparison.OrdinalIgnoreCase)) return "SISTEMA";
            if (string.Equals(usu, "LOCAL SERVICE", StringComparison.OrdinalIgnoreCase)) return "SERVIÇO LOCAL";
            if (string.Equals(usu, "NETWORK SERVICE", StringComparison.OrdinalIgnoreCase)) return "SERVIÇO DE REDE";
        }
        return usu;
    }

    public static string ObterArquitetura(int pid)
    {
        if (pid <= 4)
        {
            return "x64";
        }
        IntPtr handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (handle == IntPtr.Zero)
        {
            return "";
        }
        try
        {
            if (!IsWow64Process2(handle, out ushort machineProcesso, out ushort machineNativa))
            {
                return "";
            }
            ushort alvo = machineProcesso != 0 ? machineProcesso : machineNativa;
            return alvo switch
            {
                0x014c => "x86",
                0xAA64 => "ARM64",
                0x01c0 => "ARM",
                _ => "x64",
            };
        }
        catch
        {
            return "";
        }
        finally
        {
            CloseHandle(handle);
        }
    }

    public static int ObterQuantidadeDeIdentificadores(int pid)
    {
        if (pid <= 4)
        {
            return 0;
        }
        IntPtr handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (handle == IntPtr.Zero)
        {
            return 0;
        }
        try
        {
            int status = NtQueryInformationProcess(handle, QuantidadeIdentificadores, out int quantidade, sizeof(int), out _);
            return status == 0 ? quantidade : 0;
        }
        catch
        {
            return 0;
        }
        finally
        {
            CloseHandle(handle);
        }
    }

    public static int ObterProcessoPai(int pid)
    {
        if (pid <= 4)
        {
            return 0;
        }
        IntPtr handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (handle == IntPtr.Zero)
        {
            return 0;
        }
        try
        {
            var buffer = new byte[48];
            int status = NtQueryInformationProcess(handle, 0, buffer, buffer.Length, out _);
            if (status != 0)
            {
                return 0;
            }
            return BitConverter.ToInt32(buffer, 40);
        }
        catch
        {
            return 0;
        }
        finally
        {
            CloseHandle(handle);
        }
    }

    public static bool ObterIo(int pid, out ulong leituraBytes, out ulong escritaBytes)
    {
        leituraBytes = 0;
        escritaBytes = 0;
        if (pid <= 4)
        {
            return false;
        }
        IntPtr handle = OpenProcess(0x0400, false, pid);
        if (handle == IntPtr.Zero)
        {
            return false;
        }
        try
        {
            var buffer = new byte[48];
            int status = NtQueryInformationProcess(handle, 2, buffer, buffer.Length, out _);
            if (status != 0)
            {
                return false;
            }
            leituraBytes = BitConverter.ToUInt64(buffer, 24);
            escritaBytes = BitConverter.ToUInt64(buffer, 32);
            return true;
        }
        catch
        {
            return false;
        }
        finally
        {
            CloseHandle(handle);
        }
    }


    public static string ObterDescricaoArquivo(string caminho)
    {
        if (string.IsNullOrWhiteSpace(caminho) || !File.Exists(caminho))
        {
            return "";
        }
        try
        {
            return FileVersionInfo.GetVersionInfo(caminho).FileDescription ?? "";
        }
        catch
        {
            return "";
        }
    }

    public static string ObterEditorArquivo(string caminho)
    {
        if (string.IsNullOrWhiteSpace(caminho) || !File.Exists(caminho))
        {
            return "";
        }
        try
        {
            return FileVersionInfo.GetVersionInfo(caminho).CompanyName ?? "";
        }
        catch
        {
            return "";
        }
    }
}
