using System.Runtime.InteropServices;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>Dados de um processo lidos do retrato único do sistema.</summary>
internal sealed class RegistroRetrato
{
    public int ProcessoPai;
    public int SessaoId;
    public int Threads;
    public int Identificadores;
    public long TicksCpu;
    public long InicioTicks;
    public ulong LeituraBytes;
    public ulong EscritaBytes;
    public long MemoriaBytes;
    public long MemoriaPrivadaBytes;
    public int PrioridadeBase;
}

/// <summary>
/// Lê todos os processos com uma só chamada a NtQuerySystemInformation
/// (classe SystemProcessInformation), em vez de abrir cada processo.
/// Deslocamentos do SYSTEM_PROCESS_INFORMATION x64 (phnt).
/// </summary>
internal static class RetratoProcessos
{
    private const int OfNext = 0x00;
    private const int OfThreads = 0x04;
    private const int OfKernel = 0x18;
    private const int OfUser = 0x20;
    private const int OfCreate = 0x28;
    private const int OfPrioridadeBase = 0x38;
    private const int OfPid = 0x40;
    private const int OfPai = 0x48;
    private const int OfHandles = 0x50;
    private const int OfSessao = 0x54;
    private const int OfWorkingSet = 0x80;
    private const int OfWorkingSetPrivado = 0xC0;
    private const int OfIoLeitura = 0xE8;
    private const int OfIoEscrita = 0xF0;
    private const int TamanhoMinimo = 0xF8;

    [DllImport("ntdll.dll")]
    private static extern int NtQuerySystemInformation(int classe, byte[] buffer, int tamanho, out int retorno);

    public static Dictionary<int, RegistroRetrato> LerDoBuffer(byte[] buffer)
    {
        return Ler(buffer);
    }

    internal static Dictionary<int, RegistroRetrato> Ler(ReadOnlySpan<byte> buffer)
    {
        var resultado = new Dictionary<int, RegistroRetrato>();
        int desloc = 0;
        while (desloc + TamanhoMinimo <= buffer.Length)
        {
            uint proximo = BitConverter.ToUInt32(buffer.Slice(desloc + OfNext));
            int pid = unchecked((int)BitConverter.ToUInt64(buffer.Slice(desloc + OfPid)));
            if (!resultado.ContainsKey(pid))
            {
                resultado[pid] = new RegistroRetrato
                {
                    Threads = (int)BitConverter.ToUInt32(buffer.Slice(desloc + OfThreads)),
                    TicksCpu = BitConverter.ToInt64(buffer.Slice(desloc + OfKernel))
                             + BitConverter.ToInt64(buffer.Slice(desloc + OfUser)),
                    InicioTicks = BitConverter.ToInt64(buffer.Slice(desloc + OfCreate)),
                    PrioridadeBase = BitConverter.ToInt32(buffer.Slice(desloc + OfPrioridadeBase)),
                    ProcessoPai = unchecked((int)BitConverter.ToUInt64(buffer.Slice(desloc + OfPai))),
                    Identificadores = (int)BitConverter.ToUInt32(buffer.Slice(desloc + OfHandles)),
                    SessaoId = (int)BitConverter.ToUInt32(buffer.Slice(desloc + OfSessao)),
                    MemoriaBytes = unchecked((long)BitConverter.ToUInt64(buffer.Slice(desloc + OfWorkingSet))),
                    MemoriaPrivadaBytes = unchecked((long)BitConverter.ToUInt64(buffer.Slice(desloc + OfWorkingSetPrivado))),
                    LeituraBytes = BitConverter.ToUInt64(buffer.Slice(desloc + OfIoLeitura)),
                    EscritaBytes = BitConverter.ToUInt64(buffer.Slice(desloc + OfIoEscrita)),
                };
            }
            if (proximo == 0) break;
            desloc += (int)proximo;
        }
        return resultado;
    }

    /// <summary>Retrato atual do sistema, ou null quando a leitura nativa falha.</summary>
    public static Dictionary<int, RegistroRetrato>? TentarLer()
    {
        try
        {
            int tamanho = 1 << 20;
            for (int tentativa = 0; tentativa < 6; tentativa++)
            {
                byte[] buffer = new byte[tamanho];
                int status = NtQuerySystemInformation(5, buffer, tamanho, out int retorno);
                if (status == 0)
                {
                    int valido = Math.Min(retorno, buffer.Length);
                    var resultado = Ler(buffer.AsSpan(0, valido));
                    return resultado.Count > 0 ? resultado : null;
                }
                // STATUS_INFO_LENGTH_MISMATCH: o retrato cresceu; tenta de novo maior.
                if (status != unchecked((int)0xC0000004) && retorno <= tamanho) return null;
                tamanho = Math.Max(tamanho * 2, retorno);
                if (tamanho > 16 << 20) return null;
            }
        }
        catch
        {
            // Sem retrato: o amostrador volta ao caminho por processo.
        }
        return null;
    }
}
