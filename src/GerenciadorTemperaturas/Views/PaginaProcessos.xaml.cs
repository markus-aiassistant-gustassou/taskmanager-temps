using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaProcessos : UserControl
{
    public PaginaProcessos()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
    private void CabProc_Click(object sender, RoutedEventArgs e) => Dono.CabProc_Click(sender, e);
    private void Lst_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.Lst_SelectionChanged(sender, e);
    private void LstProc_MouseDoubleClick(object sender, MouseButtonEventArgs e) => Dono.LstProc_MouseDoubleClick(sender, e);
}
