using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using GerenciadorTemperaturas.Core.Sampling;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private bool _pausadoMinimizado;
    private bool _pausadoPeloUsuario;
    private int _geracaoColeta;

    /// <summary>Janela visível (não minimizada nem escondida na bandeja).</summary>
    private bool EstaAtiva()
    {
        return IsVisible && WindowState != WindowState.Minimized && !_ocultoNaBandeja;
    }

    private static PaginaColeta ColetaDe(Pagina pagina) => pagina switch
    {
        Pagina.Processos => PaginaColeta.Processos,
        Pagina.Desempenho => PaginaColeta.Desempenho,
        Pagina.Temperaturas => PaginaColeta.Temperaturas,
        Pagina.Historico => PaginaColeta.Historico,
        Pagina.Inicializacao => PaginaColeta.Inicializacao,
        Pagina.Usuarios => PaginaColeta.Usuarios,
        Pagina.Detalhes => PaginaColeta.Detalhes,
        Pagina.Servicos => PaginaColeta.Servicos,
        _ => PaginaColeta.Configuracoes,
    };

    private void PararTodosTemporizadores()
    {
        _timer?.Stop();
        _timerPerf?.Stop();
        _timerPaginas?.Stop();
    }

    private void PausarColetas()
    {
        _geracaoColeta++;
        PararTodosTemporizadores();
        _sampler.PausarRede();
    }

    /// <summary>
    /// Chamado ao mostrar, esconder, minimizar e restaurar: minimizado ou
    /// escondido não coleta nada; ao voltar, a página atual recomeça na hora.
    /// </summary>
    private void AtualizarPausaPorVisibilidade()
    {
        bool ativa = EstaAtiva();
        if (ativa && _pausadoMinimizado)
        {
            _pausadoMinimizado = false;
            AoMudarPagina(_paginaAtual);
        }
        else if (!ativa && !_pausadoMinimizado)
        {
            _pausadoMinimizado = true;
            PausarColetas();
        }
    }

    private void BtnPausar_Click(object sender, RoutedEventArgs e)
    {
        AlternarPausa();
    }

    private void AlternarPausa()
    {
        _pausadoPeloUsuario = !_pausadoPeloUsuario;
        if (_pausadoPeloUsuario)
        {
            PausarColetas();
        }
        else
        {
            AoMudarPagina(_paginaAtual);
        }
        AtualizarUiPausa();
    }

    private void AtualizarUiPausa()
    {
        if (TxtPausarAtualizacao is not null)
        {
            TxtPausarAtualizacao.Text = _pausadoPeloUsuario ? "Retomar" : "Pausar";
        }
        if (PausaAviso is not null)
        {
            PausaAviso.Visibility = _pausadoPeloUsuario ? Visibility.Visible : Visibility.Collapsed;
        }
    }

    /// <summary>Coleta única, mesmo pausado, sem religar os temporizadores.</summary>
    private void ColetarUmaVez()
    {
        if (!EstaAtiva()) return;
        switch (_paginaAtual)
        {
            case Pagina.Processos:
            case Pagina.Detalhes:
            case Pagina.Usuarios:
                _ = AtualizarAmostraAsync();
                break;
            case Pagina.Desempenho:
            case Pagina.Temperaturas:
                _ = AtualizarDesempenhoAsync();
                break;
            case Pagina.Servicos:
            case Pagina.Inicializacao:
                _ = AtualizarPaginaAsync(_paginaAtual);
                break;
            case Pagina.Historico:
                _ = CarregarHistoricoAsync(forcar: false);
                break;
        }
    }

    private void Janela_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        if (Keyboard.Modifiers == ModifierKeys.Control && e.Key == Key.F)
        {
            TxtBuscar.Focus();
            TxtBuscar.SelectAll();
            e.Handled = true;
            return;
        }
        if (e.Key == Key.Escape)
        {
            if (PainelDetalhes.Visibility == Visibility.Visible)
            {
                FecharDetalhes();
                e.Handled = true;
            }
            else if (TxtBuscar.Text.Length > 0)
            {
                TxtBuscar.Clear();
                e.Handled = true;
            }
            return;
        }
        if (e.Key == Key.F5)
        {
            ColetarUmaVez();
            e.Handled = true;
            return;
        }
        if (e.Key == Key.Space && !EstaEmCampoDigitavel())
        {
            AlternarPausa();
            e.Handled = true;
        }
    }

    private static bool EstaEmCampoDigitavel()
    {
        var focado = Keyboard.FocusedElement as DependencyObject;
        while (focado is not null)
        {
            if (focado is TextBoxBase or ComboBox or ButtonBase) return true;
            focado = VisualTreeHelper.GetParent(focado);
        }
        return false;
    }
}
