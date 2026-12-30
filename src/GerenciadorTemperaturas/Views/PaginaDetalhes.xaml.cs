using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaDetalhes : UserControl
{
    public PaginaDetalhes()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
    private void CabDet_Click(object sender, RoutedEventArgs e) => Dono.CabDet_Click(sender, e);
    private void Lst_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.Lst_SelectionChanged(sender, e);
    private void LstDet_MouseDoubleClick(object sender, MouseButtonEventArgs e) => Dono.LstDet_MouseDoubleClick(sender, e);
}
