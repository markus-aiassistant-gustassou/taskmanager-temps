using System.Diagnostics;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Text.Json;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Core.Atualizacao;

/// <summary>
/// Verifica no GitHub se há versão nova, baixa o instalador conferindo
/// tamanho e SHA-256, e inicia a instalação silenciosa. Só age quando o
/// usuário pede; nada é consultado em segundo plano.
/// </summary>
public static class Atualizador
{
    public const string NomeAssetInstalador = "taskmanager-temps-setup.exe";
    public const string Repositorio = "markus-aiassistant-gustassou/taskmanager-temps";
    public const string AppIdInstalador = "{7C4E2A91-5B3D-4E8F-A6C2-1D9B0E3F5A72}";

    private const string UrlApiUltimaRelease = "https://api.github.com/repos/" + Repositorio + "/releases/latest";
    private const string PrefixoUrlDownload = "https://github.com/" + Repositorio + "/releases/download/";
    private const string ArgumentosInstalacaoSilenciosa =
        "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS";

    /// <summary>Versão do executável em execução, com três partes (ex.: 0.7.0).</summary>
    public static string VersaoAtual()
    {
        var versao = Assembly.GetEntryAssembly()?.GetName().Version
            ?? Assembly.GetExecutingAssembly().GetName().Version;
        if (versao is null)
        {
            return "0.0.0";
        }
        return $"{versao.Major}.{versao.Minor}.{Math.Max(versao.Build, 0)}";
    }

    /// <summary>Normaliza uma tag como "v0.7.0" para "0.7.0"; devolve null se não for versão válida.</summary>
    public static string? NormalizarVersao(string? texto)
    {
        if (string.IsNullOrWhiteSpace(texto))
        {
            return null;
        }
        string limpo = texto.Trim();
        if (limpo.StartsWith('v') || limpo.StartsWith('V'))
        {
            limpo = limpo[1..];
        }
        return Version.TryParse(limpo, out var versao)
            ? $"{versao.Major}.{versao.Minor}.{Math.Max(versao.Build, 0)}"
            : null;
    }

    public static bool TemAtualizacao(string versaoAtual, string? versaoNova)
    {
        var atual = NormalizarVersao(versaoAtual);
        var nova = NormalizarVersao(versaoNova);
        if (atual is null || nova is null)
        {
            return false;
        }
        return Version.Parse(nova) > Version.Parse(atual);
    }

    /// <summary>Interpreta o JSON da última release do GitHub; null se a tag não for uma versão válida.</summary>
    public static InfoAtualizacao? InterpretarRelease(string json)
    {
        using var doc = JsonDocument.Parse(json);
        var raiz = doc.RootElement;
        string tag = raiz.TryGetProperty("tag_name", out var tagEl) ? tagEl.GetString() ?? "" : "";
        string? versao = NormalizarVersao(tag);
        if (versao is null)
        {
            return null;
        }
        var info = new InfoAtualizacao
        {
            Tag = tag,
            Versao = versao,
            PaginaUrl = raiz.TryGetProperty("html_url", out var urlEl) ? urlEl.GetString() ?? "" : "",
            Notas = raiz.TryGetProperty("body", out var corpoEl) ? corpoEl.GetString() ?? "" : "",
        };

        if (raiz.TryGetProperty("assets", out var assets) && assets.ValueKind == JsonValueKind.Array)
        {
            foreach (var asset in assets.EnumerateArray())
            {
                string nome = asset.TryGetProperty("name", out var nomeEl) ? nomeEl.GetString() ?? "" : "";
                if (!string.Equals(nome, NomeAssetInstalador, StringComparison.OrdinalIgnoreCase))
                {
                    continue;
                }
                string url = asset.TryGetProperty("browser_download_url", out var urlAssetEl) ? urlAssetEl.GetString() ?? "" : "";
                if (!url.StartsWith(PrefixoUrlDownload, StringComparison.OrdinalIgnoreCase))
                {
                    continue;
                }
                string digest = asset.TryGetProperty("digest", out var digestEl) ? digestEl.GetString() ?? "" : "";
                string sha256 = digest.StartsWith("sha256:", StringComparison.OrdinalIgnoreCase) ? digest[7..] : digest;
                long tamanho = asset.TryGetProperty("size", out var tamEl) ? tamEl.GetInt64() : 0;
                info.Instalador = new InstaladorDisponivel
                {
                    Nome = nome,
                    Url = url,
                    TamanhoBytes = tamanho,
                    Sha256 = sha256.Trim(),
                };
                break;
            }
        }
        return info;
    }

