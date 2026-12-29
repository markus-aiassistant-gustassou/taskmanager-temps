using System.Runtime.InteropServices;
using LibreHardwareMonitor.PawnIo;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>
/// Leitura direta do sensor térmico digital (DTS) de processadores Intel
/// através do driver PawnIO, no mesmo espírito do Core Temp: o TjMax vem do
/// MSR de alvo térmico e a temperatura do pacote é TjMax menos o delta
/// lido do MSR de status térmico. Somente leitura: nenhum MSR é escrito.
/// </summary>
public sealed class DtsIntel : IDisposable
{
    // IA32_TEMPERATURE_TARGET: TjMax nos bits 23:16 do EAX.
    private const uint MsrTemperatureTarget = 0x1A2;
    // IA32_PACKAGE_THERM_STATUS: bit 31 válido, delta nos bits 22:16.
    private const uint MsrPackageThermStatus = 0x1B1;
    // IA32_THERM_STATUS do núcleo 0, usado se a leitura do pacote falhar.
    private const uint MsrThermStatus = 0x19C;

    private readonly IntelMsr _msr = new();

    [DllImport("kernel32.dll")]
    private static extern UIntPtr GetCurrentThread();

    [DllImport("kernel32.dll")]
    private static extern UIntPtr SetThreadAffinityMask(UIntPtr hThread, UIntPtr dwThreadAffinityMask);

    /// <summary>Extrai o TjMax (bits 23:16) do valor do MSR de alvo térmico.</summary>
    public static double? TjMaxDoMsr(ulong valorMsr)
    {
        double tjMax = (valorMsr >> 16) & 0xFF;
        return tjMax is < 50 or > 125 ? null : tjMax;
    }

    /// <summary>Converte o MSR de status térmico em temperatura: TjMax - delta nos bits 22:16.</summary>
    public static double? TemperaturaDe(double tjMax, ulong statusMsr)
    {
        if ((statusMsr & 0x8000_0000UL) == 0) return null;
        double delta = (statusMsr >> 16) & 0x7F;
        double temperatura = tjMax - delta;
        return temperatura is < 0 or > 125 ? null : temperatura;
    }

    /// <summary>
    /// Lê a temperatura do pacote no primeiro processador lógico, restaurando
    /// a afinidade da thread ao sair. Retorna false sem inventar valor quando
    /// a leitura não for válida.
    /// </summary>
    public bool TentarLerPacote(out double temperatura)
    {
        temperatura = 0;
        UIntPtr thread = GetCurrentThread();
        UIntPtr anterior = SetThreadAffinityMask(thread, (UIntPtr)1);
        try
        {
            if (!_msr.ReadMsr(MsrTemperatureTarget, out ulong alvo)) return false;
            if (TjMaxDoMsr(alvo) is not double tjMax) return false;
            foreach (uint msr in new[] { MsrPackageThermStatus, MsrThermStatus })
            {
                if (_msr.ReadMsr(msr, out ulong status) && TemperaturaDe(tjMax, status) is double temp)
                {
                    temperatura = temp;
                    return true;
                }
            }
            return false;
        }
        catch
        {
            return false;
        }
        finally
        {
            if (anterior != UIntPtr.Zero)
            {
                SetThreadAffinityMask(thread, anterior);
            }
        }
    }

    public void Dispose()
    {
        try { _msr.Close(); } catch { }
    }
}
