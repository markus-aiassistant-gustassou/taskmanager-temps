using System.Windows;

namespace GerenciadorTemperaturas.Themes;

/// <summary>
/// Dicionário dos modelos de linha. Os cliques de expandir são repassados
/// à janela dona do controle que gerou o evento.
/// </summary>
public partial class Modelos : ResourceDictionary
{
    public Modelos()
    {
        InitializeComponent();
    }

    private static MainWindow DonoDe(object sender)
    {
        return (MainWindow)Window.GetWindow((DependencyObject)sender);
    }

    private void GrupoExpandir_Click(object sender, RoutedEventArgs e)
    {
        DonoDe(sender).GrupoExpandir_Click(sender, e);
    }

    private void ArvoreExpandir_Click(object sender, RoutedEventArgs e)
    {
        DonoDe(sender).ArvoreExpandir_Click(sender, e);
    }
}
