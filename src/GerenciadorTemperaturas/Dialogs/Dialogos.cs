using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Dialogs;

public static class Dialogos
{
    private static Brush Recurso(string chave)
    {
        return (Brush)Application.Current.TryFindResource(chave)!;
    }

    private static Window CriarJanela(Window? dono, string titulo, double largura)
    {
        var janela = new Window
        {
            Title = titulo,
            Width = largura,
            SizeToContent = SizeToContent.Height,
            WindowStyle = WindowStyle.None,
            ResizeMode = ResizeMode.NoResize,
            ShowInTaskbar = false,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            Owner = dono,
            Background = Recurso("ContentBg"),
        };
        var raiz = new Border
        {
            BorderBrush = Recurso("BorderBrush"),
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(8),
            Background = Recurso("ContentBg"),
        };
        janela.Content = raiz;
        return janela;
    }

    private static Border Moldura(Window janela)
    {
        return (Border)janela.Content;
    }

    private static Button BotaoGhost(string texto)
    {
        var botao = new Button
        {
            Content = texto,
            Padding = new Thickness(14, 6, 14, 6),
            MinWidth = 88,
            Background = Brushes.Transparent,
            BorderThickness = new Thickness(0),
            Foreground = Recurso("TextPrimary"),
            FontSize = 13,
            Cursor = System.Windows.Input.Cursors.Hand,
        };
        botao.Style = (Style)Application.Current.TryFindResource("GhostButton")!;
        return botao;
    }

    private static Button BotaoPrimario(string texto)
    {
        var botao = new Button
        {
            Content = texto,
            Padding = new Thickness(14, 6, 14, 6),
            MinWidth = 88,
            FontSize = 13,
            Cursor = System.Windows.Input.Cursors.Hand,
            BorderThickness = new Thickness(0),
            Foreground = Brushes.White,
            Background = new SolidColorBrush(Color.FromRgb(0, 103, 192)),
        };
        botao.Template = ModeloBotaoArredondado();
        var gatilho = new System.Windows.Style(typeof(Button));
        return botao;
    }

    private static ControlTemplate ModeloBotaoArredondado()
    {
        var template = new ControlTemplate(typeof(Button));
        var fabrica = new FrameworkElementFactory(typeof(Border));
        fabrica.Name = "bd";
        fabrica.SetValue(Border.BackgroundProperty, new TemplateBindingExtension(Button.BackgroundProperty));
        fabrica.SetValue(Border.CornerRadiusProperty, new CornerRadius(4));
        fabrica.SetValue(Border.PaddingProperty, new TemplateBindingExtension(Button.PaddingProperty));
        var apresentador = new FrameworkElementFactory(typeof(ContentPresenter));
        apresentador.SetValue(ContentPresenter.HorizontalAlignmentProperty, HorizontalAlignment.Center);
        apresentador.SetValue(ContentPresenter.VerticalAlignmentProperty, VerticalAlignment.Center);
        fabrica.AppendChild(apresentador);
        template.VisualTree = fabrica;
        return template;
    }

    private static StackPanel LinhaBotoes(params Button[] botoes)
    {
        var painel = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
        foreach (var botao in botoes)
        {
            botao.Margin = new Thickness(8, 0, 0, 0);
            painel.Children.Add(botao);
        }
        return painel;
    }

    public static bool Confirmar(Window? dono, string titulo, string mensagem, string textoConfirmar)
    {
        var janela = CriarJanela(dono, titulo, 480);
        var grade = new Grid();
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.Margin = new Thickness(24, 18, 24, 18);

        var tituloTexto = new TextBlock { Text = titulo, FontSize = 16, FontWeight = FontWeights.SemiBold, Foreground = Recurso("TextPrimary") };
        Grid.SetRow(tituloTexto, 0);
        grade.Children.Add(tituloTexto);

        var mensagemTexto = new TextBlock
        {
            Text = mensagem,
            FontSize = 13,
            TextWrapping = TextWrapping.Wrap,
            Foreground = Recurso("TextPrimary"),
            Margin = new Thickness(0, 10, 0, 0),
            LineHeight = 19,
        };
        Grid.SetRow(mensagemTexto, 1);
        grade.Children.Add(mensagemTexto);

        var cancelar = BotaoGhost("Cancelar");
        cancelar.Click += (_, _) => { janela.DialogResult = false; janela.Close(); };
        var confirmar = BotaoPrimario(textoConfirmar);
        confirmar.Click += (_, _) => { janela.DialogResult = true; janela.Close(); };
        var linha = LinhaBotoes(cancelar, confirmar);
        linha.Margin = new Thickness(0, 18, 0, 0);
        Grid.SetRow(linha, 2);
        grade.Children.Add(linha);

        Moldura(janela).Child = grade;
        janela.Loaded += (_, _) => confirmar.Focus();
        return janela.ShowDialog() == true;
    }

