param(
    [string]$Processo = 'taskmanager-temps',
    [int]$Segundos = 10
)

# Mede o consumo de CPU de um processo em execucao no Windows.
# Saida: CPU de um nucleo (100% = um nucleo inteiro) e da maquina toda,
# mais threads, identificadores e memoria. Uso:
#   powershell -File tools\medir-cpu.ps1 [-Segundos 10]
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

$p = Get-Process -Name $Processo -ErrorAction Stop | Select-Object -First 1
$nucleos = [Environment]::ProcessorCount
$inicio = $p.TotalProcessorTime.TotalSeconds
Start-Sleep -Seconds $Segundos
$p.Refresh()
$fim = $p.TotalProcessorTime.TotalSeconds
$umNucleo = ($fim - $inicio) / $Segundos * 100.0

Write-Output ('PROCESSO=' + $p.ProcessName + ' PID=' + $p.Id)
Write-Output ('NUCLEOS_LOGICOS=' + $nucleos)
Write-Output ('CPU_UM_NUCLEO_PCT=' + [Math]::Round($umNucleo, 1))
Write-Output ('CPU_MAQUINA_PCT=' + [Math]::Round($umNucleo / $nucleos, 1))
Write-Output ('THREADS=' + $p.Threads.Count)
Write-Output ('HANDLES=' + $p.HandleCount)
Write-Output ('RAM_MB=' + [Math]::Round($p.WorkingSet64 / 1MB, 1))
Write-Output ('RESPOSTA_JANELA=' + $p.Responding)
