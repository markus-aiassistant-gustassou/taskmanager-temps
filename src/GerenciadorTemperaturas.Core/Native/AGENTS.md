# Índice de funções

Gerado a partir das assinaturas do código. Atualizar no mesmo commit de quem mudar estas funções.

## `AtalhosWindows.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `ObterDestinoAtalho` | 9-43 | `string caminhoAtalho` | Método obter destino atalho. |

## `ProcessoNativo.Detalhes.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `ReadProcessMemory` | 19-58 | `` | Método read process memory. |
| `ObterLinhaComando` | 59-66 | `int pid` | Método obter linha comando. |
| `ObterLinhaWmi` | 68-81 | `int pid` | Método obter linha wmi. |
| `TentarLinhaNativa` | 83-116 | `int pid` | Método tentar linha nativa. |
| `VerificarAssinaturaArquivo` | 117-152 | `string caminho` | Método verificar assinatura arquivo. |

## `ProcessoNativo.Servicos.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `EnumServicesStatusEx` | 43-66 | `` | Método enum services status ex. |
| `ObterTodosServicos` | 67-126 | `` | Método obter todos servicos. |

## `ProcessoNativo.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `NtQueryInformationProcess` | 26-29 | `` | Método nt query information process. |
| `NtQueryInformationProcess` | 30-42 | `` | Método nt query information process. |
| `GetTokenInformation` | 43-48 | `` | Método get token information. |
| `ObterCaminhoImagem` | 51-91 | `int pid` | Método obter caminho imagem. |
| `ConverterCaminhoDeDispositivo` | 93-186 | `string caminhoDispositivo` | Método converter caminho de dispositivo. |
| `ObterUsuario` | 188-192 | `int pid` | Método obter usuario. |
| `TraduzirUsuario` | 194-205 | `string dominio, string nome` | Método traduzir usuario. |
| `ObterArquitetura` | 207-241 | `int pid` | Método obter arquitetura. |
| `ObterQuantidadeDeIdentificadores` | 243-267 | `int pid` | Método obter quantidade de identificadores. |
| `ObterProcessoPai` | 269-298 | `int pid` | Método obter processo pai. |
| `ObterIo` | 300-333 | `int pid, out ulong leituraBytes, out ulong escritaBytes` | Método obter io. |
| `ObterDescricaoArquivo` | 336-350 | `string caminho` | Método obter descricao arquivo. |
| `ObterEditorArquivo` | 352-367 | `string caminho` | Método obter editor arquivo. |

## `SessoesWindows.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `TraduzirEstado` | 57-73 | `uint codigo` | Método traduzir estado. |
| `LerSessoes` | 75-87 | `` | Método ler sessoes. |
| `InvalidarCache` | 89-96 | `` | Método invalidar cache. |
| `Desconectar` | 98-105 | `uint sessaoId, string usuarioEsperado` | Método desconectar. |
| `FazerLogoff` | 107-114 | `uint sessaoId, string usuarioEsperado` | Método fazer logoff. |
| `SessaoConfere` | 116-126 | `uint sessaoId, string usuarioEsperado` | Método sessao confere. |
| `LerTodas` | 128-168 | `` | Método ler todas. |
| `ConsultarTexto` | 170-192 | `uint sessaoId, int classe` | Método consultar texto. |