    public static void Aviso(Window? dono, string titulo, string mensagem)
    {
        var janela = CriarJanela(dono, titulo, 440);
        var grade = new Grid();
        grade.Margin = new Thickness(24, 18, 24, 18);
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        var tituloTexto = new TextBlock { Text = titulo, FontSize = 15, FontWeight = FontWeights.SemiBold, Foreground = Recurso("TextPrimary") };
        Grid.SetRow(tituloTexto, 0);
        grade.Children.Add(tituloTexto);
        var mensagemTexto = new TextBlock
        {
            Text = mensagem,
            FontSize = 13,
            TextWrapping = TextWrapping.Wrap,
            Foreground = Recurso("TextPrimary"),
            Margin = new Thickness(0, 10, 0, 0),
            LineHeight = 19,
        };
        Grid.SetRow(mensagemTexto, 1);
        grade.Children.Add(mensagemTexto);
        var ok = BotaoPrimario("OK");
        ok.Click += (_, _) => { janela.DialogResult = true; janela.Close(); };
        var linha = LinhaBotoes(ok);
        linha.Margin = new Thickness(0, 18, 0, 0);
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        Grid.SetRow(linha, 2);
        grade.Children.Add(linha);
        Moldura(janela).Child = grade;
        janela.Loaded += (_, _) => ok.Focus();
        janela.ShowDialog();
    }

    public sealed record ResultadoNovaTarefa(string Comando, bool ComoAdministrador);

    public static ResultadoNovaTarefa? NovaTarefa(Window? dono, List<string> historico)
    {
        var janela = CriarJanela(dono, "Criar nova tarefa", 520);
        var grade = new Grid();
        grade.Margin = new Thickness(24, 18, 24, 18);
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

        var tituloTexto = new TextBlock
        {
            Text = "Digite o nome de um programa, pasta, documento ou recurso da Internet e o Windows o abrirá para você.",
            FontSize = 13,
            TextWrapping = TextWrapping.Wrap,
            Foreground = Recurso("TextPrimary"),
            LineHeight = 19,
        };
        Grid.SetRow(tituloTexto, 0);
        grade.Children.Add(tituloTexto);

        var linhaAbrir = new Grid { Margin = new Thickness(0, 16, 0, 0) };
        linhaAbrir.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        linhaAbrir.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var rotulo = new TextBlock { Text = "Abrir:", FontSize = 13, Foreground = Recurso("TextPrimary"), VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 10, 0) };
        Grid.SetColumn(rotulo, 0);
        linhaAbrir.Children.Add(rotulo);
        var combo = new ComboBox
        {
            IsEditable = true,
            FontSize = 13,
            Height = 32,
            Foreground = Recurso("TextPrimary"),
            Background = Recurso("CardBg"),
            BorderBrush = Recurso("BorderBrush"),
        };
        foreach (string item in historico) combo.Items.Add(item);
        Grid.SetColumn(combo, 1);
        linhaAbrir.Children.Add(combo);
        Grid.SetRow(linhaAbrir, 1);
        grade.Children.Add(linhaAbrir);

        var administrativo = new CheckBox
        {
            Content = "Criar esta tarefa com privilégios administrativos",
            FontSize = 13,
            Foreground = Recurso("TextPrimary"),
            Margin = new Thickness(52, 10, 0, 0),
        };
        Grid.SetRow(administrativo, 2);
        grade.Children.Add(administrativo);

        ResultadoNovaTarefa? resultado = null;
        var procurar = BotaoGhost("Procurar...");
        procurar.Click += (_, _) =>
        {
            var dialogo = new OpenFileDialog { Title = "Procurar", CheckFileExists = true };
            if (dialogo.ShowDialog() == true)
            {
                combo.Text = "\"" + dialogo.FileName + "\"";
            }
        };
        var cancelar = BotaoGhost("Cancelar");
        cancelar.Click += (_, _) => { janela.DialogResult = false; janela.Close(); };
        var ok = BotaoPrimario("OK");
        ok.IsEnabled = false;
        combo.AddHandler(System.Windows.Controls.TextBox.TextChangedEvent, new TextChangedEventHandler((_, _) => ok.IsEnabled = !string.IsNullOrWhiteSpace(combo.Text)));
        ok.Click += (_, _) =>
        {
            resultado = new ResultadoNovaTarefa(combo.Text.Trim(), administrativo.IsChecked == true);
            janela.DialogResult = true;
            janela.Close();
        };
        var linha = LinhaBotoes(procurar, cancelar, ok);
        linha.Margin = new Thickness(0, 18, 0, 0);
        Grid.SetRow(linha, 3);
        grade.Children.Add(linha);