    public static async Task<ResultadoVerificacao> VerificarAsync(HttpClient? cliente = null, CancellationToken cancelamento = default)
    {
        string versaoAtual = VersaoAtual();
        bool clienteProprio = cliente is null;
        cliente ??= new HttpClient { Timeout = TimeSpan.FromSeconds(30) };
        try
        {
            using var pedido = new HttpRequestMessage(HttpMethod.Get, UrlApiUltimaRelease);
            pedido.Headers.UserAgent.ParseAdd($"taskmanager-temps/{versaoAtual}");
            pedido.Headers.Accept.ParseAdd("application/vnd.github+json");
            using var resposta = await cliente.SendAsync(pedido, cancelamento);
            if (!resposta.IsSuccessStatusCode)
            {
                throw new AtualizacaoException($"Não foi possível verificar atualizações agora (HTTP {(int)resposta.StatusCode}). Tente novamente em alguns instantes.");
            }
            string json = await resposta.Content.ReadAsStringAsync(cancelamento);
            var info = InterpretarRelease(json);
            if (info is null)
            {
                throw new AtualizacaoException("Não foi possível verificar atualizações agora. Tente novamente em alguns instantes.");
            }
            bool tem = TemAtualizacao(versaoAtual, info.Versao);
            if (tem && info.Instalador is null)
            {
                throw new AtualizacaoException($"A versão {info.Versao} foi publicada, mas o instalador dela ainda não está disponível. Tente mais tarde.");
            }
            return new ResultadoVerificacao
            {
                TemAtualizacao = tem,
                VersaoAtual = versaoAtual,
                Info = info,
            };
        }
        catch (AtualizacaoException)
        {
            throw;
        }
        catch (OperationCanceledException)
        {
            throw;
        }
        catch (Exception ex) when (ex is HttpRequestException or TaskCanceledException or JsonException)
        {
            throw new AtualizacaoException("Não foi possível verificar atualizações agora. Verifique sua conexão e tente novamente.", ex);
        }
        finally
        {
            if (clienteProprio)
            {
                cliente.Dispose();
            }
        }
    }

