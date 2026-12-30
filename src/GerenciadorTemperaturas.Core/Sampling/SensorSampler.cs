using System.Diagnostics;
using System.Management;
using GerenciadorTemperaturas.Core.Models;
using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.PawnIo;
using Microsoft.Win32;

namespace GerenciadorTemperaturas.Core.Sampling;

public sealed partial class SensorSampler : IDisposable
{
    private readonly object _cadeado = new();
    private readonly Dictionary<string, double> _minimos = new();
    private readonly Dictionary<string, double> _maximos = new();
    private Computer? _computador;
    private bool _aberto;
    private string _mensagemErro = "";
    private readonly Dictionary<string, (DateTime Hora, double Valor)> _nvidiaCache = new();
    private DateTime _ultimaNvidia = DateTime.MinValue;
    private DtsIntel? _dts;
    private bool? _ehIntel;

    public void Abrir()
    {
        lock (_cadeado)
        {
            if (_aberto) return;
            try
            {
                _computador = new Computer
                {
                    IsCpuEnabled = true,
                    IsGpuEnabled = true,
                    IsMotherboardEnabled = true,
                    IsControllerEnabled = true,
                    IsStorageEnabled = true,
                    IsMemoryEnabled = true,
                    IsNetworkEnabled = false,
                    IsBatteryEnabled = false,
                    IsPsuEnabled = false,
                    IsPowerMonitorEnabled = false,
                };
                _computador.Open();
                _aberto = true;
                _mensagemErro = "";
            }
            catch (Exception ex)
            {
                _mensagemErro = ex.Message;
                _aberto = false;
            }
        }
    }

    public SensoresLeitura Ler()
    {
        var leitura = new SensoresLeitura { UltimaAtualizacao = DateTime.Now };
        lock (_cadeado)
        {
            if (!_aberto)
            {
                Abrir();
            }
            DetectarPawnIo(leitura);
            if (!_aberto || _computador is null)
            {
                leitura.DriverDisponivel = false;
                leitura.PidValido = ServicoPawnIoEmExecucao();
                leitura.Mensagem = leitura.PawnIoInstalado
                    ? "Não foi possível abrir a leitura de hardware: " + _mensagemErro
                    : "A leitura de processador e placa mãe precisa do driver PawnIO. Instale-o e abra o aplicativo como administrador.";
                PreencherFallback(leitura);
                return leitura;
            }

            leitura.DriverDisponivel = true;
            leitura.PidValido = ServicoPawnIoEmExecucao();
            try
            {
                foreach (var hardware in _computador.Hardware)
                {
                    AtualizarHardware(hardware, null, leitura);
                }
            }
            catch (Exception ex)
            {
                leitura.Mensagem = "Alguma leitura falhou: " + ex.Message;
            }
            if (!leitura.CpuTemTemperatura && leitura.PawnIoInstalado && EhIntel())
            {
                TentarReservaDts(leitura);
            }
            PreencherFallback(leitura);
        }
        return leitura;
    }

    private bool ServicoPawnIoEmExecucao()
    {
        try
        {
            using var s = new ManagementObjectSearcher("SELECT State FROM Win32_SystemDriver WHERE Name='PawnIO'");
            foreach (ManagementObject item in s.Get())
            {
                return string.Equals((item["State"] ?? "").ToString(), "Running", StringComparison.OrdinalIgnoreCase);
            }
        }
        catch { }
        return false;
    }

    /// <summary>True quando o PawnIO está ausente ou abaixo da versão 2.0.</summary>
    public static bool PrecisaInstalarPawnIo(bool instalado, string versao)
    {
        if (!instalado) return true;
        return Version.TryParse(versao, out var v) && v < new Version(2, 0, 0, 0);
    }

    /// <summary>Fecha computador e reserva DTS; a próxima leitura reabre tudo.</summary>
    public void Recarregar()
    {
        lock (_cadeado)
        {
            try { _dts?.Dispose(); } catch { }
            _dts = null;
            try { _computador?.Close(); } catch { }
            _computador = null;
            _aberto = false;
            _mensagemErro = "";
        }
    }

    private static void DetectarPawnIo(SensoresLeitura leitura)
    {
        try
        {
            leitura.PawnIoInstalado = PawnIo.IsInstalled;
            leitura.VersaoPawnIo = PawnIo.Version?.ToString() ?? "";
        }
        catch { }
    }

    private bool EhIntel()
    {
        if (_ehIntel.HasValue) return _ehIntel.Value;
        bool intel = false;
        try
        {
            using var key = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
            intel = string.Equals(key?.GetValue("VendorIdentifier") as string, "GenuineIntel", StringComparison.OrdinalIgnoreCase);
        }
        catch { }
        _ehIntel = intel;
        return intel;
    }

    private void TentarReservaDts(SensoresLeitura leitura)
    {
        try
        {
            _dts ??= new DtsIntel();
            if (_dts.TentarLerPacote(out double temp))
            {
                const string id = "dts/package";
                AtualizarMinMax(id, temp);
                leitura.TemperaturaCpu = temp;
                leitura.CpuTemTemperatura = true;
                leitura.Processador.Add(new LeituraSensor
                {
                    Id = id,
                    Grupo = GrupoSensor.Processador,
                    Nome = "CPU Package",
                    Hardware = "Intel (DTS via PawnIO)",
                    Valor = temp,
                    Unidade = "°C",
                    Minimo = _minimos[id],
                    Maximo = _maximos[id],
                    UltimaLeitura = DateTime.Now,
                    Fonte = "PawnIO DTS",
                });
            }
        }
        catch { }
    }

    private void AtualizarHardware(IHardware hardware, IHardware? pai, SensoresLeitura leitura)
    {
        try { hardware.Update(); } catch { }
        foreach (var filho in hardware.SubHardware)
        {
            try { filho.Update(); } catch { }
            ColetarSensores(filho, hardware, leitura, true);
            foreach (var neto in filho.SubHardware)
            {
                try { neto.Update(); } catch { }
                ColetarSensores(neto, hardware, leitura, true);
            }
        }
        ColetarSensores(hardware, pai, leitura, false);
    }

}
