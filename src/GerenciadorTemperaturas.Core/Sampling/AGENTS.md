# Índice de funções

Gerado a partir das assinaturas do código. Atualizar no mesmo commit de quem mudar estas funções.

## `ContadoresPdh.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Registrar` | 62-65 | `string categoria, string contador` | Método registrar. |
| `Coletar` | 67-82 | `` | Método coletar. |
| `Instancias` | 83-86 | `string categoria` | Método instancias. |
| `Ler` | 88-106 | `string categoria, string contador, string instancia` | Método ler. |
| `TentarPid` | 107-115 | `string instancia, out int pid` | Método tentar pid. |
| `AtualizarInstanciasSePreciso` | 117-182 | `` | Método atualizar instancias se preciso. |
| `Dispose` | 184-194 | `` | Método dispose. |

## `DesempenhoSampler.DiscosRedeGpu.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `InstanciasDe` | 23-37 | `string categoria` | Método instancias de. |
| `LerDiscos` | 38-177 | `` | Método ler discos. |
| `LerRedes` | 178-199 | `` | Método ler redes. |
| `LerGpu` | 200-309 | `DesempenhoLeitura leitura` | Método ler gpu. |
| `ContemIgnoreCase` | 311-314 | `string texto, string parte` | Método contem ignore case. |
| `ExecutarNvidiaSmi` | 316-331 | `string argumentos` | Método executar nvidia smi. |
| `TipoDiscoDe` | 332-352 | `string? mediaType, string? busType, string? modelo` | Método tipo disco de. |
| `LerContador` | 354-386 | `Dictionary<string, PerformanceCounter> cache, string categoria, string contador, string instancia` | Método ler contador. |
| `Dispose` | 388-399 | `` | Método dispose. |

## `DesempenhoSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Amostrar` | 124-187 | `` | Método amostrar. |
| `LerCpuTotal` | 189-255 | `` | Método ler cpu total. |

## `DtsIntel.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `TjMaxDoMsr` | 30-36 | `ulong valorMsr` | Método tj max do msr. |
| `TemperaturaDe` | 37-49 | `double tjMax, ulong statusMsr` | Método temperatura de. |
| `TentarLerPacote` | 50-80 | `out double temperatura` | Método tentar ler pacote. |
| `Dispose` | 82-86 | `` | Método dispose. |

## `HistoricoAgregador.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `PeriodoInicio` | 16-20 | `DateTime agoraUtc` | Método periodo inicio. |
| `SegundosDeCpu` | 22-25 | `ulong ciclos, double ciclosPorSegundo` | Método segundos de cpu. |
| `ValorDeCampo` | 26-42 | `IReadOnlyList<(uint Id, uint Tipo, ulong Valor` | Método valor de campo. |
| `FamiliaDoPacote` | 44-48 | `string nomeCompleto` | Método familia do pacote. |
| `NomeCurto` | 50-57 | `TipoAplicativoHistorico tipo, string nomeApp` | Método nome curto. |
| `ChaveDoAplicativo` | 58-63 | `TipoAplicativoHistorico tipo, string nomeApp` | Método chave do aplicativo. |
| `ChavePrograma` | 65-78 | `string caminhoNt` | Método chave programa. |
| `EhPastaVersao` | 80-88 | `string parte` | Método eh pasta versao. |
| `EhSidIncluido` | 90-101 | `string? sid, string? usuarioAtual` | Método eh sid incluido. |
| `SidUsuarioAtual` | 103-114 | `` | Método sid usuario atual. |
| `CorrespondeABusca` | 116-128 | `string nome, string? filtro` | Método corresponde a busca. |
| `Agregar` | 129-218 | `` | Método agregar. |
| `Somar` | 220-272 | `RegistroUsoSrum registro` | Método somar. |
| `ConverterComMapa` | 274-294 | `string caminhoNt, Dictionary<string, string> mapa` | Método converter com mapa. |
| `ConverterCaminhoDevice` | 295-297 | `string caminhoNt` | Método converter caminho device. |

