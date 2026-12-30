namespace GerenciadorTemperaturas.Core.Sampling;

public enum TipoAplicativoHistorico
{
    Programa,
    Servico,
    Pacote,
}

/// <summary>O uso de um aplicativo em um intervalo do SRUM, já reduzido aos valores do histórico.</summary>
public sealed class RegistroUsoSrum
{
    public DateTime MomentoUtc { get; set; }
    public TipoAplicativoHistorico Tipo { get; set; }
    public string NomeApp { get; set; } = "";
    public string? Sid { get; set; }
    public ulong Ciclos { get; set; }
    public ulong BytesEnviados { get; set; }
    public ulong BytesRecebidos { get; set; }
    public ulong BytesNotificacoes { get; set; }
}

public sealed class ItemHistoricoAplicativo
{
    public string Chave { get; set; } = "";
    public string Nome { get; set; } = "";
    public string NomeExibicao { get; set; } = "";
    public TipoAplicativoHistorico Tipo { get; set; }
    public string CaminhoImagem { get; set; } = "";
    public double CpuSegundos { get; set; }
    public ulong BytesEnviados { get; set; }
    public ulong BytesRecebidos { get; set; }
    public ulong BytesNotificacoes { get; set; }
    public ulong BytesRede => BytesEnviados + BytesRecebidos;
}

public sealed class HistoricoAplicativosLeitura
{
    public DateTime DesdeUtc { get; set; }
    public bool IncluiContasSistema { get; set; }
    public List<ItemHistoricoAplicativo> Itens { get; set; } = new();
}

public sealed class HistoricoIndisponivelException : Exception
{
    public HistoricoIndisponivelException(string mensagem) : base(mensagem) { }
    public HistoricoIndisponivelException(string mensagem, Exception interna) : base(mensagem, interna) { }
}
