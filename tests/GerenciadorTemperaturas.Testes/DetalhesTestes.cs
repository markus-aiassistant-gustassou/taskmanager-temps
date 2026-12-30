using GerenciadorTemperaturas.Core.Native;
using GerenciadorTemperaturas.Core.Sampling;

namespace GerenciadorTemperaturas.Testes;

public static class DetalhesTestes
{
    public static int Rodar()
    {
        int falhas = 0;
        void Checar(string nome, bool ok, string detalhe = "")
        {
            Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
            if (!ok) falhas++;
        }

        int pidAtual = Environment.ProcessId;
        var detalhes = ProcessoDetalhesSampler.Ler(pidAtual, DateTime.MinValue, Array.Empty<GerenciadorTemperaturas.Core.Models.ProcessoLeitura>());
        Checar("detalhes processo atual existe", detalhes is not null);
        Checar("detalhes linha de comando do atual", detalhes is not null && detalhes.LinhaComando.Length > 0,
            $"status={ProcessoNativo.UltimoStatusLinha} retorno={ProcessoNativo.UltimoRetornoLinha} comp={ProcessoNativo.UltimoComprimentoLinha} texto={(detalhes?.LinhaComando ?? "null")}");
        Checar("detalhes pid inexistente retorna null",
            ProcessoDetalhesSampler.Ler(999999, DateTime.MinValue, Array.Empty<GerenciadorTemperaturas.Core.Models.ProcessoLeitura>()) is null);

        var (estadoKernel, publicadorKernel) = ProcessoDetalhesSampler.VerificarAssinatura(@"C:\Windows\System32\kernel32.dll");
        Checar("assinatura kernel32 valida", estadoKernel == "Válida" && publicadorKernel.Contains("Microsoft"),
            estadoKernel + " | " + publicadorKernel + " | codigo=" + ProcessoDetalhesSampler.UltimoCodigoAssinatura.ToString("X8"));

        string temporario = Path.Combine(Path.GetTempPath(), "gt-sem-assinatura-" + Guid.NewGuid().ToString("N") + ".txt");
        try
        {
            File.WriteAllText(temporario, "sem assinatura");
            var (estadoTemp, _) = ProcessoDetalhesSampler.VerificarAssinatura(temporario);
            Checar("arquivo sem assinatura nao e valido", estadoTemp != "Válida", estadoTemp);
        }
        finally
        {
            try { File.Delete(temporario); } catch { }
        }

        return falhas;
    }
}
