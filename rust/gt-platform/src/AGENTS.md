# src

<!-- agents-index:begin -->
## Index

### `hawk_chip.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `codigo_controle` | 11-13 | `tipo: u32, funcao: u32, metodo: u32, acesso: u32` | Monta um codigo de controle IOCTL no formato CTL_CODE. |
| `Hawk.ler_configuracao` | 120-157 | `&self, porta_indice: u16, modo: u16, registrador: u8, dispositivo_logico: Option<u8>` | Le um registrador de configuracao SuperIO pelo caminho interno do driver. |
| `Hawk.detectar_chips` | 164-179 | `&self` | Pede a deteccao de chips de placa mae feita pelo driver. |
| `Hawk.identificar_chips` | 186-241 | `&self` | Recupera a lista de chips identificados pelo driver. |
| `Hawk.registrar_transporte` | 248-250 | `&self, chip: &InfoChip` | Registra o transporte de um chip e recebe o handle das leituras seguintes. |
| `Hawk.registrar_transporte_info` | 257-279 | `&self, chip: &InfoChip` | Registra o transporte e devolve o handle e a descricao normalizada pelo driver. |
| `Hawk.ler_registrador_chip` | 286-313 | `&self, handle: u32, registrador: u8` | Le um registrador em tempo de execucao de um chip registrado. |
| `test.tamanhos_batem_com_o_protocolo` | 322-327 | none | Tamanhos dos pacotes de chip batem com o protocolo. |
| `test.codigos_batem_com_as_constantes` | 331-337 | none | Codigos de controle de chip batem com as constantes do DriverAPI. |

### `pawnio.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ultimo_erro_windows` | 65-71 | none | Le o ultimo erro do Windows na thread atual. |
| `para_wide` | 74-76 | `texto: &str` | Converte um texto para UTF-16 terminado em zero. |
| `PawnIo.abrir` | 89-108 | none | Abre o dispositivo do driver. |
| `PawnIo.carregar_modulo` | 115-134 | `&self, binario: &[u8]` | Carrega um binario de modulo no executor. |
| `PawnIo.executar` | 141-191 | `&self, nome: &str, entrada: &[i64], saida_len: usize` | Executa uma funcao do modulo carregado. |
| `PawnIo.drop` | 196-204 | `&mut self` | Fecha o handle do PawnIO uma unica vez. |

### `placa_hawk.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SensorPlacaHawk.abrir` | 52-122 | `caminho_sys: &Path` | Sobe o servico, abre o dispositivo, inicializa a sessao e registra o chip. |
| `SensorPlacaHawk.handle_chip` | 125-127 | `&self` | Handle do transporte registrado para este chip. |
| `SensorPlacaHawk.inicializacao` | 130-132 | `&self` | Resultado devolvido pela inicializacao da sessao. |
| `SensorPlacaHawk.hawk` | 135-137 | `&self` | Acesso ao cliente do driver, para diagnostico. |
| `SensorPlacaHawk.ler_registrador_cru` | 140-144 | `&self, registrador: u8` | Le um registrador cru do endereco base, para diagnostico. |
| `SensorPlacaHawk.ler` | 147-212 | `&self` | Le o instante atual de temperaturas e ventoinhas. |

### `sensores_cpu.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `AfinidadeAnterior.definir` | 45-51 | `processador_logico: u32` | Troca a afinidade para o processador logico e guarda a anterior. |
| `AfinidadeAnterior.drop` | 56-63 | `&mut self` | Restaura a mascara de afinidade anterior. |
| `SensorCpu.abrir` | 80-93 | none | Abre o executor e carrega o modulo IntelMSR. |
| `SensorCpu.ler_msr` | 96-100 | `&self, processador_logico: u32, indice: i64` | Le um MSR no processador logico com afinidade temporaria. |
| `SensorCpu.ler` | 103-161 | `&mut self` | Le o instante atual do processador. |
| `SensorCpu.ler_potencia_pacote` | 164-186 | `&mut self` | Calcula a potencia do pacote pela energia acumulada do RAPL. |
| `test.modulo_embutido_nao_esta_vazio` | 195-197 | none | Modulo IntelMSR embutido nao esta vazio. |

### `sensores_placa.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SensorPlaca.abrir` | 44-85 | none | Abre o executor, localiza o dispositivo ambiental e guarda o endereco base. |
| `SensorPlaca.ler_modo_config` | 91-108 | `&self` | Le temperaturas e tacometros ainda em modo de configuracao, para diagnostico. |
| `SensorPlaca.ler_registrador_cru` | 111-113 | `&self, registrador: u8` | Le um registrador cru do endereco base, para diagnostico. |
| `SensorPlaca.ler_registrador_indice` | 116-118 | `&self, registrador: u8` | Le um registrador pela porta de indice do slot, para diagnostico. |
| `SensorPlaca.ler_porta_cru` | 121-123 | `&self, porta: u16` | Le uma porta crua, para diagnostico. |
| `SensorPlaca.chamar_cru` | 126-133 | `&self, nome: &str, entrada: &[i64], saida: usize` | Executa uma chamada crua do modulo, para diagnostico. |
| `SensorPlaca.ler_registrador` | 136-141 | `&self, registrador: u8` | Le registrador do ambiente pelas portas base mais 5 e 6. |
| `SensorPlaca.ler` | 144-187 | `&self` | Le o instante atual de temperaturas e ventoinhas. |
| `escrever_porta` | 191-194 | `pawn: &PawnIo, porta: u16, valor: u8` | Escreve um byte em uma porta IO pelo modulo PawnIO. |
| `ler_porta` | 197-200 | `pawn: &PawnIo, porta: u16` | Le um byte de uma porta IO pelo modulo PawnIO. |
| `ler_superio` | 203-206 | `pawn: &PawnIo, registrador: u8` | Le um registrador SuperIO em modo de configuracao. |
| `test.modulo_embutido_nao_esta_vazio` | 214-216 | none | Modulo LpcIO embutido nao esta vazio. |
<!-- agents-index:end -->

<!-- folder-indexes:begin -->
## Folder indexes

- [rust/gt-platform/src/hawk/AGENTS.md](hawk/AGENTS.md)
<!-- folder-indexes:end -->
