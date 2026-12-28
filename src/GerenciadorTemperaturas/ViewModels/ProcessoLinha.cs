using System.Windows.Media;
using System.Windows.Media.Imaging;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.ViewModels;

public sealed class ProcessoLinha : ProcessoLeitura
{
    private BitmapSource? _icone;
    private string _iconeCaminho = "";

    public BitmapSource? Icone
    {
        get => _icone;
        set { if (_icone != value) { _icone = value; Avisar(); } }
    }

    public string IconeCaminho
    {
        get => _iconeCaminho;
        set { if (_iconeCaminho != value) { _iconeCaminho = value; Avisar(); } }
    }
}
