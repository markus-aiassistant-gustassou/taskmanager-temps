using System.Collections.ObjectModel;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Sampling;
using GerenciadorTemperaturas.Services;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private readonly ObservableCollection<CartaoTemperatura> _cartoesTemp = new();
    private CartaoTemperatura? _cardCpu, _cardGpu, _cardPlaca, _cardArmazenamento;
    private bool _pawnIoPerguntado;
    private bool _instalandoPawnIo;

    private void InicializarTemperaturas()
    {
        PaginaTemperaturasView.ListaCartoesTemperatura.ItemsSource = _cartoesTemp;
    }

    private void AtualizarTemperaturas(SensoresLeitura? s)
    {
        if (s is null || _paginaAtual != Pagina.Temperaturas)
        {
            return;
        }
        var pt = System.Globalization.CultureInfo.GetCultureInfo("pt-BR");
        if (_cartoesTemp.Count == 0)
        {
            _cardCpu = new CartaoTemperatura { Chave = "cpu", Titulo = "Processador" };
            _cardGpu = new CartaoTemperatura { Chave = "gpu", Titulo = "Placa de vídeo" };
            _cardPlaca = new CartaoTemperatura { Chave = "placa", Titulo = "Placa mãe e ventoinhas" };
            _cardArmazenamento = new CartaoTemperatura { Chave = "armazenamento", Titulo = "Armazenamento" };
            _cartoesTemp.Add(_cardCpu);
            _cartoesTemp.Add(_cardGpu);
            _cartoesTemp.Add(_cardPlaca);
            _cartoesTemp.Add(_cardArmazenamento);
        }

        AtualizarCartaoCpu(s, pt);
        AtualizarCartaoGpu(s, pt);
        AtualizarCartaoPlaca(s, pt);
        AtualizarCartaoArmazenamento(s, pt);

        bool driverAusente = !s.PawnIoInstalado;
        bool precisaInstalar = SensorSampler.PrecisaInstalarPawnIo(s.PawnIoInstalado, s.VersaoPawnIo);
        bool leituraFalhou = s.PawnIoInstalado && !s.CpuTemTemperatura;
        PaginaTemperaturasView.TempAvisoDriver.Visibility = precisaInstalar || leituraFalhou ? Visibility.Visible : Visibility.Collapsed;
        PaginaTemperaturasView.BtnInstalarPawnIo.Visibility = precisaInstalar ? Visibility.Visible : Visibility.Collapsed;
        if (driverAusente)
        {
            PaginaTemperaturasView.TempAvisoTexto.Text = "Para ver processador e placa mãe, instale o driver PawnIO ou use o botão Instalar PawnIO.";
        }
        else if (precisaInstalar)
        {
            PaginaTemperaturasView.TempAvisoTexto.Text = "O driver PawnIO está desatualizado. Atualize para ler processador e placa mãe.";
        }
        else if (leituraFalhou)
        {
            PaginaTemperaturasView.TempAvisoTexto.Text = "A leitura de processador e placa mãe não respondeu agora. Os demais sensores continuam funcionando.";
        }

        string agora = s.UltimaAtualizacao.ToString("HH:mm:ss", pt);
        string cpuTxt = s.CpuTemTemperatura ? Math.Round(s.TemperaturaCpu) + " °C" : "—";
        string gpuTxt = s.GpuTemTemperatura ? Math.Round(s.TemperaturaGpu) + " °C" : "—";
        PaginaTemperaturasView.TempResumoPrincipal.Text = $"Processador {cpuTxt}   ·   GPU {gpuTxt}   ·   {_infoSistema?.NomeCpu ?? ""}";
        string estadoLeitura = s.CpuTemTemperatura ? "Leitura ao vivo" : driverAusente ? "Leitura parcial (driver ausente)" : "Leitura parcial";
        PaginaTemperaturasView.TempResumoDetalhe.Text = estadoLeitura + $"  ·   atualizado às {agora}  ·  mínimo e máximo desde a abertura do aplicativo";
        VerificarPromptPawnIo(s);
    }

    private void VerificarPromptPawnIo(SensoresLeitura s)
    {
        if (_pawnIoPerguntado || _instalandoPawnIo) return;
        if (!SensorSampler.PrecisaInstalarPawnIo(s.PawnIoInstalado, s.VersaoPawnIo)) return;
        _pawnIoPerguntado = true;
        string texto = s.PawnIoInstalado
            ? "O driver PawnIO está desatualizado. Quer atualizar agora para ler a temperatura do processador?"
            : "O driver PawnIO não está instalado. Ele é o componente que permite ler a temperatura do processador. Quer instalar agora?";
        if (MessageBox.Show(this, texto, "PawnIO", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes)
        {
            _ = InstalarPawnIoAsync();
        }
    }

    internal void BtnInstalarPawnIo_Click(object sender, RoutedEventArgs e)
    {
        _ = InstalarPawnIoAsync();
    }

    private async Task InstalarPawnIoAsync()
    {
        if (_instalandoPawnIo) return;
        _instalandoPawnIo = true;
        try
        {
            int codigo = await Task.Run(() => PawnIoInstalador.Instalar());
            var leitura = await Task.Run(() =>
            {
                _sensorSampler.Recarregar();
                return _sensorSampler.Ler();
            });
            _ultimaSensores = leitura;
            if (_paginaAtual == Pagina.Temperaturas) AtualizarTemperaturas(leitura);
            if (codigo != 0 && !leitura.PawnIoInstalado)
            {
                MessageBox.Show(this, "A instalação do PawnIO não terminou como esperado. Tente de novo pelo botão Instalar PawnIO ou pelo winget install namazso.PawnIO.", "PawnIO", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, ex.Message, "PawnIO", MessageBoxButton.OK, MessageBoxImage.Warning);
        }
        finally
        {
            _instalandoPawnIo = false;
        }
    }

    private static LeituraSensor? Achar(List<LeituraSensor> lista, Func<LeituraSensor, bool> filtro)
    {
        return lista.FirstOrDefault(filtro);
    }

    private static void SincronizarSensores(CartaoTemperatura card, List<SensorLinha> desejados)
    {
        var atuais = card.Sensores.ToDictionary(l => l.ChaveSensor, StringComparer.Ordinal);
        var nova = new ObservableCollection<SensorLinha>();
        foreach (var d in desejados)
        {
            nova.Add(atuais.TryGetValue(d.ChaveSensor, out var ex) ? ex : d);
        }
        bool iguais = nova.Count == card.Sensores.Count
            && nova.Zip(card.Sensores).All(par => ReferenceEquals(par.First, par.Second));
        if (!iguais)
        {
            card.Sensores = nova;
        }
    }

    private void AtualizarCartaoCpu(SensoresLeitura s, System.Globalization.CultureInfo pt)
    {
        var card = _cardCpu!;
        card.Subtitulo = _infoSistema?.NomeCpu ?? "Processador";
        var pacote = Achar(s.Processador, x => x.Nome.Contains("Package", StringComparison.OrdinalIgnoreCase))
                     ?? Achar(s.Processador, x => x.Nome.Contains("Core Max", StringComparison.OrdinalIgnoreCase));
        if (pacote is not null)
        {
            card.ResumoTemperatura = Math.Round(pacote.Valor) + " °C";
            card.CorResumo = CorTemperaturaTexto(pacote.Valor);
            string extra = "";
            if (s.FrequenciaCpuGhz is double f) extra += f.ToString("0.00", pt) + " GHz";
            if (s.PotenciaCpuW is double p) extra += (extra.Length > 0 ? "  ·  " : "") + p.ToString("0.0", pt) + " W";
            card.ResumoSecundario = extra;
        }
        else
        {
            card.ResumoTemperatura = "—";
            card.ResumoSecundario = s.PawnIoInstalado ? "pacote não exposto" : "driver ausente";
            card.CorResumo = RecursoBrush("TextSecondary");
        }

        var desejados = new List<SensorLinha>();
        if (pacote is not null)
        {
            desejados.Add(new SensorLinha { ChaveSensor = pacote.Id, Nome = "Pacote do processador", Unidade = "°C" });
        }
        foreach (var item in s.Processador.Where(x => x.Nome.Contains("CPU Core #", StringComparison.OrdinalIgnoreCase) && !x.Nome.Contains("Distance", StringComparison.OrdinalIgnoreCase)))
        {
            desejados.Add(new SensorLinha { ChaveSensor = item.Id, Nome = item.Nome.Replace("CPU ", ""), Unidade = "°C" });
        }
        if (desejados.Count == 0)
        {
            desejados.Add(new SensorLinha { ChaveSensor = "vazio", Nome = "Nenhum sensor de processador disponível", Unidade = "°C", EhBarra = false });
        }
        SincronizarSensores(card, desejados);
        foreach (var sensor in card.Sensores)
        {
            var item = s.Processador.FirstOrDefault(x => x.Id == sensor.ChaveSensor);
            if (item is not null) sensor.Atualizar(item.Valor, item.Minimo, item.Maximo);
        }
    }

    private void AtualizarCartaoGpu(SensoresLeitura s, System.Globalization.CultureInfo pt)
    {
        var card = _cardGpu!;
        card.Subtitulo = _infoSistema?.NomeGpu ?? "Placa de vídeo";
        var nucleo = Achar(s.PlacaDeVideo, x => x.Nome.Contains("GPU Core", StringComparison.OrdinalIgnoreCase));
        if (nucleo is not null)
        {
            card.ResumoTemperatura = Math.Round(nucleo.Valor) + " °C";
            card.CorResumo = CorTemperaturaTexto(nucleo.Valor);
            string extra = "";
            if (s.ClockGpuMhz is double c) extra += c.ToString("0") + " MHz";
            if (s.PotenciaGpuW is double p) extra += (extra.Length > 0 ? "  ·  " : "") + p.ToString("0.0", pt) + " W";
            card.ResumoSecundario = extra;
        }
        else
        {
            card.ResumoTemperatura = "—";
            card.ResumoSecundario = "sensor não exposto";
            card.CorResumo = RecursoBrush("TextSecondary");
        }

        var desejados = new List<SensorLinha>();
        foreach (var nome in new[] { "GPU Core", "GPU Hot Spot", "GPU Memory Junction" })
        {
            var item = Achar(s.PlacaDeVideo, x => x.Nome.Equals(nome, StringComparison.OrdinalIgnoreCase));
            if (item is not null)
            {
                desejados.Add(new SensorLinha { ChaveSensor = item.Id, Nome = NomeAmigavelGpu(item.Nome), Unidade = "°C" });
            }
        }
        if (desejados.Count == 0)
        {
            desejados.Add(new SensorLinha { ChaveSensor = "vazio", Nome = "Nenhum sensor de placa de vídeo disponível", Unidade = "°C", EhBarra = false });
        }
        SincronizarSensores(card, desejados);
        foreach (var sensor in card.Sensores)
        {
            var item = s.PlacaDeVideo.FirstOrDefault(x => x.Id == sensor.ChaveSensor);
            if (item is not null) sensor.Atualizar(item.Valor, item.Minimo, item.Maximo);
        }
    }

    private static string NomeAmigavelGpu(string nome)
    {
        if (nome.Contains("Hot Spot", StringComparison.OrdinalIgnoreCase)) return "Hotspot";
        if (nome.Contains("Memory Junction", StringComparison.OrdinalIgnoreCase)) return "Memória da GPU";
        return "Núcleo da GPU";
    }

    private void AtualizarCartaoPlaca(SensoresLeitura s, System.Globalization.CultureInfo pt)
    {
        var card = _cardPlaca!;
        card.Subtitulo = (_infoSistema?.PlacaMae ?? "Placa mãe") + (s.PlacaMae.Count > 0 ? "  ·  chip ITE IT8688E" : "");

        var desejados = new List<SensorLinha>();
        foreach (var item in s.PlacaMae)
        {
            string nome = item.Nome;
            if (nome.StartsWith("Temperature #", StringComparison.OrdinalIgnoreCase)) nome = "Temperatura " + nome.Substring(12);
            desejados.Add(new SensorLinha { ChaveSensor = item.Id, Nome = nome, Unidade = "°C" });
        }
        foreach (var item in s.Ventoinhas)
        {
            desejados.Add(new SensorLinha { ChaveSensor = item.Id, Nome = item.Nome.Replace("Fan #", "Ventoinha "), Unidade = "RPM", LimiteAlerta = 9999, LimiteCritico = 9999 });
        }
        if (desejados.Count == 0)
        {
            desejados.Add(new SensorLinha { ChaveSensor = "vazio", Nome = "Nenhum sensor da placa mãe disponível", Unidade = "°C", EhBarra = false });
        }
        SincronizarSensores(card, desejados);
        foreach (var sensor in card.Sensores)
        {
            var lista = sensor.Unidade == "RPM" ? s.Ventoinhas : s.PlacaMae;
            var item = lista.FirstOrDefault(x => x.Id == sensor.ChaveSensor);
            if (item is not null) sensor.Atualizar(item.Valor, item.Minimo, item.Maximo);
        }

        if (s.PlacaMae.Count > 0)
        {
            double maior = s.PlacaMae.Max(x => x.Valor);
            card.ResumoTemperatura = Math.Round(maior) + " °C";
            card.CorResumo = CorTemperaturaTexto(maior);
            card.ResumoSecundario = s.Ventoinhas.Count > 0
                ? string.Join("  ·  ", s.Ventoinhas.Select(x => Math.Round(x.Valor) + " RPM"))
                : "sem leitura de ventoinha";
        }
        else
        {
            card.ResumoTemperatura = "—";
            card.ResumoSecundario = s.DriverDisponivel ? "placa mãe sem sensores" : "driver ausente";
            card.CorResumo = RecursoBrush("TextSecondary");
        }
    }

    private void AtualizarCartaoArmazenamento(SensoresLeitura s, System.Globalization.CultureInfo pt)
    {
        var card = _cardArmazenamento!;
        var discos = s.Armazenamento;

        var desejados = discos
            .Select(item => new SensorLinha { ChaveSensor = item.Id, Nome = item.Hardware, Unidade = "°C", LimiteAlerta = 65, LimiteCritico = 75 })
            .ToList();
        if (desejados.Count == 0)
        {
            desejados.Add(new SensorLinha { ChaveSensor = "vazio", Nome = "Nenhum disco com sensor disponível", Unidade = "°C", EhBarra = false });
        }
        SincronizarSensores(card, desejados);
        card.Subtitulo = discos.Count > 0 ? "Discos deste computador" : "";
        foreach (var sensor in card.Sensores)
        {
            var item = s.Armazenamento.FirstOrDefault(x => x.Id == sensor.ChaveSensor);
            if (item is not null) sensor.Atualizar(item.Valor, item.Minimo, item.Maximo);
        }

        if (discos.Count > 0)
        {
            var maior = discos.OrderByDescending(d => d.Valor).First();
            card.ResumoTemperatura = Math.Round(maior.Valor) + " °C";
            card.CorResumo = CorTemperaturaTexto(maior.Valor);
            card.ResumoSecundario = discos.Count > 1 ? $"{discos.Count} discos" : "";
        }
        else
        {
            card.ResumoTemperatura = "—";
            card.ResumoSecundario = "sem sensores";
            card.CorResumo = RecursoBrush("TextSecondary");
        }
    }

    private static Brush Congelar(Color cor)
    {
        var b = new SolidColorBrush(cor);
        b.Freeze();
        return b;
    }

    private static readonly Brush TempTextoAlta = Congelar(Color.FromRgb(235, 110, 100));
    private static readonly Brush TempTextoMedia = Congelar(Color.FromRgb(242, 178, 72));
    private static readonly Brush TempTextoBaixa = Congelar(Color.FromRgb(120, 196, 255));

    private static Brush CorTemperaturaTexto(double valor)
    {
        return valor >= 88 ? TempTextoAlta : valor >= 75 ? TempTextoMedia : TempTextoBaixa;
    }
}
