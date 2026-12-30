namespace GerenciadorTemperaturas.Core.Atualizacao;

/// <summary>Asset do instalador da versão nova, como publicado no GitHub.</summary>
public sealed class InstaladorDisponivel
{
    public string Nome { get; set; } = "";
    public string Url { get; set; } = "";
    public long TamanhoBytes { get; set; }
    public string Sha256 { get; set; } = "";
}

/// <summary>Release mais recente encontrada, com o instalador dela quando existir.</summary>
public sealed class InfoAtualizacao
{
    public string Tag { get; set; } = "";
    public string Versao { get; set; } = "";
    public string PaginaUrl { get; set; } = "";
    public string Notas { get; set; } = "";
    public InstaladorDisponivel? Instalador { get; set; }
}

/// <summary>Resultado da verificação: se há versão nova e qual é.</summary>
public sealed class ResultadoVerificacao
{
    public bool TemAtualizacao { get; set; }
    public string VersaoAtual { get; set; } = "";
    public InfoAtualizacao? Info { get; set; }
}

public sealed class AtualizacaoException : Exception
{
    public AtualizacaoException(string mensagem) : base(mensagem) { }
    public AtualizacaoException(string mensagem, Exception interna) : base(mensagem, interna) { }
}
