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
        PerfMemSlots.Text = info.MemoriaSlotsTotais > 0 ? $"{info.MemoriaSlotsUsados} de {info.MemoriaSlotsTotais}" : "—";
        PerfMemFormato.Text = info.MemoriaFormato;
        PerfMemReservada.Text = FormatacaoPtBr.MemoriaMB(0);
        PerfGpuNome.Text = !string.IsNullOrWhiteSpace(_ultimoDesempenho?.GpuNome) ? _ultimoDesempenho!.GpuNome : info.NomeGpu;
    }

    private void AtualizarCpu(DesempenhoLeitura d, Brush texto)
    {
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        PerfCpuUtil.Text = FormatacaoPtBr.PercentualTotal(d.CpuPercentual);
        PerfCpuVel.Text = d.CpuVelocidadeGhz.ToString("0.00", pt) + " GHz";
        PerfCpuProc.Text = d.Processos > 0 ? d.Processos.ToString() : (_ultimosTotais.Processos > 0 ? _ultimosTotais.Processos.ToString() : _ultimaLeitura.Count.ToString());
        PerfCpuThreads.Text = d.Threads > 0 ? d.Threads.ToString() : (_ultimosTotais.Threads > 0 ? _ultimosTotais.Threads.ToString() : _ultimaLeitura.Sum(i => i.Threads).ToString());
        PerfCpuHandles.Text = d.Identificadores > 0 ? d.Identificadores.ToString("0", pt) : (_ultimosTotais.Identificadores > 0 ? _ultimosTotais.Identificadores.ToString("0", pt) : _ultimaLeitura.Sum(i => i.Identificadores).ToString("0", pt));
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

        var azul = AzulCpu;
        var area = AreaCpu;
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
        var azul = AzulMemoria;
        var area = AreaMemoria;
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
        long totalVram = d.GpuDedicadaTotalBytes;
        string dedicadaTexto = totalVram > 0
            ? FormatacaoPtBr.MemoriaMB(d.GpuDedicadaBytes) + " / " + FormatacaoPtBr.MemoriaMB(totalVram)
            : FormatacaoPtBr.MemoriaMB(d.GpuDedicadaBytes);
        PerfGpuMemTotal.Text = dedicadaTexto;
        PerfGpuDedicada.Text = dedicadaTexto;
        PerfGpuCompartilhada.Text = FormatacaoPtBr.MemoriaMB(d.GpuCompartilhadaBytes);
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
        if (GrafRede.Series.Count == 0)
        {
            GrafRede.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(70, 200, 150)), Nome = "Enviar" });
            GrafRede.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(224, 86, 154)), Nome = "Receber" });
        }
        GrafRede.AtualizarSeries(he, _histRedeReceb[rede.Nome]);
        PerfRedeIp.Text = _ipPrincipalCache ??= ObterIpv4Principal();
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
        if (GrafDiscoTaxa.Series.Count == 0)
        {
            GrafDiscoTaxa.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(123, 211, 59)), Nome = "Leitura" });
            GrafDiscoTaxa.Series.Add(new GraficoLinha.Serie { Cor = new SolidColorBrush(Color.FromRgb(240, 160, 60)), Nome = "Gravação" });
        }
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
        if (celsius >= 85) return TempAlta;
        if (celsius >= 70) return TempMedia;
        return TempBaixa;
    }
}
