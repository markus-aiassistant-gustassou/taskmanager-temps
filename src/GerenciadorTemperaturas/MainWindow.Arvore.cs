using System.Windows;
using System.Windows.Controls;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private readonly HashSet<int> _arvoreExpandidos = new();
    private readonly Dictionary<int, ArvoreLinha> _arvorePorPid = new();
    private readonly HashSet<string> _filtrosRapidos = new(StringComparer.Ordinal);
    private SeletorTemplateProcessos? _seletorGrupos;
    private SeletorTemplateProcessos? _seletorArvore;
    private ContextMenu? _menuFiltros;

    private bool PassaFiltrosRapidos(ProcessoLeitura item)
    {
        return FiltrosProcesso.Passa(item, _filtrosRapidos);
    }

    private void ReconstruirArvore()
    {
        PaginaProcessosView.LstProcessos.ItemTemplateSelector = _seletorArvore ??= new SeletorTemplateProcessos
        {
            GrupoTemplate = (DataTemplate)FindResource("TplGrupoProcessos"),
            ItemTemplate = (DataTemplate)FindResource("TplArvoreProcessos"),
        };

        string filtro = TxtBuscar.Text;
        var linhasAtuais = SincronizarLinhas();
        var todos = linhasAtuais.Values.Cast<ProcessoLeitura>().ToList();

        var expandidos = new HashSet<int>(_arvoreExpandidos);
        if (_config.SeguirSelecionado && ProcessoSelecionado(PaginaProcessosView.LstProcessos) is ProcessoLinha selecionado)
        {
            var porPid = new Dictionary<int, ProcessoLeitura>();
            foreach (var item in todos) porPid[item.Pid] = item;
            GerenciadorTemperaturas.Core.Models.ProcessoLeitura atual = selecionado;
            while (porPid.TryGetValue(atual.ParentPid, out var pai) && pai.Pid != atual.Pid)
            {
                if (!expandidos.Add(pai.Pid)) break;
                atual = pai;
            }
        }

        Func<ProcessoLeitura, bool>? filtroFunc =
            filtro.Trim().Length > 0 || _filtrosRapidos.Count > 0
                ? item => Calculos.CorrespondeABusca(item, filtro) && PassaFiltrosRapidos(item)
                : null;

        var nos = ArvoreProcessos.Achat(todos, expandidos,
            p => ValorLinhaProc((ProcessoLinha)p, _colunaProc), _descProc, filtroFunc);

        foreach (int pid in _arvorePorPid.Keys.Where(k => !linhasAtuais.ContainsKey(k)).ToList())
        {
            _arvorePorPid.Remove(pid);
        }

        var linhas = new List<object>();
        var assinatura = new List<string>();
        foreach (var no in nos)
        {
            if (!_arvorePorPid.TryGetValue(no.Processo.Pid, out var linhaArvore))
            {
                linhaArvore = new ArvoreLinha((ProcessoLinha)no.Processo);
                _arvorePorPid[no.Processo.Pid] = linhaArvore;
            }
            linhaArvore.Atualizar(no);
            linhas.Add(linhaArvore);
            assinatura.Add("A|" + no.Processo.Pid + "|" + no.Nivel);
        }
        _assinaturaProc = AplicarLinhas(_linhasProcessos, PaginaProcessosView.LstProcessos, linhas, assinatura, _assinaturaProc, _config.SeguirSelecionado);
    }

    private void BtnModoLista_Click(object sender, RoutedEventArgs e)
    {
        _config.ModoLista = _config.ModoLista == "Arvore" ? "Agrupado" : "Arvore";
        _config.Salvar();
        AtualizarBotaoModoLista();
        if (_paginaAtual == Pagina.Processos) ReconstruirProcessos();
    }

    private void AtualizarBotaoModoLista()
    {
        if (TxtModoLista is not null)
        {
            TxtModoLista.Text = _config.ModoLista == "Arvore" ? "Agrupado" : "Árvore";
        }
    }

    private void BtnFiltrar_Click(object sender, RoutedEventArgs e)
    {
        if (sender is not FrameworkElement botao) return;
        var menu = ObterMenuFiltros();
        botao.ContextMenu = menu;
        menu.IsOpen = true;
    }

    private ContextMenu ObterMenuFiltros()
    {
        if (_menuFiltros is not null) return _menuFiltros;
        var menu = new ContextMenu { Style = (Style)FindResource("EstiloMenu") };
        var opcoes = new List<(string Chave, string Rotulo)>
        {
            (FiltrosProcesso.SemResposta, "Sem resposta"),
            (FiltrosProcesso.Rede, "Usando rede"),
            (FiltrosProcesso.Gpu, "Usando GPU"),
            (FiltrosProcesso.Disco, "Usando disco"),
            (FiltrosProcesso.SemEditor, "Sem editor identificado"),
        };
        foreach (var (chave, rotulo) in opcoes)
        {
            var itemMenu = new MenuItem
            {
                Header = rotulo,
                Style = (Style)FindResource("ItemMenu"),
                IsCheckable = true,
                IsChecked = _filtrosRapidos.Contains(chave),
            };
            itemMenu.Click += (_, _) =>
            {
                if (itemMenu.IsChecked) _filtrosRapidos.Add(chave);
                else _filtrosRapidos.Remove(chave);
                AtualizarTextoFiltro();
                if (_paginaAtual == Pagina.Processos) ReconstruirProcessos();
                else if (_paginaAtual == Pagina.Detalhes) ReconstruirDetalhes();
            };
            menu.Items.Add(itemMenu);
        }
        _menuFiltros = menu;
        return menu;
    }

    private void AtualizarTextoFiltro()
    {
        string texto = _filtrosRapidos.Count > 0 ? $"Filtrar ({_filtrosRapidos.Count})" : "Filtrar";
        if (TxtFiltrarProcessos is not null) TxtFiltrarProcessos.Text = texto;
        if (TxtFiltrarDetalhes is not null) TxtFiltrarDetalhes.Text = texto;
    }

    internal void ArvoreExpandir_Click(object sender, RoutedEventArgs e)
    {
        if (sender is FrameworkElement elemento && elemento.DataContext is ArvoreLinha linha)
        {
            if (!_arvoreExpandidos.Add(linha.Pid)) _arvoreExpandidos.Remove(linha.Pid);
            ReconstruirProcessos();
        }
    }
}
