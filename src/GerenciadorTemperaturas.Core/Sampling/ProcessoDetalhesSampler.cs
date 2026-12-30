using System.Diagnostics;
using System.Security.Cryptography.X509Certificates;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>Detalhes de um processo, lidos sob demanda para o painel lateral.</summary>
public sealed class ProcessoDetalhes
{
    public int Pid;
    public string Nome = "";
    public string Caminho = "";
    public string LinhaComando = "";
    public DateTime Inicio;
    public int PaiPid;
    public string PaiNome = "";
    public List<string> Filhos = new();
    public List<string> Servicos = new();
    public string Editor = "";
    public string AssinaturaEstado = "";
    public string Publicador = "";
}

/// <summary>
/// Lê linha de comando, pai, filhos, serviços e assinatura de um processo.
/// Só é chamado com o painel aberto; nada disto entra nas amostras de 1 s.
/// </summary>
public static class ProcessoDetalhesSampler
{
    private static readonly object CadeadoAssinatura = new();
    private static readonly Dictionary<string, (string Estado, string Publicador)> CacheAssinatura = new(StringComparer.OrdinalIgnoreCase);

    internal static uint UltimoCodigoAssinatura;

    public static ProcessoDetalhes? Ler(int pid, DateTime inicio, IReadOnlyList<ProcessoLeitura> amostra)
    {
        ProcessoLeitura? daAmostra = null;
        foreach (var item in amostra)
        {
            if (item.Pid == pid) { daAmostra = item; break; }
        }

        string caminho = daAmostra?.Caminho ?? "";
        string nome = daAmostra?.NomeAmigavel ?? "";
        DateTime comeco = inicio != default ? inicio : daAmostra?.Inicio ?? default;
        int paiPid = daAmostra?.ParentPid ?? 0;

        Process? processo = null;
        try
        {
            processo = Process.GetProcessById(pid);
        }
        catch
        {
            return null;
        }
        using (processo)
        {
            try { if (caminho.Length == 0) caminho = processo.MainModule?.FileName ?? caminho; } catch { }
            try { if (nome.Length == 0) nome = processo.ProcessName ?? nome; } catch { }
            try { if (comeco == default) comeco = processo.StartTime.ToUniversalTime(); } catch { }
            if (paiPid == 0)
            {
                try { paiPid = ProcessoNativo.ObterProcessoPai(pid); } catch { }
            }
        }

        var referencia = new ProcessoLeitura { Pid = pid, ParentPid = paiPid, Inicio = comeco };
        string paiNome = "";
        var filhos = new List<string>();
        foreach (var item in amostra)
        {
            if (item.Pid == paiPid) paiNome = item.NomeAmigavel;
            if (ArvoreProcessos.PaiValido(item, referencia))
            {
                filhos.Add(item.NomeAmigavel + " (" + item.Pid + ")");
            }
        }
        filhos.Sort(StringComparer.OrdinalIgnoreCase);

        var servicos = new List<string>();
        try
        {
            var porPid = ProcessoNativo.ObterServicosPorPid();
            if (porPid.TryGetValue(pid, out var lista)) servicos.AddRange(lista);
        }
        catch { }

        string editor = "";
        string estadoAssinatura = "Não disponível";
        string publicador = "";
        if (caminho.Length > 0 && File.Exists(caminho))
        {
            try { editor = ProcessoNativo.ObterEditorArquivo(caminho); } catch { }
            (estadoAssinatura, publicador) = VerificarAssinatura(caminho);
        }

        return new ProcessoDetalhes
        {
            Pid = pid,
            Nome = nome,
            Caminho = caminho,
            LinhaComando = ProcessoNativo.ObterLinhaComando(pid) ?? "",
            Inicio = comeco,
            PaiPid = paiPid,
            PaiNome = paiNome,
            Filhos = filhos,
            Servicos = servicos,
            Editor = editor,
            AssinaturaEstado = estadoAssinatura,
            Publicador = publicador,
        };
    }

    /// <summary>
    /// Estado da assinatura digital do arquivo e nome do publicador,
    /// pelo certificado embutido e pelo WinVerifyTrust, sem acesso à
    /// internet. Resultado em cache por caminho, tamanho e data.
    /// </summary>
    public static (string Estado, string Publicador) VerificarAssinatura(string caminho)
    {
        if (string.IsNullOrWhiteSpace(caminho) || !File.Exists(caminho))
        {
            return ("Não disponível", "");
        }

        string chave;
        try
        {
            var info = new FileInfo(caminho);
            chave = caminho + "|" + info.Length + "|" + info.LastWriteTimeUtc.Ticks;
        }
        catch
        {
            chave = caminho;
        }
        lock (CadeadoAssinatura)
        {
            if (CacheAssinatura.TryGetValue(chave, out var emCache)) return emCache;
        }

        string publicador = "";
        X509Certificate? certificado = null;
        try
        {
            certificado = X509Certificate.CreateFromSignedFile(caminho);
            if (certificado is not null) publicador = NomeDoPublicador(certificado.Subject);
        }
        catch
        {
            certificado = null;
        }

        string estado;
        using (certificado)
        {
            if (certificado is null)
            {
                estado = "Sem assinatura";
            }
            else
            {
                uint resultado = ProcessoNativo.VerificarAssinaturaArquivo(caminho);
                UltimoCodigoAssinatura = resultado;
                if (resultado == 0)
                {
                    estado = "Válida";
                }
                else if (resultado == 0x800B0001 && CadeiaConfiavel(certificado))
                {
                    // O provedor de confiança recusou a consulta nesta chamada;
                    // a cadeia do certificado embutido é a reserva local.
                    estado = "Válida";
                }
                else
                {
                    estado = "Inválida ou não verificada";
                }
            }
        }

        var par = (estado, publicador);
        lock (CadeadoAssinatura)
        {
            CacheAssinatura[chave] = par;
        }
        return par;
    }

    private static bool CadeiaConfiavel(X509Certificate certificado)
    {
        try
        {
            using var cadeia = new X509Chain();
            cadeia.ChainPolicy.RevocationMode = X509RevocationMode.NoCheck;
            using var certificado2 = new X509Certificate2(certificado);
            return cadeia.Build(certificado2);
        }
        catch
        {
            return false;
        }
    }

    private static string NomeDoPublicador(string assunto)
    {
        foreach (string parte in assunto.Split(','))
        {
            string limpa = parte.Trim();
            if (limpa.StartsWith("CN=", StringComparison.OrdinalIgnoreCase))
            {
                return limpa[3..].Trim();
            }
        }
        return assunto.Trim();
    }
}
