using System.Collections.ObjectModel;
using System.Windows;
using GerenciadorTemperaturas.Core.Sampling;
using GerenciadorTemperaturas.Services;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private readonly ObservableCollection<HistoricoLinha> _linhasHistorico = new();
    private List<ItemHistoricoAplicativo> _itensHistorico = new();
    private HistoricoAplicativosLeitura? _historicoLeitura;
    private DateTime? _historicoLidoEm;
    private string? _historicoErro;
    private bool _historicoErroGenerico;
    private bool _historicoCarregando;
    private int _historicoVersao;
    private DateTime? _historicoUltimaTentativa;

    private async Task CarregarHistoricoAsync(bool forcar)
    {
        if (_historicoCarregando)
        {
            return;
        }
        if (!forcar && _historicoUltimaTentativa.HasValue
            && DateTime.Now - _historicoUltimaTentativa.Value < TimeSpan.FromMinutes(5))
        {
            return;
        }
        _historicoCarregando = true;
        _historicoUltimaTentativa = DateTime.Now;
        int versao = ++_historicoVersao;
        if (_linhasHistorico.Count == 0)
        {
            PaginaHistoricoView.TxtHistoricoEstado.Text = "Lendo o histórico de aplicativos...";
            PaginaHistoricoView.TxtHistoricoEstado.Visibility = Visibility.Visible;
        }
        try
        {
            var leitura = await Task.Run(() => HistoricoSampler.Ler());
            if (versao != _historicoVersao)
            {
                return;
            }
            AplicarLeituraHistorico(leitura);
        }
        catch (HistoricoIndisponivelException ex)
        {
            if (versao != _historicoVersao)
            {
                return;
            }
            AplicarErroHistorico(ex.Message, generico: false);
        }
        catch (Exception ex)
        {
            if (versao != _historicoVersao)
            {
                return;
            }
            Diagnostico.Registrar("Historico.Carregar", ex);
            AplicarErroHistorico("Não foi possível ler o histórico de aplicativos. Tente novamente em alguns instantes.", generico: true);
        }
        finally
        {
            _historicoCarregando = false;
        }
    }

    private void AplicarLeituraHistorico(HistoricoAplicativosLeitura leitura)
    {
        _historicoLeitura = leitura;
        _historicoLidoEm = DateTime.Now;
        _historicoErro = null;
        _historicoErroGenerico = false;
        _itensHistorico = leitura.Itens;
        AplicarFiltroHistorico();
    }

    private void AplicarErroHistorico(string mensagem, bool generico)
    {
        _historicoLeitura = null;
        _historicoLidoEm = null;
        _historicoErro = mensagem;
        _historicoErroGenerico = generico;
        _itensHistorico = new List<ItemHistoricoAplicativo>();
        AplicarFiltroHistorico();
    }

    private void AplicarFiltroHistorico()
    {
        if (PaginaHistoricoView.LstHistorico is null || PaginaHistoricoView.TxtHistoricoEstado is null
            || PaginaHistoricoView.TxtHistoricoResumo is null || PaginaHistoricoView.BordaCabecalhoHistorico is null)
        {
            return;
        }
        string filtro = TxtBuscar?.Text ?? "";
        bool todos = _config.MostrarHistoricoDeTodosOsProcessos;
        var filtrados = _itensHistorico
            .Where(i => todos || i.Tipo == TipoAplicativoHistorico.Pacote)
            .Where(i => HistoricoAgregador.CorrespondeABusca(i.NomeExibicao, filtro)
                || HistoricoAgregador.CorrespondeABusca(i.Nome, filtro))
            .OrderBy(i => i.NomeExibicao, StringComparer.CurrentCultureIgnoreCase)
            .ToList();

        var existentes = _linhasHistorico.ToDictionary(l => l.Chave, StringComparer.Ordinal);
        var novas = new List<HistoricoLinha>();
        foreach (var item in filtrados)
        {
            if (!existentes.TryGetValue(item.Chave, out var linha))
            {
                linha = new HistoricoLinha { Chave = item.Chave };
            }
            linha.Nome = item.Nome;
            linha.NomeExibicao = item.NomeExibicao;
            linha.Tipo = item.Tipo;
            linha.CaminhoImagem = item.CaminhoImagem;
            linha.CpuSegundos = item.CpuSegundos;
            linha.BytesRede = item.BytesRede;
            linha.BytesNotificacoes = item.BytesNotificacoes;
            novas.Add(linha);
        }
        if (novas.Count != _linhasHistorico.Count || novas.Zip(_linhasHistorico).Any(p => p.First.Chave != p.Second.Chave))
        {
            _linhasHistorico.Clear();
            foreach (var l in novas)
            {
                _linhasHistorico.Add(l);
            }
        }

        bool temLinhas = _linhasHistorico.Count > 0;
        PaginaHistoricoView.LstHistorico.Visibility = temLinhas ? Visibility.Visible : Visibility.Collapsed;
        PaginaHistoricoView.BordaCabecalhoHistorico.Visibility = temLinhas ? Visibility.Visible : Visibility.Collapsed;
        PaginaHistoricoView.TxtHistoricoEstado.Visibility = temLinhas ? Visibility.Collapsed : Visibility.Visible;

        if (_historicoLeitura is not null)
        {
            string desde = _historicoLeitura.DesdeUtc.ToLocalTime().ToString("dd/MM/yyyy");
            string atualizado = _historicoLidoEm?.ToString("HH:mm:ss") ?? "";
            PaginaHistoricoView.TxtHistoricoResumo.Text = $"Uso dos últimos 30 dias, desde {desde} · atualizado às {atualizado}"
                + (_historicoLeitura.IncluiContasSistema ? "" : " · somente a sua conta");
        }
        else
        {
            PaginaHistoricoView.TxtHistoricoResumo.Text = "";
        }

        if (temLinhas)
        {
            PaginaHistoricoView.TxtHistoricoEstado.Text = "";
            return;
        }

        if (_historicoErro is not null)
        {
            PaginaHistoricoView.TxtHistoricoEstado.Text = _historicoErroGenerico
                ? _historicoErro
                : $"Não foi possível ler o histórico de aplicativos: {_historicoErro}. Verifique se o serviço de Política de Diagnóstico (DPS) do Windows está em execução.";
        }
        else if (_itensHistorico.Count == 0)
        {
            PaginaHistoricoView.TxtHistoricoEstado.Text = _historicoLeitura is null
                ? "Lendo o histórico de aplicativos..."
                : "Nenhum uso de aplicativos foi registrado nos últimos 30 dias.";
        }
        else if (!string.IsNullOrWhiteSpace(filtro))
        {
            PaginaHistoricoView.TxtHistoricoEstado.Text = "Nenhum aplicativo encontrado para a pesquisa.";
        }
        else
        {
            PaginaHistoricoView.TxtHistoricoEstado.Text = "Nenhum pacote foi registrado nos últimos 30 dias.";
        }
    }
}
