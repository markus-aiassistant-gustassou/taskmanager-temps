using System.Diagnostics;
using Microsoft.Diagnostics.Tracing.Parsers;
using Microsoft.Diagnostics.Tracing.Session;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed class RedePorProcessoEtw : IDisposable
{
    private const string PrefixoSessao = "GerenciadorTemperaturasEtw";
    private static readonly string[] CamposTamanho = { "size", "length", "byteCount", "BytesSent", "BytesReceived" };

    private readonly Dictionary<int, long> _bytes = new();
    private readonly Dictionary<string, int> _indicePorEvento = new(StringComparer.Ordinal);
    private TraceEventSession? _sessao;
    private Thread? _thread;
    private readonly object _cadeado = new();

    public bool Disponivel { get; private set; }

    internal string UltimoErro { get; private set; } = "";

    public RedePorProcessoEtw()
    {
        LimparSessoesOrfas();
        try
        {
            string nome = PrefixoSessao + Environment.ProcessId;
            _sessao = new TraceEventSession(nome);
            _sessao.EnableKernelProvider(KernelTraceEventParser.Keywords.NetworkTCPIP);
            _sessao.Source.Kernel.TcpIpSend += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.TcpIpRecv += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.TcpIpSendIPV6 += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.TcpIpRecvIPV6 += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.UdpIpSend += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.UdpIpRecv += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.UdpIpSendIPV6 += dados => Acumular(dados.ProcessID, dados);
            _sessao.Source.Kernel.UdpIpRecvIPV6 += dados => Acumular(dados.ProcessID, dados);
            _thread = new Thread(() =>
            {
                try
                {
                    _sessao.Source.Process();
                }
                catch
                {
                    // Encerramento normal da sessão cai aqui.
                }
            })
            { IsBackground = true, Name = "EtwRede" };
            _thread.Start();
            Disponivel = true;
        }
        catch (Exception ex)
        {
            Disponivel = false;
            UltimoErro = ex.ToString();
            try { _sessao?.Dispose(); } catch { }
            _sessao = null;
            _thread = null;
        }
    }

    /// <summary>
    /// Verdadeiro para sessão deste programa cujo PID não é o atual nem
    /// pertence a outra instância viva do programa.
    /// </summary>
    internal static bool EhSessaoOrfa(string nomeSessao, int pidAtual, ISet<int> pidsVivos)
    {
        if (string.IsNullOrEmpty(nomeSessao) || !nomeSessao.StartsWith(PrefixoSessao, StringComparison.Ordinal)) return false;
        if (!int.TryParse(nomeSessao[PrefixoSessao.Length..], out int pid)) return false;
        if (pid == pidAtual) return false;
        return !pidsVivos.Contains(pid);
    }

    /// <summary>Encerra sessões ETW deixadas por execuções encerradas à força.</summary>
    private static void LimparSessoesOrfas()
    {
        try
        {
            string caminho = Path.Combine(Environment.SystemDirectory, "logman.exe");
            if (!File.Exists(caminho)) return;

            var vivos = new HashSet<int> { Environment.ProcessId };
            foreach (var proc in Process.GetProcessesByName("taskmanager-temps"))
            {
                using (proc) vivos.Add(proc.Id);
            }

            string? saida = ProcessoExterno.Executar(caminho, "query -ets", 3000);
            if (saida is null) return;
            foreach (string linha in saida.Split('\n'))
            {
                string limpa = linha.Trim();
                if (limpa.Length == 0) continue;
                string nome = limpa.Split(new[] { ' ', '\t' }, StringSplitOptions.RemoveEmptyEntries)[0];
                if (EhSessaoOrfa(nome, Environment.ProcessId, vivos))
                {
                    ProcessoExterno.Executar(caminho, "stop -ets " + nome, 3000);
                }
            }
        }
        catch
        {
            // A limpeza é um acabamento: falhar nela não impede a leitura.
        }
    }

    private void Acumular(int pid, Microsoft.Diagnostics.Tracing.TraceEvent dados)
    {
        if (pid <= 0) return;
        long tamanho = ObterTamanho(dados);
        if (tamanho <= 0) return;
        lock (_cadeado)
        {
            _bytes.TryGetValue(pid, out long atual);
            _bytes[pid] = atual + tamanho;
        }
    }

    private long ObterTamanho(Microsoft.Diagnostics.Tracing.TraceEvent dados)
    {
        string evento = dados.EventName ?? "";
        int indice;
        lock (_cadeado)
        {
            if (!_indicePorEvento.TryGetValue(evento, out indice))
            {
                indice = -1;
                foreach (string candidato in CamposTamanho)
                {
                    try
                    {
                        int encontrado = dados.PayloadIndex(candidato);
                        if (encontrado >= 0) { indice = encontrado; break; }
                    }
                    catch
                    {
                        // Campo inexistente neste tipo de evento. Tenta o próximo.
                    }
                }
                _indicePorEvento[evento] = indice;
            }
        }
        if (indice < 0) return 0;
        try
        {
            return ParaLong(dados.PayloadValue(indice));
        }
        catch
        {
            return 0;
        }
    }

    private static long ParaLong(object? valor) => valor switch
    {
        long l => l,
        int i => i,
        uint u => u,
        ulong ul => unchecked((long)ul),
        short s => s,
        ushort us => us,
        byte b => b,
        sbyte sb => sb,
        float f => (long)f,
        double d => (long)d,
        _ => 0,
    };

    public Dictionary<int, double> LerBytesPorSegundo(double segundos)
    {
        var resultado = new Dictionary<int, double>();
        if (segundos <= 0)
        {
            return resultado;
        }
        lock (_cadeado)
        {
            foreach (var par in _bytes)
            {
                resultado[par.Key] = par.Value / segundos;
            }
            _bytes.Clear();
        }
        return resultado;
    }

    public void Dispose()
    {
        try
        {
            _sessao?.Dispose();
        }
        catch
        {
            // Nada a fazer no encerramento.
        }
        _thread = null;
        _sessao = null;
    }
}
