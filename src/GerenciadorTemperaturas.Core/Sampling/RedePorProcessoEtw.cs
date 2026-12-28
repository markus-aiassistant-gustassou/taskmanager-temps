using System.Collections.Concurrent;
using Microsoft.Diagnostics.Tracing.Parsers;
using Microsoft.Diagnostics.Tracing.Session;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed class RedePorProcessoEtw : IDisposable
{
    private readonly ConcurrentDictionary<int, long> _bytes = new();
    private TraceEventSession? _sessao;
    private Thread? _thread;
    private readonly object _cadeado = new();

    public bool Disponivel { get; private set; }

    public RedePorProcessoEtw()
    {
        try
        {
            string nome = "GerenciadorTemperaturasEtw" + Environment.ProcessId;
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
        catch
        {
            Disponivel = false;
        }
    }

    private void Acumular(int pid, Microsoft.Diagnostics.Tracing.TraceEvent dados)
    {
        if (pid <= 0)
        {
            return;
        }
        long tamanho = 0;
        foreach (string campo in new[] { "size", "length", "byteCount", "BytesSent", "BytesReceived" })
        {
            try
            {
                object? valor = dados.PayloadByName(campo);
                if (valor is not null)
                {
                    tamanho = Convert.ToInt64(valor);
                    break;
                }
            }
            catch
            {
                // Campo inexistente neste evento. Tenta o próximo nome.
            }
        }
        if (tamanho > 0)
        {
            _bytes.AddOrUpdate(pid, tamanho, (_, atual) => atual + tamanho);
        }
    }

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
