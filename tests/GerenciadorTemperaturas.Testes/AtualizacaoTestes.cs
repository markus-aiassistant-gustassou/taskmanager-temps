using System.Net;
using System.Security.Cryptography;
using System.Text;
using GerenciadorTemperaturas.Core.Atualizacao;

namespace GerenciadorTemperaturas.Testes;

public static class AtualizacaoTestes
{
    private sealed class HandlerFalso : HttpMessageHandler
    {
        private readonly Func<HttpRequestMessage, HttpResponseMessage> _responder;

        public HandlerFalso(Func<HttpRequestMessage, HttpResponseMessage> responder) => _responder = responder;

        protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken) =>
            Task.FromResult(_responder(request));
    }

    private const string JsonRelease = """
        {
          "tag_name": "v0.9.0",
          "html_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/tag/v0.9.0",
          "body": "Notas da versao de teste.",
          "assets": [
            {
              "name": "taskmanager-temps.exe",
              "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v0.9.0/taskmanager-temps.exe",
              "size": 999,
              "digest": "sha256:0000"
            },
            {
              "name": "taskmanager-temps-setup.exe",
              "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v0.9.0/taskmanager-temps-setup.exe",
              "size": 12345,
              "digest": "sha256:ABC123def"
            }
          ]
        }
        """;

    public static async Task<int> RodarAsync()
    {
        int falhas = 0;
        void Checar(string nome, bool ok, string detalhe = "")
        {
            Console.WriteLine((ok ? "PASS " : "FAIL ") + nome + (detalhe.Length > 0 ? " | " + detalhe : ""));
            if (!ok)
            {
                falhas++;
            }
        }

        Checar("normalizar versao com v", Atualizador.NormalizarVersao(" v1.2.3 ") == "1.2.3");
        Checar("normalizar versao invalida", Atualizador.NormalizarVersao("lixo") is null);
        Checar("tem atualizacao maior", Atualizador.TemAtualizacao("0.7.0", "v0.8.0"));
        Checar("tem atualizacao igual nao", !Atualizador.TemAtualizacao("0.7.0", "0.7.0"));
        Checar("tem atualizacao menor nao", !Atualizador.TemAtualizacao("0.8.0", "0.7.0"));
        Checar("tem atualizacao invalida nao", !Atualizador.TemAtualizacao("0.7.0", "lixo"));

        var info = Atualizador.InterpretarRelease(JsonRelease);
        Checar("interpretar release versao", info is not null && info.Versao == "0.9.0", info?.Versao ?? "null");
        Checar("interpretar release asset setup", info?.Instalador is not null
            && info.Instalador.Nome == "taskmanager-temps-setup.exe"
            && info.Instalador.TamanhoBytes == 12345
            && string.Equals(info.Instalador.Sha256, "ABC123def", StringComparison.OrdinalIgnoreCase),
            info?.Instalador is null ? "sem instalador" : $"{info.Instalador.Nome} {info.Instalador.TamanhoBytes} {info.Instalador.Sha256}");

        var semSetup = Atualizador.InterpretarRelease(JsonRelease.Replace("taskmanager-temps-setup.exe", "outro.exe"));
        Checar("interpretar release sem setup", semSetup is not null && semSetup.Instalador is null);

        string jsonMaior = JsonRelease.Replace("v0.9.0", "v9.9.9");
        using (var cliente = new HttpClient(new HandlerFalso(_ => new HttpResponseMessage(HttpStatusCode.OK)
        {
            Content = new StringContent(jsonMaior, Encoding.UTF8, "application/json"),
        })))
        {
            var resultado = await Atualizador.VerificarAsync(cliente);
            Checar("verificar com handler falso encontra nova", resultado.TemAtualizacao && resultado.Info?.Versao == "9.9.9", resultado.Info?.Versao ?? "null");
        }

        byte[] bytes = Encoding.UTF8.GetBytes("instalador de teste");
        string hashCerto = Convert.ToHexString(SHA256.HashData(bytes));
        string destinoOk = Path.Combine(Path.GetTempPath(), $"tm-testes-setup-ok-{Guid.NewGuid():N}.exe");
        var infoDownload = new InfoAtualizacao
        {
            Tag = "v9.9.9",
            Versao = "9.9.9",
            Instalador = new InstaladorDisponivel
            {
                Nome = Atualizador.NomeAssetInstalador,
                Url = "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v9.9.9/taskmanager-temps-setup.exe",
                TamanhoBytes = bytes.Length,
                Sha256 = hashCerto,
            },
        };
        using (var cliente = new HttpClient(new HandlerFalso(_ => new HttpResponseMessage(HttpStatusCode.OK)
        {
            Content = new ByteArrayContent(bytes),
        })))
        {
            string caminho = await Atualizador.BaixarInstaladorAsync(infoDownload, destinoOk, cliente: cliente);
            bool conteudoOk = File.Exists(caminho) && File.ReadAllBytes(caminho).SequenceEqual(bytes);
            Checar("baixar instalador confere hash", conteudoOk);
            try { File.Delete(caminho); } catch { }
        }

        string destinoRuim = Path.Combine(Path.GetTempPath(), $"tm-testes-setup-ruim-{Guid.NewGuid():N}.exe");
        var infoHashErrado = new InfoAtualizacao
        {
            Tag = "v9.9.9",
            Versao = "9.9.9",
            Instalador = new InstaladorDisponivel
            {
                Nome = Atualizador.NomeAssetInstalador,
                Url = infoDownload.Instalador!.Url,
                TamanhoBytes = bytes.Length,
                Sha256 = new string('0', 64),
            },
        };
        bool recusou = false;
        using (var cliente = new HttpClient(new HandlerFalso(_ => new HttpResponseMessage(HttpStatusCode.OK)
        {
            Content = new ByteArrayContent(bytes),
        })))
        {
            try
            {
                await Atualizador.BaixarInstaladorAsync(infoHashErrado, destinoRuim, cliente: cliente);
            }
            catch (AtualizacaoException)
            {
                recusou = true;
            }
        }
        Checar("baixar instalador recusa hash errado e apaga", recusou && !File.Exists(destinoRuim));

        return falhas;
    }
}
