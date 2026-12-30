using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaDesempenho : UserControl
{
    public PaginaDesempenho()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
}
