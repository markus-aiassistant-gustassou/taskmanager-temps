# Índice de funções

Gerado a partir das assinaturas do código. Atualizar no mesmo commit de quem mudar estas funções.

## `ArvoreProcessos.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `PaiValido` | 19-24 | `ProcessoLeitura filho, ProcessoLeitura pai` | Método pai valido. |
| `Achat` | 26-136 | `` | Método achat. |

## `Calculos.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `PercentualCpu` | 5-18 | `long deltaTicks, double segundosDecorridos, int processadoresLogicos` | Método percentual cpu. |
| `TaxaBytesPorSegundo` | 20-27 | `ulong deltaBytes, double segundosDecorridos` | Método taxa bytes por segundo. |
| `FracaoMapaDeCalor` | 29-37 | `double valor, double maximo` | Método fracao mapa de calor. |
| `NomeDoGrupo` | 39-58 | `int pid, string nomeExecutavel, string nomeAmigavel, string? primeiroServico` | Método nome do grupo. |
| `NomeSemExtensao` | 60-66 | `string nomeExecutavel` | Método nome sem extensao. |
| `NomeContaExibicao` | 67-80 | `string? dominio, string? nome, bool completo` | Método nome conta exibicao. |
| `CorrespondeABusca` | 82-98 | `ProcessoLeitura item, string? filtro` | Método corresponde a busca. |

## `DiffLista.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Aplicar` | 11-46 | `ObservableCollection<object> destino, IReadOnlyList<object> alvo` | Método aplicar. |

## `FiltrosProcesso.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Passa` | 12-30 | `ProcessoLeitura item, IReadOnlyCollection<string>? filtros` | Método passa. |

## `FormatacaoPtBr.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `PercentualTotal` | 9-12 | `double valor` | Método percentual total. |
| `PercentualProcesso` | 14-22 | `double valor` | Método percentual processo. |
| `MemoriaMB` | 24-36 | `long bytes` | Método memoria. |
| `MemoriaDetalhes` | 38-46 | `long bytes` | Método memoria detalhes. |
| `VelocidadeMBs` | 48-57 | `double bytesPorSegundo` | Método velocidade m bs. |
| `VelocidadeMbps` | 59-68 | `double bytesPorSegundo` | Método velocidade mbps. |
| `Inteiro` | 70-73 | `long valor` | Método inteiro. |
| `TempoCpu` | 75-86 | `double segundos` | Método tempo cpu. |
| `UsoMB` | 88-101 | `ulong bytes` | Método uso. |

## `HistoricoSimples.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Adicionar` | 18-30 | `double valor` | Método adicionar. |
| `Limpar` | 32-36 | `` | Método limpar. |
| `ParaVetor` | 38-46 | `` | Método para vetor. |
| `Media` | 48-54 | `` | Método media. |
| `Maximo` | 56-65 | `` | Método maximo. |

## `ProcessoLeitura.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Avisar` | 31-173 | `[CallerMemberName] string? nome = null` | Método avisar. |
| `CopiarDe` | 175-205 | `ProcessoLeitura outro` | Método copiar de. |