## `HistoricoSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Ler` | 18-84 | `DateTime? agoraUtc = null` | Método ler. |
| `LerEscopo` | 86-100 | `DateTime inicioUtc, DateTime fimUtc, uint escopo, List<RegistroUsoSrum> destino` | Método ler escopo. |
| `LerCiclosPorSegundo` | 101-152 | `` | Método ler ciclos por segundo. |

## `InfoSistemaSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `LerCacheL1` | 16-53 | `` | Método ler cache 1. |
| `LerSlotsTotais` | 55-67 | `` | Método ler slots totais. |
| `Ler` | 69-159 | `` | Método ler. |

## `PaginasSampler.Traducoes.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `TraduzirTipoInicio` | 7-18 | `int inicio, int atraso` | Método traduzir tipo inicio. |
| `TraduzirConta` | 20-29 | `string? conta` | Método traduzir conta. |
| `TraduzirEstadoSessao` | 31-36 | `uint codigo` | Método traduzir estado sessao. |

## `PaginasSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `LerInicializacao` | 60-103 | `` | Método ler inicializacao. |
| `Habilitado` | 105-110 | `string nome, Dictionary<string, bool> aprovados` | Método habilitado. |
| `LerRun` | 112-135 | `RegistryKey? chave, string origem, Dictionary<string, bool> aprovados, List<ItemInicializacao> itens` | Método ler run. |
| `LerPastaInicio` | 137-160 | `string pasta, string origem, Dictionary<string, bool> aprovados, List<ItemInicializacao> itens` | Método ler pasta inicio. |
| `ExtrairCaminho` | 163-174 | `string comando` | Método extrair caminho. |
| `AlternarInicializacao` | 176-190 | `ItemInicializacao item` | Método alternar inicializacao. |
| `GravarAprovado` | 192-207 | `string raiz, string caminho, string nome, bool habilitadoAtualmente` | Método gravar aprovado. |
| `LerServicos` | 208-273 | `` | Método ler servicos. |
| `TraduzirEstado` | 275-288 | `uint estado` | Método traduzir estado. |
| `ControlarServico` | 290-301 | `string nome, string acao` | Método controlar servico. |
| `LerSessoes` | 303-351 | `bool nomeCompleto = false` | Método ler sessoes. |

## `PoliticaAtualizacao.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Para` | 36-39 | `PaginaColeta pagina, bool janelaVisivel` | Método para. |
| `Para` | 41-60 | `PaginaColeta pagina, bool janelaVisivel, bool pausado` | Método para. |

## `ProcessoDetalhesSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Ler` | 36-189 | `int pid, DateTime inicio, IReadOnlyList<ProcessoLeitura> amostra` | Método ler. |
| `CadeiaConfiavel` | 191-204 | `X509Certificate certificado` | Método cadeia confiavel. |
| `NomeDoPublicador` | 206-218 | `string assunto` | Método nome do publicador. |

## `ProcessoExterno.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Executar` | 9-47 | `string caminho, string argumentos, int tempoLimiteMs` | Método executar. |

## `ProcessoSampler.Contadores.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `LerRedeTotal` | 88-120 | `List<ProcessoLeitura> itens` | Método ler rede total. |
| `ObterContador` | 122-130 | `Dictionary<string, PerformanceCounter> mapa, string categoria, string contador, string instancia` | Método obter contador. |
| `RemoverContador` | 132-139 | `Dictionary<string, PerformanceCounter> mapa, string instancia` | Método remover contador. |
| `LimparAusentes` | 141-148 | `Dictionary<string, PerformanceCounter> mapa, string[] nomes` | Método limpar ausentes. |
| `TryParsePid` | 150-153 | `string instancia, out int pid` | Método try parse pid. |
| `LerValor` | 155-171 | `ref PerformanceCounter? campo, string categoria, string contador, string instancia` | Método ler valor. |
| `Dispose` | 173-186 | `` | Método dispose. |

## `ProcessoSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `MsDesde` | 78-83 | `long inicio` | Método ms desde. |
| `PausarRede` | 84-338 | `` | Método pausar rede. |
| `NomeConta` | 340-344 | `int pid, bool completo` | Método nome conta. |
| `ObterInfo` | 346-395 | `Process proc, int pid, long inicioTicks, bool nomeCompleto` | Método obter info. |

