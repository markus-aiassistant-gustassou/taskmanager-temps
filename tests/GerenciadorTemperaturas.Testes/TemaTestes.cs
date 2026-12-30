using System.Text.RegularExpressions;
using System.Xml.Linq;

namespace GerenciadorTemperaturas.Testes;

public static class TemaTestes
{
    private static readonly string[] ChavesNovas =
    [
        "CardBorderColor", "ControlBgColor", "ControlBorderColor", "ControlHoverColor",
        "ControlPressedColor", "ControlSelectedColor", "AccentTextColor", "ScrollThumbColor",
    ];

    public static int Rodar()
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

        string? pastaTemas = AcharPastaTemas();
        Checar("tema pasta encontrada", pastaTemas is not null, pastaTemas ?? "");
        if (pastaTemas is null)
        {
            return falhas + 1;
        }

        Dictionary<string, string> escuro;
        Dictionary<string, string> claro;
        HashSet<string> pincelsEscuro;
        HashSet<string> pincelsClaro;
        try
        {
            (escuro, pincelsEscuro) = LerTema(Path.Combine(pastaTemas, "Dark.xaml"));
            (claro, pincelsClaro) = LerTema(Path.Combine(pastaTemas, "Light.xaml"));
        }
        catch (Exception ex)
        {
            Checar("tema leitura dos xaml", false, ex.Message);
            return falhas + 1;
        }

        foreach (string chave in ChavesNovas)
        {
            Checar("tema escuro tem " + chave, escuro.ContainsKey(chave));
            Checar("tema claro tem " + chave, claro.ContainsKey(chave));
        }

        string soEscuro = string.Join(",", escuro.Keys.Except(claro.Keys).OrderBy(k => k));
        string soClaro = string.Join(",", claro.Keys.Except(escuro.Keys).OrderBy(k => k));
        Checar("tema paridade de cores", soEscuro.Length == 0 && soClaro.Length == 0, soEscuro + "|" + soClaro);

        string pincelSoEscuro = string.Join(",", pincelsEscuro.Except(pincelsClaro).OrderBy(k => k));
        string pincelSoClaro = string.Join(",", pincelsClaro.Except(pincelsEscuro).OrderBy(k => k));
        Checar("tema paridade de pincels", pincelSoEscuro.Length == 0 && pincelSoClaro.Length == 0, pincelSoEscuro + "|" + pincelSoClaro);

        foreach (string chave in escuro.Keys)
        {
            if (chave.EndsWith("Color", StringComparison.Ordinal))
            {
                // Exceção histórica: BorderColor vira BorderBrush, não Border.
                string pincel = chave == "BorderColor" ? "BorderBrush" : chave[..^5];
                Checar("tema pincel de " + chave, pincelsEscuro.Contains(pincel) && pincelsClaro.Contains(pincel));
            }
        }

        void Contraste(string rotulo, Dictionary<string, string> tema, string frente, string fundo, double minimo)
        {
            if (!tema.TryGetValue(frente, out string? corF) || !tema.TryGetValue(fundo, out string? corB))
            {
                Checar(rotulo, false, "chave ausente " + frente + "/" + fundo);
                return;
            }
            double razao = RazaoContraste(corF, corB);
            Checar(rotulo, razao >= minimo, razao.ToString("0.00") + " minimo " + minimo);
        }

