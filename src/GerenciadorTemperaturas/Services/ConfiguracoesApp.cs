using System.IO;
using System.Text.Json;

namespace GerenciadorTemperaturas.Services;

public sealed class ConfiguracoesApp
{
    public string Tema { get; set; } = "Sistema";
    public string PaginaInicial { get; set; } = "Processos";
    public string VelocidadeAtualizacao { get; set; } = "Normal";
    public bool SempreVisivel { get; set; }
    public bool MinimizarEmUso { get; set; } = true;
    public bool OcultarAoMinimizar { get; set; }
    public bool MostrarNomeCompletoDaConta { get; set; }
    public bool MostrarHistoricoDeTodosOsProcessos { get; set; } = true;
    public bool PerguntarAntesDoModoDeEficiencia { get; set; } = true;
    public string ModoLista { get; set; } = "Agrupado";
    public bool SeguirSelecionado { get; set; }
    public List<string> UltimasTarefas { get; set; } = new();

    public int IntervaloMs => VelocidadeAtualizacao switch
    {
        "Rápida" => 500,
        "Lenta" => 2000,
        _ => 1000,
    };

    private static string CaminhoArquivo => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "GerenciadorTemperaturas",
        "configuracoes.json");

    public static ConfiguracoesApp Carregar()
    {
        try
        {
            if (File.Exists(CaminhoArquivo))
            {
                string json = File.ReadAllText(CaminhoArquivo);
                var cfg = JsonSerializer.Deserialize<ConfiguracoesApp>(json);
                if (cfg is not null)
                {
                    return cfg;
                }
            }
        }
        catch
        {
            // Configuração inválida volta ao padrão sem impedir a abertura.
        }
        return new ConfiguracoesApp();
    }

    public void Salvar()
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(CaminhoArquivo)!);
            string json = JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true });
            File.WriteAllText(CaminhoArquivo, json);
        }
        catch
        {
            // Falha ao salvar não derruba o aplicativo.
        }
    }
}
