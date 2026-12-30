using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Security.Principal;

namespace GerenciadorTemperaturas.Core.Sampling;

/// <summary>
/// Camada de interoperabilidade com srumapi.dll, a biblioteca que o Windows
/// usa para responder o historico de uso (a mesma fonte do Gerenciador de
/// Tarefas). A API nao e documentada e nao esta no SDK do Windows, entao o
/// layout dos registros abaixo e o conferido nas assinaturas e no tamanho
/// das estruturas. Como o formato pode mudar entre builds do Windows, nada
/// e lido por ponteiro antes de a memoria ser conferida como legivel e as
/// contagens passarem de limites de segurança: layout inesperado vira erro
/// claro em vez de derrubar o aplicativo.
/// </summary>
public static unsafe class SrumApi
{
    public const uint ProvedorRede = 0;
    public const uint ProvedorRecursos = 1;
    public const uint ProvedorNotificacoes = 2;

    public const uint EscopoUsuarioAtual = 1;
    public const uint EscopoTodosUsuarios = 2;

    private const uint MaximoRegistros = 16_000_000;
    private const ushort MaximoCampos = 256;
    private const int MaximoNome = 32768;
    private const int ErroDadosInvalidos = 13;

    [StructLayout(LayoutKind.Sequential)]
    internal struct SystemTimeSrum
    {
        public ushort Ano;
        public ushort Mes;
        public ushort DiaDaSemana;
        public ushort Dia;
        public ushort Hora;
        public ushort Minuto;
        public ushort Segundo;
        public ushort Milissegundo;

        public static SystemTimeSrum DeUtc(DateTime utc) => new()
        {
            Ano = (ushort)utc.Year,
            Mes = (ushort)utc.Month,
            DiaDaSemana = (ushort)utc.DayOfWeek,
            Dia = (ushort)utc.Day,
            Hora = (ushort)utc.Hour,
            Minuto = (ushort)utc.Minute,
            Segundo = (ushort)utc.Second,
            Milissegundo = (ushort)utc.Millisecond,
        };

        public DateTime ParaUtc() => new(Ano, Mes, Dia, Hora, Minuto, Segundo, Milissegundo, DateTimeKind.Utc);
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct ConjuntoRegistrosSrum
    {
        public uint Quantidade;
        public RegistroSrum* Registros;
    }

    [StructLayout(LayoutKind.Explicit, Size = 0x40)]
    internal struct RegistroSrum
    {
        [FieldOffset(0x00)] public SystemTimeSrum Momento;
        [FieldOffset(0x10)] public uint TipoIdentidade;
        [FieldOffset(0x18)] public char* Nome;
        [FieldOffset(0x20)] public uint TamanhoSid;
        [FieldOffset(0x28)] public void* Sid;
        [FieldOffset(0x30)] public ushort QuantidadeCampos;
        [FieldOffset(0x38)] public CampoSrum* Campos;
    }

    [StructLayout(LayoutKind.Explicit, Size = 0x18)]
    internal struct CampoSrum
    {
        [FieldOffset(0)] public ushort Id;
        [FieldOffset(4)] public uint Tipo;
        [FieldOffset(8)] public ulong Valor;
        [FieldOffset(0x10)] public void* Dados;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct InfoMemoria
    {
        public nuint IniBase;
        public nuint IniAlocacao;
        public uint ProtecaoAlocacao;
        public ushort IdParticao;
        public nuint TamanhoRegiao;
        public uint Estado;
        public uint Protecao;
        public uint Tipo;
    }

    /// <summary>Confere se os tamanhos das estruturas batem com o esperado no x64.</summary>
    public static bool TamanhosCorretos() =>
        sizeof(RegistroSrum) == 0x40
        && sizeof(CampoSrum) == 0x18
        && sizeof(ConjuntoRegistrosSrum) == 16
        && sizeof(SystemTimeSrum) == 16;