        foreach (var (rotulo, tema) in new[] { ("escuro", escuro), ("claro", claro) })
        {
            Contraste("tema " + rotulo + " texto principal sobre cartao", tema, "TextPrimaryColor", "CardBgColor", 4.5);
            Contraste("tema " + rotulo + " texto principal sobre conteudo", tema, "TextPrimaryColor", "ContentBgColor", 4.5);
            Contraste("tema " + rotulo + " texto principal sobre controle", tema, "TextPrimaryColor", "ControlBgColor", 4.5);
            Contraste("tema " + rotulo + " texto secundario sobre cartao", tema, "TextSecondaryColor", "CardBgColor", 4.5);
            Contraste("tema " + rotulo + " texto sobre destaque", tema, "AccentTextColor", "AccentColor", 4.5);
            Contraste("tema " + rotulo + " texto sobre destaque hover", tema, "AccentTextColor", "PrimaryHoverColor", 4.5);
            Contraste("tema " + rotulo + " texto sobre destaque pressionado", tema, "AccentTextColor", "PrimaryPressedColor", 4.5);
            Contraste("tema " + rotulo + " destaque sobre item selecionado", tema, "AccentColor", "ControlSelectedColor", 4.5);
            Contraste("tema " + rotulo + " borda sobre cartao", tema, "ControlBorderColor", "CardBgColor", 3.0);
            Contraste("tema " + rotulo + " borda sobre controle", tema, "ControlBorderColor", "ControlBgColor", 3.0);
            Contraste("tema " + rotulo + " polegar sobre conteudo", tema, "ScrollThumbColor", "ContentBgColor", 3.0);
            Contraste("tema " + rotulo + " polegar sobre janela", tema, "ScrollThumbColor", "WindowBgColor", 3.0);
        }

        string pastaApp = Directory.GetParent(pastaTemas)!.FullName;
        var usadas = new HashSet<string>(StringComparer.Ordinal);
        foreach (string arquivo in new[]
        {
            Path.Combine(pastaTemas, "Controles.xaml"),
            Path.Combine(pastaApp, "MainWindow.xaml"),
        })
        {
            if (!File.Exists(arquivo))
            {
                Checar("tema arquivo xaml " + Path.GetFileName(arquivo), false, "ausente");
                continue;
            }
            foreach (Match m in Regex.Matches(File.ReadAllText(arquivo), @"\{DynamicResource\s+([A-Za-z0-9_]+)\}"))
            {
                usadas.Add(m.Groups[1].Value);
            }
        }
        string faltantes = string.Join(",", usadas.Where(k => !pincelsEscuro.Contains(k) || !pincelsClaro.Contains(k)).OrderBy(k => k));
        Checar("tema recursos dinamicos existem nos dois temas", faltantes.Length == 0, faltantes);

        return falhas;
    }

    private static string? AcharPastaTemas()
    {
        DirectoryInfo? dir = new(AppContext.BaseDirectory);
        while (dir is not null)
        {
            string candidato = Path.Combine(dir.FullName, "src", "GerenciadorTemperaturas", "Themes");
            if (File.Exists(Path.Combine(candidato, "Dark.xaml")))
            {
                return candidato;
            }
            dir = dir.Parent;
        }
        return null;
    }

    private static (Dictionary<string, string> Cores, HashSet<string> Pinceis) LerTema(string caminho)
    {
        var doc = XDocument.Load(caminho);
        var cores = new Dictionary<string, string>(StringComparer.Ordinal);
        var pinceis = new HashSet<string>(StringComparer.Ordinal);
        var nsX = XNamespace.Get("http://schemas.microsoft.com/winfx/2006/xaml");
        foreach (var el in doc.Descendants())
        {
            string? chave = el.Attribute(nsX + "Key")?.Value;
            if (chave is null)
            {
                continue;
            }
            if (el.Name.LocalName == "Color")
            {
                cores[chave] = el.Value.Trim();
            }
            else if (el.Name.LocalName == "SolidColorBrush")
            {
                pinceis.Add(chave);
            }
        }
        return (cores, pinceis);
    }

    private static double RazaoContraste(string hexA, string hexB)
    {
        double la = Luminancia(hexA);
        double lb = Luminancia(hexB);
        double maior = Math.Max(la, lb);
        double menor = Math.Min(la, lb);
        return (maior + 0.05) / (menor + 0.05);
    }

    private static double Luminancia(string hex)
    {
        string h = hex.Trim().TrimStart('#');
        if (h.Length == 8)
        {
            h = h[2..];
        }
        if (h.Length != 6)
        {
            throw new FormatException("cor invalida " + hex);
        }
        double Canal(int inicio)
        {
            double c = Convert.ToInt32(h.Substring(inicio, 2), 16) / 255.0;
            return c <= 0.03928 ? c / 12.92 : Math.Pow((c + 0.055) / 1.055, 2.4);
        }
        return 0.2126 * Canal(0) + 0.7152 * Canal(2) + 0.0722 * Canal(4);
    }
}
