using System.ComponentModel;
using System.Runtime.CompilerServices;

namespace GerenciadorTemperaturas.Core.Models;

public class ProcessoLeitura : INotifyPropertyChanged
{
    private string _nomeExecutavel = "";
    private string _nomeAmigavel = "";
    private string _grupo = "";
    private string _caminho = "";
    private string _descricao = "";
    private string _editor = "";
    private string _usuario = "";
    private string _status = "";
    private string _arquitetura = "";
    private string _prioridade = "";
    private double _cpuPercentual;
    private long _memoriaBytes;
    private long _memoriaPrivadaBytes;
    private double _discoBytesPorSegundo;
    private double _redeBytesPorSegundo;
    private long _gpuMemoriaBytes;
    private double _gpuMotorPercentual;
    private int _threads;
    private int _identificadores;
    private bool _modoEficiencia;

    public event PropertyChangedEventHandler? PropertyChanged;

    protected void Avisar([CallerMemberName] string? nome = null)
    {
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));
    }

    public int Pid { get; set; }
    public int ParentPid { get; set; }

    public string NomeExecutavel
    {
        get => _nomeExecutavel;
        set { if (_nomeExecutavel != value) { _nomeExecutavel = value; Avisar(); } }
    }

    public string NomeAmigavel
    {
        get => _nomeAmigavel;
        set { if (_nomeAmigavel != value) { _nomeAmigavel = value; Avisar(); } }
    }

    public string Grupo
    {
        get => _grupo;
        set { if (_grupo != value) { _grupo = value; Avisar(); } }
    }

    public string Caminho
    {
        get => _caminho;
        set { if (_caminho != value) { _caminho = value; Avisar(); } }
    }

    public string Descricao
    {
        get => _descricao;
        set { if (_descricao != value) { _descricao = value; Avisar(); } }
    }

    public string Editor
    {
        get => _editor;
        set { if (_editor != value) { _editor = value; Avisar(); } }
    }

    public string Usuario
    {
        get => _usuario;
        set { if (_usuario != value) { _usuario = value; Avisar(); } }
    }

    public int SessaoId { get; set; }

    public string Status
    {
        get => _status;
        set { if (_status != value) { _status = value; Avisar(); } }
    }

    public string Arquitetura
    {
        get => _arquitetura;
        set { if (_arquitetura != value) { _arquitetura = value; Avisar(); } }
    }

    public string Prioridade
    {
        get => _prioridade;
        set { if (_prioridade != value) { _prioridade = value; Avisar(); } }
    }

    public double CpuPercentual
    {
        get => _cpuPercentual;
        set { if (!Math.Abs(_cpuPercentual - value).Equals(0.0)) { _cpuPercentual = value; Avisar(); Avisar(nameof(CpuTexto)); } }
    }

    public long MemoriaBytes
    {
        get => _memoriaBytes;
        set { if (_memoriaBytes != value) { _memoriaBytes = value; Avisar(); Avisar(nameof(MemoriaTexto)); } }
    }

    public long MemoriaPrivadaBytes
    {
        get => _memoriaPrivadaBytes;
        set { if (_memoriaPrivadaBytes != value) { _memoriaPrivadaBytes = value; Avisar(); Avisar(nameof(MemoriaPrivadaTexto)); } }
    }

    public double DiscoBytesPorSegundo
    {
        get => _discoBytesPorSegundo;
        set { if (_discoBytesPorSegundo != value) { _discoBytesPorSegundo = value; Avisar(); Avisar(nameof(DiscoTexto)); } }
    }

    public double RedeBytesPorSegundo
    {
        get => _redeBytesPorSegundo;
        set { if (_redeBytesPorSegundo != value) { _redeBytesPorSegundo = value; Avisar(); Avisar(nameof(RedeTexto)); } }
    }

    public long GpuMemoriaBytes
    {
        get => _gpuMemoriaBytes;
        set { if (_gpuMemoriaBytes != value) { _gpuMemoriaBytes = value; Avisar(); Avisar(nameof(GpuMemoriaTexto)); } }
    }

    public double GpuMotorPercentual
    {
        get => _gpuMotorPercentual;
        set { if (_gpuMotorPercentual != value) { _gpuMotorPercentual = value; Avisar(); Avisar(nameof(GpuMotorTexto)); } }
    }

    public int Threads
    {
        get => _threads;
        set { if (_threads != value) { _threads = value; Avisar(); } }
    }

    public int Identificadores
    {
        get => _identificadores;
        set { if (_identificadores != value) { _identificadores = value; Avisar(); } }
    }

    public bool ModoEficiencia
    {
        get => _modoEficiencia;
        set { if (_modoEficiencia != value) { _modoEficiencia = value; Avisar(); } }
    }

    public DateTime Inicio { get; set; }

    public double TempoCpuSegundos { get; set; }
    public IntPtr JanelaPrincipal { get; set; }
    public string TituloJanela { get; set; } = "";

    public string CpuTexto => FormatacaoPtBr.PercentualProcesso(_cpuPercentual);
    public string MemoriaTexto => FormatacaoPtBr.MemoriaMB(_memoriaBytes);
    public string MemoriaPrivadaTexto => FormatacaoPtBr.MemoriaDetalhes(_memoriaPrivadaBytes);
    public string DiscoTexto => FormatacaoPtBr.VelocidadeMBs(_discoBytesPorSegundo);
    public string RedeTexto => FormatacaoPtBr.VelocidadeMbps(_redeBytesPorSegundo);
    public string GpuMemoriaTexto => FormatacaoPtBr.MemoriaMB(_gpuMemoriaBytes);
    public string GpuMotorTexto => FormatacaoPtBr.PercentualProcesso(_gpuMotorPercentual);

    public void CopiarDe(ProcessoLeitura outro)
    {
        Pid = outro.Pid;
        ParentPid = outro.ParentPid;
        NomeExecutavel = outro.NomeExecutavel;
        NomeAmigavel = outro.NomeAmigavel;
        Grupo = outro.Grupo;
        Caminho = outro.Caminho;
        Descricao = outro.Descricao;
        Editor = outro.Editor;
        Usuario = outro.Usuario;
        SessaoId = outro.SessaoId;
        Status = outro.Status;
        Arquitetura = outro.Arquitetura;
        Prioridade = outro.Prioridade;
        CpuPercentual = outro.CpuPercentual;
        MemoriaBytes = outro.MemoriaBytes;
        MemoriaPrivadaBytes = outro.MemoriaPrivadaBytes;
        DiscoBytesPorSegundo = outro.DiscoBytesPorSegundo;
        RedeBytesPorSegundo = outro.RedeBytesPorSegundo;
        GpuMemoriaBytes = outro.GpuMemoriaBytes;
        GpuMotorPercentual = outro.GpuMotorPercentual;
        Threads = outro.Threads;
        Identificadores = outro.Identificadores;
        ModoEficiencia = outro.ModoEficiencia;
        Inicio = outro.Inicio;
        TempoCpuSegundos = outro.TempoCpuSegundos;
        JanelaPrincipal = outro.JanelaPrincipal;
        TituloJanela = outro.TituloJanela;
    }
}