    [DllImport("srumapi.dll", EntryPoint = "SruQueryStats", CallingConvention = CallingConvention.StdCall)]
    internal static extern uint SruQueryStats(uint provedor, SystemTimeSrum* inicio, SystemTimeSrum* fim, uint escopo, ConjuntoRegistrosSrum** conjunto);

    [DllImport("srumapi.dll", EntryPoint = "SruFreeRecordSet", CallingConvention = CallingConvention.StdCall)]
    internal static extern void SruFreeRecordSet(ConjuntoRegistrosSrum* conjunto);

    [DllImport("ole32.dll", EntryPoint = "CoInitializeEx")]
    private static extern int CoInitializeEx(IntPtr reservado, uint modelo);

    [DllImport("ole32.dll", EntryPoint = "CoUninitialize")]
    private static extern void CoUninitialize();

    [DllImport("kernel32.dll", EntryPoint = "VirtualQuery")]
    private static extern nuint VirtualQuery(void* endereco, InfoMemoria* info, nuint tamanho);

    /// <summary>Inicializa o COM multimodelo; o chamador deve chamar FinalizarCom com o retorno.</summary>
    internal static int InicializarCom() => CoInitializeEx(IntPtr.Zero, 0);

    /// <summary>Finaliza o COM somente quando a inicialização teve sucesso.</summary>
    internal static void FinalizarCom(int com)
    {
        if (com >= 0)
        {
            CoUninitialize();
        }
    }

    /// <summary>Consulta um provedor do SRUM e devolve os registros ja reduzidos aos valores do historico.</summary>
    internal static List<RegistroUsoSrum> Consultar(uint provedor, DateTime inicioUtc, DateTime fimUtc, uint escopo)
    {
        var inicio = SystemTimeSrum.DeUtc(inicioUtc);
        var fim = SystemTimeSrum.DeUtc(fimUtc);
        ConjuntoRegistrosSrum* conjunto = null;
        uint erro = SruQueryStats(provedor, &inicio, &fim, escopo, &conjunto);
        try
        {
            if (erro != 0)
            {
                throw new Win32Exception((int)erro);
            }
            var registros = new List<RegistroUsoSrum>();
            if (conjunto is null)
            {
                return registros;
            }
            Converter(provedor, conjunto, registros);
            return registros;
        }
        finally
        {
            if (conjunto is not null)
            {
                SruFreeRecordSet(conjunto);
            }
        }
    }

    private static void Converter(uint provedor, ConjuntoRegistrosSrum* conjunto, List<RegistroUsoSrum> destino)
    {
        var memoria = new MemoriaLegivel();
        if (conjunto->Quantidade > MaximoRegistros
            || !memoria.Cobre(conjunto->Registros, (nuint)conjunto->Quantidade * (nuint)sizeof(RegistroSrum)))
        {
            throw new Win32Exception(ErroDadosInvalidos);
        }

        for (uint i = 0; i < conjunto->Quantidade; i++)
        {
            var registro = conjunto->Registros + i;
            if (registro->TipoIdentidade is not (0 or 1 or 2))
            {
                continue;
            }
            if (registro->Nome is null || registro->QuantidadeCampos > MaximoCampos)
            {
                continue;
            }
            if (registro->QuantidadeCampos > 0 && registro->Campos is null)
            {
                throw new Win32Exception(ErroDadosInvalidos);
            }
            int tamanhoNome = memoria.ComprimentoTexto(registro->Nome, MaximoNome);
            if (tamanhoNome < 0)
            {
                throw new Win32Exception(ErroDadosInvalidos);
            }
            if (registro->QuantidadeCampos > 0 && !memoria.Cobre(registro->Campos, (nuint)registro->QuantidadeCampos * (nuint)sizeof(CampoSrum)))
            {
                throw new Win32Exception(ErroDadosInvalidos);
            }

            string nome = new ReadOnlySpan<char>(registro->Nome, tamanhoNome).ToString();
            if (nome.Length == 0)
            {
                continue;
            }

            DateTime momento;
            try
            {
                momento = registro->Momento.ParaUtc();
            }
            catch
            {
                continue;
            }

            var campos = new List<(uint Id, uint Tipo, ulong Valor)>();
            for (int f = 0; f < registro->QuantidadeCampos; f++)
            {
                var campo = registro->Campos + f;
                campos.Add((campo->Id, campo->Tipo, campo->Valor));
            }

            var tipo = registro->TipoIdentidade switch
            {
                0 => TipoAplicativoHistorico.Programa,
                1 => TipoAplicativoHistorico.Servico,
                _ => TipoAplicativoHistorico.Pacote,
            };

            var item = new RegistroUsoSrum
            {
                MomentoUtc = momento,
                Tipo = tipo,
                NomeApp = nome,
                Sid = LerSid(registro),
            };
            switch (provedor)
            {
                case ProvedorRecursos:
                    item.Ciclos = HistoricoAgregador.ValorDeCampo(campos, 0) + HistoricoAgregador.ValorDeCampo(campos, 1);
                    break;
                case ProvedorRede:
                    item.BytesEnviados = HistoricoAgregador.ValorDeCampo(campos, 3);
                    item.BytesRecebidos = HistoricoAgregador.ValorDeCampo(campos, 4);
                    break;
                case ProvedorNotificacoes:
                    item.BytesNotificacoes = HistoricoAgregador.ValorDeCampo(campos, 1);
                    break;
            }
            destino.Add(item);
        }
    }

