using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Dialogs;
using GerenciadorTemperaturas.Services;
using GerenciadorTemperaturas.ViewModels;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private object? _itemMenuAtual;

    private MenuItem CriarItem(string cabecalho, Action acao, bool habilitado = true, bool marcavel = false, bool marcado = false)
    {
        var item = new MenuItem
        {
            Header = cabecalho,
            Style = (Style)FindResource("ItemMenu"),
            IsEnabled = habilitado,
            IsCheckable = marcavel,
            IsChecked = marcado,
        };
        item.Click += (_, _) => acao();
        return item;
    }

    private static Separator Separador()
    {
        return new Separator();
    }

    private void MenuContexto_Opening(object sender, RoutedEventArgs e)
    {
        if (sender is not ContextMenu menu)
        {
            return;
        }
        menu.Items.Clear();
        _itemMenuAtual = ItemDoEvento(e.OriginalSource);
        if (_itemMenuAtual is GerenciadorTemperaturas.ViewModels.ArvoreLinha arvoreSel)
        {
            PaginaProcessosView.LstProcessos.SelectedItem = arvoreSel;
        }
        object? item = Desembrulhar(_itemMenuAtual);
        if (item is ProcessoLinha selecionado)
        {
            if (_paginaAtual == Pagina.Detalhes)
            {
                PaginaDetalhesView.LstDetalhes.SelectedItem = selecionado;
            }
            else if (_itemMenuAtual is ProcessoLinha)
            {
                PaginaProcessosView.LstProcessos.SelectedItem = selecionado;
            }
        }
        else if (item is GrupoLinha grupoSel)
        {
            PaginaProcessosView.LstProcessos.SelectedItem = grupoSel;
        }
        if (item is GrupoLinha grupo)
        {
            MontarMenuGrupo(menu, grupo);
        }
        else if (item is ProcessoLinha linha)
        {
            // Quem chamou guarda o alvo em _itemMenuAtual pela abertura da lista.
            if (_paginaAtual == Pagina.Detalhes)
            {
                MontarMenuDetalhes(menu, linha);
            }
            else
            {
                MontarMenuProcesso(menu, linha);
            }
        }
    }

    private void MontarMenuGrupo(ContextMenu menu, GrupoLinha grupo)
    {
        menu.Items.Add(CriarItem(grupo.Expandido ? "Recolher" : "Expandir", () =>
        {
            if (!_gruposExpandidos.Add(grupo.Chave)) _gruposExpandidos.Remove(grupo.Chave);
            grupo.Expandido = _gruposExpandidos.Contains(grupo.Chave);
            ReconstruirProcessos();
        }));
        var alternar = CriarItem("Alternar para", () =>
        {
            foreach (int pid in grupo.Pids)
            {
                if (_linhasPorPid.TryGetValue(pid, out var filho) && filho.JanelaPrincipal != IntPtr.Zero)
                {
                    AcoesProcesso.AlternarPara(filho.JanelaPrincipal);
                    break;
                }
            }
        }, grupo.Pids.Any(pid => _linhasPorPid.TryGetValue(pid, out var f) && f.JanelaPrincipal != IntPtr.Zero));
        menu.Items.Add(alternar);
        menu.Items.Add(CriarItem("Finalizar tarefa", () => FinalizarGrupo(grupo)));
        menu.Items.Add(Separador());
        int primeiro = grupo.Pids.FirstOrDefault();
        menu.Items.Add(CriarItem("Ir para detalhes", () => IrParaDetalhes(primeiro), grupo.Pids.Count > 0));
    }

    private void MontarMenuProcesso(ContextMenu menu, ProcessoLinha linha)
    {
        menu.Items.Add(CriarItem("Ver detalhes", () => AbrirDetalhes(linha)));
        int noGrupo = _ultimaLeitura.Count(i => i.Grupo == linha.Grupo);
        menu.Items.Add(CriarItem("Expandir", () =>
        {
            _gruposExpandidos.Add(linha.Grupo);
            ReconstruirProcessos();
            if (_linhasPorPid.TryGetValue(linha.Pid, out var atual))
            {
                PaginaProcessosView.LstProcessos.SelectedItem = atual;
            }
        }, noGrupo > 1));
        menu.Items.Add(CriarItem("Alternar para", () => AcoesProcesso.AlternarPara(linha.JanelaPrincipal), linha.JanelaPrincipal != IntPtr.Zero));
        menu.Items.Add(CriarItem("Finalizar tarefa", () => FinalizarProcesso(linha, false, true), linha.Pid > 4));

        var valores = new MenuItem
        {
            Header = "Valores de recursos",
            Style = (Style)FindResource("ItemMenu"),
        };
        valores.Items.Add(CriarItem("Memória da GPU", () =>
        {
            MostrarGpuMemoria = !MostrarGpuMemoria;
            AjustarPainelProcessos();
        }, true, true, MostrarGpuMemoria));
        valores.Items.Add(CriarItem("Motor da GPU", () =>
        {
            MostrarGpuMotor = !MostrarGpuMotor;
            AjustarPainelProcessos();
        }, true, true, MostrarGpuMotor));
        valores.Items.Add(Separador());
        valores.Items.Add(CriarItem("Selecionar colunas...", SelecionarColunasProcessos));
        menu.Items.Add(valores);

        var comentarios = CriarItem("Enviar comentários", () => { }, false);
        comentarios.ToolTip = "Não disponível neste aplicativo.";
        menu.Items.Add(comentarios);
        menu.Items.Add(Separador());
        menu.Items.Add(CriarItem("Modo de eficiência", () => AlternarEficiencia(linha), linha.Pid > 4, true, linha.ModoEficiencia));
        menu.Items.Add(CriarItem("Depurar", () => Depurar(linha), linha.Pid > 4));
        menu.Items.Add(CriarItem("Criar arquivo de despejo de memória", () => CriarDespejo(linha), linha.Pid > 4));
        menu.Items.Add(Separador());
        menu.Items.Add(CriarItem("Ir para detalhes", () => IrParaDetalhes(linha.Pid)));
        menu.Items.Add(CriarItem("Abrir local do arquivo", () => AcoesProcesso.AbrirLocalDoArquivo(linha.Caminho), linha.Caminho.Length > 0));
        menu.Items.Add(CriarItem("Pesquisar online", () => AcoesProcesso.PesquisarOnline(linha)));
        menu.Items.Add(CriarItem("Propriedades", () => AcoesProcesso.AbrirPropriedades(linha.Caminho), linha.Caminho.Length > 0));
    }

    private void MontarMenuDetalhes(ContextMenu menu, ProcessoLinha linha)
    {
        menu.Items.Add(CriarItem("Ver detalhes", () => AbrirDetalhes(linha)));
        menu.Items.Add(CriarItem("Finalizar tarefa", () => FinalizarProcesso(linha, false, false), linha.Pid > 4));
        menu.Items.Add(CriarItem("Finalizar árvore de tarefas", () => FinalizarProcesso(linha, true, true), linha.Pid > 4));
        menu.Items.Add(Separador());

        var prioridadeAtual = AcoesProcesso.ObterPrioridade(linha.Pid);
        var submenuPrioridade = new MenuItem
        {
            Header = "Definir prioridade",
            Style = (Style)FindResource("ItemMenu"),
            IsEnabled = linha.Pid > 4,
        };
        var opcoes = new List<(string Nome, ProcessPriorityClass Classe)>
        {
            ("Baixa", ProcessPriorityClass.Idle),
            ("Abaixo do normal", ProcessPriorityClass.BelowNormal),
            ("Normal", ProcessPriorityClass.Normal),
            ("Acima do normal", ProcessPriorityClass.AboveNormal),
            ("Alta", ProcessPriorityClass.High),
            ("Tempo real", ProcessPriorityClass.RealTime),
        };
        foreach (var opcao in opcoes)
        {
            var classe = opcao.Classe;
            submenuPrioridade.Items.Add(CriarItem(opcao.Nome, () =>
            {
                if (classe == ProcessPriorityClass.RealTime)
                {
                    if (!Dialogos.Confirmar(this, "Definir prioridade",
                        $"Definir prioridade em Tempo real para {linha.NomeAmigavel}? Um processo em tempo real pode travar o sistema inteiro se entrar em laço.",
                        "Tempo real"))
                    {
                        return;
                    }
                }
                AcoesProcesso.DefinirPrioridade(linha.Pid, classe);
                _ = AtualizarAmostraAsync();
            }, true, true, prioridadeAtual == classe));
        }
        menu.Items.Add(submenuPrioridade);

        menu.Items.Add(CriarItem("Definir afinidade", () =>
        {
            var mascara = AcoesProcesso.ObterAfinidade(linha.Pid) ?? IntPtr.Zero;
            var nova = Dialogos.Afinidade(this, linha.NomeAmigavel, mascara, Environment.ProcessorCount);
            if (nova is not null)
            {
                AcoesProcesso.DefinirAfinidade(linha.Pid, nova.Value);
            }
        }, linha.Pid > 4));
        menu.Items.Add(CriarItem("Modo de eficiência", () => AlternarEficiencia(linha), linha.Pid > 4, true, linha.ModoEficiencia));
        menu.Items.Add(CriarItem("Depurar", () => Depurar(linha), linha.Pid > 4));
        menu.Items.Add(CriarItem("Criar arquivo de despejo de memória", () => CriarDespejo(linha), linha.Pid > 4));
        menu.Items.Add(Separador());
        menu.Items.Add(CriarItem("Abrir local do arquivo", () => AcoesProcesso.AbrirLocalDoArquivo(linha.Caminho), linha.Caminho.Length > 0));
        menu.Items.Add(CriarItem("Pesquisar online", () => AcoesProcesso.PesquisarOnline(linha)));
        menu.Items.Add(CriarItem("Propriedades", () => AcoesProcesso.AbrirPropriedades(linha.Caminho), linha.Caminho.Length > 0));
    }

    private void SelecionarColunasProcessos()
    {
        var opcoes = new List<(string, bool)>
        {
            ("Memória da GPU", MostrarGpuMemoria),
            ("Motor da GPU", MostrarGpuMotor),
        };
        var resultado = Dialogos.SelecionarColunas(this, "Selecionar colunas", opcoes);
        if (resultado is null || resultado.Length < 2)
        {
            return;
        }
        MostrarGpuMemoria = resultado[0];
        MostrarGpuMotor = resultado[1];
        AjustarPainelProcessos();
    }

    private void Depurar(ProcessoLinha linha)
    {
        try
        {
            Process.Start(new ProcessStartInfo("devenv.exe", $"/p {linha.Pid}") { UseShellExecute = true });
        }
        catch
        {
            Dialogos.Aviso(this, "Depurar", "O Visual Studio não foi encontrado neste computador. Instale o Visual Studio para depurar processos a partir daqui.");
        }
    }

    private void CriarDespejo(ProcessoLinha linha)
    {
        string? caminho = AcoesProcesso.CriarDespejoDeMemoria(linha);
        if (caminho is not null)
        {
            Dialogos.Aviso(this, "Criar arquivo de despejo de memória", $"Despejo criado na área de trabalho:\n{caminho}");
        }
        else
        {
            Dialogos.Aviso(this, "Criar arquivo de despejo de memória", "Não foi possível criar o despejo. O processo pode estar protegido pelo sistema.");
        }
    }
}
