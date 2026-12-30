using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>
/// Lê o histórico de aplicativos do mesmo lugar do Gerenciador de Tarefas:
/// os registros que o Windows guarda no SRUM, consultados pela srumapi.dll.
/// O SRUM mantém cerca de 30 dias. Como administrador, o aplicativo consulta
/// todos os usuários e mostra o usuário atual e as contas de sistema.
/// </summary>
public static unsafe class HistoricoSampler
{
    public static readonly TimeSpan Periodo = TimeSpan.FromDays(30);

    /// <summary>Lê os últimos 30 dias. Lança HistoricoIndisponivelException com mensagem pronta para a tela.</summary>
    public static HistoricoAplicativosLeitura Ler(DateTime? agoraUtc = null)
    {
        var agora = agoraUtc ?? DateTime.UtcNow;
        if (agora.Kind == DateTimeKind.Local)
        {
            agora = agora.ToUniversalTime();
        }
        else if (agora.Kind == DateTimeKind.Unspecified)
        {
            agora = DateTime.SpecifyKind(agora, DateTimeKind.Utc);
        }
        var inicio = HistoricoAgregador.PeriodoInicio(agora);

        // srumapi fala com o serviço por COM: inicializa uma vez para as três consultas.
        int com = SrumApi.InicializarCom();
        try
        {
            var registros = new List<RegistroUsoSrum>();
            bool todosUsuarios;
            try
            {
                LerEscopo(inicio, agora, SrumApi.EscopoTodosUsuarios, registros);
                todosUsuarios = true;
            }
            catch (DllNotFoundException ex)
            {
                throw new HistoricoIndisponivelException("Este Windows não oferece a leitura do histórico de aplicativos.", ex);
            }
            catch (EntryPointNotFoundException ex)
            {
                throw new HistoricoIndisponivelException("Este Windows não oferece a leitura do histórico de aplicativos.", ex);
            }
            catch (Win32Exception)
            {
                registros.Clear();
                try
                {
                    LerEscopo(inicio, agora, SrumApi.EscopoUsuarioAtual, registros);
                }
                catch (DllNotFoundException ex)
                {
                    throw new HistoricoIndisponivelException("Este Windows não oferece a leitura do histórico de aplicativos.", ex);
                }
                catch (EntryPointNotFoundException ex)
                {
                    throw new HistoricoIndisponivelException("Este Windows não oferece a leitura do histórico de aplicativos.", ex);
                }
                catch (Win32Exception ex)
                {
                    throw new HistoricoIndisponivelException(ex.Message, ex);
                }
                todosUsuarios = false;
            }

            var itens = HistoricoAgregador.Agregar(registros, LerCiclosPorSegundo());
            return new HistoricoAplicativosLeitura
            {
                DesdeUtc = inicio,
                IncluiContasSistema = todosUsuarios,
                Itens = itens,
            };
        }
        finally
        {
            SrumApi.FinalizarCom(com);
        }
    }

    private static void LerEscopo(DateTime inicioUtc, DateTime fimUtc, uint escopo, List<RegistroUsoSrum> destino)
    {
        destino.AddRange(SrumApi.Consultar(SrumApi.ProvedorRecursos, inicioUtc, fimUtc, escopo));
        destino.AddRange(SrumApi.Consultar(SrumApi.ProvedorRede, inicioUtc, fimUtc, escopo));
        try
        {
            destino.AddRange(SrumApi.Consultar(SrumApi.ProvedorNotificacoes, inicioUtc, fimUtc, escopo));
        }
        catch
        {
            // Notificações são a coluna menos crítica: sem elas a página continua útil.
        }
    }

    /// <summary>Ciclos por segundo do contador do processador, para converter o uso do SRUM em tempo de CPU.</summary>
    public static double LerCiclosPorSegundo()
    {
        double? pelaEnergia = CiclosPelaInformacaoDeEnergia();
        if (pelaEnergia is > 0)
        {
            return pelaEnergia.Value;
        }
        try
        {
            using var chave = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
            if (chave?.GetValue("~MHz") is int mhz && mhz > 0)
            {
                return mhz * 1e6;
            }
        }
        catch { }
        return 1e9;
    }

    private static unsafe double? CiclosPelaInformacaoDeEnergia()
    {
        try
        {
            int quantidade = Math.Max(1, (int)GetActiveProcessorCount(0xffff));
            var info = new uint[6 * quantidade];
            fixed (uint* dados = info)
            {
                // Nível 11 é ProcessorInformation; o segundo valor de cada bloco é o MHz máximo.
                if (CallNtPowerInformation(11, null, 0, dados, (uint)(info.Length * sizeof(uint))) != 0)
                {
                    return null;
                }
                uint maiorMhz = 0;
                for (int i = 1; i < info.Length; i += 6)
                {
                    maiorMhz = Math.Max(maiorMhz, info[i]);
                }
                return maiorMhz == 0 ? null : maiorMhz * 1e6;
            }
        }
        catch
        {
            return null;
        }
    }

    [DllImport("kernel32.dll", EntryPoint = "GetActiveProcessorCount")]
    private static extern uint GetActiveProcessorCount(ushort grupo);

    [DllImport("powrprof.dll", EntryPoint = "CallNtPowerInformation")]
    private static extern uint CallNtPowerInformation(uint nivel, void* entrada, uint tamanhoEntrada, void* saida, uint tamanhoSaida);
}
