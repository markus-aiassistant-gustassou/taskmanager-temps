using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

namespace GerenciadorTemperaturas.Core.Native;

public static class ProcessoNativo
{
    private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
    private const uint TOKEN_QUERY = 0x0008;
    private const int StatusInfo = 0;
    private const int QuantidadeIdentificadores = 0x40;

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

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern IntPtr OpenSCManager(string? maquina, string? banco, uint acesso);

    [DllImport("advapi32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CloseServiceHandle(IntPtr handle);

    [StructLayout(LayoutKind.Sequential)]
    private struct ENUM_SERVICE_STATUS_PROCESS
    {
        public IntPtr NomeServico;
        public IntPtr NomeExibicao;
        public uint TipoServico;
        public uint EstadoAtual;
        public uint ControlesAceitos;
        public uint CodigoSaidaWin32;
        public uint CodigoSaidaEspecifico;
        public uint PontoVerificacao;
        public uint TempoEspera;
        public uint Pid;
        public uint Flags;
    }

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool EnumServicesStatusEx(
        IntPtr gerente, int nivelInfo, uint tipoServico, uint estadoServico,
        byte[] buffer, uint tamanhoBuffer, out uint bytesNecessarios,
        out uint servicosRetornados, out uint reserva, string? nomeGrupo);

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

    public static string ObterUsuario(int pid)
    {
        if (pid == 0 || pid == 4)
        {
            return "SISTEMA";
        }
        IntPtr handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (handle == IntPtr.Zero)
        {
            return "";
        }
        IntPtr token = IntPtr.Zero;
        try
        {
            if (!OpenProcessToken(handle, TOKEN_QUERY, out token))
            {
                return "";
            }
            if (!GetTokenInformation(token, 1, null, 0, out int tamanho) || tamanho <= 0)
            {
                return "";
            }
            var buffer = new byte[tamanho];
            if (!GetTokenInformation(token, 1, buffer, tamanho, out _))
            {
                return "";
            }
            IntPtr ponteiroSid = new(BitConverter.ToInt64(buffer, 0));
            if (ponteiroSid == IntPtr.Zero)
            {
                return "";
            }
            uint tamanhoNome = 256;
            uint tamanhoDominio = 256;
            var nome = new StringBuilder(256);
            var dominio = new StringBuilder(256);
            if (!LookupAccountSid(null, ponteiroSid, nome, ref tamanhoNome, dominio, ref tamanhoDominio, out _))
            {
                return "";
            }
            return TraduzirUsuario(dominio.ToString(), nome.ToString());
        }
        catch
        {
            return "";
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

    public static Dictionary<int, List<string>> ObterServicosPorPid()
    {
        var resultado = new Dictionary<int, List<string>>();
        IntPtr gerente = OpenSCManager(null, null, 0x0004);
        if (gerente == IntPtr.Zero)
        {
            return resultado;
        }
        try
        {
            uint tamanho = 64 * 1024;
            byte[] buffer = new byte[tamanho];
            uint retornados = 0;
            uint bytesNecessarios = 0;
            uint reserva = 0;
            bool ok = EnumServicesStatusEx(gerente, 0, 0x30, 0x03, buffer, tamanho, out bytesNecessarios, out retornados, out reserva, null);
            if (!ok && bytesNecessarios > tamanho)
            {
                tamanho = bytesNecessarios;
                buffer = new byte[tamanho];
                reserva = 0;
                ok = EnumServicesStatusEx(gerente, 0, 0x30, 0x03, buffer, tamanho, out bytesNecessarios, out retornados, out reserva, null);
            }
            if (!ok)
            {
                return resultado;
            }
            int tamanhoRegistro = Marshal.SizeOf<ENUM_SERVICE_STATUS_PROCESS>();
            IntPtr baseBuffer = Marshal.AllocHGlobal(buffer.Length);
            try
            {
                Marshal.Copy(buffer, 0, baseBuffer, buffer.Length);
                for (int i = 0; i < retornados; i++)
                {
                    var registro = Marshal.PtrToStructure<ENUM_SERVICE_STATUS_PROCESS>(baseBuffer + i * tamanhoRegistro);
                    if (registro.Pid == 0 || registro.NomeExibicao == IntPtr.Zero)
                    {
                        continue;
                    }
                    string exibicao = Marshal.PtrToStringUni(registro.NomeExibicao) ?? "";
                    if (string.IsNullOrWhiteSpace(exibicao))
                    {
                        continue;
                    }
                    if (!resultado.TryGetValue((int)registro.Pid, out var lista))
                    {
                        lista = new List<string>();
                        resultado[(int)registro.Pid] = lista;
                    }
                    lista.Add(exibicao);
                }
            }
            finally
            {
                Marshal.FreeHGlobal(baseBuffer);
            }
        }
        catch
        {
            return resultado;
        }
        finally
        {
            CloseServiceHandle(gerente);
        }
        return resultado;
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
