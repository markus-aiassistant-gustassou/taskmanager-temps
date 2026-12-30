namespace GerenciadorTemperaturas.Core.Models;

public static class Calculos
{
    public static double PercentualCpu(long deltaTicks, double segundosDecorridos, int processadoresLogicos)
    {
        if (segundosDecorridos <= 0 || processadoresLogicos <= 0)
        {
            return 0;
        }
        double segundosCpu = deltaTicks / (double)TimeSpan.TicksPerSecond;
        double valor = segundosCpu / segundosDecorridos * 100.0 / processadoresLogicos;
        if (valor < 0)
        {
            return 0;
        }
        return Math.Min(valor, 100.0);
    }

    public static double TaxaBytesPorSegundo(ulong deltaBytes, double segundosDecorridos)
    {
        if (segundosDecorridos <= 0)
        {
            return 0;
        }
        return deltaBytes / segundosDecorridos;
    }

    public static double FracaoMapaDeCalor(double valor, double maximo)
    {
        if (valor <= 0 || maximo <= 0)
        {
            return 0;
        }
        double fracao = Math.Min(1.0, valor / maximo);
        return Math.Sqrt(fracao);
    }

    public static string NomeDoGrupo(int pid, string nomeExecutavel, string nomeAmigavel, string? primeiroServico)
    {
        if (pid == 0 || pid == 4)
        {
            return "NT Kernel & System";
        }
        string exe = (nomeExecutavel ?? "").Trim();
        if (string.Equals(exe, "svchost.exe", StringComparison.OrdinalIgnoreCase))
        {
            return string.IsNullOrWhiteSpace(primeiroServico)
                ? "Host de Serviço"
                : "Host de Serviço: " + primeiroServico.Trim();
        }
        string amigavel = (nomeAmigavel ?? "").Trim();
        if (!string.IsNullOrWhiteSpace(amigavel))
        {
            return amigavel;
        }
        return NomeSemExtensao(exe);
    }

    public static string NomeSemExtensao(string nomeExecutavel)
    {
        string nome = Path.GetFileNameWithoutExtension((nomeExecutavel ?? "").Trim());
        return string.IsNullOrWhiteSpace(nome) ? (nomeExecutavel ?? "") : nome;
    }

    /// <summary>Nome da conta para exibição: contas de sistema sempre traduzidas e curtas.</summary>
    public static string NomeContaExibicao(string? dominio, string? nome, bool completo)
    {
        string n = (nome ?? "").Trim();
        if (n.Length == 0)
        {
            return "";
        }
        string dom = (dominio ?? "").Trim();
        if (string.Equals(dom, "NT AUTHORITY", StringComparison.OrdinalIgnoreCase))
        {
            return Native.ProcessoNativo.TraduzirUsuario(dom, n);
        }
        return completo && dom.Length > 0 ? dom + "\\" + n : n;
    }

    public static bool CorrespondeABusca(ProcessoLeitura item, string? filtro)
    {
        if (string.IsNullOrWhiteSpace(filtro))
        {
            return true;
        }
        string termo = filtro.Trim();
        return item.NomeAmigavel.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.NomeExecutavel.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.Descricao.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.Editor.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.Caminho.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.Usuario.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.Grupo.Contains(termo, StringComparison.OrdinalIgnoreCase)
            || item.Pid.ToString().Equals(termo, StringComparison.Ordinal);
    }
}
