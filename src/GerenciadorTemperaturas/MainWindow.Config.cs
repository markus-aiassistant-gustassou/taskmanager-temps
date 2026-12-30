using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using GerenciadorTemperaturas.Conversores;
using GerenciadorTemperaturas.Core.Atualizacao;
using GerenciadorTemperaturas.Dialogs;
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
        _config.SeguirSelecionado = ChkSeguirProcesso.IsChecked == true;
        _config.Salvar();
        AplicarFiltroHistorico();
        if (!_config.OcultarAoMinimizar && _ocultoNaBandeja)
        {
            RestaurarDaBandeja();
        }
    }

    private bool _atualizando;
    private bool _instalandoAtualizacao;
    private InfoAtualizacao? _infoAtualizacao;

    private async void BtnVerificarAtualizacao_Click(object sender, RoutedEventArgs e)
    {
        if (_atualizando)
        {
            return;
        }
        _atualizando = true;
        _infoAtualizacao = null;
        BtnVerificarAtualizacao.IsEnabled = false;
        BtnInstalarAtualizacao.Visibility = Visibility.Collapsed;
        TxtAtualizacaoStatus.Text = "Verificando atualizações no GitHub...";
        try
        {
            var resultado = await Atualizador.VerificarAsync();
            bool instalado = Atualizador.EstaInstalado(out _);
            if (resultado.TemAtualizacao && resultado.Info is not null)
            {
                _infoAtualizacao = resultado.Info;
                TxtAtualizacaoStatus.Text = $"Versão {resultado.Info.Versao} disponível."
                    + (instalado ? "" : " Esta cópia é portátil: use o instalador para poder atualizar pelo próprio programa.");
                BtnInstalarAtualizacao.Visibility = instalado ? Visibility.Visible : Visibility.Collapsed;
            }
            else
            {
                TxtAtualizacaoStatus.Text = $"Você já está na versão mais recente ({resultado.VersaoAtual})."
                    + (instalado ? "" : " Esta é uma cópia portátil.");
            }
        }
        catch (AtualizacaoException ex)
        {
            Diagnostico.Registrar("Atualizacao.Verificar", ex);
            TxtAtualizacaoStatus.Text = ex.Message;
        }
        catch (Exception ex)
        {
            Diagnostico.Registrar("Atualizacao.Verificar", ex);
            TxtAtualizacaoStatus.Text = "Não foi possível verificar atualizações agora. Verifique sua conexão e tente novamente.";
        }
        finally
        {
            _atualizando = false;
            BtnVerificarAtualizacao.IsEnabled = true;
        }
    }

    private async void BtnInstalarAtualizacao_Click(object sender, RoutedEventArgs e)
    {
        if (_atualizando || _infoAtualizacao is null)
        {
            return;
        }
        var info = _infoAtualizacao;
        if (!Dialogos.Confirmar(this, "Atualizar",
            $"Baixar e instalar a versão {info.Versao}?\n\nO programa baixa o instalador, confere o arquivo, fecha e reabre já atualizado.",
            "Baixar e instalar"))
        {
            return;
        }
        _atualizando = true;
        BtnVerificarAtualizacao.IsEnabled = false;
        BtnInstalarAtualizacao.IsEnabled = false;
        try
        {
            var progresso = new Progress<int>(p => TxtAtualizacaoStatus.Text = $"Baixando a versão {info.Versao}... {p}%");
            TxtAtualizacaoStatus.Text = $"Baixando a versão {info.Versao}... 0%";
            string caminho = await Atualizador.BaixarInstaladorAsync(info, progresso: progresso);
            TxtAtualizacaoStatus.Text = "Download conferido. Instalando a atualização: o programa vai fechar e reabrir.";
            _instalandoAtualizacao = true;
            if (!Atualizador.IniciarInstalador(caminho))
            {
                _instalandoAtualizacao = false;
                TxtAtualizacaoStatus.Text = "Não foi possível iniciar o instalador. Tente de novo em alguns instantes.";
                return;
            }
            Application.Current.Shutdown();
        }
        catch (AtualizacaoException ex)
        {
            Diagnostico.Registrar("Atualizacao.Instalar", ex);
            TxtAtualizacaoStatus.Text = ex.Message;
        }
        catch (Exception ex)
        {
            Diagnostico.Registrar("Atualizacao.Instalar", ex);
            TxtAtualizacaoStatus.Text = "Algo deu errado ao baixar a atualização. Tente de novo em alguns instantes.";
        }
        finally
        {
            if (!_instalandoAtualizacao)
            {
                _atualizando = false;
                BtnVerificarAtualizacao.IsEnabled = true;
                BtnInstalarAtualizacao.IsEnabled = true;
            }
        }
    }
}