        Moldura(janela).Child = grade;
        janela.Loaded += (_, _) => combo.Focus();
        return janela.ShowDialog() == true ? resultado : null;
    }

    public static IntPtr? Afinidade(Window? dono, string nomeProcesso, IntPtr mascaraAtual, int quantidade)
    {
        var janela = CriarJanela(dono, "Afinidade do processador", 440);
        var grade = new Grid();
        grade.Margin = new Thickness(24, 18, 24, 18);
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

        var tituloTexto = new TextBlock
        {
            Text = $"Processadores permitidos para {nomeProcesso}",
            FontSize = 13,
            TextWrapping = TextWrapping.Wrap,
            Foreground = Recurso("TextPrimary"),
            LineHeight = 19,
        };
        Grid.SetRow(tituloTexto, 0);
        grade.Children.Add(tituloTexto);

        var painel = new WrapPanel { Margin = new Thickness(0, 14, 0, 0), MaxWidth = 400 };
        var caixas = new List<CheckBox>();
        long mascara = mascaraAtual.ToInt64();
        for (int i = 0; i < quantidade; i++)
        {
            var caixa = new CheckBox
            {
                Content = $"CPU {i}",
                FontSize = 13,
                Foreground = Recurso("TextPrimary"),
                Margin = new Thickness(0, 0, 18, 8),
                IsChecked = (mascara & (1L << i)) != 0,
                MinWidth = 76,
            };
            caixas.Add(caixa);
            painel.Children.Add(caixa);
        }
        Grid.SetRow(painel, 1);
        grade.Children.Add(painel);

        IntPtr? resultado = null;
        var cancelar = BotaoGhost("Cancelar");
        cancelar.Click += (_, _) => { janela.DialogResult = false; janela.Close(); };
        var ok = BotaoPrimario("OK");
        ok.Click += (_, _) =>
        {
            long nova = 0;
            for (int i = 0; i < caixas.Count; i++)
            {
                if (caixas[i].IsChecked == true) nova |= 1L << i;
            }
            if (nova == 0)
            {
                MessageBox.Show("Selecione ao menos um processador.", "Afinidade do processador", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }
            resultado = new IntPtr(nova);
            janela.DialogResult = true;
            janela.Close();
        };
        var linha = LinhaBotoes(cancelar, ok);
        linha.Margin = new Thickness(0, 14, 0, 0);
        Grid.SetRow(linha, 2);
        grade.Children.Add(linha);

        Moldura(janela).Child = grade;
        return janela.ShowDialog() == true ? resultado : null;
    }

    public static bool[]? SelecionarColunas(Window? dono, string titulo, List<(string Nome, bool Ligado)> opcoes)
    {
        var janela = CriarJanela(dono, titulo, 360);
        var grade = new Grid();
        grade.Margin = new Thickness(24, 18, 24, 18);
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

        var tituloTexto = new TextBlock
        {
            Text = titulo,
            FontSize = 15,
            FontWeight = FontWeights.SemiBold,
            Foreground = Recurso("TextPrimary"),
            Margin = new Thickness(0, 0, 0, 12),
        };
        Grid.SetRow(tituloTexto, 0);
        grade.Children.Add(tituloTexto);

        var pilha = new StackPanel();
        var caixas = new List<CheckBox>();
        foreach (var opcao in opcoes)
        {
            var caixa = new CheckBox
            {
                Content = opcao.Nome,
                IsChecked = opcao.Ligado,
                FontSize = 13,
                Foreground = Recurso("TextPrimary"),
                Margin = new Thickness(0, 4, 0, 4),
            };
            caixas.Add(caixa);
            pilha.Children.Add(caixa);
        }
        Grid.SetRow(pilha, 1);
        grade.Children.Add(pilha);

        var espaco = new StackPanel { Margin = new Thickness(0, 16, 0, 0) };
        Grid.SetRow(espaco, 2);
        grade.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grade.Children.Add(espaco);
        bool[]? resultado = null;
        var cancelar = BotaoGhost("Cancelar");
        cancelar.Click += (_, _) => { janela.DialogResult = false; janela.Close(); };
        var ok = BotaoPrimario("OK");
        ok.Click += (_, _) =>
        {
            resultado = caixas.Select(c => c.IsChecked == true).ToArray();
            janela.DialogResult = true;
            janela.Close();
        };
        var linha = LinhaBotoes(cancelar, ok);
        Grid.SetRow(linha, 2);
        espaco.Children.Add(linha);

        Moldura(janela).Child = grade;
        return janela.ShowDialog() == true ? resultado : null;
    }
}
