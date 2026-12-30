using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PaginaHistorico : UserControl
{
    public PaginaHistorico()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
}
