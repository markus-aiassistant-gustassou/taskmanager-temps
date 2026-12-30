using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Runtime.CompilerServices;
using System.Windows.Media;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.ViewModels;

public sealed class SensorLinha : INotifyPropertyChanged
{
    private double _valor;
    private double? _minimo;
    private double? _maximo;
    private string _textoValor = "—";
    private Brush _corBarra = Brushes.Gray;
    private double _fracaoBarra;
    private string _minMax = "";
    private bool _temLeitura;

    public event PropertyChangedEventHandler? PropertyChanged;

    private void Avisar([CallerMemberName] string? nome = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));

    public string Nome { get; set; } = "";
    /// <summary>Identificador estável do sensor (LeituraSensor.Id), usado para casar linhas entre leituras.</summary>
    public string ChaveSensor { get; set; } = "";
    public string Unidade { get; set; } = "°C";
    public string Hardware { get; set; } = "";
    public string Fonte { get; set; } = "LibreHardwareMonitor";
    public bool Destaque { get; set; }
    public bool EhBarra { get; set; } = true;
    public double LimiteAlerta { get; set; } = 75;
    public double LimiteCritico { get; set; } = 88;

    public double Valor
    {
        get => _valor;
        set
        {
            if (Math.Abs(_valor - value) > 0.049 || !_temLeitura)
            {
                _temLeitura = true;
                _valor = value;
                Avisar();
                Avisar(nameof(TemLeitura));
                AtualizarTextos();
            }
        }
    }

    public bool TemLeitura
    {
        get => _temLeitura;
        private set { if (_temLeitura != value) { _temLeitura = value; Avisar(); } }
    }

    public string TextoValor
    {
        get => _textoValor;
        private set { if (_textoValor != value) { _textoValor = value; Avisar(); } }
    }

    public Brush CorBarra
    {
        get => _corBarra;
        private set { if (_corBarra != value) { _corBarra = value; Avisar(); } }
    }

    public double FracaoBarra
    {
        get => _fracaoBarra;
        private set { if (Math.Abs(_fracaoBarra - value) > 0.004) { _fracaoBarra = value; Avisar(); } }
    }

    public string TextoMinMax
    {
        get => _minMax;
        private set { if (_minMax != value) { _minMax = value; Avisar(); } }
    }

    public void Atualizar(double valor, double? minimo, double? maximo)
    {
        double? minVisto = _minimo is null ? minimo : Math.Min(_minimo.Value, minimo ?? valor);
        double? maxVisto = _maximo is null ? maximo : Math.Max(_maximo.Value, maximo ?? valor);
        if (minVisto is null || valor < minVisto) minVisto = valor;
        if (maxVisto is null || valor > maxVisto) maxVisto = valor;
        _minimo = minVisto;
        _maximo = maxVisto;
        Valor = valor;
    }

    private void AtualizarTextos()
    {
        if (EhBarra && Unidade == "°C")
        {
            TextoValor = Math.Round(_valor).ToString("0") + " °C";
            FracaoBarra = Math.Clamp(_valor / 100.0, 0, 1);
            CorBarra = CorPorTemperatura(_valor);
            TextoMinMax = $"mín {Math.Round(_minimo ?? _valor):0}  máx {Math.Round(_maximo ?? _valor):0}";
        }
        else if (Unidade == "°C")
        {
            TextoValor = Math.Round(_valor).ToString("0") + " °C";
            FracaoBarra = 0;
            CorBarra = CorPorTemperatura(_valor);
            TextoMinMax = $"mín {Math.Round(_minimo ?? _valor):0}  máx {Math.Round(_maximo ?? _valor):0}";
        }
        else if (Unidade == "RPM")
        {
            TextoValor = Math.Round(_valor).ToString("0") + " RPM";
            double baseRpm = Math.Max(3000.0, (_maximo ?? _valor) * 1.15);
            FracaoBarra = Math.Clamp(_valor / baseRpm, 0, 1);
            CorBarra = new SolidColorBrush(Color.FromRgb(76, 194, 255));
            TextoMinMax = $"mín {Math.Round(_minimo ?? _valor):0}  máx {Math.Round(_maximo ?? _valor):0} RPM";
        }
        else
        {
            TextoValor = _valor.ToString("0.0") + " " + Unidade;
            FracaoBarra = Math.Clamp(_valor / 150.0, 0, 1);
            CorBarra = new SolidColorBrush(Color.FromRgb(154, 123, 255));
            TextoMinMax = "";
        }
    }

    private Brush CorPorTemperatura(double c)
    {
        Color cor = c >= LimiteCritico
            ? Color.FromRgb(232, 100, 90)
            : c >= LimiteAlerta
                ? Color.FromRgb(240, 170, 60)
                : Color.FromRgb(76, 194, 255);
        var b = new SolidColorBrush(cor);
        b.Freeze();
        return b;
    }
}

public sealed class CartaoTemperatura : INotifyPropertyChanged
{
    private string _resumoTemperatura = "—";
    private string _resumoSecundario = "";
    private string _titulo = "";
    private string _subtitulo = "";
    private Brush _corResumo = Brushes.White;
    private bool _expandido = true;
    private bool _destaque;

    public event PropertyChangedEventHandler? PropertyChanged;

    private void Avisar([CallerMemberName] string? nome = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));

    private ObservableCollection<SensorLinha> _sensores = new();

    public string Chave { get; set; } = "";

    public ObservableCollection<SensorLinha> Sensores
    {
        get => _sensores;
        set { if (!ReferenceEquals(_sensores, value)) { _sensores = value; Avisar(); } }
    }

    public string Titulo
    {
        get => _titulo;
        set { if (_titulo != value) { _titulo = value; Avisar(); } }
    }

    public string Subtitulo
    {
        get => _subtitulo;
        set { if (_subtitulo != value) { _subtitulo = value; Avisar(); } }
    }

    public string ResumoTemperatura
    {
        get => _resumoTemperatura;
        set { if (_resumoTemperatura != value) { _resumoTemperatura = value; Avisar(); } }
    }

    public string ResumoSecundario
    {
        get => _resumoSecundario;
        set { if (_resumoSecundario != value) { _resumoSecundario = value; Avisar(); } }
    }

    public Brush CorResumo
    {
        get => _corResumo;
        set { if (_corResumo != value) { _corResumo = value; Avisar(); } }
    }

    public bool Expandido
    {
        get => _expandido;
        set { if (_expandido != value) { _expandido = value; Avisar(); } }
    }

    public bool Destaque
    {
        get => _destaque;
        set { if (_destaque != value) { _destaque = value; Avisar(); } }
    }
}
