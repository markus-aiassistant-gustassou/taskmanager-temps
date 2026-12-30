using GerenciadorTemperaturas.Core.Models;
using GerenciadorTemperaturas.Core.Sampling;

namespace GerenciadorTemperaturas.Testes;

public static class ArvoreTestes
{
    private static readonly DateTime Base = new(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc);

    private static ProcessoLeitura Fazer(int pid, int pai, int inicioSegundos, string nome)
    {
        return new ProcessoLeitura
        {
            Pid = pid,
            ParentPid = pai,
            Inicio = Base.AddSeconds(inicioSegundos),
            NomeAmigavel = nome,
            NomeExecutavel = nome + ".exe",
            Caminho = @"C:\Apps\" + nome + ".exe",
            Usuario = "Pessoa Teste",
            Grupo = "Grupo " + nome,
            Editor = "",
        };
    }

    public static int Rodar()
    {
        int falhas = 0;
        void Checar(string nome, bool ok, string detalhe = "")
        {
            Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
            if (!ok) falhas++;
        }

        var todos = new List<ProcessoLeitura>
        {
            Fazer(1, 0, 100, "Alpha"),
            Fazer(2, 1, 110, "Beta"),
            Fazer(3, 1, 120, "Gama"),
            Fazer(4, 2, 130, "Delta"),
            Fazer(5, 999, 140, "Orfão"),
            Fazer(6, 7, 150, "Seis"),
            Fazer(7, 6, 160, "Sete"),
            Fazer(8, 1, 50, "CedoDemais"),
        };

        var achatada = ArvoreProcessos.Achat(todos, new HashSet<int> { 1, 2, 6 }, p => p.Pid, false, null);
        string ordem = string.Join(",", achatada.Select(n => n.Processo.Pid));
        Checar("arvore achata na ordem esperada", ordem == "1,2,4,3,5,6,7,8", ordem);
        Checar("arvore niveis corretos", achatada.Select(n => n.Nivel).SequenceEqual(new[] { 0, 1, 2, 1, 0, 0, 1, 0 }),
            string.Join(",", achatada.Select(n => n.Nivel)));
        Checar("arvore tem filhos marcados", achatada.First(n => n.Processo.Pid == 1).TemFilhos
            && achatada.First(n => n.Processo.Pid == 2).TemFilhos
            && !achatada.First(n => n.Processo.Pid == 4).TemFilhos);

        var recolhida = ArvoreProcessos.Achat(todos, new HashSet<int>(), p => p.Pid, false, null);
        string ordemRecolhida = string.Join(",", recolhida.Select(n => n.Processo.Pid));
        Checar("arvore recolhida mostra so raizes", ordemRecolhida == "1,5,6,8", ordemRecolhida);

        var filtrada = ArvoreProcessos.Achat(todos, new HashSet<int>(), p => p.Pid, false, p => p.Pid == 4);
        string ordemFiltrada = string.Join(",", filtrada.Select(n => n.Processo.Pid));
        Checar("arvore filtro mantem ancestrais", ordemFiltrada == "1,2,4", ordemFiltrada);

        var itemBusca = Fazer(42, 0, 200, "Zeta");
        itemBusca.Caminho = @"D:\Pasta\Coisa.exe";
        itemBusca.Usuario = "Maria";
        itemBusca.Grupo = "Serviço X";
        Checar("busca por caminho", Calculos.CorrespondeABusca(itemBusca, "pasta"));
        Checar("busca por usuario", Calculos.CorrespondeABusca(itemBusca, "maria"));
        Checar("busca por grupo", Calculos.CorrespondeABusca(itemBusca, "serviço x"));

        var itemFiltro = Fazer(50, 0, 300, "Filtro");
        itemFiltro.Status = "Não respondendo";
        itemFiltro.RedeBytesPorSegundo = 100;
        itemFiltro.GpuMemoriaBytes = 10;
        itemFiltro.DiscoBytesPorSegundo = 5;
        Checar("filtro sem resposta", FiltrosProcesso.Passa(itemFiltro, new[] { FiltrosProcesso.SemResposta }));
        Checar("filtro usando rede", FiltrosProcesso.Passa(itemFiltro, new[] { FiltrosProcesso.Rede }));
        Checar("filtro usando gpu", FiltrosProcesso.Passa(itemFiltro, new[] { FiltrosProcesso.Gpu }));
        Checar("filtro usando disco", FiltrosProcesso.Passa(itemFiltro, new[] { FiltrosProcesso.Disco }));
        Checar("filtro sem editor", FiltrosProcesso.Passa(itemFiltro, new[] { FiltrosProcesso.SemEditor }));
        var itemOk = Fazer(51, 0, 310, "Ok");
        itemOk.Status = "Em execução";
        itemOk.Editor = "Microsoft";
        Checar("filtros combinados rejeitam item ok", !FiltrosProcesso.Passa(itemOk,
            new[] { FiltrosProcesso.SemResposta, FiltrosProcesso.SemEditor, FiltrosProcesso.Rede }));
        Checar("sem filtros passa tudo", FiltrosProcesso.Passa(itemOk, Array.Empty<string>()));

        Checar("politica pausada nao coleta", !PoliticaAtualizacao.Para(PaginaColeta.Processos, true, true).Processos);
        Checar("politica retomada coleta", PoliticaAtualizacao.Para(PaginaColeta.Processos, true, false).Processos);
        Checar("politica pausada desempenho nao coleta", !PoliticaAtualizacao.Para(PaginaColeta.Desempenho, true, true).Desempenho);

        return falhas;
    }
}
