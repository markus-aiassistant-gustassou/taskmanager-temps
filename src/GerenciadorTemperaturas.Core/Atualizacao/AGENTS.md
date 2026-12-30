# Índice de funções

Gerado a partir das assinaturas do código. Atualizar no mesmo commit de quem mudar estas funções.

## `Atualizador.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `VersaoAtual` | 27-38 | `` | Método versao atual. |
| `NormalizarVersao` | 39-53 | `string? texto` | Método normalizar versao. |
| `TemAtualizacao` | 55-66 | `string versaoAtual, string? versaoNova` | Método tem atualizacao. |
| `InterpretarRelease` | 67-113 | `string json` | Método interpretar release. |
| `VerificarAsync` | 115-169 | `HttpClient? cliente = null, CancellationToken cancelamento = default` | Método verificar async. |
| `BaixarInstaladorAsync` | 170-250 | `` | Método baixar instalador async. |
| `ApagarSeExistir` | 252-264 | `string caminho` | Método apagar se existir. |
| `EstaInstalado` | 265-275 | `out string? pastaInstalacao` | Método esta instalado. |
| `LerPastaInstalada` | 277-292 | `` | Método ler pasta instalada. |
| `IniciarInstalador` | 293-309 | `string caminhoInstalador` | Método iniciar instalador. |
