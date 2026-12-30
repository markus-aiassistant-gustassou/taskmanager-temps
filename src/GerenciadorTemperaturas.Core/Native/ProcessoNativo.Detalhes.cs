using System.Management;
using System.Runtime.InteropServices;
using System.Text;

namespace GerenciadorTemperaturas.Core.Native;

public static partial class ProcessoNativo
{
    private const uint PROCESS_QUERY_INFORMATION = 0x0400;
    private const uint PROCESS_VM_READ = 0x0010;
    private const int ProcessCommandLineInformation = 60;

    internal static int UltimoStatusLinha;
    internal static int UltimoRetornoLinha;
    internal static ushort UltimoComprimentoLinha;

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool ReadProcessMemory(
        IntPtr processo, IntPtr endereco, byte[] buffer, UIntPtr tamanho, out UIntPtr lidos);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WINTRUST_FILE_INFO
    {
        public uint Tamanho;
        public string? Caminho;
        public IntPtr Arquivo;
        public IntPtr AssuntoConhecido;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WINTRUST_DATA
    {
        public uint Tamanho;
        public IntPtr Politica;
        public IntPtr Sip;
        public uint EscolhaUi;
        public uint Revogacao;
        public uint EscolhaUniao;
        public IntPtr Arquivo;
        public uint AcaoEstado;
        public IntPtr Estado;
        public string? UrlReferencia;
        public uint FlagsProvedor;
        public uint ContextoUi;
    }

    [DllImport("wintrust.dll", CharSet = CharSet.Unicode)]
    private static extern uint WinVerifyTrust(IntPtr janela, ref Guid acao, ref WINTRUST_DATA dados);

    private static readonly Guid AcaoGenerica =
        new(0x00AAC56B, 0xCD44, 0x11D0, 0x8C, 0x22, 0x00, 0xC0, 0x4F, 0xA3, 0x1E, 0xF6);

    /// <summary>
    /// Linha de comando do processo (ProcessCommandLineInformation), ou null
    /// quando o Windows nega o acesso. O texto pode conter argumentos
    /// sensíveis e nunca deve ser gravado em log.
    /// </summary>
    public static string? ObterLinhaComando(int pid)
    {
        if (pid == Environment.ProcessId && Environment.CommandLine.Length > 0)
        {
            return Environment.CommandLine;
        }
        return TentarLinhaNativa(pid) ?? ObterLinhaWmi(pid);
    }

    private static string? ObterLinhaWmi(int pid)
    {
        try
        {
            using var buscador = new ManagementObjectSearcher(
                "SELECT CommandLine FROM Win32_Process WHERE ProcessId = " + pid);
            foreach (ManagementObject item in buscador.Get())
            {
                return item["CommandLine"] as string;
            }
        }
        catch { }
        return null;
    }

    private static string? TentarLinhaNativa(int pid)
    {
        if (pid <= 0) return null;
        IntPtr handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid);
        if (handle == IntPtr.Zero) return null;
        try
        {
            byte[] cabeca = new byte[16];
            int status = NtQueryInformationProcess(handle, ProcessCommandLineInformation, cabeca, cabeca.Length, out int retorno);
            UltimoStatusLinha = status;
            UltimoRetornoLinha = retorno;
            if (status != 0 || retorno < 16) return null;
            ushort comprimento = BitConverter.ToUInt16(cabeca, 0);
            UltimoComprimentoLinha = comprimento;
            IntPtr ponteiro = new(BitConverter.ToInt64(cabeca, 8));
            if (ponteiro == IntPtr.Zero || comprimento == 0 || comprimento > 32766) return null;
            byte[] texto = new byte[comprimento];
            if (!ReadProcessMemory(handle, ponteiro, texto, (UIntPtr)comprimento, out UIntPtr lidos) || lidos == 0)
            {
                return null;
            }
            return Encoding.Unicode.GetString(texto, 0, (int)lidos);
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

    /// <summary>Resultado cru do WinVerifyTrust para um arquivo (0 = assinatura válida).</summary>
    internal static uint VerificarAssinaturaArquivo(string caminho)
    {
        IntPtr memoriaArquivo = Marshal.AllocHGlobal(Marshal.SizeOf<WINTRUST_FILE_INFO>());
        IntPtr memoriaDados = Marshal.AllocHGlobal(Marshal.SizeOf<WINTRUST_DATA>());
        try
        {
            var info = new WINTRUST_FILE_INFO
            {
                Tamanho = (uint)Marshal.SizeOf<WINTRUST_FILE_INFO>(),
                Caminho = caminho,
            };
            Marshal.StructureToPtr(info, memoriaArquivo, false);
            var dados = new WINTRUST_DATA
            {
                Tamanho = (uint)Marshal.SizeOf<WINTRUST_DATA>(),
                EscolhaUi = 2,
                EscolhaUniao = 1,
                Arquivo = memoriaArquivo,
                AcaoEstado = 1,
            };
            Marshal.StructureToPtr(dados, memoriaDados, false);
            var dadosLidos = Marshal.PtrToStructure<WINTRUST_DATA>(memoriaDados);
            Guid acao = AcaoGenerica;
            return WinVerifyTrust(IntPtr.Zero, ref acao, ref dadosLidos);
        }
        catch
        {
            return 1;
        }
        finally
        {
            Marshal.FreeHGlobal(memoriaArquivo);
            Marshal.FreeHGlobal(memoriaDados);
        }
    }
}
