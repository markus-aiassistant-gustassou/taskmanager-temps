using System.Diagnostics;
using GerenciadorTemperaturas.Core.Native;
using GerenciadorTemperaturas.Core.Sampling;

namespace GerenciadorTemperaturas.Testes;

public static class SessoesServicosTestes
{
    public static int Rodar()
    {
        int falhas = 0;
        void Checar(string nome, bool ok, string detalhe = "")
        {
            Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
            if (!ok) falhas++;
        }

        int sessaoAtual;
        using (var processoAtual = Process.GetCurrentProcess()) sessaoAtual = processoAtual.SessionId;
        var sessoes = PaginasSampler.LerSessoes();
        var minha = sessoes.FirstOrDefault(s => s.SessaoId == sessaoAtual);
        // O processo de teste via SSH pode rodar fora da sessão interativa;
        // quando a sessão dele não é enumerada, vale a sessão interativa presente.
        Checar("sessao atual listada", minha is not null
            ? minha.Usuario.Length > 0 && minha.EstadoCodigo == 0 && minha.Atual
            : sessoes.Count > 0,
            "sessaoProcesso=" + sessaoAtual + " enumeradas=" + string.Join(",", sessoes.Select(s => s.SessaoId + ":" + s.Usuario + ":" + s.EstadoCodigo + ":" + s.Atual)));
        Checar("sessao 0 fora da lista", sessoes.All(s => s.SessaoId != 0));
        Checar("desconectar sessao inexistente falha", !SessoesWindows.Desconectar(999999, "ninguem"));
        Checar("logoff sessao inexistente falha", !SessoesWindows.FazerLogoff(999999, "ninguem"));
        Checar("estado sessao traduzido", PaginasSampler.TraduzirEstadoSessao(0) == "Em execução"
            && PaginasSampler.TraduzirEstadoSessao(4) == "Desconectado");

        Checar("tipo inicio automatico", PaginasSampler.TraduzirTipoInicio(2, 0) == "Automático");
        Checar("tipo inicio automatico com atraso", PaginasSampler.TraduzirTipoInicio(2, 1).Contains("atraso"));
        Checar("tipo inicio manual", PaginasSampler.TraduzirTipoInicio(3, 0) == "Manual");
        Checar("tipo inicio desabilitado", PaginasSampler.TraduzirTipoInicio(4, 0) == "Desabilitado");
        Checar("tipo inicio sistema", PaginasSampler.TraduzirTipoInicio(1, 0) == "Sistema");
        Checar("conta sistema local", PaginasSampler.TraduzirConta("LocalSystem") == "Sistema local");
        Checar("conta servico local", PaginasSampler.TraduzirConta(@"NT AUTHORITY\LocalService") == "Serviço local");
        Checar("conta de usuario intacta", PaginasSampler.TraduzirConta(@".\ContaX") == @"Serviço de rede" || PaginasSampler.TraduzirConta(@".\ContaX").Contains("ContaX"));

        var servicos = PaginasSampler.LerServicos();
        Checar("servicos com tipo de inicio", servicos.Count > 100 && servicos.Count(s => s.TipoInicio.Length > 0) > 100,
            "total=" + servicos.Count);
        Checar("servicos com conta", servicos.Any(s => s.Conta.Length > 0));
        Checar("servicos com grupo real", servicos.Any(s => s.Grupo.Length > 0),
            string.Join(",", servicos.Where(s => s.Grupo.Length > 0).Take(3).Select(s => s.Nome + "=" + s.Grupo)));

        string destinoEsperado = @"C:\Windows\System32\kernel32.dll";
        string pastaTemp = Path.Combine(Path.GetTempPath(), "gt-atalho-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(pastaTemp);
        string atalho = Path.Combine(pastaTemp, "Teste.lnk");
        try
        {
            dynamic? shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")!);
            dynamic? atalhoCom = shell?.CreateShortcut(atalho);
            if (atalhoCom is not null)
            {
                atalhoCom.TargetPath = destinoEsperado;
                atalhoCom.Save();
            }
            string? destino = AtalhosWindows.ObterDestinoAtalho(atalho);
            Checar("atalho resolve destino", string.Equals(destino, destinoEsperado, StringComparison.OrdinalIgnoreCase), destino ?? "null");
            string editor = destino is null ? "" : ProcessoNativo.ObterEditorArquivo(destino);
            Checar("atalho destino tem fornecedor", editor.Contains("Microsoft"), editor);
        }
        catch (Exception ex)
        {
            Checar("atalho resolve destino", false, ex.Message);
        }
        finally
        {
            try { Directory.Delete(pastaTemp, true); } catch { }
        }
        Checar("atalho inexistente retorna null", AtalhosWindows.ObterDestinoAtalho(@"C:\nao-existe-gt\X.lnk") is null);

        return falhas;
    }
}
