using System.Runtime.InteropServices;
using System.Windows;

namespace GerenciadorTemperaturas;

public partial class MainWindow
{
    private System.Windows.Forms.NotifyIcon? _tray;
    private bool _ocultoNaBandeja;

    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint GetWindowThreadProcessId(IntPtr handle, out uint pid);

    private void IniciarBandeja()
    {
        CriarBandeja();
        StateChanged += Janela_StateChanged;
        Deactivated += Janela_Deactivated;
    }

    private void CriarBandeja()
    {
        var menu = new System.Windows.Forms.ContextMenuStrip();
        var abrir = new System.Windows.Forms.ToolStripMenuItem("Abrir");
        abrir.Click += (_, _) => RestaurarDaBandeja();
        var sair = new System.Windows.Forms.ToolStripMenuItem("Sair");
        sair.Click += (_, _) => Close();
        menu.Items.Add(abrir);
        menu.Items.Add(sair);
        _tray = new System.Windows.Forms.NotifyIcon
        {
            Text = "Gerenciador de Tarefas",
            Icon = System.Drawing.Icon.ExtractAssociatedIcon(Environment.ProcessPath ?? "") ?? System.Drawing.SystemIcons.Application,
            ContextMenuStrip = menu,
            Visible = false,
        };
        _tray.DoubleClick += (_, _) => RestaurarDaBandeja();
    }

    private void RestaurarDaBandeja()
    {
        if (!_ocultoNaBandeja)
        {
            return;
        }
        _ocultoNaBandeja = false;
        if (_tray is not null)
        {
            _tray.Visible = false;
        }
        Show();
        WindowState = WindowState.Normal;
        Activate();
    }

    private void Janela_StateChanged(object? sender, EventArgs e)
    {
        AtualizarGlifoMaximizar();
        AtualizarPausaPorVisibilidade();
        if (WindowState == WindowState.Minimized && _config.OcultarAoMinimizar && !_ocultoNaBandeja)
        {
            _ocultoNaBandeja = true;
            if (_tray is not null)
            {
                _tray.Visible = true;
            }
            Hide();
        }
    }

    private void Janela_Deactivated(object? sender, EventArgs e)
    {
        if (!_config.MinimizarEmUso || WindowState == WindowState.Minimized)
        {
            return;
        }
        IntPtr frente = GetForegroundWindow();
        if (frente == IntPtr.Zero)
        {
            return;
        }
        GetWindowThreadProcessId(frente, out uint pidFrente);
        if (pidFrente == (uint)Environment.ProcessId)
        {
            return;
        }
        WindowState = WindowState.Minimized;
    }

}
