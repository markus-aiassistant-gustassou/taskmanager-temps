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

    private string _corTexto = "#FFFFFF";
    private string _corChart = "#111111";
    private string _corGrade = "#2A2A2A";

    private void InicializarDesempenho()
    {
        _timerPerf = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(1000) };
        _timerPerf.Tick += async (_, _) => await AtualizarDesempenhoAsync();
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
        Dispatcher.Invoke(() =>
        {
            MontarCartoesDesempenho();
            AtualizarCabecalhoInfo();
        });
    }

    private void MontarCartoesDesempenho()
    {
        if (_cartoes.Count > 0 && _ultimoDesempenho is null)
        {
            return;
        }
        PainelCartoesPerf.Children.Clear();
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
            foreach (var r in _ultimoDesempenho.Redes.Where(r => r.EnvioBytesPorSegundo + r.RecebimentoBytesPorSegundo > 0).Take(1).Concat(_ultimoDesempenho.Redes.Where(r => r.EnvioBytesPorSegundo + r.RecebimentoBytesPorSegundo <= 0).Take(0)))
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
        PainelCartoesPerf.Children.Add(container);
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
        foreach (var par in new[] { ("CPU", PerfCpu), ("Memoria", PerfMemoria), ("GPU", PerfGpu), ("Rede", PerfRede) })
        {
            par.Item2.Visibility = (chave == par.Item1 || (par.Item1 == "Rede" && chave.StartsWith("Rede:"))) ? Visibility.Visible : Visibility.Collapsed;
        }
        PerfDisco.Visibility = chave.StartsWith("Disco:") ? Visibility.Visible : Visibility.Collapsed;
        if (chave.StartsWith("Rede:"))
        {
            PerfRedeTitulo.Text = EncurtarRede(chave[5..]);
            PerfRedeAdaptador.Text = chave[5..];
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
        try
        {
            var dados = await Task.Run(() =>
            {
                var d = _desempenhoSampler.Amostrar();
                SensoresLeitura? s = null;
                if (!_sensoresProntos || (DateTime.Now - _ultimaSondaSensores).TotalSeconds >= 1)
                {
                    _ultimaSondaSensores = DateTime.Now;
                    try
                    {
                        if (!_sensoresProntos) { _sensorSampler.Abrir(); _sensoresProntos = true; }
                        s = _sensorSampler.Ler();
                    }
                    catch { s = new SensoresLeitura(); }
                }
                return (d, s);
            });
            _ultimoDesempenho = dados.d;
            if (dados.s is not null) _ultimaSensores = dados.s;
            AplicarDesempenho();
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
        if (_cartoes.Count == 0 || _ordemCartoes.All(c => !c.Chave.StartsWith("Disco:", StringComparison.Ordinal)) && d.Discos.Count > 0)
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
        AtualizarTemperaturas(_ultimaSensores);
    }

    private static void InscreverCorSerie(GraficoLinha grafico, string hex)
    {
        Color cor = (Color)ColorConverter.ConvertFromString(hex);
        var pincel = new SolidColorBrush(cor);
        pincel.Freeze();
        var area = new SolidColorBrush(Color.FromArgb(70, cor.R, cor.G, cor.B));
        area.Freeze();
        if (grafico.Series.Count == 0)
        {
            grafico.Series.Add(new GraficoLinha.Serie { Cor = pincel, Preenchimento = area });
        }
        else
        {
            grafico.Series[0].Cor = pincel;
            grafico.Series[0].Preenchimento = area;
        }
    }

    private void RedesenharGraficosPerf()
    {
        var d = _ultimoDesempenho;
        if (d is null || _infoSistema is null) return;
        var texto = RecursoBrush("TextSecondary");
        var grade = RecursoBrush("GridLine");
        var chart = RecursoBrush("ChartBg");

        foreach (var cartao in _ordemCartoes)
        {
            cartao.Mini.CorGrade = grade;
            cartao.Mini.CorFundo = chart;
            cartao.Mini.TextoVazio = "";
            cartao.Mini.AtualizarSeries(cartao.Historico);
        }

        if (PerfCpu.Visibility == Visibility.Visible) AtualizarCpu(d, texto);
        if (PerfMemoria.Visibility == Visibility.Visible) AtualizarMemoria(d, texto);
        if (PerfGpu.Visibility == Visibility.Visible) AtualizarGpu(d, texto);
        if (PerfRede.Visibility == Visibility.Visible) AtualizarRede(d, texto);
        if (PerfDisco.Visibility == Visibility.Visible) AtualizarDisco(d, texto);
    }

    private void AtualizarCabecalhoInfo()
    {
        var info = _infoSistema;
        if (info is null) return;
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PerfCpuNome.Text = info.NomeCpu;
        PerfCpuBase.Text = info.VelocidadeBaseGhz.ToString("0.00", pt) + " GHz";
        PerfCpuNucleos.Text = info.NucleosFisicos.ToString();
        PerfCpuLogicos.Text = info.ProcessadoresLogicos.ToString();
        PerfCpuVirt.Text = info.Virtualizacao;
        PerfCpuL1.Text = info.CacheL1;
        PerfCpuL2.Text = info.CacheL2;
        PerfCpuL3.Text = info.CacheL3;
        PerfMemTotalTitulo.Text = FormatacaoPtBr.MemoriaMB(info.MemoriaTotalBytes).Replace(" MB", " MB");
        PerfMemVel.Text = info.MemoriaVelocidadeMts.ToString("0") + " MT/s";
        PerfMemSlots.Text = $"{info.MemoriaSlotsUsados} de {info.MemoriaSlotsTotais}";
        PerfMemFormato.Text = info.MemoriaFormato;
        PerfMemReservada.Text = FormatacaoPtBr.MemoriaMB(0);
        PerfGpuNome.Text = _ultimoDesempenho?.GpuNome ?? info.NomeGpu;
        PerfGpuNome.Text = info.NomeGpu;
    }

    private void AtualizarCpu(DesempenhoLeitura d, Brush texto)
    {
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PerfCpuUtil.Text = FormatacaoPtBr.PercentualTotal(d.CpuPercentual);
        PerfCpuVel.Text = d.CpuVelocidadeGhz.ToString("0.00", pt) + " GHz";
        PerfCpuProc.Text = _ultimosTotais.Processos > 0 ? _ultimosTotais.Processos.ToString() : _ultimaLeitura.Count.ToString();
        PerfCpuThreads.Text = _ultimosTotais.Threads > 0 ? _ultimosTotais.Threads.ToString() : (_ultimaLeitura.Sum(i => i.Threads)).ToString();
        PerfCpuHandles.Text = _ultimosTotais.Identificadores > 0 ? _ultimosTotais.Identificadores.ToString("0", pt) : _ultimaLeitura.Sum(i => i.Identificadores).ToString("0", pt);
        if (_ultimaSensores is { CpuTemTemperatura: true })
        {
            PerfCpuTemp.Text = TemperatureTexto(_ultimaSensores.TemperaturaCpu);
            PerfCpuTemp.Foreground = BrushTemperatura(_ultimaSensores.TemperaturaCpu);
        }
        else
        {
            PerfCpuTemp.Text = "—";
            PerfCpuTemp.Foreground = texto;
        }
        var inicio = _infoSistema?.InicioSistema ?? DateTime.Now;
        var decorrido = DateTime.Now - inicio;
        if (decorrido.TotalDays >= 1) PerfCpuTempo.Text = $"{decorrido.Days}:{decorrido:hh\\:mm\\:ss}";
        else PerfCpuTempo.Text = $"{(int)decorrido.TotalHours}:{decorrido.Minutes:00}:{decorrido.Seconds:00}";

        var azul = new SolidColorBrush(Color.FromRgb(60, 190, 240));
        var area = new SolidColorBrush(Color.FromArgb(62, 40, 150, 210));
        GrafCpu.Maximo = 100;
        GrafCpu.CorGrade = RecursoBrush("GridLine");
        GrafCpu.CorFundo = RecursoBrush("ChartBg");
        GrafCpu.CorTexto = RecursoBrush("TextSecondary");
        if (GrafCpu.Series.Count == 0) GrafCpu.Series.Add(new GraficoLinha.Serie());
        GrafCpu.Series[0].Cor = azul;
        GrafCpu.Series[0].Preenchimento = area;
        GrafCpu.AtualizarSeries(_histCpu);
    }

    private void AtualizarMemoria(DesempenhoLeitura d, Brush texto)
    {
        PerfMemEmUso.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaEmUsoBytes);
        PerfMemDisponivel.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaDisponivelBytes);
        PerfMemConfirmado.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaConfirmadaBytes);
        PerfMemCache.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaEmCacheBytes);
        PerfMemPaginavel.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaReservadaPaginavel);
        PerfMemNaoPaginavel.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaReservadaNaoPaginavel);
        PerfMemTotalTitulo.Text = FormatacaoPtBr.MemoriaMB(_infoSistema?.MemoriaTotalBytes ?? d.MemoriaTotalBytes);
        var azul = new SolidColorBrush(Color.FromRgb(70, 140, 255));
        var area = new SolidColorBrush(Color.FromArgb(66, 40, 90, 220));
        GrafMemoria.Maximo = 100;
        GrafMemoria.CorGrade = RecursoBrush("GridLine");
        GrafMemoria.CorFundo = RecursoBrush("ChartBg");
        GrafMemoria.CorTexto = RecursoBrush("TextSecondary");
        if (GrafMemoria.Series.Count == 0) GrafMemoria.Series.Add(new GraficoLinha.Serie());
        GrafMemoria.Series[0].Cor = azul;
        GrafMemoria.Series[0].Preenchimento = area;
        GrafMemoria.AtualizarSeries(_histMemoria);
    }

    private void AtualizarGpu(DesempenhoLeitura d, Brush texto)
    {
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PerfGpuUtil.Text = FormatacaoPtBr.PercentualTotal(d.GpuPercentual);
        PerfGpu3dTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotor3d);
        PerfGpuCopyTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotorCopy);
        PerfGpuEncodeTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotorEncode);
        PerfGpuDecodeTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotorDecode);
        long totalVram = d.GpuDedicadaTotalBytes > 0 ? d.GpuDedicadaTotalBytes : 12288L * 1024 * 1024;
        PerfGpuMemTotal.Text = $"{FormatacaoPtBr.MemoriaMB(d.GpuDedicadaBytes)}, {FormatacaoPtBr.MemoriaMB(d.GpuCompartilhadaBytes)}";
        PerfGpuDedicada.Text = FormatacaoPtBr.MemoriaMB(d.GpuDedicadaBytes) + " / " + FormatacaoPtBr.MemoriaMB(totalVram);
        PerfGpuCompartilhada.Text = FormatacaoPtBr.MemoriaMB(d.GpuCompartilhadaBytes) + " / " + FormatacaoPtBr.MemoriaMB(totalVram);
        if (_ultimaSensores is { GpuTemTemperatura: true })
        {
            PerfGpuTemp.Text = TemperatureTexto(_ultimaSensores.TemperaturaGpu);
            PerfGpuTemp.Foreground = BrushTemperatura(_ultimaSensores.TemperaturaGpu);
        }
        else if (d.GpuTemTemperatura)
        {
            PerfGpuTemp.Text = TemperatureTexto(d.GpuTemperatura);
            PerfGpuTemp.Foreground = BrushTemperatura(d.GpuTemperatura);
        }
        if (_ultimaSensores?.PotenciaGpuW is double pot) PerfGpuPotencia.Text = pot.ToString("0.0", pt) + " W";
        if (_ultimaSensores?.ClockGpuMhz is double clock) PerfGpuClock.Text = clock.ToString("0") + " MHz";
        PerfGpuDriver.Text = _infoSistema?.GpuDriverVersao ?? "—";

        Color corGpu = Color.FromRgb(150, 120, 255);
        Color cor3d = Color.FromRgb(224, 86, 154);
        Color corCopy = Color.FromRgb(96, 170, 255);
        Color corEnc = Color.FromRgb(70, 200, 150);
        Color corDec = Color.FromRgb(240, 180, 70);
        InscreverCor(GrafGpu3d, cor3d);
        InscreverCor(GrafGpuCopy, corCopy);
        InscreverCor(GrafGpuEncode, corEnc);
        InscreverCor(GrafGpuDecode, corDec);
        foreach (var g in new[] { GrafGpu3d, GrafGpuCopy, GrafGpuEncode, GrafGpuDecode })
        {
            g.Maximo = 100;
            g.CorGrade = RecursoBrush("GridLine");
            g.CorFundo = RecursoBrush("ChartBg");
        }
        GrafGpu3d.AtualizarSeries(_histGpu3d);
        GrafGpuCopy.AtualizarSeries(_histGpuCopy);
        GrafGpuEncode.AtualizarSeries(_histGpuEncode);
        GrafGpuDecode.AtualizarSeries(_histGpuDecode);
    }

    private static void InscreverCor(GraficoLinha grafico, Color cor)
    {
        var pincel = new SolidColorBrush(cor);
        pincel.Freeze();
        var area = new SolidColorBrush(Color.FromArgb(40, cor.R, cor.G, cor.B));
        area.Freeze();
        if (grafico.Series.Count == 0)
        {
            grafico.Series.Add(new GraficoLinha.Serie { Cor = pincel, Preenchimento = area });
        }
        else
        {
            grafico.Series[0].Cor = pincel;
            grafico.Series[0].Preenchimento = area;
        }
    }

    private void AtualizarRede(DesempenhoLeitura d, Brush texto)
    {
        string nome = _paginaPerf.StartsWith("Rede:") ? _paginaPerf[5..] : (d.Redes.FirstOrDefault()?.Nome ?? "");
        var rede = d.Redes.FirstOrDefault(r => r.Nome == nome) ?? d.Redes.FirstOrDefault();
        if (rede is null) return;
        PerfRedeEnvio.Text = FormatacaoPtBr.VelocidadeMbps(rede.EnvioBytesPorSegundo);
        PerfRedeReceb.Text = FormatacaoPtBr.VelocidadeMbps(rede.RecebimentoBytesPorSegundo);
        if (!_histRedeEnvio.TryGetValue(rede.Nome, out var he))
        {
            he = new HistoricoSimples(60);
            _histRedeEnvio[rede.Nome] = he;
            _histRedeReceb[rede.Nome] = new HistoricoSimples(60);
        }
        GrafRede.Maximo = Math.Max(125000, Math.Max(_histRedeEnvio[rede.Nome].Maximo(), _histRedeReceb[rede.Nome].Maximo()) * 1.1);
        GrafRede.CorGrade = RecursoBrush("GridLine");
        GrafRede.CorFundo = RecursoBrush("ChartBg");
        var envio = new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(70, 200, 150)), Nome = "Enviar" };
        var receb = new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(224, 86, 154)), Nome = "Receber" };
        GrafRede.AtualizarSeries(he, _histRedeReceb[rede.Nome]);
        PerfRedeIp.Text = ObterIpv4Principal();
    }

    private static string ObterIpv4Principal()
    {
        try
        {
            foreach (var ip in Dns.GetHostAddresses(Dns.GetHostName()))
            {
                if (ip.AddressFamily == AddressFamily.InterNetwork && !IPAddress.IsLoopback(ip))
                {
                    return ip.ToString();
                }
            }
        }
        catch { }
        return "—";
    }

    private void AtualizarDisco(DesempenhoLeitura d, Brush texto)
    {
        string chave = _paginaPerf.StartsWith("Disco:") ? _paginaPerf[6..] : "";
        var disco = d.Discos.FirstOrDefault(x => x.Chave == chave) ?? d.Discos.FirstOrDefault();
        if (disco is null) return;
        PerfDiscoTitulo.Text = disco.Letra.Length > 0 ? "Disco " + disco.Letra : "Disco";
        PerfDiscoModelo.Text = disco.Modelo;
        PerfDiscoAtiv.Text = FormatacaoPtBr.PercentualTotal(disco.AtividadePercentual);
        PerfDiscoResposta.Text = disco.TempoRespostaMs < 1 ? disco.TempoRespostaMs.ToString("0.00", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " ms" : disco.TempoRespostaMs.ToString("0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " ms";
        PerfDiscoLeitura.Text = VelocidadeArquivo(disco.LeituraBytesPorSegundo);
        PerfDiscoEscrita.Text = VelocidadeArquivo(disco.EscritaBytesPorSegundo);
        PerfDiscoCapacidade.Text = disco.CapacidadeBytes > 0 ? Math.Round(disco.CapacidadeBytes / 1073741824.0) + " GB" : "—";
        PerfDiscoSistema.Text = "Disco do sistema: " + (disco.DiscoDoSistema ? "Sim" : "Não");
        PerfDiscoTipo.Text = "Tipo: " + disco.Tipo;
        if (!_histDiscoAtiv.TryGetValue(disco.Chave, out var ha))
        {
            ha = new HistoricoSimples(60);
            _histDiscoAtiv[disco.Chave] = ha;
            _histDiscoLeitura[disco.Chave] = new HistoricoSimples(60);
            _histDiscoEscrita[disco.Chave] = new HistoricoSimples(60);
        }
        var verde = Color.FromRgb(123, 211, 59);
        GrafDiscoAtividade.Maximo = 100;
        GrafDiscoAtividade.CorGrade = RecursoBrush("GridLine");
        GrafDiscoAtividade.CorFundo = RecursoBrush("ChartBg");
        InscreverCor(GrafDiscoAtividade, verde);
        GrafDiscoAtividade.AtualizarSeries(ha);
        GrafDiscoTaxa.Maximo = Math.Max(1048576, Math.Max(_histDiscoLeitura[disco.Chave].Maximo(), _histDiscoEscrita[disco.Chave].Maximo()) * 1.1);
        GrafDiscoTaxa.CorGrade = RecursoBrush("GridLine");
        GrafDiscoTaxa.CorFundo = RecursoBrush("ChartBg");
        GrafDiscoTaxa.AtualizarSeries(_histDiscoLeitura[disco.Chave], _histDiscoEscrita[disco.Chave]);
    }

    private static string VelocidadeArquivo(double bytesPorSegundo)
    {
        double kb = bytesPorSegundo / 1024.0;
        if (kb < 1024) return kb < 10 ? kb.ToString("0.0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " KB/s" : Math.Round(kb).ToString("0") + " KB/s";
        double mb = kb / 1024.0;
        return mb.ToString("0.0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " MB/s";
    }

    private static string TemperatureTexto(double valor)
    {
        return Math.Round(valor).ToString("0") + " °C";
    }

    private static Brush BrushTemperatura(double celsius)
    {
        if (celsius >= 85) return new SolidColorBrush(Color.FromRgb(232, 100, 90));
        if (celsius >= 70) return new SolidColorBrush(Color.FromRgb(240, 170, 60));
        return new SolidColorBrush(Color.FromRgb(200, 225, 255));
    }
}
