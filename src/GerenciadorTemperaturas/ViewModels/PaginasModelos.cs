using System.ComponentModel;
using System.Runtime.CompilerServices;

namespace GerenciadorTemperaturas.ViewModels;

public sealed class InicioLinha : INotifyPropertyChanged
{
    private string _fornecedor = "";
    public event PropertyChangedEventHandler? PropertyChanged;
    private void Avisar([CallerMemberName] string? nome = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));

    public string Chave { get; set; } = "";
    public string Nome { get; set; } = "";
    public string Status { get; set; } = "";
    public string Impacto { get; set; } = "";
    public bool Habilitado { get; set; }
    public string Origem { get; set; } = "";
    public string Caminho { get; set; } = "";
    public string Comando { get; set; } = "";
    public bool EhAtalho { get; set; }

    public string Fornecedor
    {
        get => _fornecedor;
        set { if (_fornecedor != value) { _fornecedor = value; Avisar(); } }
    }
}

public sealed class ServicoLinha : INotifyPropertyChanged
{
    private string _status = "";
    private int _pid;
    private string _descricao = "";
    private string _grupo = "";
    private bool _emExecucao;
    public event PropertyChangedEventHandler? PropertyChanged;
    private void Avisar([CallerMemberName] string? nome = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));

    public string Nome { get; set; } = "";
    public string NomeExibicao { get; set; } = "";

    public string DescricaoCurta
    {
        get
        {
            string texto = _descricao.Replace("\r", " ").Replace("\n", " ").Trim();
            if (texto.Length > 110) return texto[..107].TrimEnd() + "...";
            return texto;
        }
    }

    public string Descricao
    {
        get => _descricao;
        set { if (_descricao != value) { _descricao = value; Avisar(); } }
    }

    public int Pid
    {
        get => _pid;
        set { if (_pid != value) { _pid = value; Avisar(); Avisar(nameof(PidTexto)); } }
    }

    public string PidTexto => _pid > 0 ? _pid.ToString() : "";

    public string Status
    {
        get => _status;
        set { if (_status != value) { _status = value; Avisar(); } }
    }

    public string Grupo
    {
        get => _grupo;
        set { if (_grupo != value) { _grupo = value; Avisar(); } }
    }

    private string _tipoInicio = "";
    private string _conta = "";

    public string TipoInicio
    {
        get => _tipoInicio;
        set { if (_tipoInicio != value) { _tipoInicio = value; Avisar(); } }
    }

    public string Conta
    {
        get => _conta;
        set { if (_conta != value) { _conta = value; Avisar(); } }
    }

    public bool EmExecucao
    {
        get => _emExecucao;
        set { if (_emExecucao != value) { _emExecucao = value; Avisar(); } }
    }
}

public sealed class UsuarioLinha : INotifyPropertyChanged
{
    private string _nome = "";
    private string _status = "Em execução";
    private double _cpu;
    private long _memoria;
    private double _disco;
    private double _rede;
    private int _processos;
    public event PropertyChangedEventHandler? PropertyChanged;
    private void Avisar([CallerMemberName] string? nome = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));

    public int SessaoId { get; set; }
    public uint EstadoCodigo { get; set; }
    public bool Atual { get; set; }
    public string UsuarioCompleto { get; set; } = "";

    public string Nome
    {
        get => _nome;
        set { if (_nome != value) { _nome = value; Avisar(); Avisar(nameof(UsuarioComContagem)); } }
    }

    public string UsuarioComContagem => _processos > 0 ? $"{_nome} ({_processos})" : _nome;

    public int Processos
    {
        get => _processos;
        set { if (_processos != value) { _processos = value; Avisar(); Avisar(nameof(UsuarioComContagem)); } }
    }

    public string Status
    {
        get => _status;
        set { if (_status != value) { _status = value; Avisar(); } }
    }

    public double Cpu
    {
        get => _cpu;
        set { if (Math.Abs(_cpu - value) > 0.001) { _cpu = value; Avisar(); Avisar(nameof(CpuTexto)); } }
    }

    public string CpuTexto => Core.Models.FormatacaoPtBr.PercentualProcesso(_cpu);

    public long Memoria
    {
        get => _memoria;
        set { if (_memoria != value) { _memoria = value; Avisar(); Avisar(nameof(MemoriaTexto)); } }
    }

    public string MemoriaTexto => Core.Models.FormatacaoPtBr.MemoriaMB(_memoria);

    public double Disco
    {
        get => _disco;
        set { if (Math.Abs(_disco - value) > 0.001) { _disco = value; Avisar(); Avisar(nameof(DiscoTexto)); } }
    }

    public string DiscoTexto => Core.Models.FormatacaoPtBr.VelocidadeMBs(_disco);

    public double Rede
    {
        get => _rede;
        set { if (Math.Abs(_rede - value) > 0.001) { _rede = value; Avisar(); Avisar(nameof(RedeTexto)); } }
    }

    public string RedeTexto => Core.Models.FormatacaoPtBr.VelocidadeMbps(_rede);
}

public sealed class HistoricoLinha : INotifyPropertyChanged
{
    private string _nomeExibicao = "";
    private double _cpuSegundos;
    private ulong _bytesRede;
    private ulong _bytesNotificacoes;
    public event PropertyChangedEventHandler? PropertyChanged;
    private void Avisar([CallerMemberName] string? nome = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));

    public string Chave { get; set; } = "";
    public string Nome { get; set; } = "";
    public GerenciadorTemperaturas.Core.Sampling.TipoAplicativoHistorico Tipo { get; set; }
    public string CaminhoImagem { get; set; } = "";

    public string NomeExibicao
    {
        get => _nomeExibicao;
        set { if (_nomeExibicao != value) { _nomeExibicao = value; Avisar(); } }
    }

    public double CpuSegundos
    {
        get => _cpuSegundos;
        set { if (Math.Abs(_cpuSegundos - value) > 0.001) { _cpuSegundos = value; Avisar(); Avisar(nameof(CpuTexto)); } }
    }

    public string CpuTexto => Core.Models.FormatacaoPtBr.TempoCpu(_cpuSegundos);

    public ulong BytesRede
    {
        get => _bytesRede;
        set { if (_bytesRede != value) { _bytesRede = value; Avisar(); Avisar(nameof(RedeTexto)); } }
    }

    public string RedeTexto => Core.Models.FormatacaoPtBr.UsoMB(_bytesRede);

    public ulong BytesNotificacoes
    {
        get => _bytesNotificacoes;
        set { if (_bytesNotificacoes != value) { _bytesNotificacoes = value; Avisar(); Avisar(nameof(NotificacoesTexto)); } }
    }

    public string NotificacoesTexto => Core.Models.FormatacaoPtBr.UsoMB(_bytesNotificacoes);
}
