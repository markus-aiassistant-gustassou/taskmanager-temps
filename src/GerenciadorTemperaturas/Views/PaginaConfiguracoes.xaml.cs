using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaConfiguracoes : UserControl
{
    public PaginaConfiguracoes()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
    private void CmbTema_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.CmbTema_SelectionChanged(sender, e);
    private void CmbPaginaInicial_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.CmbPaginaInicial_SelectionChanged(sender, e);
    private void CmbVelocidade_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.CmbVelocidade_SelectionChanged(sender, e);
    private void ChkSempreVisivel_Changed(object sender, RoutedEventArgs e) => Dono.ChkSempreVisivel_Changed(sender, e);
    private void ChkOpcoes_Changed(object sender, RoutedEventArgs e) => Dono.ChkOpcoes_Changed(sender, e);
    private void BtnVerificarAtualizacao_Click(object sender, RoutedEventArgs e) => Dono.BtnVerificarAtualizacao_Click(sender, e);
    private void BtnInstalarAtualizacao_Click(object sender, RoutedEventArgs e) => Dono.BtnInstalarAtualizacao_Click(sender, e);
}
