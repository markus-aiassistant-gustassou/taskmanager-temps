using System.Diagnostics;
using System.Management;
using System.ServiceProcess;
using Microsoft.Win32;
using GerenciadorTemperaturas.Core.Native;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed class ItemInicializacao
{
    public string Nome { get; set; } = "";
    public string Fornecedor { get; set; } = "";
    public string Status { get; set; } = "";
    public string Impacto { get; set; } = "Não medido(a)";
    public bool Habilitado { get; set; }
    public string Origem { get; set; } = "";
    public string Chave { get; set; } = "";
    public string Caminho { get; set; } = "";
    public string Comando { get; set; } = "";
    public bool EhAtalho { get; set; }
}

public sealed class ItemServico
{
    public string Nome { get; set; } = "";
    public string Descricao { get; set; } = "";
    public int Pid { get; set; }
    public string Status { get; set; } = "";
    public string Grupo { get; set; } = "";
    public string TipoInicio { get; set; } = "";
    public string Conta { get; set; } = "";
    public bool EmExecucao { get; set; }
    public string NomeExibicao { get; set; } = "";
    public bool PodeIniciar { get; set; }
    public bool PodeParar { get; set; }
    public bool PodeReiniciar { get; set; }
}

public sealed class SessaoUsuario
{
    public string Usuario { get; set; } = "";
    public string Dominio { get; set; } = "";
    public string Status { get; set; } = "";
    public uint EstadoCodigo { get; set; }
    public bool Atual { get; set; }
    public double CpuPercentual { get; set; }
    public long MemoriaBytes { get; set; }
    public double DiscoBytesPorSegundo { get; set; }
    public double RedeBytesPorSegundo { get; set; }
    public int SessaoId { get; set; }
    public int Processos { get; set; }
}

public static partial class PaginasSampler
{
    private static readonly object CadeadoDescricoes = new();
    private static Dictionary<string, (string Exibicao, string Descricao, string TipoInicio, string Conta, string Grupo)> _descricoesServicos = new(StringComparer.OrdinalIgnoreCase);
    private static DateTime _descricoesEm = DateTime.MinValue;

    public static List<ItemInicializacao> LerInicializacao()
    {
        var aprovados = LerAprovados();
        var itens = new List<ItemInicializacao>();
        using var chaveRunUsuario = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run");
        LerRun(chaveRunUsuario, "Usuário", aprovados, itens);
        using var chaveRunMaquina = Registry.LocalMachine.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run");
        LerRun(chaveRunMaquina, "Computador", aprovados, itens);
        using var chaveRun32 = Registry.LocalMachine.OpenSubKey(@"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run");
        LerRun(chaveRun32, "Computador (32 bits)", aprovados, itens);
        LerPastaInicio(Environment.GetFolderPath(Environment.SpecialFolder.Startup), "Usuário", aprovados, itens);
        LerPastaInicio(Environment.GetFolderPath(Environment.SpecialFolder.CommonStartup), "Computador", aprovados, itens);
        return itens.OrderBy(i => i.Nome, StringComparer.OrdinalIgnoreCase).ToList();
    }

