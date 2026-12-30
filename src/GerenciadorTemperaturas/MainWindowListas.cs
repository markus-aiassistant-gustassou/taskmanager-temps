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
        PaginaProcessosView.LstProcessos.ItemsSource = _linhasProcessos;
        PaginaDetalhesView.LstDetalhes.ItemsSource = _linhasDetalhes;
        PaginaProcessosView.LstProcessos.ItemTemplateSelector = _seletorGrupos = new SeletorTemplateProcessos
        {
            GrupoTemplate = (DataTemplate)FindResource("TplGrupoProcessos"),
            ItemTemplate = (DataTemplate)FindResource("TplItemProcessos"),
        };
        PaginaDetalhesView.LstDetalhes.ItemTemplate = (DataTemplate)FindResource("TplDetalhes");
        foreach (var lista in new[] { PaginaProcessosView.LstProcessos, PaginaDetalhesView.LstDetalhes })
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
            _tray?.Dispose();
            _tray = null;
        };
        IsVisibleChanged += (_, _) => AtualizarPausaPorVisibilidade();
        PreviewKeyDown += Janela_PreviewKeyDown;
        AtualizarBotaoModoLista();
        AtualizarTextoFiltro();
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
        _geracaoColeta++;
        PararTodosTemporizadores();
        var politica = PoliticaAtualizacao.Para(ColetaDe(pagina), EstaAtiva(), _pausadoPeloUsuario);
        if (politica.Processos)
        {
            _timer.Interval = TimeSpan.FromMilliseconds(_config.IntervaloMs);
            _ = AtualizarAmostraAsync();
            _timer.Start();
            if (politica.Usuarios)
            {
                _ = AtualizarPaginaAsync(pagina);
            }
            return;
        }
        if (politica.Desempenho || politica.SensoresCompletos)
        {
            GarantirInfoSistema();
            if (_timerPerf is not null)
            {
                _timerPerf.Interval = TimeSpan.FromMilliseconds(1000);
                _ = AtualizarDesempenhoAsync();
                _timerPerf.Start();
            }
            if (pagina == Pagina.Temperaturas && _ultimaSensores is not null)
            {
                Dispatcher.BeginInvoke(new Action(() => AtualizarTemperaturas(_ultimaSensores)), System.Windows.Threading.DispatcherPriority.Loaded);
            }
            return;
        }
        if (politica.InicializacaoUmaVez)
        {
            _ = AtualizarPaginaAsync(pagina);
            return;
        }
        if (politica.ServicosPeriodico)
        {
            _ = AtualizarPaginaAsync(pagina);
            _timerPaginas?.Start();
            return;
        }
        if (politica.HistoricoPeriodico)
        {
            _ = CarregarHistoricoAsync(forcar: true);
            _timerPaginas?.Start();
        }
    }
    private async Task AtualizarAmostraAsync()
    {
        if (_amostrando)
        {
            return;
        }
        _amostrando = true;
        int geracao = _geracaoColeta;
        try
        {
            var resultado = await Task.Run(() => _sampler.Amostrar(_config.MostrarNomeCompletoDaConta));
            if (geracao != _geracaoColeta || !EstaAtiva()) return;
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
        switch (_paginaAtual)
        {
            case Pagina.Processos:
                ReconstruirProcessos();
                AtualizarTotaisCabecalho();
                break;
            case Pagina.Detalhes:
                SincronizarLinhas();
                ReconstruirDetalhes();
                break;
            case Pagina.Usuarios:
                PreencherUsuarios(PaginasSampler.LerSessoes(_config.MostrarNomeCompletoDaConta));
                break;
        }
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

    /// <summary>Copia a leitura nova para as linhas reutilizáveis e descarta PIDs mortos.</summary>
    private Dictionary<int, ProcessoLinha> SincronizarLinhas()
    {
        var linhasAtuais = new Dictionary<int, ProcessoLinha>();
        foreach (var leitura in _ultimaLeitura)
        {
            linhasAtuais[leitura.Pid] = ObterLinha(leitura);
        }
        foreach (int pid in _linhasPorPid.Keys.Where(k => !linhasAtuais.ContainsKey(k)).ToList())
        {
            _linhasPorPid.Remove(pid);
        }
        return linhasAtuais;
    }

    private void ReconstruirProcessos()
    {
        if (_config.ModoLista == "Arvore")
        {
            ReconstruirArvore();
            return;
        }
        if (_seletorGrupos is not null) PaginaProcessosView.LstProcessos.ItemTemplateSelector = _seletorGrupos;
        string filtro = TxtBuscar.Text;
        var linhasAtuais = SincronizarLinhas();
        var filtrados = _ultimaLeitura
            .Where(i => Calculos.CorrespondeABusca(i, filtro) && PassaFiltrosRapidos(i))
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
            var filhos = _descProc
                ? item.Linhas.OrderByDescending(l => ValorLinhaProc(l, _colunaProc), ComparadorValores(false))
                : item.Linhas.OrderBy(l => ValorLinhaProc(l, _colunaProc), ComparadorValores(false));
            foreach (var filho in filhos)
            {
                linhas.Add(filho);
                assinatura.Add("P|" + filho.Pid);
            }
        }
        _assinaturaProc = AplicarLinhas(_linhasProcessos, PaginaProcessosView.LstProcessos, linhas, assinatura, _assinaturaProc, _config.SeguirSelecionado);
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
        double cpu = 0, disco = 0, rede = 0, gpuMotor = 0;
        long memoria = 0, gpuMemoria = 0;
        ProcessoLinha? principal = null;
        var pids = new List<int>(filhos.Count);
        foreach (var filho in filhos)
        {
            pids.Add(filho.Pid);
            cpu += filho.CpuPercentual;
            memoria += filho.MemoriaBytes;
            disco += filho.DiscoBytesPorSegundo;
            rede += filho.RedeBytesPorSegundo;
            gpuMemoria += filho.GpuMemoriaBytes;
            gpuMotor += filho.GpuMotorPercentual;
            if (principal is null || filho.MemoriaBytes > principal.MemoriaBytes) principal = filho;
        }
        grupo.Pids = pids;
        grupo.CpuPercentual = cpu;
        grupo.MemoriaBytes = memoria;
        grupo.DiscoBytesPorSegundo = disco;
        grupo.RedeBytesPorSegundo = rede;
        grupo.GpuMemoriaBytes = gpuMemoria;
        grupo.GpuMotorPercentual = gpuMotor;
        grupo.Icone = principal?.Icone;
        return grupo;
    }

    private void ReconstruirDetalhes()
    {
        string filtro = TxtBuscar.Text;
        var ordenados = _ultimaLeitura
            .Where(i => Calculos.CorrespondeABusca(i, filtro) && PassaFiltrosRapidos(i))
            .Select(i => _linhasPorPid.TryGetValue(i.Pid, out var l) ? l : ObterLinha(i))
            .OrderBy(l => ValorLinhaDet(l, _colunaDet), ComparadorValores(_descDet))
            .ToList();
        var linhas = ordenados.Cast<object>().ToList();
        var assinatura = ordenados.Select(l => "P|" + l.Pid).ToList();
        _assinaturaDet = AplicarLinhas(_linhasDetalhes, PaginaDetalhesView.LstDetalhes, linhas, assinatura, _assinaturaDet, _config.SeguirSelecionado);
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

}
