using System.Diagnostics;
using System.Runtime.InteropServices;

namespace GerenciadorTemperaturas.Core.Native;

/// <summary>Uma sessão interativa do Windows lida pelas APIs WTS.</summary>
internal sealed class SessaoInfo
{
    public uint Id;
    public string Usuario = "";
    public string Dominio = "";
    public uint EstadoCodigo;
    public bool Atual;
    public string UsuarioCompleto => Dominio.Length > 0 ? Dominio + "\\" + Usuario : Usuario;
}

/// <summary>
/// Sessões do Windows pelas APIs WTS: enumeração com cache curto de 2 s e
/// ações de desconectar e fazer logoff, que revalidam a sessão antes de agir.
/// </summary>
internal static class SessoesWindows
{
    private const int ClasseNomeUsuario = 5;
    private const int ClasseNomeDominio = 7;

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WTS_SESSION_INFO
    {
        public uint SessaoId;
        public string? Estacao;
        public int Estado;
    }

    [DllImport("wtsapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool WTSEnumerateSessionsW(IntPtr servidor, uint reservado, uint versao, out IntPtr informacoes, out uint quantidade);

    [DllImport("wtsapi32.dll", CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool WTSQuerySessionInformationW(IntPtr servidor, uint sessaoId, int classe, out IntPtr buffer, out uint bytesRetornados);

    [DllImport("wtsapi32.dll")]
    private static extern void WTSFreeMemory(IntPtr memoria);

    [DllImport("wtsapi32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool WTSDisconnectSession(IntPtr servidor, uint sessaoId, bool aguardar);

    [DllImport("wtsapi32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool WTSLogoffSession(IntPtr servidor, uint sessaoId, bool aguardar);

    private static readonly object Cadeado = new();
    private static List<SessaoInfo> _cache = new();
    private static DateTime _cacheEm = DateTime.MinValue;

    public static string TraduzirEstado(uint codigo)
    {
        return codigo switch
        {
            0 => "Em execução",
            1 => "Conectando",
            2 => "Conectando",
            3 => "Observada",
            4 => "Desconectado",
            5 => "Ociosa",
            6 => "Ouvindo",
            7 => "Reiniciando",
            8 => "Encerrando",
            9 => "Iniciando",
            _ => "Desconhecido",
        };
    }

    public static List<SessaoInfo> LerSessoes()
    {
        lock (Cadeado)
        {
            if ((DateTime.UtcNow - _cacheEm) < TimeSpan.FromSeconds(2) && _cache.Count > 0)
            {
                return _cache;
            }
            _cache = LerTodas();
            _cacheEm = DateTime.UtcNow;
            return _cache;
        }
    }

    internal static void InvalidarCache()
    {
        lock (Cadeado)
        {
            _cache = new List<SessaoInfo>();
            _cacheEm = DateTime.MinValue;
        }
    }

    public static bool Desconectar(uint sessaoId, string usuarioEsperado)
    {
        if (!SessaoConfere(sessaoId, usuarioEsperado)) return false;
        bool ok = false;
        try { ok = WTSDisconnectSession(IntPtr.Zero, sessaoId, false); } catch { }
        if (ok) InvalidarCache();
        return ok;
    }

    public static bool FazerLogoff(uint sessaoId, string usuarioEsperado)
    {
        if (!SessaoConfere(sessaoId, usuarioEsperado)) return false;
        bool ok = false;
        try { ok = WTSLogoffSession(IntPtr.Zero, sessaoId, false); } catch { }
        if (ok) InvalidarCache();
        return ok;
    }

    private static bool SessaoConfere(uint sessaoId, string usuarioEsperado)
    {
        if (string.IsNullOrWhiteSpace(usuarioEsperado)) return false;
        foreach (var sessao in LerTodas())
        {
            if (sessao.Id != sessaoId) continue;
            return string.Equals(sessao.UsuarioCompleto, usuarioEsperado, StringComparison.OrdinalIgnoreCase)
                || string.Equals(sessao.Usuario, usuarioEsperado, StringComparison.OrdinalIgnoreCase);
        }
        return false;
    }

    private static List<SessaoInfo> LerTodas()
    {
        var resultado = new List<SessaoInfo>();
        uint sessaoAtual = 0;
        try
        {
            using var processo = Process.GetCurrentProcess();
            sessaoAtual = unchecked((uint)processo.SessionId);
        }
        catch { }

        if (!WTSEnumerateSessionsW(IntPtr.Zero, 0, 1, out IntPtr informacoes, out uint quantidade) || informacoes == IntPtr.Zero)
        {
            return resultado;
        }
        try
        {
            int tamanho = Marshal.SizeOf<WTS_SESSION_INFO>();
            for (int i = 0; i < quantidade; i++)
            {
                var info = Marshal.PtrToStructure<WTS_SESSION_INFO>(informacoes + i * tamanho);
                if (info.SessaoId == 0) continue;
                string usuario = ConsultarTexto(info.SessaoId, ClasseNomeUsuario);
                if (usuario.Length == 0) continue;
                resultado.Add(new SessaoInfo
                {
                    Id = info.SessaoId,
                    Usuario = usuario,
                    Dominio = ConsultarTexto(info.SessaoId, ClasseNomeDominio),
                    EstadoCodigo = unchecked((uint)info.Estado),
                    Atual = info.SessaoId == sessaoAtual,
                });
            }
        }
        catch { }
        finally
        {
            WTSFreeMemory(informacoes);
        }
        return resultado;
    }

    private static string ConsultarTexto(uint sessaoId, int classe)
    {
        try
        {
            if (!WTSQuerySessionInformationW(IntPtr.Zero, sessaoId, classe, out IntPtr buffer, out _))
            {
                return "";
            }
            try
            {
                return Marshal.PtrToStringUni(buffer) ?? "";
            }
            finally
            {
                WTSFreeMemory(buffer);
            }
        }
        catch
        {
            return "";
        }
    }
}
