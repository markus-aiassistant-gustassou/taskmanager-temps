using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace GerenciadorTemperaturas.Views;

public partial class PerfGpu : UserControl
{
    public PerfGpu()
    {
        InitializeComponent();
    }

    private MainWindow Dono => (MainWindow)Window.GetWindow(this);
}