    /// <summary>Confere revisão 1, contagem de subautoridades coerente com o tamanho (8 a 68 bytes).</summary>
    internal static bool SidValido(ReadOnlySpan<byte> bytes)
    {
        if (bytes.Length < 8 || bytes.Length > 68)
        {
            return false;
        }
        if (bytes[0] != 1)
        {
            return false;
        }
        int sub = bytes[1];
        return sub <= 15 && bytes.Length == 8 + 4 * sub;
    }

    private static string? LerSid(RegistroSrum* registro)
    {
        try
        {
            uint tamanho = registro->TamanhoSid;
            if (registro->Sid is null || tamanho == 0 || tamanho > 68)
            {
                return null;
            }
            var memoria = new MemoriaLegivel();
            if (!memoria.Cobre(registro->Sid, tamanho))
            {
                return null;
            }
            var bytes = new ReadOnlySpan<byte>((byte*)registro->Sid, (int)tamanho);
            if (!SidValido(bytes))
            {
                return null;
            }
            return new SecurityIdentifier(bytes.ToArray(), 0).Value;
        }
        catch
        {
            return null;
        }
    }

    /// <summary>Responde se um endereço está em memória comprometida e legível; guarda a última região conferida.</summary>
    private struct MemoriaLegivel
    {
        private nuint _ini;
        private nuint _fim;

        private const uint MemCommitted = 0x1000;
        private const uint PagSemAcesso = 0x01;
        private const uint PagGuarda = 0x100;

        public bool Cobre(void* endereco, nuint tamanho)
        {
            nuint de = (nuint)endereco;
            nuint ate = de + tamanho;
            if (endereco is null || ate < de)
            {
                return false;
            }
            while (de < ate)
            {
                if (de < _ini || de >= _fim)
                {
                    InfoMemoria info;
                    if (VirtualQuery((void*)de, &info, (nuint)sizeof(InfoMemoria)) == 0
                        || info.Estado != MemCommitted
                        || (info.Protecao & (PagSemAcesso | PagGuarda)) != 0
                        || info.Protecao == 0)
                    {
                        return false;
                    }
                    _ini = info.IniBase;
                    _fim = info.IniBase + info.TamanhoRegiao;
                }
                de = _fim;
            }
            return true;
        }

        /// <summary>Caracteres até o zero final, ou -1 se o texto não é legível ou passa do máximo.</summary>
        public int ComprimentoTexto(char* texto, int maximo)
        {
            for (int i = 0; i <= maximo; i++)
            {
                if (!Cobre(texto + i, sizeof(char)))
                {
                    return -1;
                }
                if (texto[i] == 0)
                {
                    return i;
                }
            }
            return -1;
        }
    }
}
