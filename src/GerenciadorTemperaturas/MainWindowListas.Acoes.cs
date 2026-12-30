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
    private static List<string> AplicarLinhas(
        ObservableCollection<object> destino, ListBox lista,
        List<object> linhas, List<string> assinatura, List<string> assinaturaAtual, bool seguirSelecionado = false)
    {
        if (assinatura.SequenceEqual(assinaturaAtual))
        {
            return assinaturaAtual;
        }
        object? selecionado = lista.SelectedItem;
        var rolagem = EncontrarRolagem(lista);
        double deslocamento = rolagem?.VerticalOffset ?? 0;

        DiffLista.Aplicar(destino, linhas);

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
        else if (selecionado is ArvoreLinha al)
        {
            var novo = linhas.OfType<ArvoreLinha>().FirstOrDefault(x => x.Pid == al.Pid);
            if (novo is not null) lista.SelectedItem = novo;
        }
        if (seguirSelecionado && lista.SelectedItem is not null)
        {
            try { lista.ScrollIntoView(lista.SelectedItem); } catch { }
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
        PaginaProcessosView.TotProcCpu.Text = FormatacaoPtBr.PercentualTotal(_ultimosTotais.CpuPercentual);
        double memoriaPct = _ultimosTotais.MemoriaTotalBytes > 0
            ? _ultimosTotais.MemoriaEmUsoBytes * 100.0 / _ultimosTotais.MemoriaTotalBytes
            : 0;
        PaginaProcessosView.TotProcMemoria.Text = FormatacaoPtBr.PercentualTotal(memoriaPct);
        PaginaProcessosView.TotProcDisco.Text = FormatacaoPtBr.PercentualTotal(_ultimosTotais.DiscoPercentual);
        PaginaProcessosView.TotProcRede.Text = FormatacaoPtBr.VelocidadeMbps(_ultimosTotais.RedeBytesPorSegundo);
    }

    private void AtualizarSetas()
    {
        DefinirSeta(PaginaProcessosView.SetaProcNome, _colunaProc == ColunaProc.Nome, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcStatus, _colunaProc == ColunaProc.Status, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcCpu, _colunaProc == ColunaProc.Cpu, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcMemoria, _colunaProc == ColunaProc.Memoria, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcDisco, _colunaProc == ColunaProc.Disco, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcRede, _colunaProc == ColunaProc.Rede, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcGpuMemoria, _colunaProc == ColunaProc.GpuMemoria, _descProc);
        DefinirSeta(PaginaProcessosView.SetaProcGpuMotor, _colunaProc == ColunaProc.GpuMotor, _descProc);

        DefinirSeta(PaginaDetalhesView.SetaDetNome, _colunaDet == ColunaDet.Nome, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetPid, _colunaDet == ColunaDet.Pid, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetStatus, _colunaDet == ColunaDet.Status, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetUsuario, _colunaDet == ColunaDet.Usuario, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetCpu, _colunaDet == ColunaDet.Cpu, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetMemoria, _colunaDet == ColunaDet.Memoria, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetArquitetura, _colunaDet == ColunaDet.Arquitetura, _descDet);
        DefinirSeta(PaginaDetalhesView.SetaDetDescricao, _colunaDet == ColunaDet.Descricao, _descDet);
    }

    private static void DefinirSeta(TextBlock elemento, bool ativa, bool decrescente)
    {
        elemento.Visibility = ativa ? Visibility.Visible : Visibility.Collapsed;
        elemento.Text = decrescente ? "˅" : "˄";
    }

    internal void CabProc_Click(object sender, RoutedEventArgs e)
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

    internal void CabDet_Click(object sender, RoutedEventArgs e)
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
        PaginaProcessosView.PainelProc.InvalidateMeasure();
    }

    private void AjustarPainelDetalhes()
    {
        PaginaDetalhesView.PainelDet.InvalidateMeasure();
    }

    internal void GrupoExpandir_Click(object sender, RoutedEventArgs e)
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

    internal void Lst_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        AtualizarBotoesAcao();
        AtualizarDetalhesSeAberto();
    }

    private void AtualizarBotoesAcao()
    {
        BtnFinalizarProcessos.IsEnabled = _paginaAtual == Pagina.Processos && PaginaProcessosView.LstProcessos.SelectedItem is not null;
        BtnFinalizarDetalhes.IsEnabled = _paginaAtual == Pagina.Detalhes && PaginaDetalhesView.LstDetalhes.SelectedItem is not null;
        BtnEficienciaProcessos.IsEnabled = _paginaAtual == Pagina.Processos
            && ProcessoSelecionado(PaginaProcessosView.LstProcessos) is ProcessoLinha { Pid: > 4 };
    }

    private ProcessoLinha? ProcessoSelecionado(ListBox lista)
    {
        return lista.SelectedItem switch
        {
            ProcessoLinha processo => processo,
            ArvoreLinha arvore => arvore.Processo,
            _ => null,
        };
    }

    private static ProcessoLinha? Desembrulhar(object? item)
    {
        return item switch
        {
            ProcessoLinha processo => processo,
            ArvoreLinha arvore => arvore.Processo,
            _ => null,
        };
    }

    internal void LstProc_MouseDoubleClick(object sender, MouseButtonEventArgs e)
    {
        if (Desembrulhar(ItemDoEvento(e.OriginalSource)) is ProcessoLinha linha)
        {
            AbrirDetalhes(linha);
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

    internal void LstDet_MouseDoubleClick(object sender, MouseButtonEventArgs e)
    {
        if (Desembrulhar(ItemDoEvento(e.OriginalSource)) is ProcessoLinha linha)
        {
            AbrirDetalhes(linha);
        }
    }

    internal void IrParaDetalhes(int pid)
    {
        IrPara(Pagina.Detalhes);
        ReconstruirDetalhes();
        if (_linhasPorPid.TryGetValue(pid, out var linha))
        {
            PaginaDetalhesView.LstDetalhes.SelectedItem = linha;
            PaginaDetalhesView.LstDetalhes.ScrollIntoView(linha);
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
        var lista = deDetalhes ? PaginaDetalhesView.LstDetalhes : PaginaProcessosView.LstProcessos;
        if (lista.SelectedItem is GrupoLinha grupo)
        {
            FinalizarGrupo(grupo);
        }
        else if (ProcessoSelecionado(lista) is ProcessoLinha linha)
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
        if (ProcessoSelecionado(PaginaProcessosView.LstProcessos) is ProcessoLinha linha)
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
