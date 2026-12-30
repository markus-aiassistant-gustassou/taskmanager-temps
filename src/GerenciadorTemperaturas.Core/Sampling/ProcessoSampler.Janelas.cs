using System.Runtime.InteropServices;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class ProcessoSampler
{
    private delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);

    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr hwnd);

    [DllImport("user32.dll")]
    private static extern bool IsHungAppWindow(IntPtr hwnd);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowTextLength(IntPtr hwnd);

    /// <summary>Mapa PID para janela principal visível com título, numa enumeração só.</summary>
    private static Dictionary<int, IntPtr> MapearJanelas()
    {
        var mapa = new Dictionary<int, IntPtr>();
        try
        {
            EnumWindows((hwnd, _) =>
            {
                try
                {
                    if (!IsWindowVisible(hwnd)) return true;
                    GetWindowThreadProcessId(hwnd, out uint pidBruto);
                    int pid = unchecked((int)pidBruto);
                    if (pid == 0 || mapa.ContainsKey(pid)) return true;
                    if (GetWindowTextLength(hwnd) <= 0) return true;
                    mapa[pid] = hwnd;
                }
                catch { }
                return true;
            }, IntPtr.Zero);
        }
        catch { }
        return mapa;
    }

}