    private static Dictionary<string, bool> LerAprovados()
    {
        var mapa = new Dictionary<string, bool>(StringComparer.OrdinalIgnoreCase);
        var chaves = new[]
        {
            (Registry.CurrentUser, @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"),
            (Registry.CurrentUser, @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder"),
            (Registry.LocalMachine, @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"),
            (Registry.LocalMachine, @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32"),
            (Registry.LocalMachine, @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder"),
        };
        foreach (var (raiz, caminho) in chaves)
        {
            try
            {
                using var chave = raiz.OpenSubKey(caminho);
                if (chave is null) continue;
                foreach (string nome in chave.GetValueNames())
                {
                    if (chave.GetValue(nome) is byte[] bytes && bytes.Length > 0)
                    {
                        mapa[nome] = (bytes[0] & 1) == 0;
                    }
                }
            }
            catch { }
        }
        return mapa;
    }

    private static bool Habilitado(string nome, Dictionary<string, bool> aprovados)
    {
        if (aprovados.TryGetValue(nome, out bool sim)) return sim;
        if (aprovados.TryGetValue(nome + ".lnk", out sim)) return sim;
        return true;
    }

    private static void LerRun(RegistryKey? chave, string origem, Dictionary<string, bool> aprovados, List<ItemInicializacao> itens)
    {
        if (chave is null) return;
        foreach (string nome in chave.GetValueNames())
        {
            string comando = chave.GetValue(nome) as string ?? "";
            if (comando.Length == 0) continue;
            string caminho = ExtrairCaminho(comando);
            string fornecedor = ProcessoNativo.ObterEditorArquivo(caminho);
            bool habilitado = Habilitado(nome, aprovados);
            itens.Add(new ItemInicializacao
            {
                Nome = nome,
                Fornecedor = fornecedor,
                Status = habilitado ? "Habilitado" : "Desabilitado",
                Habilitado = habilitado,
                Impacto = habilitado ? "Não medido(a)" : "Nenhum",
                Origem = origem,
                Chave = origem + "|Run|" + nome,
                Caminho = caminho,
                Comando = comando,
            });
        }
    }

    private static void LerPastaInicio(string pasta, string origem, Dictionary<string, bool> aprovados, List<ItemInicializacao> itens)
    {
        if (string.IsNullOrWhiteSpace(pasta) || !Directory.Exists(pasta)) return;
        foreach (string arquivo in Directory.GetFiles(pasta).Where(f => f.EndsWith(".lnk", StringComparison.OrdinalIgnoreCase)))
        {
            string nome = Path.GetFileNameWithoutExtension(arquivo);
            bool habilitado = Habilitado(nome, aprovados);
            string? destino = AtalhosWindows.ObterDestinoAtalho(arquivo);
            string fornecedor = destino is null ? "" : ProcessoNativo.ObterEditorArquivo(destino);
            itens.Add(new ItemInicializacao
            {
                Nome = nome,
                Fornecedor = fornecedor,
                Status = habilitado ? "Habilitado" : "Desabilitado",
                Habilitado = habilitado,
                Impacto = habilitado ? "Não medido(a)" : "Nenhum",
                Origem = origem,
                Chave = origem + "|Pasta|" + nome,
                Caminho = arquivo,
                Comando = arquivo,
                EhAtalho = true,
            });
        }
    }


    private static string ExtrairCaminho(string comando)
    {
        string c = comando.Trim();
        if (c.StartsWith("\""))
        {
            int fim = c.IndexOf('"', 1);
            if (fim > 0) return Environment.ExpandEnvironmentVariables(c[1..fim]);
        }
        int espaco = c.IndexOf(' ');
        string bruto = espaco > 0 ? c[..espaco] : c;
        return Environment.ExpandEnvironmentVariables(bruto);
    }

    public static bool AlternarInicializacao(ItemInicializacao item)
    {
        try
        {
            if (item.EhAtalho)
            {
                string raiz = item.Origem == "Usuário" ? "HKCU" : "HKLM";
                return GravarAprovado(raiz, @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder", item.Nome + ".lnk", item.Habilitado);
            }
            string sub = item.Origem.Contains("32") ? @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32" : @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
            string raizRun = item.Origem == "Usuário" ? "HKCU" : "HKLM";
            return GravarAprovado(raizRun, sub, item.Nome, item.Habilitado);
        }
        catch { return false; }
    }

    private static bool GravarAprovado(string raiz, string caminho, string nome, bool habilitadoAtualmente)
    {
        // Valor 02 = permitido, 03 = desativado. Se fica inverso, ajusta a decisão do usuário.
        using var chave = raiz == "HKCU" ? Registry.CurrentUser.CreateSubKey(caminho) : Registry.LocalMachine.CreateSubKey(caminho);
        if (chave is null) return false;
        byte[] valor = new byte[12];
        valor[0] = habilitadoAtualmente ? (byte)3 : (byte)2;
        chave.SetValue(nome, valor, RegistryValueKind.Binary);
        return true;
    }

    /// <summary>
    /// Serviços pelo SCM (estado e PID a cada chamada). Nome de exibição e
    /// descrição vêm do WMI e tipo de início, conta e grupo do registro,
    /// em cache de 60 segundos.
    /// </summary>
    public static List<ItemServico> LerServicos()
    {
        var descricoes = ObterDescricoesServicos();
        var resultado = new List<ItemServico>();
        foreach (var registro in ProcessoNativo.ObterTodosServicos())
        {
            descricoes.TryGetValue(registro.Nome, out var desc);
            resultado.Add(new ItemServico
            {
                Nome = registro.Nome,
                NomeExibicao = desc.Exibicao is { Length: > 0 } ? desc.Exibicao : registro.NomeExibicao,
                Descricao = desc.Descricao ?? "",
                Pid = unchecked((int)registro.Pid),
                EmExecucao = registro.Estado == 4,
                Status = TraduzirEstado(registro.Estado),
                TipoInicio = desc.TipoInicio ?? "",
                Conta = desc.Conta ?? "",
                Grupo = desc.Grupo ?? "",
            });
        }
        return resultado.OrderBy(x => x.Nome, StringComparer.OrdinalIgnoreCase).ToList();
    }

    private static Dictionary<string, (string Exibicao, string Descricao, string TipoInicio, string Conta, string Grupo)> ObterDescricoesServicos()
    {
        lock (CadeadoDescricoes)
        {
            if (_descricoesServicos.Count > 0 && (DateTime.UtcNow - _descricoesEm) < TimeSpan.FromSeconds(60))
            {
                return _descricoesServicos;
            }
            var mapa = new Dictionary<string, (string Exibicao, string Descricao, string TipoInicio, string Conta, string Grupo)>(StringComparer.OrdinalIgnoreCase);
            try
            {
                using var s = new ManagementObjectSearcher("SELECT Name, DisplayName, Description FROM Win32_Service");
                foreach (ManagementObject item in s.Get())
                {
                    string nome = (item["Name"] ?? "").ToString()!;
                    if (nome.Length == 0) continue;
                    mapa[nome] = ((item["DisplayName"] ?? "").ToString()!, (item["Description"] ?? "").ToString()!, "", "", "");
                }
            }
            catch { }

            try
            {
                using var chaveServicos = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Services");
                foreach (string nome in chaveServicos?.GetSubKeyNames() ?? Array.Empty<string>())
                {
                    using var chave = chaveServicos!.OpenSubKey(nome);
                    if (chave is null) continue;
                    int inicio = chave.GetValue("Start") is int valorInicio ? valorInicio : -1;
                    int atraso = chave.GetValue("DelayedAutostart") is int valorAtraso ? valorAtraso : 0;
                    string conta = TraduzirConta(chave.GetValue("ObjectName") as string);
                    string grupo = chave.GetValue("Group") as string ?? "";
                    mapa.TryGetValue(nome, out var atual);
                    mapa[nome] = (atual.Exibicao ?? "", atual.Descricao ?? "", TraduzirTipoInicio(inicio, atraso), conta, grupo);
                }
            }
            catch { }

            _descricoesServicos = mapa;
            _descricoesEm = DateTime.UtcNow;
            return mapa;
        }
    }

    private static string TraduzirEstado(uint estado)
    {
        return estado switch
        {
            4 => "Em execução",
            1 => "Parado",
            7 => "Pausado",
            2 => "Iniciando",
            3 => "Parando",
            5 => "Continuando",
            6 => "Pausando",
            _ => "Desconhecido",
        };
    }

    public static bool ControlarServico(string nome, string acao)
    {
        try
        {
            using var servico = new ServiceController(nome);
            if (acao == "iniciar") servico.Start();
            else if (acao == "parar") servico.Stop();
            else if (acao == "reiniciar") { servico.Stop(); servico.WaitForStatus(ServiceControllerStatus.Stopped, TimeSpan.FromSeconds(15)); servico.Start(); }
            return true;
        }
        catch { return false; }
    }

    public static List<SessaoUsuario> LerSessoes(bool nomeCompleto = false)
    {
        var resultado = new List<SessaoUsuario>();
        try
        {
            foreach (var sessao in SessoesWindows.LerSessoes())
            {
                string usuario = nomeCompleto
                    ? GerenciadorTemperaturas.Core.Models.Calculos.NomeContaExibicao(sessao.Dominio, sessao.Usuario, true)
                    : sessao.Usuario;
                if (!nomeCompleto && usuario.Length > 0) usuario = char.ToUpper(usuario[0]) + usuario[1..];
                resultado.Add(new SessaoUsuario
                {
                    SessaoId = unchecked((int)sessao.Id),
                    Usuario = usuario,
                    Dominio = sessao.Dominio,
                    Status = TraduzirEstadoSessao(sessao.EstadoCodigo),
                    EstadoCodigo = sessao.EstadoCodigo,
                    Atual = sessao.Atual,
                });
            }
        }
        catch { }

        if (resultado.Count == 0)
        {
            try
            {
                using var processoAtual = Process.GetCurrentProcess();
                int sessaoAtual = processoAtual.SessionId;
                string usuario = nomeCompleto
                    ? GerenciadorTemperaturas.Core.Models.Calculos.NomeContaExibicao(Environment.UserDomainName, Environment.UserName, true)
                    : Environment.UserName;
                if (!nomeCompleto && usuario.Length > 0) usuario = char.ToUpper(usuario[0]) + usuario[1..];
                resultado.Add(new SessaoUsuario
                {
                    SessaoId = sessaoAtual,
                    Usuario = usuario,
                    Dominio = Environment.UserDomainName,
                    Status = "Em execução",
                    EstadoCodigo = 0,
                    Atual = true,
                });
            }
            catch { }
        }
        return resultado;
    }
}
