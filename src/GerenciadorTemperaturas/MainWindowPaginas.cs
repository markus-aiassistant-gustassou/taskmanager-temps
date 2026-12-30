using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;
using GerenciadorTemperaturas.Core.Native;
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
    private DispatcherTimer? _timerPaginas;
    private bool _carregandoPaginas;

    private void InicializarPaginas()
    {
        PaginaInicializacaoView.LstInicio.ItemsSource = _linhasInicio;
        PaginaServicosView.LstServicos.ItemsSource = _linhasServicos;
        PaginaUsuariosView.LstUsuarios.ItemsSource = _linhasUsuarios;
        PaginaHistoricoView.LstHistorico.ItemsSource = _linhasHistorico;
        _timerPaginas = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) };
        _timerPaginas.Tick += async (_, _) =>
        {
            if (_paginaAtual == Pagina.Servicos)
            {
                await AtualizarPaginaAsync(Pagina.Servicos);
            }
            else if (_paginaAtual == Pagina.Historico)
            {
                await CarregarHistoricoAsync(forcar: false);
            }
        };
    }

    private async Task AtualizarPaginaAsync(Pagina pagina)
    {
        if (_carregandoPaginas) return;
        _carregandoPaginas = true;
        try
        {
            if (pagina == Pagina.Inicializacao)
            {
                var itens = await Task.Run(PaginasSampler.LerInicializacao);
                Dispatcher.Invoke(() => PreencherInicio(itens));
            }
            if (pagina == Pagina.Servicos)
            {
                var itens = await Task.Run(PaginasSampler.LerServicos);
                Dispatcher.Invoke(() => PreencherServicos(itens));
            }
            if (pagina == Pagina.Usuarios)
            {
                var sessoes = await Task.Run(() => PaginasSampler.LerSessoes(_config.MostrarNomeCompletoDaConta));
                Dispatcher.Invoke(() => PreencherUsuarios(sessoes));
            }
            if (pagina == Pagina.Historico)
            {
                await CarregarHistoricoAsync(forcar: false);
            }
        }
        catch (Exception ex) { Diagnostico.Registrar("Paginas.Atualizar", ex); }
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
            linha.TipoInicio = item.TipoInicio;
            linha.Conta = item.Conta;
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
        int? selecionada = (PaginaUsuariosView.LstUsuarios.SelectedItem as UsuarioLinha)?.SessaoId;
        var existentes = _linhasUsuarios.ToDictionary(u => u.SessaoId);
        var novas = new List<UsuarioLinha>();
        foreach (var s in sessoes)
        {
            var doSessao = _ultimaLeitura.Where(p => p.SessaoId == s.SessaoId).ToList();
            if (!existentes.TryGetValue(s.SessaoId, out var linha))
            {
                linha = new UsuarioLinha { SessaoId = s.SessaoId };
            }
            linha.Nome = s.Usuario;
            linha.Status = s.Status;
            linha.EstadoCodigo = s.EstadoCodigo;
            linha.Atual = s.Atual;
            linha.UsuarioCompleto = _config.MostrarNomeCompletoDaConta || s.Dominio.Length == 0
                ? s.Usuario
                : s.Dominio + "\\" + s.Usuario;
            linha.Processos = doSessao.Count;
            linha.Cpu = doSessao.Sum(p => p.CpuPercentual);
            linha.Memoria = doSessao.Sum(p => p.MemoriaBytes);
            linha.Disco = doSessao.Sum(p => p.DiscoBytesPorSegundo);
            linha.Rede = doSessao.Sum(p => p.RedeBytesPorSegundo);
            novas.Add(linha);
        }
        bool mesmaOrdem = novas.Count == _linhasUsuarios.Count
            && novas.Zip(_linhasUsuarios).All(par => ReferenceEquals(par.First, par.Second));
        if (!mesmaOrdem)
        {
            _linhasUsuarios.Clear();
            foreach (var linha in novas) _linhasUsuarios.Add(linha);
            if (selecionada is int idSelecionado)
            {
                PaginaUsuariosView.LstUsuarios.SelectedItem = novas.FirstOrDefault(u => u.SessaoId == idSelecionado);
            }
        }
        AtualizarBotoesPagina();
    }


    private void AtualizarBotoesPagina()
    {
        BtnHabilitarInicio.IsEnabled = _paginaAtual == Pagina.Inicializacao && PaginaInicializacaoView.LstInicio.SelectedItem is InicioLinha { Habilitado: false };
        BtnDesabilitarInicio.IsEnabled = _paginaAtual == Pagina.Inicializacao && PaginaInicializacaoView.LstInicio.SelectedItem is InicioLinha { Habilitado: true };
        BtnPropriedadesInicio.IsEnabled = _paginaAtual == Pagina.Inicializacao && PaginaInicializacaoView.LstInicio.SelectedItem is InicioLinha;
        var servico = PaginaServicosView.LstServicos.SelectedItem as ServicoLinha;
        BtnIniciarServico.IsEnabled = _paginaAtual == Pagina.Servicos && servico is { EmExecucao: false };
        BtnPararServico.IsEnabled = _paginaAtual == Pagina.Servicos && servico is { EmExecucao: true };
        BtnReiniciarServico.IsEnabled = _paginaAtual == Pagina.Servicos && servico is { EmExecucao: true };
        var usuario = PaginaUsuariosView.LstUsuarios.SelectedItem as UsuarioLinha;
        BtnDesconectarUsuario.IsEnabled = _paginaAtual == Pagina.Usuarios && usuario is { Atual: false, EstadoCodigo: 0 };
        BtnFazerLogoffUsuario.IsEnabled = _paginaAtual == Pagina.Usuarios && usuario is not null;
    }

    private void BtnHabilitarInicio_Click(object sender, RoutedEventArgs e) => AlternarSelecionadoInicio();
    private void BtnDesabilitarInicio_Click(object sender, RoutedEventArgs e) => AlternarSelecionadoInicio();

    private void AlternarSelecionadoInicio()
    {
        if (PaginaInicializacaoView.LstInicio.SelectedItem is not InicioLinha linha) return;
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
        if (PaginaInicializacaoView.LstInicio.SelectedItem is InicioLinha linha && !string.IsNullOrWhiteSpace(linha.Caminho) && File.Exists(linha.Caminho))
        {
            AcoesProcesso.AbrirPropriedades(linha.Caminho);
        }
    }

    internal void LstPaginas_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        AtualizarBotoesPagina();
    }

    internal void LstInicio_MouseDoubleClick(object sender, System.Windows.Input.MouseButtonEventArgs e)
    {
        if (PaginaInicializacaoView.LstInicio.SelectedItem is InicioLinha linha && !string.IsNullOrWhiteSpace(linha.Caminho) && File.Exists(linha.Caminho))
        {
            AcoesProcesso.AbrirLocalDoArquivo(linha.Caminho);
        }
    }

    private void BtnIniciarServico_Click(object sender, RoutedEventArgs e) => ControlarServicoSelecionado("iniciar");
    private void BtnPararServico_Click(object sender, RoutedEventArgs e) => ControlarServicoSelecionado("parar");
    private void BtnReiniciarServico_Click(object sender, RoutedEventArgs e) => ControlarServicoSelecionado("reiniciar");

    private void ControlarServicoSelecionado(string acao)
    {
        if (PaginaServicosView.LstServicos.SelectedItem is not ServicoLinha servico) return;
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

    private async void BtnDesconectar_Click(object sender, RoutedEventArgs e)
    {
        if (PaginaUsuariosView.LstUsuarios.SelectedItem is not UsuarioLinha linha) return;
        if (!Dialogos.Confirmar(this, "Usuários",
            $"Desconectar {linha.Nome}? Os programas abertos nessa sessão continuarão abertos em segundo plano.",
            "Desconectar"))
        {
            return;
        }
        bool ok = await Task.Run(() => SessoesWindows.Desconectar((uint)linha.SessaoId, linha.UsuarioCompleto));
        if (!ok)
        {
            Dialogos.Aviso(this, "Usuários", "Não foi possível desconectar essa sessão. Ela pode ter mudado de usuário ou o Windows negou o acesso.");
            return;
        }
        _ = AtualizarPaginaAsync(Pagina.Usuarios);
    }

    private async void BtnFazerLogoff_Click(object sender, RoutedEventArgs e)
    {
        if (PaginaUsuariosView.LstUsuarios.SelectedItem is not UsuarioLinha linha) return;
        string avisoAtual = linha.Atual
            ? " Esta é a sua sessão atual: todos os programas abertos serão fechados e o próprio taskmanager-temps também será encerrado."
            : "";
        if (!Dialogos.Confirmar(this, "Usuários",
            $"Fazer logoff de {linha.Nome}? Todos os programas abertos nessa sessão serão fechados sem salvar.{avisoAtual}",
            "Fazer logoff"))
        {
            return;
        }
        bool ok = await Task.Run(() => SessoesWindows.FazerLogoff((uint)linha.SessaoId, linha.UsuarioCompleto));
        if (!ok)
        {
            Dialogos.Aviso(this, "Usuários", "Não foi possível fazer logoff dessa sessão. Ela pode ter mudado de usuário ou o Windows negou o acesso.");
            return;
        }
        _ = AtualizarPaginaAsync(Pagina.Usuarios);
    }
}
