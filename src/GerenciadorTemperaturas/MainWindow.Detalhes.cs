using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using GerenciadorTemperaturas.Core.Sampling;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private int _detalhesVersao;
    private int _detalhesPidAtual;
    private string _detalhesCaminhoSel = "";
    private string _detalhesLinhaSel = "";

    private void AbrirDetalhes(ProcessoLinha linha)
    {
        _detalhesPidAtual = linha.Pid;
        int versao = ++_detalhesVersao;
        TxtDetalhesTitulo.Text = linha.NomeAmigavel;
        AutomationProperties.SetLiveSetting(PainelDetalhesConteudo, AutomationLiveSetting.Polite);
        PainelDetalhes.Visibility = Visibility.Visible;
        PainelDetalhesConteudo.Children.Clear();
        AdicionarTextoDetalhe("Lendo detalhes de " + linha.NomeAmigavel + "...");
        int pid = linha.Pid;
        DateTime inicio = linha.Inicio;
        var amostra = _ultimaLeitura.ToList();
        _ = CarregarDetalhesAsync(pid, inicio, amostra, versao);
    }

    private async Task CarregarDetalhesAsync(int pid, DateTime inicio, List<GerenciadorTemperaturas.Core.Models.ProcessoLeitura> amostra, int versao)
    {
        ProcessoDetalhes? detalhes = null;
        try
        {
            detalhes = await Task.Run(() => ProcessoDetalhesSampler.Ler(pid, inicio, amostra));
        }
        catch
        {
            detalhes = null;
        }
        if (versao != _detalhesVersao || PainelDetalhes.Visibility != Visibility.Visible) return;

        PainelDetalhesConteudo.Children.Clear();
        if (detalhes is null)
        {
            AdicionarTextoDetalhe("Este processo não existe mais ou não pôde ser lido.");
            return;
        }

        _detalhesCaminhoSel = detalhes.Caminho;
        _detalhesLinhaSel = detalhes.LinhaComando;

        var botoes = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 12) };
        botoes.Children.Add(BotaoDetalhe("Copiar caminho", detalhes.Caminho.Length > 0, () => CopiarTexto(detalhes.Caminho)));
        botoes.Children.Add(BotaoDetalhe("Copiar linha de comando", detalhes.LinhaComando.Length > 0, () => CopiarTexto(detalhes.LinhaComando)));
        botoes.Children.Add(BotaoDetalhe("Abrir local do arquivo", detalhes.Caminho.Length > 0,
            () => Services.AcoesProcesso.AbrirLocalDoArquivo(detalhes.Caminho)));
        PainelDetalhesConteudo.Children.Add(botoes);

        AdicionarLinhaDetalhe("Processo", detalhes.Nome + " (" + detalhes.Pid + ")");
        AdicionarLinhaDetalhe("Caminho", ValorOuIndisponivel(detalhes.Caminho));
        AdicionarLinhaDetalhe("Linha de comando", ValorOuIndisponivel(detalhes.LinhaComando));
        AdicionarLinhaDetalhe("Início", detalhes.Inicio == default
            ? "Não disponível"
            : detalhes.Inicio.ToLocalTime().ToString("dd/MM/yyyy HH:mm:ss"));
        AdicionarLinhaDetalhe("Processo pai", detalhes.PaiNome.Length > 0
            ? detalhes.PaiNome + " (" + detalhes.PaiPid + ")"
            : detalhes.PaiPid > 0 ? detalhes.PaiPid.ToString() : "Não disponível");
        AdicionarLinhaDetalhe("Processos filhos", detalhes.Filhos.Count == 0
            ? "Nenhum filho encontrado"
            : string.Join("\n", detalhes.Filhos));
        AdicionarLinhaDetalhe("Serviços", detalhes.Servicos.Count == 0
            ? "Nenhum serviço associado"
            : string.Join("\n", detalhes.Servicos));
        AdicionarLinhaDetalhe("Editor (arquivo)", ValorOuIndisponivel(detalhes.Editor));
        AdicionarLinhaDetalhe("Assinatura digital", detalhes.Publicador.Length > 0
            ? detalhes.AssinaturaEstado + " — " + detalhes.Publicador
            : detalhes.AssinaturaEstado);

        var aviso = new TextBlock
        {
            Text = "A linha de comando pode conter senhas ou dados sensíveis passados como argumento. Ela aparece só neste painel e não é gravada em nenhum arquivo.",
            TextWrapping = TextWrapping.Wrap,
            Foreground = RecursoBrush("TextSecondary"),
            FontSize = 11,
            Margin = new Thickness(0, 4, 0, 0),
        };
        PainelDetalhesConteudo.Children.Add(aviso);
    }

    private static string ValorOuIndisponivel(string valor)
    {
        return valor.Length > 0 ? valor : "Não disponível para este processo";
    }

    private Button BotaoDetalhe(string texto, bool habilitado, Action acao)
    {
        var botao = new Button
        {
            Content = texto,
            Style = (Style)FindResource("GhostButton"),
            IsEnabled = habilitado,
            Margin = new Thickness(0, 0, 8, 0),
            Padding = new Thickness(10, 4, 10, 4),
        };
        botao.Click += (_, _) => acao();
        AutomationProperties.SetName(botao, texto);
        return botao;
    }

    private static void CopiarTexto(string texto)
    {
        try { Clipboard.SetText(texto); } catch { }
    }

    private void AdicionarLinhaDetalhe(string titulo, string valor)
    {
        var pilha = new StackPanel { Margin = new Thickness(0, 0, 0, 10) };
        var rotulo = new TextBlock
        {
            Text = titulo,
            Style = (Style)FindResource("TituloOpcao"),
            Margin = new Thickness(0, 0, 0, 2),
        };
        var campo = new TextBox
        {
            Text = valor,
            IsReadOnly = true,
            Background = System.Windows.Media.Brushes.Transparent,
            BorderThickness = new Thickness(0),
            Foreground = RecursoBrush("TextPrimary"),
            FontSize = 13,
            TextWrapping = TextWrapping.Wrap,
            AcceptsReturn = true,
        };
        AutomationProperties.SetName(campo, titulo);
        pilha.Children.Add(rotulo);
        pilha.Children.Add(campo);
        PainelDetalhesConteudo.Children.Add(pilha);
    }

    private void AdicionarTextoDetalhe(string texto)
    {
        var bloco = new TextBlock
        {
            Text = texto,
            TextWrapping = TextWrapping.Wrap,
            Foreground = RecursoBrush("TextPrimary"),
            FontSize = 13,
        };
        PainelDetalhesConteudo.Children.Add(bloco);
    }

    private void FecharDetalhes()
    {
        _detalhesVersao++;
        _detalhesPidAtual = 0;
        PainelDetalhes.Visibility = Visibility.Collapsed;
    }

    private void BtnFecharDetalhes_Click(object sender, RoutedEventArgs e)
    {
        FecharDetalhes();
    }

    private void AtualizarDetalhesSeAberto()
    {
        if (PainelDetalhes.Visibility != Visibility.Visible) return;
        var lista = _paginaAtual == Pagina.Detalhes ? PaginaDetalhesView.LstDetalhes : PaginaProcessosView.LstProcessos;
        var selecionado = ProcessoSelecionado(lista);
        if (selecionado is not null && selecionado.Pid != _detalhesPidAtual)
        {
            AbrirDetalhes(selecionado);
        }
    }
}
