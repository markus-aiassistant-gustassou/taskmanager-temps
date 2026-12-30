using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaTemperaturas : UserControl
{
    public PaginaTemperaturas()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
    private void BtnInstalarPawnIo_Click(object sender, RoutedEventArgs e) => Dono.BtnInstalarPawnIo_Click(sender, e);
}
