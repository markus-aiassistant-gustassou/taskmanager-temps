using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

namespace GerenciadorTemperaturas.Core.Native;

/// <summary>Um serviço enumerado do SCM: nome, exibição, estado (código SERVICE_STATUS) e PID.</summary>
internal sealed class RegistroServico
{
    public string Nome = "";
    public string NomeExibicao = "";
    public uint Estado;
    public uint Pid;
}

public static partial class ProcessoNativo
{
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
    public static Dictionary<int, List<string>> ObterServicosPorPid()
    {
        var resultado = new Dictionary<int, List<string>>();
        foreach (var registro in ObterTodosServicos())
        {
            if (registro.Pid == 0 || string.IsNullOrWhiteSpace(registro.NomeExibicao))
            {
                continue;
            }
            if (!resultado.TryGetValue((int)registro.Pid, out var lista))
            {
                lista = new List<string>();
                resultado[(int)registro.Pid] = lista;
            }
            lista.Add(registro.NomeExibicao);
        }
        return resultado;
    }

    /// <summary>Todos os serviços do SCM (nome, exibição, estado e PID) numa enumeração só.</summary>
    internal static List<RegistroServico> ObterTodosServicos()
    {
        var resultado = new List<RegistroServico>();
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
            bool ok = false;
            for (int tentativa = 0; tentativa < 4 && !ok; tentativa++)
            {
                ok = EnumServicesStatusEx(gerente, 0, 0x30, 0x03, buffer, tamanho, out uint bytesNecessarios, out retornados, out _, null);
                if (!ok && bytesNecessarios > tamanho)
                {
                    tamanho = bytesNecessarios;
                    buffer = new byte[tamanho];
                }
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
                    resultado.Add(new RegistroServico
                    {
                        Nome = registro.NomeServico == IntPtr.Zero ? "" : Marshal.PtrToStringUni(registro.NomeServico) ?? "",
                        NomeExibicao = registro.NomeExibicao == IntPtr.Zero ? "" : Marshal.PtrToStringUni(registro.NomeExibicao) ?? "",
                        Estado = registro.EstadoAtual,
                        Pid = registro.Pid,
                    });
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
}