## `RedePorProcessoEtw.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `EhSessaoOrfa` | 67-75 | `string nomeSessao, int pidAtual, ISet<int> pidsVivos` | Método eh sessao orfa. |
| `LimparSessoesOrfas` | 76-106 | `` | Método limpar sessoes orfas. |
| `Acumular` | 108-118 | `int pid, Microsoft.Diagnostics.Tracing.TraceEvent dados` | Método acumular. |
| `ObterTamanho` | 120-153 | `Microsoft.Diagnostics.Tracing.TraceEvent dados` | Método obter tamanho. |
| `ParaLong` | 155-186 | `object? valor` | Método para long. |
| `Dispose` | 188-201 | `` | Método dispose. |

## `SensorSampler.Coleta.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `ColetarSensores` | 12-63 | `IHardware hardware, IHardware? pai, SensoresLeitura leitura, bool sub` | Método coletar sensores. |
| `AdicionarTemperatura` | 65-136 | `IHardware hardware, IHardware? pai, string nome, double valor, SensoresLeitura leitura` | Método adicionar temperatura. |
| `AdicionarVentoinha` | 138-156 | `IHardware hardware, IHardware? pai, string nome, double valor, SensoresLeitura leitura, ISensor sensor` | Método adicionar ventoinha. |
| `AtualizarMinMax` | 158-162 | `string id, double valor` | Método atualizar min max. |
| `LimparNome` | 164-167 | `string nome` | Método limpar nome. |
| `PreencherFallback` | 169-200 | `SensoresLeitura leitura, bool somenteCpuEGpu` | Método preencher fallback. |
| `CaminhoNvidiaSmi` | 202-210 | `` | Método caminho nvidia smi. |
| `AtualizarCacheNvidia` | 211-227 | `` | Método atualizar cache nvidia. |
| `Dispose` | 229-240 | `` | Método dispose. |

## `SensorSampler.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `Abrir` | 28-60 | `` | Método abrir. |
| `Ler` | 61-102 | `bool somenteCpuEGpu = false` | Método ler. |
| `ServicoPawnIoEmExecucao` | 104-125 | `` | Método servico pawn io em execucao. |
| `PrecisaInstalarPawnIo` | 126-132 | `bool instalado, string versao` | Método precisa instalar pawn io. |
| `Recarregar` | 133-148 | `` | Método recarregar. |
| `DetectarPawnIo` | 150-167 | `SensoresLeitura leitura` | Método detectar pawn io. |
| `EhIntel` | 169-181 | `` | Método eh intel. |
| `TentarReservaDts` | 183-210 | `SensoresLeitura leitura` | Método tentar reserva dts. |
| `AtualizarHardware` | 212-232 | `IHardware hardware, IHardware? pai, SensoresLeitura leitura, bool somenteCpuEGpu` | Método atualizar hardware. |

## `SrumApi.cs`

| Function | Lines | Parameters | Description |
|---|---|---|---|
| `DeUtc` | 43-99 | `DateTime utc` | Método de utc. |
| `TamanhosCorretos` | 100-124 | `` | Método tamanhos corretos. |
| `FinalizarCom` | 125-133 | `int com` | Método finalizar com. |
| `Consultar` | 134-161 | `uint provedor, DateTime inicioUtc, DateTime fimUtc, uint escopo` | Método consultar. |
| `Converter` | 163-251 | `uint provedor, ConjuntoRegistrosSrum* conjunto, List<RegistroUsoSrum> destino` | Método converter. |
| `SidValido` | 252-264 | `ReadOnlySpan<byte> bytes` | Método sid valido. |
| `LerSid` | 266-301 | `RegistroSrum* registro` | Método ler sid. |
| `Cobre` | 303-331 | `void* endereco, nuint tamanho` | Método cobre. |
| `ComprimentoTexto` | 332-348 | `char* texto, int maximo` | Método comprimento texto. |
