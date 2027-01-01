param(
    [string]$Exe = 'C:\Program Files\Gerenciador de Temperaturas\taskmanager-temps.exe',
    [int]$Corridas = 5,
    [string]$PaginaInicial = 'Processos',
    [string]$Pasta = ''
)

# Mede a abertura do aplicativo: tempo ate a janela ficar visivel,
# CPU do processo aos 2,5 s e as marcas internas (GT_DIAGNOSTICO_TEMPO).
# Uso: powershell -File tools\medir-abertura.ps1 [-Corridas 5]
#      [-PaginaInicial Historico] [-Exe caminho\do\exe]
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public class AbreWin {
  public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassNameW(IntPtr hWnd, StringBuilder sb, int max);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
  public static IntPtr Janela(uint pid) {
    IntPtr achada = IntPtr.Zero;
    EnumWindows((h, l) => {
      uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid) {
        var c = new StringBuilder(256); GetClassNameW(h, c, 256);
        if (c.ToString() == "Window Class") achada = h;
      }
      return true;
    }, IntPtr.Zero);
    return achada;
  }
}
"@
if (-not $Pasta) { $Pasta = Join-Path $env:TEMP 'gt-medir-abertura' }
New-Item -ItemType Directory -Force -Path $Pasta | Out-Null
$local = Join-Path $Pasta 'local'
$cfgDir = Join-Path $local 'GerenciadorTemperaturas'
New-Item -ItemType Directory -Force -Path $cfgDir | Out-Null
$json = '{"PaginaInicial":"' + $PaginaInicial + '","Idioma":"pt-BR","OcultarAoMinimizar":false,"MinimizarEmUso":false}'
[IO.File]::WriteAllText((Join-Path $cfgDir 'configuracoes.json'), $json, (New-Object Text.UTF8Encoding $false))
$env:LOCALAPPDATA = $local
Remove-Item Env:GT_CAPTURA -ErrorAction SilentlyContinue
Remove-Item Env:GT_CAPTURA_MS -ErrorAction SilentlyContinue
$env:GT_DIAGNOSTICO_TEMPO = '1'
for ($r = 1; $r -le $Corridas; $r++) {
  $err = Join-Path $Pasta ("abertura-" + $r + ".err")
  $out = Join-Path $Pasta ("abertura-" + $r + ".out")
  Remove-Item -LiteralPath $err -ErrorAction SilentlyContinue
  Remove-Item -LiteralPath $out -ErrorAction SilentlyContinue
  $sw = [Diagnostics.Stopwatch]::StartNew()
  $p = Start-Process -FilePath $Exe -PassThru -RedirectStandardError $err -RedirectStandardOutput $out
  $hwnd = [IntPtr]::Zero
  while ($sw.ElapsedMilliseconds -lt 5000) {
    $hwnd = [AbreWin]::Janela([uint32]$p.Id)
    if ($hwnd -ne [IntPtr]::Zero -and [AbreWin]::IsWindowVisible($hwnd)) { break }
    Start-Sleep -Milliseconds 2
  }
  $vis = [int]$sw.ElapsedMilliseconds
  Start-Sleep -Milliseconds 2500
  $cpu = [int]$p.TotalProcessorTime.TotalMilliseconds
  $ws = [int]($p.WorkingSet64 / 1MB)
  $threads = $p.Threads.Count
  Write-Output ("RUN=$r JANELA_VISIVEL_MS=$vis CPU_MS=$cpu WS_MB=$ws THREADS=$threads")
  try { $p.CloseMainWindow() | Out-Null } catch {}
  for ($i = 0; $i -lt 50 -and -not $p.HasExited; $i++) { Start-Sleep -Milliseconds 100 }
  if (-not $p.HasExited) { try { $p.Kill() } catch {}; Write-Output 'ENCERRADO_A_FORCA' }
  if (Test-Path -LiteralPath $err) {
    Get-Content -LiteralPath $err | Where-Object { $_ -match '\[tempo\]' } | ForEach-Object { Write-Output ('MARCA=' + $_) }
  } else { Write-Output 'SEM_STDERR' }
}
Remove-Item Env:GT_DIAGNOSTICO_TEMPO -ErrorAction SilentlyContinue
Write-Output 'DONE'
