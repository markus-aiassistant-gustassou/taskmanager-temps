using System.Net;
using System.Net.Sockets;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
using GerenciadorTemperaturas.Controles;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Sampling;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private sealed class CartaoPerf
    {
        public string Chave = "";
        public string Titulo = "";
        public Border Container = null!;
        public GraficoLinha Mini = null!;
        public TextBlock Linha1 = null!;
        public TextBlock Linha2 = null!;
        public TextBlock Linha3 = null!;
        public HistoricoSimples Historico = new(60);
        public string DiscoChave = "";
        public string RedeNome = "";
    }

    private readonly DesempenhoSampler _desempenhoSampler = new();
    private readonly SensorSampler _sensorSampler = new();
    private readonly Dictionary<string, CartaoPerf> _cartoes = new();
    private readonly List<CartaoPerf> _ordemCartoes = new();
    private InfoSistema? _infoSistema;
    private DesempenhoLeitura? _ultimoDesempenho;
    private SensoresLeitura? _ultimaSensores;
    private string _paginaPerf = "CPU";
    private DispatcherTimer? _timerPerf;
    private bool _amostrandoPerf;
    private HistoricoSimples _histCpu = new(60);
    private HistoricoSimples _histMemoria = new(60);
    private readonly Dictionary<string, HistoricoSimples> _histDiscoAtiv = new();
    private readonly Dictionary<string, HistoricoSimples> _histDiscoLeitura = new();
    private readonly Dictionary<string, HistoricoSimples> _histDiscoEscrita = new();
    private readonly Dictionary<string, HistoricoSimples> _histRedeEnvio = new();
    private readonly Dictionary<string, HistoricoSimples> _histRedeReceb = new();
    private HistoricoSimples _histGpu3d = new(60);
    private HistoricoSimples _histGpuCopy = new(60);
    private HistoricoSimples _histGpuEncode = new(60);
    private HistoricoSimples _histGpuDecode = new(60);
    private HistoricoSimples _histGpuDedicada = new(60);
    private HistoricoSimples _histGpuCompartilhada = new(60);
    private DateTime _ultimaSondaSensores = DateTime.MinValue;
    private bool _sensoresProntos;
    private bool _infoCarregando;

    private void InicializarDesempenho()
    {
        _timerPerf = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(1000) };
        _timerPerf.Tick += async (_, _) => await AtualizarDesempenhoAsync();
    }

    /// <summary>Lê as informações fixas do sistema só na primeira visita à página.</summary>
    private void GarantirInfoSistema()
    {
        if (_infoSistema is not null || _infoCarregando) return;
        _infoCarregando = true;
        _ = InicializarInfoSistemaAsync();
    }

    private async Task InicializarInfoSistemaAsync()
    {
        try
        {
            _infoSistema = await Task.Run(InfoSistemaSampler.Ler);
        }
        catch
        {
            _infoSistema = new InfoSistema();
        }
        _infoCarregando = false;
        Dispatcher.Invoke(() =>
        {
            MontarCartoesDesempenho();
            AtualizarCabecalhoInfo();
            if (_ultimoDesempenho is not null) RedesenharGraficosPerf();
        });
    }

    private void MontarCartoesDesempenho()
    {
        if (_cartoes.Count > 0 && _ultimoDesempenho is null)
        {
            return;
        }
        PaginaDesempenhoView.CartoesDesempenhoView.PainelCartoesPerf.Children.Clear();
        _cartoes.Clear();
        _ordemCartoes.Clear();
        foreach (var par in new[] { ("CPU", "CPU"), ("Memoria", "Memória") })
        {
            AdicionarCartao(par.Item1, par.Item2);
        }
        if (_ultimoDesempenho is not null)
        {
            foreach (var d in _ultimoDesempenho.Discos)
            {
                string tit = (d.Letra.Length > 0 ? "Disco " + d.Letra : "Disco " + d.Modelo);
                AdicionarCartao("Disco:" + d.Chave, tit, d.Chave);
            }
            foreach (var r in _ultimoDesempenho.Redes.Where(r => !r.Nome.Contains("Loopback", StringComparison.OrdinalIgnoreCase)))
            {
                string nome = EncurtarRede(r.Nome);
                AdicionarCartao("Rede:" + r.Nome, nome, "", r.Nome);
            }
        }
        AdicionarCartao("GPU", "GPU 0");
        SelecionarPaginaPerf(_paginaPerf);
    }

    private void AdicionarCartao(string chave, string titulo, string discoChave = "", string redeNome = "")
    {
        var mini = new GraficoLinha { MostrarGrade = false, PreencherArea = true, Capacidade = 60 };
        var linha1 = new TextBlock { FontSize = 11, TextWrapping = TextWrapping.Wrap, TextTrimming = TextTrimming.CharacterEllipsis };
        var linha2 = new TextBlock { FontSize = 11, TextWrapping = TextWrapping.Wrap };
        var linha3 = new TextBlock { FontSize = 11, TextWrapping = TextWrapping.Wrap };
        var grid = new Grid();
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(68) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var bordaGrafico = new Border
        {
            Width = 60, Height = 38, BorderThickness = new Thickness(1),
            BorderBrush = RecursoBrush("GridLine"),
            Background = RecursoBrush("ChartBg"),
            Child = mini,
        };
        Grid.SetColumn(bordaGrafico, 0);
        grid.Children.Add(bordaGrafico);
        var pilha = new StackPanel { Margin = new Thickness(10, 0, 0, 0) };
        pilha.Children.Add(new TextBlock { Text = titulo, FontSize = 13, Foreground = RecursoBrush("TextPrimary") });
        pilha.Children.Add(linha1);
        pilha.Children.Add(linha2);
        pilha.Children.Add(linha3);
        Grid.SetColumn(pilha, 1);
        grid.Children.Add(pilha);
        var container = new Border
        {
            Background = RecursoBrush("CardBg"),
            BorderBrush = RecursoBrush("GridLine"),
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(4),
            Margin = new Thickness(0, 0, 0, 8),
            Padding = new Thickness(8, 7, 8, 7),
            Child = grid,
            Cursor = Cursors.Hand,
            Tag = chave,
        };
        container.PreviewMouseLeftButtonDown += (_, _) => SelecionarPaginaPerf(chave);
        PaginaDesempenhoView.CartoesDesempenhoView.PainelCartoesPerf.Children.Add(container);
        var cartao = new CartaoPerf
        {
            Chave = chave,
            Titulo = titulo,
            Container = container,
            Mini = mini,
            Linha1 = linha1,
            Linha2 = linha2,
            Linha3 = linha3,
            DiscoChave = discoChave,
            RedeNome = redeNome,
            Historico = chave switch
            {
                "CPU" => _histCpu,
                "Memoria" => _histMemoria,
                "GPU" => _histGpu3d,
                _ => new HistoricoSimples(60),
            },
        };
        mini.Maximo = chave == "CPU" || chave == "Memoria" || chave == "GPU" ? 100 : (chave.StartsWith("Disco:") ? 100 : 100000);
        _cartoes[chave] = cartao;
        _ordemCartoes.Add(cartao);
    }

    private static Brush RecursoBrush(string chave)
    {
        return (Application.Current.TryFindResource(chave) as Brush) ?? Brushes.Gray;
    }

    private static string EncurtarRede(string nome)
    {
        string n = nome.Replace("Realtek ", "").Replace("Controller", "").Trim();
        if (n.Contains("Gaming GbE", StringComparison.OrdinalIgnoreCase)) return "Ethernet";
        if (n.Contains("Wi-Fi", StringComparison.OrdinalIgnoreCase) || n.Contains("802.11", StringComparison.OrdinalIgnoreCase)) return "Wi-Fi";
        if (n.Contains("Tailscale", StringComparison.OrdinalIgnoreCase)) return "Tailscale";
        return n.Length > 18 ? n[..18] : n;
    }

    private void SelecionarPaginaPerf(string chave)
    {
        _paginaPerf = chave;
        foreach (var par in new (string, FrameworkElement)[] { ("CPU", PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView), ("Memoria", PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView), ("GPU", PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView), ("Rede", PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView) })
        {
            par.Item2.Visibility = (chave == par.Item1 || (par.Item1 == "Rede" && chave.StartsWith("Rede:"))) ? Visibility.Visible : Visibility.Collapsed;
        }
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.Visibility = chave.StartsWith("Disco:") ? Visibility.Visible : Visibility.Collapsed;
        if (chave.StartsWith("Rede:"))
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.PerfRedeTitulo.Text = EncurtarRede(chave[5..]);
            PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.PerfRedeAdaptador.Text = chave[5..];
        }
        foreach (var cartao in _ordemCartoes)
        {
            cartao.Container.BorderBrush = cartao.Chave == chave ? RecursoBrush("TextSecondary") : RecursoBrush("GridLine");
            cartao.Container.BorderThickness = new Thickness(1);
            if (cartao.Chave == chave)
            {
                cartao.Container.Background = RecursoBrush("SelectedBg");
            }
            else
            {
                cartao.Container.Background = RecursoBrush("CardBg");
            }
        }
        RedesenharGraficosPerf();
    }

    private async Task AtualizarDesempenhoAsync()
    {
        if (_amostrandoPerf)
        {
            return;
        }
        _amostrandoPerf = true;
        int geracao = _geracaoColeta;
        bool temperaturas = _paginaAtual == Pagina.Temperaturas;
        try
        {
            var dados = await Task.Run(() =>
            {
                DesempenhoLeitura? d = temperaturas ? null : _desempenhoSampler.Amostrar();
                SensoresLeitura? s = null;
                if (!_sensoresProntos || (DateTime.Now - _ultimaSondaSensores).TotalSeconds >= 1)
                {
                    _ultimaSondaSensores = DateTime.Now;
                    try
                    {
                        if (!_sensoresProntos) { _sensorSampler.Abrir(); _sensoresProntos = true; }
                        s = _sensorSampler.Ler(!temperaturas);
                    }
                    catch { s = new SensoresLeitura(); }
                }
                return (d, s);
            });
            if (geracao != _geracaoColeta || !EstaAtiva()) return;
            if (dados.d is not null)
            {
                _ultimoDesempenho = dados.d;
                if (dados.s is not null) _ultimaSensores = dados.s;
                AplicarDesempenho();
            }
            else if (dados.s is not null)
            {
                _ultimaSensores = dados.s;
                AtualizarTemperaturas(dados.s);
            }
        }
        catch
        {
            // Mantém o último quadro bom quando uma leitura falha.
        }
        finally
        {
            _amostrandoPerf = false;
        }
    }

    private void AplicarDesempenho()
    {
        var d = _ultimoDesempenho;
        if (d is null) return;
        bool faltamDiscos = d.Discos.Any(x => !_cartoes.ContainsKey("Disco:" + x.Chave));
        bool faltamRedes = d.Redes.Any(r => !r.Nome.Contains("Loopback", StringComparison.OrdinalIgnoreCase)
            && !_cartoes.ContainsKey("Rede:" + r.Nome));
        if (_cartoes.Count == 0 || faltamDiscos || faltamRedes)
        {
            MontarCartoesDesempenho();
        }

        _histCpu.Adicionar(d.CpuPercentual);
        _histMemoria.Adicionar(d.MemoriaPercentual);
        _histGpu3d.Adicionar(d.GpuMotor3d);
        _histGpuCopy.Adicionar(d.GpuMotorCopy);
        _histGpuEncode.Adicionar(d.GpuMotorEncode);
        _histGpuDecode.Adicionar(d.GpuMotorDecode);

        foreach (var cartao in _ordemCartoes)
        {
            if (cartao.Chave == "CPU")
            {
                cartao.Linha1.Text = FormatacaoPtBr.PercentualTotal(d.CpuPercentual);
                cartao.Linha2.Text = d.CpuVelocidadeGhz.ToString("0.00", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " GHz";
                double? tempCpu = _ultimaSensores?.CpuTemTemperatura == true ? _ultimaSensores.TemperaturaCpu : null;
                cartao.Linha3.Text = tempCpu.HasValue ? TemperatureTexto(tempCpu.Value) : "";
                cartao.Linha3.Foreground = tempCpu.HasValue ? BrushTemperatura(tempCpu.Value) : RecursoBrush("TextSecondary");
                cartao.Mini.Maximo = 100;
                cartao.Mini.CorGrade = RecursoBrush("GridLine");
                InscreverCorSerie(cartao.Mini, "#4CC2FF");
            }
            else if (cartao.Chave == "Memoria")
            {
                cartao.Linha1.Text = FormatacaoPtBr.PercentualTotal(d.MemoriaPercentual);
                cartao.Linha2.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaEmUsoBytes);
                cartao.Linha3.Text = "";
                cartao.Mini.Maximo = 100;
                InscreverCorSerie(cartao.Mini, "#3D8BFF");
            }
            else if (cartao.Chave == "GPU")
            {
                cartao.Linha1.Text = FormatacaoPtBr.PercentualTotal(d.GpuPercentual);
                cartao.Linha2.Text = d.GpuTemTemperatura ? TemperatureTexto(d.GpuTemperatura) : "";
                cartao.Linha3.Text = "";
                cartao.Linha2.Foreground = d.GpuTemTemperatura ? BrushTemperatura(d.GpuTemperatura) : RecursoBrush("TextSecondary");
                cartao.Mini.Maximo = 100;
                InscreverCorSerie(cartao.Mini, "#9A7BFF");
            }
            else if (cartao.Chave.StartsWith("Disco:", StringComparison.Ordinal))
            {
                var disco = d.Discos.FirstOrDefault(x => x.Chave == cartao.DiscoChave);
                if (disco is not null)
                {
                    cartao.Linha1.Text = disco.Tipo;
                    cartao.Linha2.Text = FormatacaoPtBr.PercentualTotal(disco.AtividadePercentual);
                    cartao.Linha3.Text = "";
                    if (!_histDiscoAtiv.TryGetValue(cartao.DiscoChave, out var hist))
                    {
                        hist = new HistoricoSimples(60);
                        _histDiscoAtiv[cartao.DiscoChave] = hist;
                        _histDiscoLeitura[cartao.DiscoChave] = new HistoricoSimples(60);
                        _histDiscoEscrita[cartao.DiscoChave] = new HistoricoSimples(60);
                    }
                    hist.Adicionar(disco.AtividadePercentual);
                    _histDiscoLeitura[cartao.DiscoChave].Adicionar(disco.LeituraBytesPorSegundo);
                    _histDiscoEscrita[cartao.DiscoChave].Adicionar(disco.EscritaBytesPorSegundo);
                    cartao.Historico = hist;
                    cartao.Mini.Maximo = 100;
                    InscreverCorSerie(cartao.Mini, "#7BD33B");
                }
            }
            else if (cartao.Chave.StartsWith("Rede:", StringComparison.Ordinal))
            {
                var rede = d.Redes.FirstOrDefault(x => x.Nome == cartao.RedeNome);
                if (rede is not null)
                {
                    if (!_histRedeEnvio.TryGetValue(cartao.RedeNome, out var he))
                    {
                        he = new HistoricoSimples(60);
                        _histRedeEnvio[cartao.RedeNome] = he;
                        _histRedeReceb[cartao.RedeNome] = new HistoricoSimples(60);
                    }
                    he.Adicionar(rede.EnvioBytesPorSegundo);
                    _histRedeReceb[cartao.RedeNome].Adicionar(rede.RecebimentoBytesPorSegundo);
                    cartao.Linha1.Text = "";
                    cartao.Linha2.Text = "S: " + FormatacaoPtBr.VelocidadeMbps(rede.EnvioBytesPorSegundo);
                    cartao.Linha3.Text = "R: " + FormatacaoPtBr.VelocidadeMbps(rede.RecebimentoBytesPorSegundo);
                    cartao.Historico = he;
                    cartao.Mini.Maximo = Math.Max(125000, Math.Max(he.Maximo(), _histRedeReceb[cartao.RedeNome].Maximo()) * 1.15);
                    InscreverCorSerie(cartao.Mini, "#E0559A");
                }
            }
        }

        AtualizarCabecalhoInfo();
        RedesenharGraficosPerf();
        if (_ultimaSensores is not null) VerificarPromptPawnIo(_ultimaSensores);
        AtualizarTemperaturas(_ultimaSensores);
    }

}
