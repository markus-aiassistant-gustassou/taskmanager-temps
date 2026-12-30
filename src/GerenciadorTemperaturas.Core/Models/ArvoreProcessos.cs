namespace GerenciadorTemperaturas.Core.Models;

/// <summary>Uma linha visível da árvore de processos.</summary>
internal sealed class NoArvore
{
    public ProcessoLeitura Processo { get; init; } = null!;
    public int Nivel { get; init; }
    public bool TemFilhos { get; init; }
    public bool Expandido { get; init; }
}

/// <summary>
/// Monta a hierarquia pai e filho a partir da amostra. O pai só é aceito
/// se existir na amostra e não tiver começado depois do filho, o que
/// evita ligar processos a um PID reutilizado.
/// </summary>
internal static class ArvoreProcessos
{
    public static bool PaiValido(ProcessoLeitura filho, ProcessoLeitura pai)
    {
        return pai.Pid == filho.ParentPid
            && pai.Pid != filho.Pid
            && (pai.Inicio == default || filho.Inicio == default || pai.Inicio <= filho.Inicio);
    }

    public static List<NoArvore> Achat(
        IReadOnlyList<ProcessoLeitura> todos,
        ISet<int> expandidos,
        Func<ProcessoLeitura, object?> chave,
        bool decrescente,
        Func<ProcessoLeitura, bool>? filtro)
    {
        var porPid = new Dictionary<int, ProcessoLeitura>();
        foreach (var item in todos)
        {
            if (!porPid.ContainsKey(item.Pid)) porPid[item.Pid] = item;
        }

        ProcessoLeitura? PaiReal(ProcessoLeitura item)
        {
            var vistos = new HashSet<int> { item.Pid };
            var atual = item;
            while (true)
            {
                int paiPid = atual.ParentPid;
                if (paiPid == 0 || paiPid == atual.Pid || !porPid.TryGetValue(paiPid, out var pai)) return null;
                if (!PaiValido(atual, pai)) return null;
                if (!vistos.Add(paiPid)) return null;
                return pai;
            }
        }

        HashSet<int> visiveis;
        var expandidosEfetivos = new HashSet<int>(expandidos);
        if (filtro is null)
        {
            visiveis = new HashSet<int>(porPid.Keys);
        }
        else
        {
            visiveis = new HashSet<int>();
            foreach (var item in porPid.Values)
            {
                if (!filtro(item)) continue;
                visiveis.Add(item.Pid);
                var ancestral = PaiReal(item);
                var guarda = new HashSet<int> { item.Pid };
                while (ancestral is not null && guarda.Add(ancestral.Pid))
                {
                    visiveis.Add(ancestral.Pid);
                    expandidosEfetivos.Add(ancestral.Pid);
                    ancestral = PaiReal(ancestral);
                }
            }
        }

        var filhosPorPai = new Dictionary<int, List<ProcessoLeitura>>();
        var raizes = new List<ProcessoLeitura>();
        foreach (var item in porPid.Values)
        {
            if (!visiveis.Contains(item.Pid)) continue;
            var pai = PaiReal(item);
            if (pai is null || !visiveis.Contains(pai.Pid))
            {
                raizes.Add(item);
            }
            else
            {
                if (!filhosPorPai.TryGetValue(pai.Pid, out var lista))
                {
                    lista = new List<ProcessoLeitura>();
                    filhosPorPai[pai.Pid] = lista;
                }
                lista.Add(item);
            }
        }

        int Comparar(ProcessoLeitura a, ProcessoLeitura b)
        {
            object? ka = chave(a);
            object? kb = chave(b);
            int c = ka is string sa && kb is string sb
                ? string.Compare(sa, sb, StringComparison.OrdinalIgnoreCase)
                : Comparer<object>.Default.Compare(ka, kb);
            return decrescente ? -c : c;
        }

        raizes.Sort(Comparar);
        foreach (var lista in filhosPorPai.Values) lista.Sort(Comparar);

        var resultado = new List<NoArvore>();
        var caminho = new HashSet<int>();

        void Adicionar(ProcessoLeitura item, int nivel)
        {
            bool temFilhos = filhosPorPai.TryGetValue(item.Pid, out var filhos) && filhos.Count > 0;
            resultado.Add(new NoArvore
            {
                Processo = item,
                Nivel = nivel,
                TemFilhos = temFilhos,
                Expandido = expandidosEfetivos.Contains(item.Pid),
            });
            if (!temFilhos || !expandidosEfetivos.Contains(item.Pid)) return;
            caminho.Add(item.Pid);
            foreach (var filho in filhos!)
            {
                if (!caminho.Contains(filho.Pid)) Adicionar(filho, nivel + 1);
            }
            caminho.Remove(item.Pid);
        }

        foreach (var raiz in raizes) Adicionar(raiz, 0);
        return resultado;
    }
}
