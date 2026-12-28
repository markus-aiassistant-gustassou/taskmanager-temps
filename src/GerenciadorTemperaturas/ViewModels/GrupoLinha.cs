using System.ComponentModel;
using System.Runtime.CompilerServices;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.ViewModels;

public sealed class GrupoLinha : INotifyPropertyChanged
{
    private string _nome = "";
    private int _contagem;
    private bool _expandido;
    private BitmapSource? _icone;
    private double _cpuPercentual;
    private long _memoriaBytes;
    private double _discoBytesPorSegundo;
    private double _redeBytesPorSegundo;
    private long _gpuMemoriaBytes;
    private double _gpuMotorPercentual;

    public event PropertyChangedEventHandler? PropertyChanged;

    private void Avisar([CallerMemberName] string? nome = null)
    {
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));
    }

    public string Chave { get; set; } = "";

    public string Nome
    {
        get => _nome;
        set { if (_nome != value) { _nome = value; Avisar(); Avisar(nameof(NomeComContagem)); } }
    }

    public string NomeComContagem => _contagem > 1 ? $"{_nome} ({_contagem})" : _nome;

    public int Contagem
    {
        get => _contagem;
        set { if (_contagem != value) { _contagem = value; Avisar(); Avisar(nameof(NomeComContagem)); } }
    }

    public bool Expandido
    {
        get => _expandido;
        set { if (_expandido != value) { _expandido = value; Avisar(); } }
    }

    public BitmapSource? Icone
    {
        get => _icone;
        set { if (_icone != value) { _icone = value; Avisar(); } }
    }

    public List<int> Pids { get; set; } = new();

    public double CpuPercentual
    {
        get => _cpuPercentual;
        set { if (_cpuPercentual != value) { _cpuPercentual = value; Avisar(); Avisar(nameof(CpuTexto)); } }
    }

    public long MemoriaBytes
    {
        get => _memoriaBytes;
        set { if (_memoriaBytes != value) { _memoriaBytes = value; Avisar(); Avisar(nameof(MemoriaTexto)); } }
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

    public string CpuTexto => FormatacaoPtBr.PercentualProcesso(_cpuPercentual);
    public string MemoriaTexto => FormatacaoPtBr.MemoriaMB(_memoriaBytes);
    public string DiscoTexto => FormatacaoPtBr.VelocidadeMBs(_discoBytesPorSegundo);
    public string RedeTexto => FormatacaoPtBr.VelocidadeMbps(_redeBytesPorSegundo);
    public string GpuMemoriaTexto => FormatacaoPtBr.MemoriaMB(_gpuMemoriaBytes);
    public string GpuMotorTexto => FormatacaoPtBr.PercentualProcesso(_gpuMotorPercentual);
}
