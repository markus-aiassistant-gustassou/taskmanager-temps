# hawk

<!-- agents-index:begin -->
## Index

### `dispositivo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Hawk.abrir` | 55-74 | none | Abre o dispositivo do driver. |
| `Hawk.controlar` | 77-105 | `&self, codigo: u32, buffer: *mut c_void, tamanho: u32` | Envia um codigo de controle com entrada e saida no mesmo buffer. |
| `Hawk.controlar_saida` | 108-136 | `&self, codigo: u32, saida: *mut c_void, tamanho: u32` | Envia um codigo de controle sem entrada, apenas com saida. |
| `Hawk.controlar_nulo` | 139-165 | `&self, codigo: u32` | Envia um codigo de controle sem entrada nem saida para medir o tamanho. |
| `Hawk.inicializar` | 172-197 | `&self` | Inicializa a sessao atual no driver. |
| `Hawk.versao` | 204-220 | `&self` | Le a versao do driver em execucao. |
| `Hawk.pacote` | 223-236 | `porta: u16, operacao: u8, valor: u64` | Monta o pacote de acesso a uma porta IO. |
| `Hawk.ler_porta` | 243-259 | `&self, porta: u16` | Le um byte de uma porta IO. |
| `Hawk.escrever_porta` | 266-275 | `&self, porta: u16, valor: u8` | Escreve um byte em uma porta IO. |
| `Hawk.drop` | 280-288 | `&mut self` | Fecha o handle do dispositivo uma unica vez. |
| `test.tamanhos_de_pacote_batem_com_o_protocolo` | 298-302 | none | Confere os tamanhos dos pacotes contra o protocolo do driver. |
| `test.codigos_de_controle_batem_com_as_constantes` | 306-310 | none | Confere os codigos de controle contra as constantes do DriverAPI. |

### `mutex.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Hawk.travar_isa_bus` | 20-43 | none | Trava o barramento ISA no mutex global compartilhado com os demais clientes. |
| `GuardaMutex.drop` | 53-62 | `&mut self` | Solta o mutex e fecha o handle uma unica vez. |

### `servico.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Hawk.garantir_servico` | 21-34 | `caminho_sys: &Path` | Garante o servico HAWK criado e iniciado a partir do arquivo dado. |
| `abrir_gerenciador` | 38-54 | none | Abre o gerenciador de servicos local com acesso para criar e iniciar. |
| `abrir_ou_criar_servico` | 57-80 | `gerenciador: Handle, nome: &[u16], binario: &[u16]` | Abre o servico HAWK existente ou cria um novo do arquivo dado. |
| `criar_servico` | 83-110 | `gerenciador: Handle, nome: &[u16], binario: &[u16]` | Cria o servico de kernel HAWK apontando para o arquivo dado. |
| `iniciar_servico` | 113-125 | `servico: Handle` | Inicia o servico e fecha o handle dele ao terminar. |

### `winapi.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `codigo_controle` | 26-28 | `tipo: u32, funcao: u32, metodo: u32, acesso: u32` | Monta um codigo de controle IOCTL no formato CTL_CODE. |
| `ultimo_erro` | 94-97 | none | Le o ultimo erro do Windows na thread atual. |
| `para_wide` | 100-102 | `texto: &str` | Converte um texto para UTF-16 terminado em zero. |
| `invalido` | 105-107 | `handle: Handle` | Diz se um handle esta nulo ou com o valor de erro. |
| `fechar_servico` | 110-118 | `handle: Handle` | Fecha um handle de servico ainda valido, uma unica vez. |
<!-- agents-index:end -->
