# Índice de funções

Gerado a partir das assinaturas do código. Atualizar no mesmo commit de quem mudar estas funções.

## `AcoesProcesso.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `MiniDumpWriteDump` | 20-46 | `` | Método mini dump write dump. |
| `Abrir` | 48-52 | `int pid` | Método abrir. |
| `Finalizar` | 54-65 | `int pid, bool arvoreCompleta` | Método finalizar. |
| `ObterDescendentes` | 67-91 | `IReadOnlyList<ProcessoLeitura> todos, int pidRaiz` | Método obter descendentes. |
| `DefinirPrioridade` | 93-99 | `int pid, ProcessPriorityClass classe` | Método definir prioridade. |
| `ObterPrioridade` | 101-107 | `int pid` | Método obter prioridade. |
| `ObterAfinidade` | 109-115 | `int pid` | Método obter afinidade. |
| `DefinirAfinidade` | 117-123 | `int pid, IntPtr mascara` | Método definir afinidade. |
| `AlternarModoEficiencia` | 125-129 | `ProcessoLeitura item` | Método alternar modo eficiencia. |
| `CriarDespejoDeMemoria` | 131-148 | `ProcessoLeitura item` | Método criar despejo de memoria. |
| `AbrirLocalDoArquivo` | 150-159 | `string caminho` | Método abrir local do arquivo. |
| `AbrirPropriedades` | 161-171 | `string caminho` | Método abrir propriedades. |
| `PesquisarOnline` | 173-182 | `ProcessoLeitura item` | Método pesquisar online. |
| `AlternarPara` | 184-227 | `IntPtr janela` | Método alternar para. |
| `ObterPastaDeTrabalho` | 229-238 | `string arquivo` | Método obter pasta de trabalho. |
| `DividirComando` | 240-273 | `string comando` | Método dividir comando. |
| `QuotarSePrecisar` | 275-280 | `string texto` | Método quotar se precisar. |

## `ConfiguracoesApp.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Carregar` | 33-52 | `` | Método carregar. |
| `Salvar` | 54-67 | `` | Método salvar. |

## `Diagnostico.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Registrar` | 19-46 | `string contexto, Exception ex` | Método registrar. |

## `IconeProvider.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Obter` | 11-47 | `string? caminho` | Método obter. |

## `PawnIoInstalador.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Instalar` | 22-52 | `` | Método instalar. |
