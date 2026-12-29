using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;
using GerenciadorTemperaturas.Core.Sampling;
using GerenciadorTemperaturas.Dialogs;
using GerenciadorTemperaturas.Services;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private readonly ObservableCollection<InicioLinha> _linhasInicio = new();
    private readonly ObservableCollection<ServicoLinha> _linhasServicos = new();
    private readonly ObservableCollection<UsuarioLinha> _linhasUsuarios = new();
    private readonly ObservableCollection<HistoricoLinha> _linhasHistorico = new();
    private List<ItemHistoricoAplicativo> _itensHistorico = new();
    private HistoricoAplicativosLeitura? _historicoLeitura;
    private string? _historicoErro;
    private bool _historicoCarregando;
    private int _historicoVersao;
    private DateTime? _historicoUltimaTentativa;
    private DispatcherTimer? _timerPaginas;
    private bool _carregandoPaginas;

    private void InicializarPaginas()
    {
        LstInicio.ItemsSource = _linhasInicio;
        LstServicos.ItemsSource = _linhasServicos;
        LstUsuarios.ItemsSource = _linhasUsuarios;
        LstHistorico.ItemsSource = _linhasHistorico;
        _timerPaginas = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) };
        _timerPaginas.Tick += async (_, _) => await AtualizarPaginaAsync(_paginaAtual);
    }

    private async Task AtualizarPaginaAsync(Pagina pagina)
    {
        if (_carregandoPaginas) return;
        _carregandoPaginas = true;
        try
        {
            if (pagina == Pagina.Inicializacao || _linhasInicio.Count == 0)
            {
                var itens = await Task.Run(PaginasSampler.LerInicializacao);
                Dispatcher.Invoke(() => PreencherInicio(itens));
            }
            if (pagina == Pagina.Servicos || _linhasServicos.Count == 0)
            {
                var itens = await Task.Run(PaginasSampler.LerServicos);
                var grupos = await Task.Run(PaginasSampler.LerGruposServicosPorPid);
                Dispatcher.Invoke(() =>
                {
                    AcoesProcesso.GruposPorPid = grupos;
                    foreach (var item in itens)
                    {
                        item.Grupo = grupos.TryGetValue(item.Pid, out var g) ? g : "";
                    }
                    PreencherServicos(itens);
                });
            }
            if (pagina == Pagina.Usuarios)
            {
                var sessoes = await Task.Run(PaginasSampler.LerSessoes);
                Dispatcher.Invoke(() => PreencherUsuarios(sessoes));
            }
            if (pagina == Pagina.Historico)
            {
                await CarregarHistoricoAsync(forcar: false);
            }
        }
        catch { }
        finally { _carregandoPaginas = false; }
    }

    private void PreencherInicio(List<ItemInicializacao> itens)
    {
        var existentes = _linhasInicio.ToDictionary(i => i.Chave, StringComparer.Ordinal);
        var novas = new List<InicioLinha>();
        foreach (var item in itens)
        {
            if (!existentes.TryGetValue(item.Chave, out var linha))
            {
                linha = new InicioLinha { Chave = item.Chave };
            }
            linha.Nome = item.Nome;
            linha.Fornecedor = item.Fornecedor;
            linha.Status = item.Status;
            linha.Impacto = item.Impacto;
            linha.Habilitado = item.Habilitado;
            linha.Origem = item.Origem;
            linha.Caminho = item.Caminho;
            linha.Comando = item.Comando;
            linha.EhAtalho = item.EhAtalho;
            novas.Add(linha);
        }
        if (novas.Count != _linhasInicio.Count || novas.Zip(_linhasInicio).Any(p => p.First.Chave != p.Second.Chave))
        {
            _linhasInicio.Clear();
            foreach (var l in novas) _linhasInicio.Add(l);
        }
        AtualizarBotoesPagina();
    }

    private void PreencherServicos(List<ItemServico> itens)
    {
        var existentes = _linhasServicos.ToDictionary(i => i.Nome, StringComparer.OrdinalIgnoreCase);
        var novas = new List<ServicoLinha>();
        foreach (var item in itens)
        {
            if (!existentes.TryGetValue(item.Nome, out var linha))
            {
                linha = new ServicoLinha { Nome = item.Nome, NomeExibicao = item.NomeExibicao };
            }
            linha.Descricao = item.Descricao;
            linha.Grupo = item.Grupo;
            linha.Pid = item.Pid;
            linha.Status = item.Status;
            linha.EmExecucao = item.EmExecucao;
            novas.Add(linha);
        }
        if (novas.Count != _linhasServicos.Count || novas.Count > 0 && novas[0].Nome != _linhasServicos[0].Nome)
        {
            _linhasServicos.Clear();
            foreach (var l in novas) _linhasServicos.Add(l);
        }
        AtualizarBotoesPagina();
    }

    private void PreencherUsuarios(List<SessaoUsuario> sessoes)
    {
        _linhasUsuarios.Clear();
        foreach (var s in sessoes)
        {
            var doSessao = _ultimaLeitura.Where(p => p.SessaoId == s.SessaoId).ToList();
            _linhasUsuarios.Add(new UsuarioLinha
            {
                SessaoId = s.SessaoId,
                Nome = s.Usuario,
                Status = s.Status,
                Processos = doSessao.Count,
                Cpu = doSessao.Sum(p => p.CpuPercentual),
                Memoria = doSessao.Sum(p => p.MemoriaBytes),
                Disco = doSessao.Sum(p => p.DiscoBytesPorSegundo),
                Rede = doSessao.Sum(p => p.RedeBytesPorSegundo),
            });
        }
    }

    private async Task CarregarHistoricoAsync(bool forcar)
    {
        if (_historicoCarregando)
        {
            return;
        }
        if (!forcar && _historicoUltimaTentativa.HasValue
            && DateTime.Now - _historicoUltimaTentativa.Value < TimeSpan.FromMinutes(5))
        {
            return;
        }
        _historicoCarregando = true;
        _historicoUltimaTentativa = DateTime.Now;
        int versao = ++_historicoVersao;
        if (_linhasHistorico.Count == 0)
        {
            TxtHistoricoEstado.Text = "Lendo o histórico de aplicativos...";
            TxtHistoricoEstado.Visibility = Visibility.Visible;
        }
        try
        {
            var leitura = await Task.Run(() => HistoricoSampler.Ler());
            if (versao != _historicoVersao)
            {
                return;
            }
            _historicoLeitura = leitura;
            _historicoErro = null;
            _itensHistorico = leitura.Itens;
            AplicarFiltroHistorico();
        }
        catch (HistoricoIndisponivelException ex)
        {
            if (versao != _historicoVersao)
            {
                return;
            }
            _historicoLeitura = null;
            _historicoErro = ex.Message;
            _itensHistorico = new List<ItemHistoricoAplicativo>();
            AplicarFiltroHistorico();
        }
        catch (Exception ex)
        {
            if (versao != _historicoVersao)
            {
                return;
            }
            _historicoLeitura = null;
            _historicoErro = ex.Message;
            _itensHistorico = new List<ItemHistoricoAplicativo>();
            AplicarFiltroHistorico();
        }
        finally
        {
            _historicoCarregando = false;
        }
    }

    private void AplicarFiltroHistorico()
    {
        if (LstHistorico is null || TxtHistoricoEstado is null)
        {
            return;
        }
        string filtro = TxtBuscar?.Text ?? "";
        bool todos = _config.MostrarHistoricoDeTodosOsProcessos;
        var filtrados = _itensHistorico
            .Where(i => todos || i.Tipo == TipoAplicativoHistorico.Pacote)
            .Where(i => HistoricoSampler.CorrespondeABusca(i.NomeExibicao, filtro)
                || HistoricoSampler.CorrespondeABusca(i.Nome, filtro))
            .OrderBy(i => i.NomeExibicao, StringComparer.CurrentCultureIgnoreCase)
            .ToList();

        var existentes = _linhasHistorico.ToDictionary(l => l.Chave, StringComparer.Ordinal);
        var novas = new List<HistoricoLinha>();
        foreach (var item in filtrados)
        {
            if (!existentes.TryGetValue(item.Chave, out var linha))
            {
                linha = new HistoricoLinha { Chave = item.Chave };
            }
            linha.Nome = item.Nome;
            linha.NomeExibicao = item.NomeExibicao;
            linha.Tipo = item.Tipo;
            linha.CaminhoImagem = item.CaminhoImagem;
            linha.CpuSegundos = item.CpuSegundos;
            linha.BytesRede = item.BytesRede;
            linha.BytesNotificacoes = item.BytesNotificacoes;
            novas.Add(linha);
        }
        if (novas.Count != _linhasHistorico.Count || novas.Zip(_linhasHistorico).Any(p => p.First.Chave != p.Second.Chave))
        {
            _linhasHistorico.Clear();
            foreach (var l in novas)
            {
                _linhasHistorico.Add(l);
            }
        }

        bool temLinhas = _linhasHistorico.Count > 0;
        LstHistorico.Visibility = temLinhas ? Visibility.Visible : Visibility.Collapsed;
        BordaCabecalhoHistorico.Visibility = temLinhas ? Visibility.Visible : Visibility.Collapsed;
        TxtHistoricoEstado.Visibility = temLinhas ? Visibility.Collapsed : Visibility.Visible;
        if (temLinhas)
        {
            TxtHistoricoEstado.Text = "";
            if (_historicoLeitura is not null)
            {
                string desde = _historicoLeitura.DesdeUtc.ToLocalTime().ToString("dd/MM/yyyy");
                string agora = DateTime.Now.ToString("HH:mm:ss");
                TxtHistoricoResumo.Text = $"Uso dos últimos 30 dias, desde {desde} · atualizado às {agora}"
                    + (_historicoLeitura.IncluiContasSistema ? "" : " · somente a sua conta");
            }
            else
            {
                TxtHistoricoResumo.Text = "";
            }
            return;
        }

        TxtHistoricoResumo.Text = "";
        if (_historicoErro is not null)
        {
            TxtHistoricoEstado.Text = $"Não foi possível ler o histórico de aplicativos: {_historicoErro}. Verifique se o serviço de Política de Diagnóstico (DPS) do Windows está em execução.";
        }
        else if (_itensHistorico.Count == 0)
        {
            TxtHistoricoEstado.Text = _historicoLeitura is null
                ? "Lendo o histórico de aplicativos..."
                : "Nenhum uso de aplicativos foi registrado nos últimos 30 dias.";
        }
        else if (!string.IsNullOrWhiteSpace(filtro))
        {
            TxtHistoricoEstado.Text = "Nenhum aplicativo encontrado para a pesquisa.";
        }
        else
        {
            TxtHistoricoEstado.Text = "Nenhum pacote foi registrado nos últimos 30 dias.";
        }
    }

    private void AtualizarBotoesPagina()
    {
        BtnHabilitarInicio.IsEnabled = _paginaAtual == Pagina.Inicializacao && LstInicio.SelectedItem is InicioLinha { Habilitado: false };
        BtnDesabilitarInicio.IsEnabled = _paginaAtual == Pagina.Inicializacao && LstInicio.SelectedItem is InicioLinha { Habilitado: true };
        BtnPropriedadesInicio.IsEnabled = _paginaAtual == Pagina.Inicializacao && LstInicio.SelectedItem is InicioLinha;
        var servico = LstServicos.SelectedItem as ServicoLinha;
        BtnIniciarServico.IsEnabled = _paginaAtual == Pagina.Servicos && servico is { EmExecucao: false };
        BtnPararServico.IsEnabled = _paginaAtual == Pagina.Servicos && servico is { EmExecucao: true };
        BtnReiniciarServico.IsEnabled = _paginaAtual == Pagina.Servicos && servico is { EmExecucao: true };
    }

    private void BtnHabilitarInicio_Click(object sender, RoutedEventArgs e) => AlternarSelecionadoInicio();
    private void BtnDesabilitarInicio_Click(object sender, RoutedEventArgs e) => AlternarSelecionadoInicio();

    private void AlternarSelecionadoInicio()
    {
        if (LstInicio.SelectedItem is not InicioLinha linha) return;
        var item = new ItemInicializacao
        {
            Nome = linha.Nome,
            Origem = linha.Origem,
            Habilitado = linha.Habilitado,
            EhAtalho = linha.EhAtalho,
        };
        if (!PaginasSampler.AlternarInicializacao(item))
        {
            Dialogos.Aviso(this, "Aplicativos de inicialização", "Não foi possível alterar a inicialização deste item.");
            return;
        }
        linha.Habilitado = !linha.Habilitado;
        linha.Status = linha.Habilitado ? "Habilitado" : "Desabilitado";
        linha.Impacto = linha.Habilitado ? "Não medido(a)" : "Nenhum";
        AtualizarBotoesPagina();
    }

    private void BtnPropriedadesInicio_Click(object sender, RoutedEventArgs e)
    {
        if (LstInicio.SelectedItem is InicioLinha linha && !string.IsNullOrWhiteSpace(linha.Caminho) && File.Exists(linha.Caminho))
        {
            AcoesProcesso.AbrirPropriedades(linha.Caminho);
        }
    }

    private void LstPaginas_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        AtualizarBotoesPagina();
    }

    private void LstInicio_MouseDoubleClick(object sender, System.Windows.Input.MouseButtonEventArgs e)
    {
        if (LstInicio.SelectedItem is InicioLinha linha && !string.IsNullOrWhiteSpace(linha.Caminho) && File.Exists(linha.Caminho))
        {
            AcoesProcesso.AbrirLocalDoArquivo(linha.Caminho);
        }
    }

    private void BtnIniciarServico_Click(object sender, RoutedEventArgs e) => ControlarServicoSelecionado("iniciar");
    private void BtnPararServico_Click(object sender, RoutedEventArgs e) => ControlarServicoSelecionado("parar");
    private void BtnReiniciarServico_Click(object sender, RoutedEventArgs e) => ControlarServicoSelecionado("reiniciar");

    private void ControlarServicoSelecionado(string acao)
    {
        if (LstServicos.SelectedItem is not ServicoLinha servico) return;
        if (acao == "parar" || acao == "reiniciar")
        {
            if (!Dialogos.Confirmar(this, "Serviços", $"{(acao == "parar" ? "Parar" : "Reiniciar")} o serviço {servico.NomeExibicao} ({servico.Nome})?", acao == "parar" ? "Parar" : "Reiniciar")) return;
        }
        if (!PaginasSampler.ControlarServico(servico.Nome, acao))
        {
            Dialogos.Aviso(this, "Serviços", "Não foi possível controlar este serviço. Alguns serviços protegidos do Windows só aceitam a ação pelos Serviços.");
        }
        _ = AtualizarPaginaAsync(Pagina.Servicos);
    }

    private void BtnAbrirServicos_Click(object sender, RoutedEventArgs e)
    {
        try { Process.Start(new ProcessStartInfo("services.msc") { UseShellExecute = true }); } catch { }
    }

    private void BtnGerenciarUsuarios_Click(object sender, RoutedEventArgs e)
    {
        try { Process.Start(new ProcessStartInfo("netplwiz.exe") { UseShellExecute = true }); } catch { }
    }

    private void BtnDesconectar_Click(object sender, RoutedEventArgs e)
    {
        if (_paginaAtual == Pagina.Usuarios)
        {
            Dialogos.Aviso(this, "Usuários", "Para desconectar outra sessão, use o menu do usuário no sistema. A sessão atual não pode ser desconectada de dentro do próprio aplicativo.");
        }
    }
}
