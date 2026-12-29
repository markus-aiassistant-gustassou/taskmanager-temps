using System.Collections.ObjectModel;
using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Data;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using GerenciadorTemperaturas.Conversores;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Sampling;
using GerenciadorTemperaturas.Dialogs;
using GerenciadorTemperaturas.Services;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    public static readonly DependencyProperty MostrarGpuMemoriaProperty =
        DependencyProperty.Register(nameof(MostrarGpuMemoria), typeof(bool), typeof(MainWindow), new PropertyMetadata(false));

    public static readonly DependencyProperty MostrarGpuMotorProperty =
        DependencyProperty.Register(nameof(MostrarGpuMotor), typeof(bool), typeof(MainWindow), new PropertyMetadata(false));

    public bool MostrarGpuMemoria
    {
        get => (bool)GetValue(MostrarGpuMemoriaProperty);
        set => SetValue(MostrarGpuMemoriaProperty, value);
    }

    public bool MostrarGpuMotor
    {
        get => (bool)GetValue(MostrarGpuMotorProperty);
        set => SetValue(MostrarGpuMotorProperty, value);
    }

    private enum ColunaProc { Nome, Status, Cpu, Memoria, Disco, Rede, GpuMemoria, GpuMotor }
    private enum ColunaDet { Nome, Pid, Status, Usuario, Cpu, Memoria, Arquitetura, Descricao }

    private readonly ProcessoSampler _sampler = new();
    private DispatcherTimer? _timer;
    private bool _amostrando;
    private List<ProcessoLeitura> _ultimaLeitura = new();
    private TotaisSistema _ultimosTotais = new();
    private readonly ObservableCollection<object> _linhasProcessos = new();
    private readonly ObservableCollection<object> _linhasDetalhes = new();
    private readonly Dictionary<int, ProcessoLinha> _linhasPorPid = new();
    private readonly Dictionary<string, GrupoLinha> _gruposPorChave = new(StringComparer.Ordinal);
    private readonly HashSet<string> _gruposExpandidos = new(StringComparer.Ordinal) { "NT Kernel & System" };
    private List<string> _assinaturaProc = new();
    private List<string> _assinaturaDet = new();
    private ColunaProc _colunaProc = ColunaProc.Memoria;
    private bool _descProc = true;
    private ColunaDet _colunaDet = ColunaDet.Nome;
    private bool _descDet;

    private void InicializarListas()
    {
        DataContext = this;
        LstProcessos.ItemsSource = _linhasProcessos;
        LstDetalhes.ItemsSource = _linhasDetalhes;
        LstProcessos.ItemTemplateSelector = new SeletorTemplateProcessos
        {
            GrupoTemplate = (DataTemplate)FindResource("TplGrupoProcessos"),
            ItemTemplate = (DataTemplate)FindResource("TplItemProcessos"),
        };
        LstDetalhes.ItemTemplate = (DataTemplate)FindResource("TplDetalhes");

        foreach (var lista in new[] { LstProcessos, LstDetalhes })
        {
            var menu = new ContextMenu { Style = (Style)FindResource("EstiloMenu") };
            menu.Opened += MenuContexto_Opening;
            lista.ContextMenu = menu;
            lista.ContextMenuOpening += (_, e) =>
            {
                if (ItemDoEvento(e.OriginalSource) is null)
                {
                    e.Handled = true;
                }
            };
        }

        _timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(_config.IntervaloMs) };
        _timer.Tick += async (_, _) => await AtualizarAmostraAsync();
        Closed += (_, _) =>
        {
            _timer?.Stop();
            _timerPerf?.Stop();
            _sampler.Dispose();
            _desempenhoSampler.Dispose();
            _sensorSampler.Dispose();
            _timerPaginas?.Stop();
        };
        AjustarPainelProcessos();
        AjustarPainelDetalhes();
        InicializarDesempenho();
        InicializarTemperaturas();
        InicializarPaginas();
    }

    private void AoMudarPagina(Pagina pagina)
    {
        if (_timer is null)
        {
            return;
        }
        if (pagina == Pagina.Processos)
        {
            _timer.Interval = TimeSpan.FromMilliseconds(_config.IntervaloMs);
            _assinaturaProc = new List<string>();
            _assinaturaDet = new List<string>();
            _linhasProcessos.Clear();
            LstProcessos.ItemsSource = null;
            LstProcessos.ItemsSource = _linhasProcessos;
            LstProcessos.InvalidateMeasure();
            _ = AtualizarAmostraAsync();
            _timer.Start();
            return;
        }
        if (pagina == Pagina.Detalhes)
        {
            _timer.Interval = TimeSpan.FromMilliseconds(_config.IntervaloMs);
            _assinaturaProc = new List<string>();
            _ = AtualizarAmostraAsync();
            _timer.Start();
            return;
        }
        _timer.Stop();
        if (pagina == Pagina.Desempenho || pagina == Pagina.Temperaturas)
        {
            if (_timerPerf is not null)
            {
                _timerPerf.Interval = TimeSpan.FromMilliseconds(1000);
                _ = AtualizarDesempenhoAsync();
                _timerPerf.Start();
            }
        }
        else if (_timerPerf is not null)
        {
            _timerPerf.Stop();
        }
        if (pagina is Pagina.Inicializacao or Pagina.Servicos or Pagina.Usuarios)
        {
            _ = AtualizarPaginaAsync(pagina);
            _timerPaginas?.Start();
        }
        else if (pagina == Pagina.Historico)
        {
            _ = CarregarHistoricoAsync(forcar: true);
            _timerPaginas?.Start();
        }
        else
        {
            _timerPaginas?.Stop();
        }
        if (pagina == Pagina.Temperaturas && _ultimaSensores is not null)
        {
            Dispatcher.BeginInvoke(new Action(() => AtualizarTemperaturas(_ultimaSensores)), System.Windows.Threading.DispatcherPriority.Loaded);
        }
        _assinaturaProc = new List<string>();
        _assinaturaDet = new List<string>();
        _linhasProcessos.Clear();
        _linhasDetalhes.Clear();
    }

    private async Task AtualizarAmostraAsync()
    {
        if (_amostrando)
        {
            return;
        }
        _amostrando = true;
        try
        {
            var resultado = await Task.Run(() => _sampler.Amostrar());
            _ultimaLeitura = resultado.Itens;
            _ultimosTotais = resultado.Totais;
            AtualizarListas();
        }
        catch
        {
            // Mantém a última lista boa quando uma leitura falha.
        }
        finally
        {
            _amostrando = false;
        }
    }

    private void AtualizarListas()
    {
        if (_ultimaLeitura.Count == 0)
        {
            return;
        }
        MapaCalorConverter.CpuTotal = Math.Max(_ultimosTotais.CpuPercentual, _ultimaLeitura.Sum(i => i.CpuPercentual));
        MapaCalorConverter.MemoriaMaxima = _ultimaLeitura.Count == 0 ? 0 : _ultimaLeitura.Max(i => i.MemoriaBytes);
        MapaCalorConverter.DiscoTotalBps = _ultimaLeitura.Sum(i => i.DiscoBytesPorSegundo);
        MapaCalorConverter.RedeTotalBps = _ultimosTotais.RedeBytesPorSegundo > 0
            ? _ultimosTotais.RedeBytesPorSegundo
            : _ultimaLeitura.Sum(i => i.RedeBytesPorSegundo);
        MapaCalorConverter.GpuMemoriaMaxima = _ultimaLeitura.Count == 0 ? 0 : _ultimaLeitura.Max(i => i.GpuMemoriaBytes);

        ReconstruirProcessos();
        ReconstruirDetalhes();
        AtualizarTotaisCabecalho();
        AtualizarSetas();
        AtualizarBotoesAcao();
    }

    private ProcessoLinha ObterLinha(ProcessoLeitura leitura)
    {
        if (!_linhasPorPid.TryGetValue(leitura.Pid, out var linha))
        {
            linha = new ProcessoLinha();
            _linhasPorPid[leitura.Pid] = linha;
        }
        linha.CopiarDe(leitura);
        if (linha.IconeCaminho != leitura.Caminho)
        {
            linha.IconeCaminho = leitura.Caminho;
            linha.Icone = IconeProvider.Obter(leitura.Caminho);
        }
        return linha;
    }

    private void ReconstruirProcessos()
    {
        string filtro = TxtBuscar.Text;
        var linhasAtuais = new Dictionary<int, ProcessoLinha>();
        foreach (var leitura in _ultimaLeitura)
        {
            linhasAtuais[leitura.Pid] = ObterLinha(leitura);
        }
        foreach (int pid in _linhasPorPid.Keys.Where(k => !linhasAtuais.ContainsKey(k)).ToList())
        {
            _linhasPorPid.Remove(pid);
        }

        var filtrados = _ultimaLeitura
            .Where(i => Calculos.CorrespondeABusca(i, filtro))
            .Select(i => linhasAtuais[i.Pid])
            .ToList();

        var grupos = filtrados
            .GroupBy(l => l.Grupo ?? "", StringComparer.Ordinal)
            .Select(g =>
            {
                var lista = g.ToList();
                return (Chave: g.Key, Linhas: lista, Grupo: ObterGrupo(g.Key, lista));
            })
            .OrderBy(x => x.Grupo, Comparer<GrupoLinha>.Create((a, b) =>
                Comparar(ValorGrupo(a, _colunaProc), ValorGrupo(b, _colunaProc))))
            .ToList();
        if (_descProc)
        {
            grupos.Reverse();
        }

        var linhas = new List<object>();
        var assinatura = new List<string>();
        foreach (var item in grupos)
        {
            linhas.Add(item.Grupo);
            assinatura.Add("G|" + item.Chave);
            if (!item.Grupo.Expandido)
            {
                continue;
            }
            var filhos = item.Linhas.AsEnumerable();
            if (AssinaturaNumerica(_colunaProc))
            {
                filhos = (item.Linhas.Count <= 40 && item.Grupo.Pids.Count > 0)
                    ? item.Linhas.OrderBy(l => ValorLinhaProc(l, _colunaProc))
                    : item.Linhas;
            }
            else
            {
                filhos = _descProc
                    ? item.Linhas.OrderByDescending(l => ValorLinhaProc(l, _colunaProc), Comparer<object?>.Default)
                    : item.Linhas.OrderBy(l => ValorLinhaProc(l, _colunaProc), Comparer<object?>.Default);
            }
            foreach (var filho in filhos)
            {
                linhas.Add(filho);
                assinatura.Add("P|" + filho.Pid);
            }
        }
        _assinaturaProc = AplicarLinhas(_linhasProcessos, LstProcessos, linhas, assinatura, _assinaturaProc);
    }

    private static bool AssinaturaNumerica(ColunaProc coluna)
    {
        return coluna is ColunaProc.Cpu or ColunaProc.Memoria or ColunaProc.Disco or ColunaProc.Rede
            or ColunaProc.GpuMemoria or ColunaProc.GpuMotor;
    }

    private GrupoLinha ObterGrupo(string chave, List<ProcessoLinha> filhos)
    {
        if (!_gruposPorChave.TryGetValue(chave, out var grupo))
        {
            grupo = new GrupoLinha { Chave = chave };
            _gruposPorChave[chave] = grupo;
        }
        grupo.Nome = chave;
        grupo.Contagem = filhos.Count;
        grupo.Expandido = _gruposExpandidos.Contains(chave);
        grupo.Pids = filhos.Select(f => f.Pid).ToList();
        grupo.CpuPercentual = filhos.Sum(f => f.CpuPercentual);
        grupo.MemoriaBytes = filhos.Sum(f => f.MemoriaBytes);
        grupo.DiscoBytesPorSegundo = filhos.Sum(f => f.DiscoBytesPorSegundo);
        grupo.RedeBytesPorSegundo = filhos.Sum(f => f.RedeBytesPorSegundo);
        grupo.GpuMemoriaBytes = filhos.Sum(f => f.GpuMemoriaBytes);
        grupo.GpuMotorPercentual = filhos.Sum(f => f.GpuMotorPercentual);
        var principal = filhos.OrderByDescending(f => f.MemoriaBytes).FirstOrDefault();
        grupo.Icone = principal?.Icone;
        return grupo;
    }

    private void ReconstruirDetalhes()
    {
        string filtro = TxtBuscar.Text;
        var ordenados = _ultimaLeitura
            .Where(i => Calculos.CorrespondeABusca(i, filtro))
            .Select(i => _linhasPorPid.TryGetValue(i.Pid, out var l) ? l : ObterLinha(i))
            .OrderBy(l => ValorLinhaDet(l, _colunaDet), ComparadorValores(_descDet))
            .ToList();
        var linhas = ordenados.Cast<object>().ToList();
        var assinatura = ordenados.Select(l => "P|" + l.Pid).ToList();
        _assinaturaDet = AplicarLinhas(_linhasDetalhes, LstDetalhes, linhas, assinatura, _assinaturaDet);
    }

    private static IComparer<object?> ComparadorValores(bool decrescente)
    {
        return Comparer<object?>.Create((a, b) =>
        {
            int c = Comparar(a, b);
            return decrescente ? -c : c;
        });
    }

    private static int Comparar(object? a, object? b)
    {
        if (a is string sa && b is string sb)
        {
            return string.Compare(sa, sb, StringComparison.OrdinalIgnoreCase);
        }
        return Comparer<object>.Default.Compare(a, b);
    }

    private static object ValorLinhaProc(ProcessoLinha l, ColunaProc coluna) => coluna switch
    {
        ColunaProc.Nome => l.NomeAmigavel,
        ColunaProc.Status => l.Status,
        ColunaProc.Cpu => l.CpuPercentual,
        ColunaProc.Memoria => l.MemoriaBytes,
        ColunaProc.Disco => l.DiscoBytesPorSegundo,
        ColunaProc.Rede => l.RedeBytesPorSegundo,
        ColunaProc.GpuMemoria => l.GpuMemoriaBytes,
        ColunaProc.GpuMotor => l.GpuMotorPercentual,
        _ => l.MemoriaBytes,
    };

    private static object ValorGrupo(GrupoLinha g, ColunaProc coluna) => coluna switch
    {
        ColunaProc.Nome => g.Nome,
        ColunaProc.Status => "",
        ColunaProc.Cpu => g.CpuPercentual,
        ColunaProc.Memoria => g.MemoriaBytes,
        ColunaProc.Disco => g.DiscoBytesPorSegundo,
        ColunaProc.Rede => g.RedeBytesPorSegundo,
        ColunaProc.GpuMemoria => g.GpuMemoriaBytes,
        ColunaProc.GpuMotor => g.GpuMotorPercentual,
        _ => g.MemoriaBytes,
    };

    private static object ValorLinhaDet(ProcessoLinha l, ColunaDet coluna) => coluna switch
    {
        ColunaDet.Nome => l.NomeExecutavel,
        ColunaDet.Pid => l.Pid,
        ColunaDet.Status => l.Status,
        ColunaDet.Usuario => l.Usuario,
        ColunaDet.Cpu => l.CpuPercentual,
        ColunaDet.Memoria => l.MemoriaPrivadaBytes,
        ColunaDet.Arquitetura => l.Arquitetura,
        ColunaDet.Descricao => l.Descricao,
        _ => l.NomeExecutavel,
    };

    private static List<string> AplicarLinhas(
        ObservableCollection<object> destino, ListBox lista,
        List<object> linhas, List<string> assinatura, List<string> assinaturaAtual)
    {
        if (assinatura.SequenceEqual(assinaturaAtual))
        {
            return assinaturaAtual;
        }
        object? selecionado = lista.SelectedItem;
        var rolagem = EncontrarRolagem(lista);
        double deslocamento = rolagem?.VerticalOffset ?? 0;

        destino.Clear();
        foreach (object linha in linhas)
        {
            destino.Add(linha);
        }

        if (selecionado is ProcessoLinha pl)
        {
            var novo = linhas.OfType<ProcessoLinha>().FirstOrDefault(x => x.Pid == pl.Pid);
            if (novo is not null) lista.SelectedItem = novo;
        }
        else if (selecionado is GrupoLinha gl)
        {
            var novo = linhas.OfType<GrupoLinha>().FirstOrDefault(x => x.Chave == gl.Chave);
            if (novo is not null) lista.SelectedItem = novo;
        }
        if (rolagem is not null && deslocamento > 0)
        {
            lista.Dispatcher.BeginInvoke(new Action(() =>
            {
                var r = EncontrarRolagem(lista);
                r?.ScrollToVerticalOffset(deslocamento);
            }), DispatcherPriority.Loaded);
        }
        return assinatura;
    }

    private static ScrollViewer? EncontrarRolagem(DependencyObject raiz)
    {
        if (raiz is ScrollViewer sv)
        {
            return sv;
        }
        for (int i = 0; i < VisualTreeHelper.GetChildrenCount(raiz); i++)
        {
            var filho = VisualTreeHelper.GetChild(raiz, i);
            if (filho is ScrollViewer encontrado)
            {
                return encontrado;
            }
            var dentro = EncontrarRolagem(filho);
            if (dentro is not null)
            {
                return dentro;
            }
        }
        return null;
    }

    private void AtualizarTotaisCabecalho()
    {
        TotProcCpu.Text = FormatacaoPtBr.PercentualTotal(_ultimosTotais.CpuPercentual);
        double memoriaPct = _ultimosTotais.MemoriaTotalBytes > 0
            ? _ultimosTotais.MemoriaEmUsoBytes * 100.0 / _ultimosTotais.MemoriaTotalBytes
            : 0;
        TotProcMemoria.Text = FormatacaoPtBr.PercentualTotal(memoriaPct);
        TotProcDisco.Text = FormatacaoPtBr.PercentualTotal(_ultimosTotais.DiscoPercentual);
        TotProcRede.Text = FormatacaoPtBr.VelocidadeMbps(_ultimosTotais.RedeBytesPorSegundo);
    }

    private void AtualizarSetas()
    {
        DefinirSeta(SetaProcNome, _colunaProc == ColunaProc.Nome, _descProc);
        DefinirSeta(SetaProcStatus, _colunaProc == ColunaProc.Status, _descProc);
        DefinirSeta(SetaProcCpu, _colunaProc == ColunaProc.Cpu, _descProc);
        DefinirSeta(SetaProcMemoria, _colunaProc == ColunaProc.Memoria, _descProc);
        DefinirSeta(SetaProcDisco, _colunaProc == ColunaProc.Disco, _descProc);
        DefinirSeta(SetaProcRede, _colunaProc == ColunaProc.Rede, _descProc);
        DefinirSeta(SetaProcGpuMemoria, _colunaProc == ColunaProc.GpuMemoria, _descProc);
        DefinirSeta(SetaProcGpuMotor, _colunaProc == ColunaProc.GpuMotor, _descProc);

        DefinirSeta(SetaDetNome, _colunaDet == ColunaDet.Nome, _descDet);
        DefinirSeta(SetaDetPid, _colunaDet == ColunaDet.Pid, _descDet);
        DefinirSeta(SetaDetStatus, _colunaDet == ColunaDet.Status, _descDet);
        DefinirSeta(SetaDetUsuario, _colunaDet == ColunaDet.Usuario, _descDet);
        DefinirSeta(SetaDetCpu, _colunaDet == ColunaDet.Cpu, _descDet);
        DefinirSeta(SetaDetMemoria, _colunaDet == ColunaDet.Memoria, _descDet);
        DefinirSeta(SetaDetArquitetura, _colunaDet == ColunaDet.Arquitetura, _descDet);
        DefinirSeta(SetaDetDescricao, _colunaDet == ColunaDet.Descricao, _descDet);
    }

    private static void DefinirSeta(TextBlock elemento, bool ativa, bool decrescente)
    {
        elemento.Visibility = ativa ? Visibility.Visible : Visibility.Collapsed;
        elemento.Text = decrescente ? "˅" : "˄";
    }

    private void CabProc_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button botao && botao.Tag is string tag && Enum.TryParse(tag, out ColunaProc coluna))
        {
            if (_colunaProc == coluna)
            {
                _descProc = !_descProc;
            }
            else
            {
                _colunaProc = coluna;
                _descProc = coluna is not (ColunaProc.Nome or ColunaProc.Status);
            }
            ReconstruirProcessos();
            AtualizarSetas();
        }
    }

    private void CabDet_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button botao && botao.Tag is string tag && Enum.TryParse(tag, out ColunaDet coluna))
        {
            if (_colunaDet == coluna)
            {
                _descDet = !_descDet;
            }
            else
            {
                _colunaDet = coluna;
                _descDet = coluna is ColunaDet.Cpu or ColunaDet.Memoria or ColunaDet.Pid;
            }
            ReconstruirDetalhes();
            AtualizarSetas();
        }
    }

    private void AjustarPainelProcessos()
    {
        PainelProc.InvalidateMeasure();
    }

    private void AjustarPainelDetalhes()
    {
        PainelDet.InvalidateMeasure();
    }

    private void GrupoExpandir_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button botao && botao.DataContext is GrupoLinha grupo)
        {
            if (!_gruposExpandidos.Add(grupo.Chave))
            {
                _gruposExpandidos.Remove(grupo.Chave);
            }
            grupo.Expandido = _gruposExpandidos.Contains(grupo.Chave);
            ReconstruirProcessos();
        }
    }

    private void Lst_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        AtualizarBotoesAcao();
    }

    private void AtualizarBotoesAcao()
    {
        BtnFinalizarProcessos.IsEnabled = _paginaAtual == Pagina.Processos && LstProcessos.SelectedItem is not null;
        BtnFinalizarDetalhes.IsEnabled = _paginaAtual == Pagina.Detalhes && LstDetalhes.SelectedItem is not null;
        BtnEficienciaProcessos.IsEnabled = _paginaAtual == Pagina.Processos
            && LstProcessos.SelectedItem is ProcessoLinha { Pid: > 4 };
    }

    private ProcessoLinha? ProcessoSelecionado(ListBox lista)
    {
        return lista.SelectedItem as ProcessoLinha;
    }

    private void LstProc_MouseDoubleClick(object sender, MouseButtonEventArgs e)
    {
        if (ItemDoEvento(e.OriginalSource) is ProcessoLinha linha)
        {
            IrParaDetalhes(linha.Pid);
        }
        else if (ItemDoEvento(e.OriginalSource) is GrupoLinha grupo)
        {
            if (!_gruposExpandidos.Add(grupo.Chave))
            {
                _gruposExpandidos.Remove(grupo.Chave);
            }
            grupo.Expandido = _gruposExpandidos.Contains(grupo.Chave);
            ReconstruirProcessos();
        }
    }

    private void LstDet_MouseDoubleClick(object sender, MouseButtonEventArgs e)
    {
        if (ItemDoEvento(e.OriginalSource) is ProcessoLinha linha && linha.Caminho.Length > 0)
        {
            AcoesProcesso.AbrirPropriedades(linha.Caminho);
        }
    }

    internal void IrParaDetalhes(int pid)
    {
        IrPara(Pagina.Detalhes);
        ReconstruirDetalhes();
        if (_linhasPorPid.TryGetValue(pid, out var linha))
        {
            LstDetalhes.SelectedItem = linha;
            LstDetalhes.ScrollIntoView(linha);
        }
    }

    private static object? ItemDoEvento(object fonte)
    {
        var atual = fonte as DependencyObject;
        while (atual is not null)
        {
            if (atual is ListBoxItem item)
            {
                return item.DataContext;
            }
            atual = VisualTreeHelper.GetParent(atual);
        }
        return null;
    }

    private void BtnFinalizar_Click(object sender, RoutedEventArgs e)
    {
        bool deDetalhes = sender == BtnFinalizarDetalhes;
        var lista = deDetalhes ? LstDetalhes : LstProcessos;
        if (lista.SelectedItem is GrupoLinha grupo)
        {
            FinalizarGrupo(grupo);
        }
        else if (lista.SelectedItem is ProcessoLinha linha)
        {
            FinalizarProcesso(linha, arvore: false, perguntarSePrecisar: true);
        }
    }

    private void FinalizarGrupo(GrupoLinha grupo)
    {
        string mensagem = grupo.Contagem > 1
            ? $"Você quer encerrar {grupo.Nome} e seus {grupo.Contagem} processos? Alterações não salvas nos programas abertos serão perdidas."
            : $"Você quer encerrar {grupo.Nome}? Alterações não salvas serão perdidas.";
        if (!Dialogos.Confirmar(this, "Finalizar tarefa", mensagem, "Finalizar tarefa"))
        {
            return;
        }
        foreach (int pid in grupo.Pids.ToList())
        {
            if (pid > 4) AcoesProcesso.Finalizar(pid, false);
        }
        _ = AtualizarAmostraAsync();
    }

    private void FinalizarProcesso(ProcessoLinha item, bool arvore, bool perguntarSePrecisar)
    {
        var descendentes = AcoesProcesso.ObterDescendentes(_ultimaLeitura, item.Pid);
        bool precisaConfirmar = perguntarSePrecisar && (item.JanelaPrincipal != IntPtr.Zero || descendentes.Count > 0 || arvore && descendentes.Count > 0);
        if (precisaConfirmar)
        {
            string mensagem = arvore && descendentes.Count > 0
                ? $"Você quer encerrar {item.NomeAmigavel} e seus {descendentes.Count} processos dependentes? Alterações não salvas serão perdidas."
                : $"Você quer encerrar {item.NomeAmigavel}? Alterações não salvas serão perdidas.";
            if (!Dialogos.Confirmar(this, "Finalizar tarefa", mensagem, "Finalizar tarefa"))
            {
                return;
            }
        }
        if (item.Pid > 4)
        {
            AcoesProcesso.Finalizar(item.Pid, arvore);
        }
        _ = AtualizarAmostraAsync();
    }

    private void BtnEficiencia_Click(object sender, RoutedEventArgs e)
    {
        if (ProcessoSelecionado(LstProcessos) is ProcessoLinha linha)
        {
            AlternarEficiencia(linha);
        }
    }

    internal void AlternarEficiencia(ProcessoLinha linha)
    {
        if (!linha.ModoEficiencia && _config.PerguntarAntesDoModoDeEficiencia)
        {
            if (!Dialogos.Confirmar(this, "Modo de eficiência",
                $"Aplicar o Modo de eficiência em {linha.NomeAmigavel}? O Windows reduz a prioridade do processo para economizar energia e pode deixá-lo mais lento.",
                "Modo de eficiência"))
            {
                return;
            }
        }
        if (AcoesProcesso.AlternarModoEficiencia(linha))
        {
            linha.ModoEficiencia = !linha.ModoEficiencia;
            _ = AtualizarAmostraAsync();
        }
    }

    internal void AbrirNovaTarefa()
    {
        var resultado = Dialogos.NovaTarefa(this, _config.UltimasTarefas);
        if (resultado is null)
        {
            return;
        }
        var (ok, erro) = AcoesProcesso.ExecutarNovaTarefa(resultado.Comando, resultado.ComoAdministrador);
        if (!ok)
        {
            Dialogos.Aviso(this, "Criar nova tarefa", erro ?? "Não foi possível abrir o programa.");
            return;
        }
        _config.UltimasTarefas.RemoveAll(t => string.Equals(t, resultado.Comando, StringComparison.OrdinalIgnoreCase));
        _config.UltimasTarefas.Insert(0, resultado.Comando);
        if (_config.UltimasTarefas.Count > 10)
        {
            _config.UltimasTarefas.RemoveRange(10, _config.UltimasTarefas.Count - 10);
        }
        _config.Salvar();
    }

    internal sealed class SeletorTemplateProcessos : DataTemplateSelector
    {
        public DataTemplate? GrupoTemplate { get; set; }
        public DataTemplate? ItemTemplate { get; set; }

        public override DataTemplate? SelectTemplate(object item, DependencyObject container)
        {
            return item is GrupoLinha ? GrupoTemplate : ItemTemplate;
        }
    }
}
