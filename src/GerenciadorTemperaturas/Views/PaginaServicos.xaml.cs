using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaServicos : UserControl
{
    public PaginaServicos()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
    private void LstPaginas_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.LstPaginas_SelectionChanged(sender, e);
}
