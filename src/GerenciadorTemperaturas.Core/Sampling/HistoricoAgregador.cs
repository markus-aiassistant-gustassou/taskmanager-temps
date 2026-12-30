using System.Runtime.InteropServices;
using System.Security.Principal;
using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>
/// Funções puras do histórico: somam os registros do SRUM por aplicativo e
/// resolvem nome e caminho. O SID do usuário e o mapa de dispositivos são
/// calculados uma vez por chamada de Agregar.
/// </summary>
public static class HistoricoAgregador
{
    private static readonly string[] ContasSistema = { "S-1-5-18", "S-1-5-19", "S-1-5-20" };

    public static DateTime PeriodoInicio(DateTime agoraUtc)
    {
        var agora = agoraUtc.Kind == DateTimeKind.Local ? agoraUtc.ToUniversalTime() : agoraUtc;
        return agora - HistoricoSampler.Periodo;
    }

    public static double SegundosDeCpu(ulong ciclos, double ciclosPorSegundo) =>
        ciclosPorSegundo > 0 ? ciclos / ciclosPorSegundo : 0;

    /// <summary>Valor de um campo do registro: tipo 1 guarda 64 bits, tipo 0 guarda 32 bits baixos, o resto é ignorado.</summary>
    public static ulong ValorDeCampo(IReadOnlyList<(uint Id, uint Tipo, ulong Valor)> campos, uint idProcurado)
    {
        foreach (var (id, tipo, valor) in campos)
        {
            if (id != idProcurado)
            {
                continue;
            }
            return tipo switch
            {
                1 => valor,
                0 => (uint)valor,
                _ => 0,
            };
        }
        return 0;
    }

    public static string FamiliaDoPacote(string nomeCompleto)
    {
        var partes = nomeCompleto.Split('_');
        return partes.Length == 5 ? $"{partes[0]}_{partes[4]}" : nomeCompleto;
    }

    public static string NomeCurto(TipoAplicativoHistorico tipo, string nomeApp) => tipo switch
    {
        TipoAplicativoHistorico.Pacote => nomeApp.Split('_')[0],
        TipoAplicativoHistorico.Servico => nomeApp,
        _ => nomeApp[(nomeApp.LastIndexOf('\\') + 1)..],
    };

    /// <summary>Chave estável do aplicativo: programas ignoram pastas de versão, pacotes usam a família.</summary>
    public static string ChaveDoAplicativo(TipoAplicativoHistorico tipo, string nomeApp) => tipo switch
    {
        TipoAplicativoHistorico.Pacote => "package:" + FamiliaDoPacote(nomeApp).ToUpperInvariant(),
        TipoAplicativoHistorico.Servico => "service:" + nomeApp.ToUpperInvariant(),
        _ => "program:" + ChavePrograma(nomeApp),
    };

    private static string ChavePrograma(string caminhoNt)
    {
        var partes = caminhoNt.ToUpperInvariant().Split('\\');
        var mantidas = new List<string>();
        for (int i = 0; i < partes.Length; i++)
        {
            if (i < partes.Length - 1 && EhPastaVersao(partes[i]))
            {
                continue;
            }
            mantidas.Add(partes[i]);
        }
        return string.Join('\\', mantidas);
    }

    private static bool EhPastaVersao(string parte)
    {
        if (parte.Length == 0 || !parte.Any(char.IsAsciiDigit))
        {
            return false;
        }
        return parte.Contains('.')
            || (parte.Length >= 8 && parte.All(char.IsAsciiHexDigit));
    }

    public static bool EhSidIncluido(string? sid, string? usuarioAtual)
    {
        if (string.IsNullOrEmpty(sid))
        {
            return true;
        }
        if (string.Equals(sid, usuarioAtual, StringComparison.OrdinalIgnoreCase))
        {
            return true;
        }
        return ContasSistema.Any(c => string.Equals(c, sid, StringComparison.OrdinalIgnoreCase));
    }

    public static string? SidUsuarioAtual()
    {
        try
        {
            using var identidade = WindowsIdentity.GetCurrent();
            return identidade.User?.Value;
        }
        catch
        {
            return null;
        }
    }

    public static bool CorrespondeABusca(string nome, string? filtro)
    {
        if (string.IsNullOrWhiteSpace(filtro))
        {
            return true;
        }
        return nome.Contains(filtro.Trim(), StringComparison.OrdinalIgnoreCase);
    }

