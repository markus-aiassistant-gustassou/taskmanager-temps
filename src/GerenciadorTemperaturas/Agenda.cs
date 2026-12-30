using System.Windows;
using GerenciadorTemperaturas.Core.Sampling;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private bool _pausadoMinimizado;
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
}
