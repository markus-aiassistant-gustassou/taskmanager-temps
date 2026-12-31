# src

<!-- agents-index:begin -->
## Index

### `callbacks.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_config` | 19-23 | `est: &mut EstadoApp` | Grava a configuração atual e registra a falha no diagnóstico. |
| `receber_atualizacao` | 26-113 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de atualização e o progresso do download. |
| `registrar_callbacks` | 116-356 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks do modelo global de dados. |

### `estado_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstadoPaginas.novo` | 115-216 | none | Sobe os trabalhadores e prepara os campos de controle. |
| `EstadoPaginas.reiniciar_prazos` | 219-226 | `&mut self, agora: Instant` | Reinicia os prazos das proximas coletas. |

### `estado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `indice_pagina` | 39-52 | `nome: &str` | Indice da pagina a partir do nome gravado na configuracao. |
| `novo` | 55-69 | `config: Configuracao, bandeja: Option<Bandeja>` | Cria o estado com a pagina inicial e a bandeja ja preparada. |
| `test.nomes_das_paginas` | 77-88 | none | Os nomes gravados na configuracao viram os indices das paginas. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 30-36 | none | Abre a janela, liga os callbacks e executa o loop da interface. |
| `alca_da_janela` | 39-47 | `ui: &MainWindow` | Handle nativo da janela, para as chamadas do Windows. |
| `ocultar_para_bandeja` | 50-62 | `ui: &MainWindow, est: &mut EstadoApp` | Esconde a janela minimizada e mostra o icone na bandeja. |
| `restaurar_da_bandeja` | 65-79 | `ui: &MainWindow, est: &mut EstadoApp` | Volta com a janela escondida na bandeja. |
| `fechar` | 82-85 | `ui: &MainWindow` | Fecha o aplicativo e encerra o loop da interface. |
| `executar` | 93-289 | none | Cria a janela principal, liga os callbacks e roda o loop da interface. |

### `modelos_desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 16-18 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `decimal` | 21-23 | `valor: f64, casas: usize` | Formata um número com casas decimais e vírgula em pt-BR. |
| `linha` | 26-31 | `rotulo: &str, valor: impl Into<String>` | Cria uma linha de rótulo e valor do painel de informações. |
| `arredondar` | 34-36 | `valor: f64` | Formata um número sem casas decimais, arredondando para inteiro. |
| `registrar_amostra` | 39-62 | `est: &mut EstadoApp` | Registra uma amostra nas series de 60 segundos dos graficos. |
| `caminho_grafico` | 65-87 | `serie: &VecDeque<f64>, maximo: f64` | Monta comandos de um grafico de linha de 60 pontos. |
| `tempo_atividade` | 90-108 | `inicio_unix: i64` | Formata o tempo desde o inicio do sistema, como a pagina Desempenho do C#. |
| `informacoes_cartao` | 111-264 | `est: &EstadoApp, id: usize` | Monta as linhas do painel lateral do cartão escolhido. |
| `definir_desempenho` | 267-345 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza os cartoes, os graficos e o painel lateral do cartao escolhido. |

### `modelos_listas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 16-18 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `contem` | 21-23 | `valor: &str, busca: &str` | Verdadeiro quando o valor contém a busca, ignorando maiúsculas e minúsculas. |
| `linha` | 26-31 | `rotulo: &str, valor: impl Into<String>` | Cria uma linha de rótulo e valor do painel de informações. |
| `definir_processos` | 34-95 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de processos e os totais do cabecalho. |
| `definir_detalhes` | 98-136 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de detalhes e o painel lateral do processo escolhido. |
| `definir_info_detalhe` | 139-201 | `ui: &MainWindow, est: &mut EstadoApp` | Monta as informacoes do painel lateral do processo selecionado. |
| `definir_historico` | 204-248 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza o historico de aplicativos filtrado pela busca. |
| `definir_inicializacao` | 251-284 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de aplicativos de inicializacao filtrada pela busca. |
| `definir_usuarios` | 287-339 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de sessoes de usuario com uso agregado dos processos. |
| `definir_servicos` | 342-384 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de servicos do Windows filtrada pela busca. |

### `modelos_temperaturas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 10-12 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `decimal` | 15-17 | `valor: f64, casas: usize` | Formata um número com casas decimais e vírgula em pt-BR. |
| `arredondar` | 20-22 | `valor: f64` | Formata um número sem casas decimais, arredondando para inteiro. |
| `grupo_rotulo` | 24-33 | `grupo: GrupoSensor` | Nome exibido do grupo de sensores. |
| `sensores_do_grupo` | 36-46 | `leitura: &'a SensoresLeitura, grupo: GrupoSensor` | Sensores da leitura que pertencem ao grupo pedido. |
| `valor_sensor` | 49-59 | `sensor: &LeituraSensor` | Formata o valor atual do sensor com a unidade. |
| `fracao_barra` | 62-71 | `sensor: &LeituraSensor` | Fração de preenchimento da barra de um sensor. |
| `minmax_sensor` | 74-83 | `sensor: &LeituraSensor` | Monta o texto de mínimo e máximo do sensor, quando medidos. |
| `definir_temperaturas` | 86-167 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a pagina Temperaturas com as leituras unificadas. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 14-16 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `aplicar_config_dados` | 19-30 | `dados: &Dados, config: &gt_core::configuracao::Configuracao` | Copia os valores da configuração para o modelo da página Configurações. |
| `iniciar` | 33-40 | `ui: &MainWindow, est: &EstadoApp` | Preenche os textos iniciais da pagina de configuracoes. |
| `ciclo` | 43-180 | `ui: &MainWindow, est: &mut EstadoApp` | Processa respostas, prazos e pedidos de coleta. |
| `receber_processos` | 183-200 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de processos na tela atual. |
| `receber_desempenho` | 203-215 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de desempenho e registra a amostra. |
| `receber_sensores` | 218-232 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sensores na tela atual. |
| `receber_historico` | 235-256 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de histórico SRUM. |
| `receber_inicializacao` | 259-268 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de inicialização. |
| `receber_servicos` | 271-281 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de serviços. |
| `receber_sessoes` | 284-294 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sessões na página Usuários. |
| `receber_detalhes` | 297-311 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de detalhes do processo escolhido. |
| `ao_buscar` | 314-324 | `ui: &MainWindow, est: &mut EstadoApp` | Reconstroi os modelos visiveis depois de mudar a busca. |

### `tema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `alto_contraste` | 100-131 | none | Monta a paleta de alto contraste com as cores atuais do Windows. |
| `cor` | 134-140 | `rgb: u32` | Converte RGB 0x00RRGGBB em cor do Slint. |
| `aplicar` | 143-181 | `ui: &MainWindow, escuro: bool, contraste: bool` | Aplica a paleta escolhida nas cores globais da interface. |
| `escuro_pela_configuracao` | 184-190 | `tema: &str` | Diz se o tema efetivo deve ser escuro, conforme configuracao e sistema. |

### `trabalhadores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Trabalhador.novo` | 14-35 | `criar: C, mut processar: F` | Sobe a thread, cria o estado com `criar` e processa cada pedido em ordem. |
| `Trabalhador.pedir` | 38-40 | `&self, pedido: Req` | Envia um pedido; falso quando a thread ja terminou. |
| `Trabalhador.tentar_receber` | 43-45 | `&self` | Pega uma resposta pronta, se houver. |
<!-- agents-index:end -->
