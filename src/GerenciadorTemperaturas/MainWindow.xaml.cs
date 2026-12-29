using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using GerenciadorTemperaturas.Conversores;
using GerenciadorTemperaturas.Services;
using Microsoft.Win32;

namespace GerenciadorTemperaturas;

public partial class MainWindow : Window
{
    private enum Pagina
    {
        Processos,
        Desempenho,
        Temperaturas,
        Historico,
        Inicializacao,
        Usuarios,
        Detalhes,
        Servicos,
        Configuracoes,
    }

    private readonly ConfiguracoesApp _config;
    private readonly Dictionary<Pagina, Button> _botoesNav;
    private readonly Dictionary<Pagina, Border> _acentos;
    private readonly Dictionary<Pagina, FrameworkElement> _paineis;
    private readonly Dictionary<Pagina, string> _titulos;
    private readonly List<TextBlock> _rotulosNav;
    private Pagina _paginaAtual = Pagina.Processos;
    private bool _colapsada;
    private bool _carregando = true;

    [DllImport("dwmapi.dll")]
    private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int valor, int tamanho);

    public MainWindow()
    {
        InitializeComponent();
        _config = ConfiguracoesApp.Carregar();

        _botoesNav = new Dictionary<Pagina, Button>
        {
            [Pagina.Processos] = NavProcessos,
            [Pagina.Desempenho] = NavDesempenho,
            [Pagina.Temperaturas] = NavTemperaturas,
            [Pagina.Historico] = NavHistorico,
            [Pagina.Inicializacao] = NavInicializacao,
            [Pagina.Usuarios] = NavUsuarios,
            [Pagina.Detalhes] = NavDetalhes,
            [Pagina.Servicos] = NavServicos,
            [Pagina.Configuracoes] = NavConfiguracoes,
        };
        _acentos = new Dictionary<Pagina, Border>
        {
            [Pagina.Processos] = AccentProcessos,
            [Pagina.Desempenho] = AccentDesempenho,
            [Pagina.Temperaturas] = AccentTemperaturas,
            [Pagina.Historico] = AccentHistorico,
            [Pagina.Inicializacao] = AccentInicializacao,
            [Pagina.Usuarios] = AccentUsuarios,
            [Pagina.Detalhes] = AccentDetalhes,
            [Pagina.Servicos] = AccentServicos,
            [Pagina.Configuracoes] = AccentConfiguracoes,
        };
        _paineis = new Dictionary<Pagina, FrameworkElement>
        {
            [Pagina.Processos] = PnlProcessos,
            [Pagina.Desempenho] = PnlDesempenho,
            [Pagina.Temperaturas] = PnlTemperaturas,
            [Pagina.Historico] = PnlHistorico,
            [Pagina.Inicializacao] = PnlInicializacao,
            [Pagina.Usuarios] = PnlUsuarios,
            [Pagina.Detalhes] = PnlDetalhes,
            [Pagina.Servicos] = PnlServicos,
            [Pagina.Configuracoes] = PnlConfiguracoes,
        };
        _titulos = new Dictionary<Pagina, string>
        {
            [Pagina.Processos] = "Processos",
            [Pagina.Desempenho] = "Desempenho",
            [Pagina.Temperaturas] = "Temperaturas",
            [Pagina.Historico] = "Histórico de aplicativos",
            [Pagina.Inicializacao] = "Aplicativos de inicialização",
            [Pagina.Usuarios] = "Usuários",
            [Pagina.Detalhes] = "Detalhes",
            [Pagina.Servicos] = "Serviços",
            [Pagina.Configuracoes] = "Configurações",
        };
        _rotulosNav = new List<TextBlock>
        {
            LblProcessos, LblDesempenho, LblTemperaturas, LblHistorico,
            LblInicializacao, LblUsuarios, LblDetalhes, LblServicos, LblConfiguracoes,
        };

        foreach (var par in _botoesNav)
        {
            AutomationProperties.SetName(par.Value, _titulos[par.Key]);
            par.Value.MouseEnter += Nav_MouseEnter;
            par.Value.MouseLeave += Nav_MouseLeave;
        }

        Topmost = _config.SempreVisivel;
        InicializarConfiguracoes();
        Pagina inicial = Pagina.Processos;
        if (Enum.TryParse(_config.PaginaInicial, out Pagina lida))
        {
            inicial = lida;
        }
        IrPara(inicial);

        InicializarListas();
        Loaded += (_, _) =>
        {
            AplicarTema();
            IrPara(_paginaAtual);
            _ = Task.Run(() =>
            {
                try
                {
                    _sensorSampler.Abrir();
                    var leitura = _sensorSampler.Ler();
                    _sensoresProntos = true;
                    Dispatcher.Invoke(() => _ultimaSensores = leitura);
                }
                catch { }
            });
        };
        StateChanged += (_, _) => AtualizarGlifoMaximizar();
        SystemEvents.UserPreferenceChanged += (_, _) =>
            Dispatcher.Invoke(() => { if (_config.Tema == "Sistema") AplicarTema(); });
        MouseLeftButtonDown += Janela_MouseLeftButtonDown;
    }

    private void InicializarConfiguracoes()
    {
        _carregando = true;
        SelecionarItem(CmbTema, _config.Tema switch
        {
            "Claro" => "Claro",
            "Escuro" => "Escuro",
            _ => "Usar a configuração do sistema",
        });
        SelecionarItem(CmbPaginaInicial, _config.PaginaInicial);
        SelecionarItem(CmbVelocidade, _config.VelocidadeAtualizacao);
        ChkSempreVisivel.IsChecked = _config.SempreVisivel;
        ChkMinimizarEmUso.IsChecked = _config.MinimizarEmUso;
        ChkOcultarAoMinimizar.IsChecked = _config.OcultarAoMinimizar;
        ChkNomeCompleto.IsChecked = _config.MostrarNomeCompletoDaConta;
        ChkHistoricoTodos.IsChecked = _config.MostrarHistoricoDeTodosOsProcessos;
        ChkPerguntarEficiencia.IsChecked = _config.PerguntarAntesDoModoDeEficiencia;
        _carregando = false;
    }

    private static void SelecionarItem(ComboBox combo, string texto)
    {
        foreach (var item in combo.Items)
        {
            if (item is ComboBoxItem cbi && cbi.Content?.ToString() == texto)
            {
                combo.SelectedItem = cbi;
                return;
            }
        }
        combo.SelectedIndex = 0;
    }

    private string? TextoSelecionado(ComboBox combo)
    {
        return (combo.SelectedItem as ComboBoxItem)?.Content?.ToString();
    }

    private void AplicarTema()
    {
        bool escuro = _config.Tema switch
        {
            "Escuro" => true,
            "Claro" => false,
            _ => TemaDoSistemaEscuro(),
        };
        var recurso = new ResourceDictionary
        {
            Source = new Uri(escuro ? "Themes/Dark.xaml" : "Themes/Light.xaml", UriKind.Relative),
        };
        var dicionarios = Application.Current.Resources.MergedDictionaries;
        if (dicionarios.Count > 0)
        {
            dicionarios[0] = recurso;
        }
        else
        {
            dicionarios.Add(recurso);
        }
        AplicarModoEscuroNaMoldura(escuro);
        MapaCalorConverter.LimparCache();
        if (_ultimaLeitura.Count > 0)
        {
            AtualizarListas();
        }
        if (_cartoesTemp.Count > 0)
        {
            foreach (var c in _cartoesTemp)
            {
                foreach (var sensor in c.Sensores)
                {
                    // Força a reavaliação das cores após a troca de tema.
                    sensor.Valor = sensor.Valor;
                }
            }
        }
        if (_cartoes.Count > 0)
        {
            foreach (var c in _cartoes.Values)
            {
                c.Mini.CorFundo = RecursoBrush("ChartBg");
                c.Mini.CorGrade = RecursoBrush("GridLine");
                c.Mini.CorTexto = RecursoBrush("TextSecondary");
                c.Mini.InvalidateVisual();
            }
            if (_ultimoDesempenho is not null)
            {
                RedesenharGraficosPerf();
            }
        }
    }

    private static bool TemaDoSistemaEscuro()
    {
        try
        {
            using var chave = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            var valor = chave?.GetValue("AppsUseLightTheme") as int?;
            // Sem a chave, o Windows novo costuma estar no tema claro.
            return valor == 0;
        }
        catch
        {
            return false;
        }
    }

    private void AplicarModoEscuroNaMoldura(bool escuro)
    {
        try
        {
            IntPtr hwnd = new WindowInteropHelper(this).Handle;
            if (hwnd != IntPtr.Zero)
            {
                int v = escuro ? 1 : 0;
                DwmSetWindowAttribute(hwnd, 20, ref v, sizeof(int));
            }
        }
        catch
        {
            // A moldura nativa é apenas um acabamento. Nada quebra sem ela.
        }
    }

    private void IrPara(Pagina pagina)
    {
        _paginaAtual = pagina;
        TxtTituloPagina.Text = _titulos[pagina];
        foreach (var par in _paineis)
        {
            par.Value.Visibility = par.Key == pagina ? Visibility.Visible : Visibility.Collapsed;
        }
        foreach (var par in _botoesNav)
        {
            bool selecionado = par.Key == pagina;
            DefinirFundoNav(par.Value, selecionado);
            _acentos[par.Key].Visibility = selecionado ? Visibility.Visible : Visibility.Hidden;
        }
        GrpProcessos.Visibility = pagina == Pagina.Processos ? Visibility.Visible : Visibility.Collapsed;
        GrpDetalhes.Visibility = pagina == Pagina.Detalhes ? Visibility.Visible : Visibility.Collapsed;
        GrpInicializacao.Visibility = pagina == Pagina.Inicializacao ? Visibility.Visible : Visibility.Collapsed;
        GrpUsuarios.Visibility = pagina == Pagina.Usuarios ? Visibility.Visible : Visibility.Collapsed;
        GrpServicos.Visibility = pagina == Pagina.Servicos ? Visibility.Visible : Visibility.Collapsed;
        AoMudarPagina(pagina);
    }

    private void DefinirFundoNav(Button botao, bool selecionado)
    {
        var fundo = botao.Template?.FindName("bd", botao) as Border;
        if (fundo is null)
        {
            return;
        }
        fundo.Background = selecionado
            ? (Brush)Application.Current.TryFindResource("SelectedBg")!
            : Brushes.Transparent;
    }

    private bool EhBotaoSelecionado(Button botao)
    {
        return _botoesNav.TryGetValue(_paginaAtual, out var atual) && ReferenceEquals(atual, botao);
    }

    private void Nav_MouseEnter(object sender, MouseEventArgs e)
    {
        if (sender is Button botao && !EhBotaoSelecionado(botao))
        {
            var fundo = botao.Template?.FindName("bd", botao) as Border;
            if (fundo is not null)
            {
                fundo.Background = (Brush)Application.Current.TryFindResource("HoverBg")!;
            }
        }
    }

    private void Nav_MouseLeave(object sender, MouseEventArgs e)
    {
        if (sender is Button botao)
        {
            DefinirFundoNav(botao, EhBotaoSelecionado(botao));
        }
    }

    private void Nav_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button botao && botao.Tag is string tag && Enum.TryParse(tag, out Pagina pagina))
        {
            IrPara(pagina);
        }
    }

    private void BtnMenu_Click(object sender, RoutedEventArgs e)
    {
        _colapsada = !_colapsada;
        ColNav.Width = new GridLength(_colapsada ? 56 : 232);
        foreach (var rotulo in _rotulosNav)
        {
            rotulo.Visibility = _colapsada ? Visibility.Collapsed : Visibility.Visible;
        }
    }

    private void TxtBuscar_TextChanged(object sender, TextChangedEventArgs e)
    {
        LblBuscarDica.Visibility = string.IsNullOrEmpty(TxtBuscar.Text) ? Visibility.Visible : Visibility.Collapsed;
        AtualizarListas();
        AplicarFiltroHistorico();
    }

    private void BtnMinimizar_Click(object sender, RoutedEventArgs e)
    {
        WindowState = WindowState.Minimized;
    }

    private void BtnMaximizar_Click(object sender, RoutedEventArgs e)
    {
        AlternarMaximizar();
    }

    private void AlternarMaximizar()
    {
        WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
    }

    private void AtualizarGlifoMaximizar()
    {
        BtnMaximizar.Content = WindowState == WindowState.Maximized ? "\uE923" : "\uE922";
    }

    private void BtnFechar_Click(object sender, RoutedEventArgs e)
    {
        Close();
    }

    private void Janela_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
    {
        if (e.ClickCount != 2)
        {
            return;
        }
        if (e.Source is Button || e.Source is TextBox || e.Source is ComboBox)
        {
            return;
        }
        var pos = e.GetPosition(this);
        if (pos.Y < 46)
        {
            AlternarMaximizar();
        }
    }

    private void BtnExecutarNovaTarefa_Click(object sender, RoutedEventArgs e)
    {
        AbrirNovaTarefa();
    }

    private void CmbTema_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_carregando)
        {
            return;
        }
        _config.Tema = TextoSelecionado(CmbTema) switch
        {
            "Claro" => "Claro",
            "Escuro" => "Escuro",
            _ => "Sistema",
        };
        _config.Salvar();
        AplicarTema();
    }

    private void CmbPaginaInicial_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_carregando)
        {
            return;
        }
        _config.PaginaInicial = TextoSelecionado(CmbPaginaInicial) ?? "Processos";
        _config.Salvar();
    }

    private void CmbVelocidade_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_carregando)
        {
            return;
        }
        _config.VelocidadeAtualizacao = TextoSelecionado(CmbVelocidade) ?? "Normal";
        _config.Salvar();
        if (_timer is not null && _timer.IsEnabled)
        {
            _timer.Interval = TimeSpan.FromMilliseconds(_config.IntervaloMs);
        }
    }

    private void ChkSempreVisivel_Changed(object sender, RoutedEventArgs e)
    {
        if (_carregando)
        {
            return;
        }
        _config.SempreVisivel = ChkSempreVisivel.IsChecked == true;
        Topmost = _config.SempreVisivel;
        _config.Salvar();
    }

    private void ChkOpcoes_Changed(object sender, RoutedEventArgs e)
    {
        if (_carregando)
        {
            return;
        }
        _config.MinimizarEmUso = ChkMinimizarEmUso.IsChecked == true;
        _config.OcultarAoMinimizar = ChkOcultarAoMinimizar.IsChecked == true;
        _config.MostrarNomeCompletoDaConta = ChkNomeCompleto.IsChecked == true;
        _config.MostrarHistoricoDeTodosOsProcessos = ChkHistoricoTodos.IsChecked == true;
        _config.PerguntarAntesDoModoDeEficiencia = ChkPerguntarEficiencia.IsChecked == true;
        _config.Salvar();
        AplicarFiltroHistorico();
    }
}
