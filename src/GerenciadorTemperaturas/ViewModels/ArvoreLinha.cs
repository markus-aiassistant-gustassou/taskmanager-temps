using System.ComponentModel;
using System.Windows;
using System.Windows.Media.Imaging;
using GerenciadorTemperaturas.Core.Models;

namespace GerenciadorTemperaturas.ViewModels;

/// <summary>Linha da árvore de processos: envolve a linha do processo com nível e expansão.</summary>
public sealed class ArvoreLinha : INotifyPropertyChanged
{
    public ArvoreLinha(ProcessoLinha processo)
    {
        Processo = processo;
        processo.PropertyChanged += Repassar;
    }

    private void Repassar(object? sender, PropertyChangedEventArgs e)
    {
        Avisar(null);
    }

    public event PropertyChangedEventHandler? PropertyChanged;

    private void Avisar(string? nome)
    {
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nome));
    }

    public ProcessoLinha Processo { get; private set; }
    public int Nivel { get; private set; }
    public bool TemFilhos { get; private set; }
    public bool Expandido { get; private set; }
    public Thickness Margem => new(Nivel * 18, 0, 0, 0);

    internal void Atualizar(NoArvore no)
    {
        if (no.Processo is ProcessoLinha linha && !ReferenceEquals(linha, Processo))
        {
            Processo.PropertyChanged -= Repassar;
            Processo = linha;
            Processo.PropertyChanged += Repassar;
        }
        Nivel = no.Nivel;
        TemFilhos = no.TemFilhos;
        Expandido = no.Expandido;
        Avisar(null);
    }

    public int Pid => Processo.Pid;
    public string NomeAmigavel => Processo.NomeAmigavel;
    public string Status => Processo.Status;
    public double CpuPercentual => Processo.CpuPercentual;
    public string CpuTexto => Processo.CpuTexto;
    public long MemoriaBytes => Processo.MemoriaBytes;
    public string MemoriaTexto => Processo.MemoriaTexto;
    public double DiscoBytesPorSegundo => Processo.DiscoBytesPorSegundo;
    public string DiscoTexto => Processo.DiscoTexto;
    public double RedeBytesPorSegundo => Processo.RedeBytesPorSegundo;
    public string RedeTexto => Processo.RedeTexto;
    public long GpuMemoriaBytes => Processo.GpuMemoriaBytes;
    public string GpuMemoriaTexto => Processo.GpuMemoriaTexto;
    public double GpuMotorPercentual => Processo.GpuMotorPercentual;
    public string GpuMotorTexto => Processo.GpuMotorTexto;
    public BitmapSource? Icone => Processo.Icone;
}
