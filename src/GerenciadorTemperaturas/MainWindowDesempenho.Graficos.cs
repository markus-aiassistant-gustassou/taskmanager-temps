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
    private static readonly Dictionary<string, (Brush Cor, Brush Area)> CacheCoresSerie = new(StringComparer.Ordinal);
    private static readonly Dictionary<Color, (Brush Cor, Brush Area)> CacheCores = new();
    private string? _ipPrincipalCache;

    private static Brush CriarCongelado(Color cor)
    {
        var pincel = new SolidColorBrush(cor);
        pincel.Freeze();
        return pincel;
    }

    private static readonly Brush AzulCpu = CriarCongelado(Color.FromRgb(60, 190, 240));
    private static readonly Brush AreaCpu = CriarCongelado(Color.FromArgb(62, 40, 150, 210));
    private static readonly Brush AzulMemoria = CriarCongelado(Color.FromRgb(70, 140, 255));
    private static readonly Brush AreaMemoria = CriarCongelado(Color.FromArgb(66, 40, 90, 220));
    private static readonly Brush TempAlta = CriarCongelado(Color.FromRgb(232, 100, 90));
    private static readonly Brush TempMedia = CriarCongelado(Color.FromRgb(240, 170, 60));
    private static readonly Brush TempBaixa = CriarCongelado(Color.FromRgb(200, 225, 255));

    private static void InscreverCorSerie(GraficoLinha grafico, string hex)
    {
        if (!CacheCoresSerie.TryGetValue(hex, out var par))
        {
            Color cor = (Color)ColorConverter.ConvertFromString(hex);
            par = (CriarCongelado(cor), CriarCongelado(Color.FromArgb(70, cor.R, cor.G, cor.B)));
            CacheCoresSerie[hex] = par;
        }
        var pincel = par.Cor;
        var area = par.Area;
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
        if (d is null) return;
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

        if (PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.Visibility == Visibility.Visible) AtualizarCpu(d, texto);
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.Visibility == Visibility.Visible) AtualizarMemoria(d, texto);
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.Visibility == Visibility.Visible) AtualizarGpu(d, texto);
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.Visibility == Visibility.Visible) AtualizarRede(d, texto);
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.Visibility == Visibility.Visible) AtualizarDisco(d, texto);
    }

    private void AtualizarCabecalhoInfo()
    {
        var info = _infoSistema;
        if (info is null) return;
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuNome.Text = info.NomeCpu;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuBase.Text = info.VelocidadeBaseGhz.ToString("0.00", pt) + " GHz";
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuNucleos.Text = info.NucleosFisicos.ToString();
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuLogicos.Text = info.ProcessadoresLogicos.ToString();
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuVirt.Text = info.Virtualizacao;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuL1.Text = info.CacheL1;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuL2.Text = info.CacheL2;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuL3.Text = info.CacheL3;
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemTotalTitulo.Text = FormatacaoPtBr.MemoriaMB(info.MemoriaTotalBytes).Replace(" MB", " MB");
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemVel.Text = info.MemoriaVelocidadeMts.ToString("0") + " MT/s";
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemSlots.Text = info.MemoriaSlotsTotais > 0 ? $"{info.MemoriaSlotsUsados} de {info.MemoriaSlotsTotais}" : "—";
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemFormato.Text = info.MemoriaFormato;
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemReservada.Text = FormatacaoPtBr.MemoriaMB(0);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuNome.Text = !string.IsNullOrWhiteSpace(_ultimoDesempenho?.GpuNome) ? _ultimoDesempenho!.GpuNome : info.NomeGpu;
    }

    private void AtualizarCpu(DesempenhoLeitura d, Brush texto)
    {
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuUtil.Text = FormatacaoPtBr.PercentualTotal(d.CpuPercentual);
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuVel.Text = d.CpuVelocidadeGhz.ToString("0.00", pt) + " GHz";
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuProc.Text = d.Processos > 0 ? d.Processos.ToString() : (_ultimosTotais.Processos > 0 ? _ultimosTotais.Processos.ToString() : _ultimaLeitura.Count.ToString());
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuThreads.Text = d.Threads > 0 ? d.Threads.ToString() : (_ultimosTotais.Threads > 0 ? _ultimosTotais.Threads.ToString() : _ultimaLeitura.Sum(i => i.Threads).ToString());
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuHandles.Text = d.Identificadores > 0 ? d.Identificadores.ToString("0", pt) : (_ultimosTotais.Identificadores > 0 ? _ultimosTotais.Identificadores.ToString("0", pt) : _ultimaLeitura.Sum(i => i.Identificadores).ToString("0", pt));
        if (_ultimaSensores is { CpuTemTemperatura: true })
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuTemp.Text = TemperatureTexto(_ultimaSensores.TemperaturaCpu);
            PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuTemp.Foreground = BrushTemperatura(_ultimaSensores.TemperaturaCpu);
        }
        else
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuTemp.Text = "—";
            PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuTemp.Foreground = texto;
        }
        var inicio = _infoSistema?.InicioSistema ?? DateTime.Now;
        var decorrido = DateTime.Now - inicio;
        if (decorrido.TotalDays >= 1) PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuTempo.Text = $"{decorrido.Days}:{decorrido:hh\\:mm\\:ss}";
        else PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.PerfCpuTempo.Text = $"{(int)decorrido.TotalHours}:{decorrido.Minutes:00}:{decorrido.Seconds:00}";

        var azul = AzulCpu;
        var area = AreaCpu;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.Maximo = 100;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.CorGrade = RecursoBrush("GridLine");
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.CorFundo = RecursoBrush("ChartBg");
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.CorTexto = RecursoBrush("TextSecondary");
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.Series.Count == 0) PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.Series.Add(new GraficoLinha.Serie());
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.Series[0].Cor = azul;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.Series[0].Preenchimento = area;
        PaginaDesempenhoView.PainelDesempenhoView.PerfCpuView.GrafCpu.AtualizarSeries(_histCpu);
    }

    private void AtualizarMemoria(DesempenhoLeitura d, Brush texto)
    {
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemEmUso.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaEmUsoBytes);
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemDisponivel.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaDisponivelBytes);
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemConfirmado.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaConfirmadaBytes);
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemCache.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaEmCacheBytes);
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemPaginavel.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaReservadaPaginavel);
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemNaoPaginavel.Text = FormatacaoPtBr.MemoriaMB(d.MemoriaReservadaNaoPaginavel);
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.PerfMemTotalTitulo.Text = FormatacaoPtBr.MemoriaMB(_infoSistema?.MemoriaTotalBytes ?? d.MemoriaTotalBytes);
        var azul = AzulMemoria;
        var area = AreaMemoria;
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.Maximo = 100;
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.CorGrade = RecursoBrush("GridLine");
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.CorFundo = RecursoBrush("ChartBg");
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.CorTexto = RecursoBrush("TextSecondary");
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.Series.Count == 0) PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.Series.Add(new GraficoLinha.Serie());
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.Series[0].Cor = azul;
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.Series[0].Preenchimento = area;
        PaginaDesempenhoView.PainelDesempenhoView.PerfMemoriaView.GrafMemoria.AtualizarSeries(_histMemoria);
    }

    private void AtualizarGpu(DesempenhoLeitura d, Brush texto)
    {
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuUtil.Text = FormatacaoPtBr.PercentualTotal(d.GpuPercentual);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpu3dTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotor3d);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuCopyTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotorCopy);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuEncodeTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotorEncode);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuDecodeTxt.Text = FormatacaoPtBr.PercentualTotal(d.GpuMotorDecode);
        long totalVram = d.GpuDedicadaTotalBytes;
        string dedicadaTexto = totalVram > 0
            ? FormatacaoPtBr.MemoriaMB(d.GpuDedicadaBytes) + " / " + FormatacaoPtBr.MemoriaMB(totalVram)
            : FormatacaoPtBr.MemoriaMB(d.GpuDedicadaBytes);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuMemTotal.Text = dedicadaTexto;
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuDedicada.Text = dedicadaTexto;
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuCompartilhada.Text = FormatacaoPtBr.MemoriaMB(d.GpuCompartilhadaBytes);
        if (_ultimaSensores is { GpuTemTemperatura: true })
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuTemp.Text = TemperatureTexto(_ultimaSensores.TemperaturaGpu);
            PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuTemp.Foreground = BrushTemperatura(_ultimaSensores.TemperaturaGpu);
        }
        else if (d.GpuTemTemperatura)
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuTemp.Text = TemperatureTexto(d.GpuTemperatura);
            PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuTemp.Foreground = BrushTemperatura(d.GpuTemperatura);
        }
        if (_ultimaSensores?.PotenciaGpuW is double pot) PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuPotencia.Text = pot.ToString("0.0", pt) + " W";
        if (_ultimaSensores?.ClockGpuMhz is double clock) PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuClock.Text = clock.ToString("0") + " MHz";
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.PerfGpuDriver.Text = _infoSistema?.GpuDriverVersao ?? "—";

        Color corGpu = Color.FromRgb(150, 120, 255);
        Color cor3d = Color.FromRgb(224, 86, 154);
        Color corCopy = Color.FromRgb(96, 170, 255);
        Color corEnc = Color.FromRgb(70, 200, 150);
        Color corDec = Color.FromRgb(240, 180, 70);
        InscreverCor(PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpu3d, cor3d);
        InscreverCor(PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuCopy, corCopy);
        InscreverCor(PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuEncode, corEnc);
        InscreverCor(PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuDecode, corDec);
        foreach (var g in new[] { PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpu3d, PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuCopy, PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuEncode, PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuDecode })
        {
            g.Maximo = 100;
            g.CorGrade = RecursoBrush("GridLine");
            g.CorFundo = RecursoBrush("ChartBg");
        }
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpu3d.AtualizarSeries(_histGpu3d);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuCopy.AtualizarSeries(_histGpuCopy);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuEncode.AtualizarSeries(_histGpuEncode);
        PaginaDesempenhoView.PainelDesempenhoView.PerfGpuView.GrafGpuDecode.AtualizarSeries(_histGpuDecode);
    }

    private static void InscreverCor(GraficoLinha grafico, Color cor)
    {
        if (!CacheCores.TryGetValue(cor, out var par))
        {
            par = (CriarCongelado(cor), CriarCongelado(Color.FromArgb(40, cor.R, cor.G, cor.B)));
            CacheCores[cor] = par;
        }
        var pincel = par.Cor;
        var area = par.Area;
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
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.PerfRedeEnvio.Text = FormatacaoPtBr.VelocidadeMbps(rede.EnvioBytesPorSegundo);
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.PerfRedeReceb.Text = FormatacaoPtBr.VelocidadeMbps(rede.RecebimentoBytesPorSegundo);
        if (!_histRedeEnvio.TryGetValue(rede.Nome, out var he))
        {
            he = new HistoricoSimples(60);
            _histRedeEnvio[rede.Nome] = he;
            _histRedeReceb[rede.Nome] = new HistoricoSimples(60);
        }
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.Maximo = Math.Max(125000, Math.Max(_histRedeEnvio[rede.Nome].Maximo(), _histRedeReceb[rede.Nome].Maximo()) * 1.1);
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.CorGrade = RecursoBrush("GridLine");
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.CorFundo = RecursoBrush("ChartBg");
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.Series.Count == 0)
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(70, 200, 150)), Nome = "Enviar" });
            PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(224, 86, 154)), Nome = "Receber" });
        }
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.GrafRede.AtualizarSeries(he, _histRedeReceb[rede.Nome]);
        PaginaDesempenhoView.PainelDesempenhoView.PerfRedeView.PerfRedeIp.Text = _ipPrincipalCache ??= ObterIpv4Principal();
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
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoTitulo.Text = disco.Letra.Length > 0 ? "Disco " + disco.Letra : "Disco";
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoModelo.Text = disco.Modelo;
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoAtiv.Text = FormatacaoPtBr.PercentualTotal(disco.AtividadePercentual);
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoResposta.Text = disco.TempoRespostaMs < 1 ? disco.TempoRespostaMs.ToString("0.00", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " ms" : disco.TempoRespostaMs.ToString("0", System.Globalization.CultureInfo.GetCultureInfo("pt-BR")) + " ms";
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoLeitura.Text = VelocidadeArquivo(disco.LeituraBytesPorSegundo);
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoEscrita.Text = VelocidadeArquivo(disco.EscritaBytesPorSegundo);
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoCapacidade.Text = disco.CapacidadeBytes > 0 ? Math.Round(disco.CapacidadeBytes / 1073741824.0) + " GB" : "—";
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoSistema.Text = "Disco do sistema: " + (disco.DiscoDoSistema ? "Sim" : "Não");
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.PerfDiscoTipo.Text = "Tipo: " + disco.Tipo;
        if (!_histDiscoAtiv.TryGetValue(disco.Chave, out var ha))
        {
            ha = new HistoricoSimples(60);
            _histDiscoAtiv[disco.Chave] = ha;
            _histDiscoLeitura[disco.Chave] = new HistoricoSimples(60);
            _histDiscoEscrita[disco.Chave] = new HistoricoSimples(60);
        }
        var verde = Color.FromRgb(123, 211, 59);
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoAtividade.Maximo = 100;
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoAtividade.CorGrade = RecursoBrush("GridLine");
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoAtividade.CorFundo = RecursoBrush("ChartBg");
        InscreverCor(PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoAtividade, verde);
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoAtividade.AtualizarSeries(ha);
        if (PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.Series.Count == 0)
        {
            PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(123, 211, 59)), Nome = "Leitura" });
            PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(240, 160, 60)), Nome = "Gravação" });
        }
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.Maximo = Math.Max(1048576, Math.Max(_histDiscoLeitura[disco.Chave].Maximo(), _histDiscoEscrita[disco.Chave].Maximo()) * 1.1);
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.CorGrade = RecursoBrush("GridLine");
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.CorFundo = RecursoBrush("ChartBg");
        PaginaDesempenhoView.PainelDesempenhoView.PerfDiscoView.GrafDiscoTaxa.AtualizarSeries(_histDiscoLeitura[disco.Chave], _histDiscoEscrita[disco.Chave]);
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
        if (celsius >= 85) return TempAlta;
        if (celsius >= 70) return TempMedia;
        return TempBaixa;
    }
}