    /// <summary>Baixa o instalador conferindo tamanho e SHA-256; apaga o arquivo se não conferir.</summary>
    public static async Task<string> BaixarInstaladorAsync(
        InfoAtualizacao info,
        string? destino = null,
        IProgress<int>? progresso = null,
        HttpClient? cliente = null,
        CancellationToken cancelamento = default)
    {
        var instalador = info.Instalador
            ?? throw new AtualizacaoException("A versão nova não trouxe o instalador esperado.");
        destino ??= Path.Combine(Path.GetTempPath(), $"taskmanager-temps-setup-{info.Versao}.exe");

        bool clienteProprio = cliente is null;
        cliente ??= new HttpClient { Timeout = TimeSpan.FromMinutes(30) };
        try
        {
            using var pedido = new HttpRequestMessage(HttpMethod.Get, instalador.Url);
            pedido.Headers.UserAgent.ParseAdd($"taskmanager-temps/{VersaoAtual()}");
            using var resposta = await cliente.SendAsync(pedido, HttpCompletionOption.ResponseHeadersRead, cancelamento);
            if (!resposta.IsSuccessStatusCode)
            {
                throw new AtualizacaoException($"Não foi possível baixar a atualização (HTTP {(int)resposta.StatusCode}). Tente novamente em alguns instantes.");
            }
            long total = instalador.TamanhoBytes > 0 ? instalador.TamanhoBytes : resposta.Content.Headers.ContentLength ?? 0;
            await using var origem = await resposta.Content.ReadAsStreamAsync(cancelamento);
            await using var arquivo = new FileStream(destino, FileMode.Create, FileAccess.Write, FileShare.None, 81920, useAsync: true);
            byte[] buffer = new byte[81920];
            long lidos = 0;
            int lido;
            while ((lido = await origem.ReadAsync(buffer, cancelamento)) > 0)
            {
                await arquivo.WriteAsync(buffer.AsMemory(0, lido), cancelamento);
                lidos += lido;
                if (total > 0)
                {
                    progresso?.Report((int)(lidos * 100 / total));
                }
            }
            progresso?.Report(100);
        }
        catch (AtualizacaoException)
        {
            ApagarSeExistir(destino);
            throw;
        }
        catch (OperationCanceledException)
        {
            ApagarSeExistir(destino);
            throw;
        }
        catch (Exception ex) when (ex is HttpRequestException or IOException or TaskCanceledException)
        {
            ApagarSeExistir(destino);
            throw new AtualizacaoException("Não foi possível baixar a atualização. Verifique sua conexão e tente novamente.", ex);
        }
        finally
        {
            if (clienteProprio)
            {
                cliente.Dispose();
            }
        }

        var arquivoInfo = new FileInfo(destino);
        if (instalador.TamanhoBytes > 0 && arquivoInfo.Length != instalador.TamanhoBytes)
        {
            ApagarSeExistir(destino);
            throw new AtualizacaoException("O arquivo baixado está incompleto. Nada foi instalado; tente baixar de novo.");
        }
        string hash;
        using (var fluxo = File.OpenRead(destino))
        using (var sha = SHA256.Create())
        {
            hash = Convert.ToHexString(sha.ComputeHash(fluxo));
        }
        if (!string.Equals(hash, instalador.Sha256, StringComparison.OrdinalIgnoreCase))
        {
            ApagarSeExistir(destino);
            throw new AtualizacaoException("O arquivo baixado não confere com o publicado no GitHub. Nada foi instalado.");
        }
        return destino;
    }

    private static void ApagarSeExistir(string caminho)
    {
        try
        {
            if (File.Exists(caminho))
            {
                File.Delete(caminho);
            }
        }
        catch { }
    }

    /// <summary>True quando o executável em execução está na pasta registrada da instalação.</summary>
    public static bool EstaInstalado(out string? pastaInstalacao)
    {
        pastaInstalacao = LerPastaInstalada();
        if (string.IsNullOrEmpty(pastaInstalacao))
        {
            return false;
        }
        string pastaExe = AppContext.BaseDirectory;
        string normalizada = pastaInstalacao.TrimEnd('\\', '/');
        return string.Equals(normalizada, pastaExe.TrimEnd('\\', '/'), StringComparison.OrdinalIgnoreCase);
    }

    private static string? LerPastaInstalada()
    {
        string subChave = $@"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{AppIdInstalador}_is1";
        using (var chave = Registry.LocalMachine.OpenSubKey(subChave))
        {
            if (chave?.GetValue("InstallLocation") is string pasta && pasta.Length > 0)
            {
                return pasta;
            }
        }
        using var chaveWow = Registry.LocalMachine.OpenSubKey(
            $@"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{AppIdInstalador}_is1");
        return chaveWow?.GetValue("InstallLocation") as string;
    }

    /// <summary>Inicia o instalador em modo silencioso; o chamador fecha o app em seguida.</summary>
    public static bool IniciarInstalador(string caminhoInstalador)
    {
        try
        {
            string log = Path.Combine(Path.GetTempPath(), "taskmanager-temps-update.log");
            var inicio = new ProcessStartInfo(caminhoInstalador, ArgumentosInstalacaoSilenciosa + $" /LOG=\"{log}\"")
            {
                UseShellExecute = true,
            };
            return Process.Start(inicio) is not null;
        }
        catch
        {
            return false;
        }
    }
}
