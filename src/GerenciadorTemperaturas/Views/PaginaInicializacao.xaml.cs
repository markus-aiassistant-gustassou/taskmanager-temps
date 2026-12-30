using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaInicializacao : UserControl
{
    public PaginaInicializacao()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
    private void LstPaginas_SelectionChanged(object sender, SelectionChangedEventArgs e) => Dono.LstPaginas_SelectionChanged(sender, e);
    private void LstInicio_MouseDoubleClick(object sender, System.Windows.Input.MouseButtonEventArgs e) => Dono.LstInicio_MouseDoubleClick(sender, e);
}