    /// <summary>
    /// Soma os registros em uma linha por aplicativo. Os parâmetros opcionais
    /// de resolução existem para os testes poderem injetar valores conhecidos.
    /// </summary>
    public static List<ItemHistoricoAplicativo> Agregar(
        IEnumerable<RegistroUsoSrum> registros,
        double ciclosPorSegundo,
        Func<string?, bool>? filtroSid = null,
        Func<string, string?>? resolverCaminho = null,
        Func<string, string>? obterDescricao = null)
    {
        if (filtroSid is null)
        {
            string? sidAtual = SidUsuarioAtual();
            filtroSid = sid => EhSidIncluido(sid, sidAtual);
        }
        Func<string, string?> resolver;
        if (resolverCaminho is null)
        {
            var mapa = CriarMapaDispositivos();
            resolver = caminhoNt => ConverterComMapa(caminhoNt, mapa);
        }
        else
        {
            resolver = resolverCaminho;
        }
        obterDescricao ??= ProcessoNativo.ObterDescricaoArquivo;

        var apps = new Dictionary<string, Acumulador>(StringComparer.Ordinal);
        foreach (var registro in registros)
        {
            if (string.IsNullOrEmpty(registro.NomeApp) || !filtroSid(registro.Sid))
            {
                continue;
            }
            string chave = ChaveDoAplicativo(registro.Tipo, registro.NomeApp);
            if (!apps.TryGetValue(chave, out var app))
            {
                apps[chave] = app = new Acumulador
                {
                    Tipo = registro.Tipo,
                    Nome = NomeCurto(registro.Tipo, registro.NomeApp),
                };
            }
            app.Somar(registro);
        }

        var itens = new List<ItemHistoricoAplicativo>();
        foreach (var (chave, app) in apps)
        {
            string? caminhoDos = null;
            string nomeExibicao = app.Nome;
            if (app.Tipo == TipoAplicativoHistorico.Programa && app.UltimoCaminhoNt is not null)
            {
                caminhoDos = resolver(app.UltimoCaminhoNt);
                if (caminhoDos is not null)
                {
                    string descricao = obterDescricao(caminhoDos).Trim();
                    if (descricao.Length > 0)
                    {
                        nomeExibicao = descricao;
                    }
                    if (!File.Exists(caminhoDos))
                    {
                        caminhoDos = null;
                    }
                }
            }
            itens.Add(new ItemHistoricoAplicativo
            {
                Chave = chave,
                Nome = app.Nome,
                NomeExibicao = nomeExibicao,
                Tipo = app.Tipo,
                CaminhoImagem = caminhoDos ?? "",
                CpuSegundos = SegundosDeCpu(app.Ciclos, ciclosPorSegundo),
                BytesEnviados = app.Enviados,
                BytesRecebidos = app.Recebidos,
                BytesNotificacoes = app.Notificacoes,
            });
        }
        return itens;
    }

    private sealed class Acumulador
    {
        public TipoAplicativoHistorico Tipo;
        public string Nome = "";
        public ulong Ciclos;
        public ulong Enviados;
        public ulong Recebidos;
        public ulong Notificacoes;
        public string? UltimoCaminhoNt;
        public DateTime UltimoMomento = DateTime.MinValue;

        public void Somar(RegistroUsoSrum registro)
        {
            Ciclos += registro.Ciclos;
            Enviados += registro.BytesEnviados;
            Recebidos += registro.BytesRecebidos;
            Notificacoes += registro.BytesNotificacoes;

            string curto = NomeCurto(registro.Tipo, registro.NomeApp);
            // Alguns provedores guardam o caminho em minúsculas; prefere a grafia que não é toda minúscula.
            if (Nome == Nome.ToLowerInvariant() && curto != curto.ToLowerInvariant())
            {
                Nome = curto;
            }
            if (registro.Tipo == TipoAplicativoHistorico.Programa && registro.MomentoUtc >= UltimoMomento)
            {
                UltimoMomento = registro.MomentoUtc;
                UltimoCaminhoNt = registro.NomeApp;
            }
        }
    }

    [DllImport("kernel32.dll", EntryPoint = "QueryDosDeviceW", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern uint QueryDosDevice(string? nomeDispositivo, char[]? alvo, uint tamanho);

    private static Dictionary<string, string> CriarMapaDispositivos()
    {
        var mapa = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        try
        {
            foreach (string unidade in Environment.GetLogicalDrives())
            {
                string letra = unidade[..2];
                var alvo = new char[1024];
                uint tamanho = QueryDosDevice(letra, alvo, (uint)alvo.Length);
                if (tamanho == 0)
                {
                    continue;
                }
                int fim = Array.IndexOf(alvo, '\0');
                if (fim < 0)
                {
                    fim = (int)tamanho;
                }
                string dispositivo = new(alvo, 0, fim);
                if (dispositivo.Length > 0)
                {
                    mapa.TryAdd(dispositivo, letra);
                }
            }
        }
        catch { }
        return mapa;
    }

    private static string? ConverterComMapa(string caminhoNt, Dictionary<string, string> mapa)
    {
        if (caminhoNt.Length >= 3 && caminhoNt[1] == ':' && caminhoNt[2] == '\\')
        {
            return caminhoNt;
        }
        const string prefixo = @"\Device\";
        if (!caminhoNt.StartsWith(prefixo, StringComparison.OrdinalIgnoreCase))
        {
            return null;
        }
        int fimDispositivo = caminhoNt.IndexOf('\\', prefixo.Length);
        if (fimDispositivo <= 0)
        {
            return null;
        }
        string dispositivo = caminhoNt[..fimDispositivo];
        return mapa.TryGetValue(dispositivo, out var letra) ? letra + caminhoNt[fimDispositivo..] : null;
    }

    /// <summary>Converte o caminho NT do SRUM (ex.: \Device\HarddiskVolume3\...) para letra de unidade (C:\...).</summary>
    public static string? ConverterCaminhoDevice(string caminhoNt) =>
        ConverterComMapa(caminhoNt, CriarMapaDispositivos());
}
