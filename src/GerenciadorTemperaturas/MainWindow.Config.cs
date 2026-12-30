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

public partial class MainWindow
{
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
