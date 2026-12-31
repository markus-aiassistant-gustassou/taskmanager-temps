# src

<!-- agents-index:begin -->
## Index

### `acoes_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 19-21 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `pedir_nova_amostra` | 24-26 | `est: &mut EstadoApp` | Pede uma amostra nova na proxima rodada, mesmo com a janela ativa. |
| `ver_detalhes` | 29-43 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Abre os detalhes do processo na pagina Detalhes, como o duplo clique. |
| `finalizar` | 46-76 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32, arvore: bool, perguntar: bool` | Finaliza pedindo confirmacao quando o C# pedia. |
| `finalizar_agora` | 79-84 | `est: &mut EstadoApp, pid: u32, arvore: bool` | Finaliza sem perguntar e pede uma amostra nova. |
| `eficiencia` | 87-106 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Alterna o modo de eficiencia, perguntando antes quando a config pede. |
| `eficiencia_agora` | 109-116 | `est: &mut EstadoApp, pid: u32` | Alterna o modo de eficiencia sem perguntar. |
| `prioridade` | 119-140 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32, classe: ClassePrioridade` | Define a prioridade, confirmando antes somente no tempo real. |
| `prioridade_agora` | 143-147 | `est: &mut EstadoApp, pid: u32, classe: ClassePrioridade` | Define a prioridade sem perguntar. |
| `despejo` | 150-168 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Cria o despejo de memoria e avisa onde ele foi salvo. |
| `iniciar_download` | 171-190 | `ui: &MainWindow, est: &mut EstadoApp` | Inicia o download da atualizacao ja confirmada. |
| `executar_acao` | 193-290 | `ui: &MainWindow, est: &mut EstadoApp, acao: AcaoPendente` | Executa a acao guardada de um menu, botao ou confirmacao. |
| `atualizar_botoes` | 293-321 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a habilitacao dos botoes de acao do cabecalho. |
| `acao_cabecalho` | 324-368 | `ui: &MainWindow, est: &mut EstadoApp, nome: &str` | Despacha o clique de um botao de acao do cabecalho pelo nome. |

### `acoes_sistema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `servico_controlar` | 13-33 | `ui: &MainWindow, est: &mut EstadoApp, exibicao: String, nome: String, acao: String` | Controla o servico, confirmando parar e reiniciar como no C#. |
| `servico_controlar_agora` | 36-47 | `ui: &MainWindow, est: &mut EstadoApp, nome: String, acao: String` | Controla o servico sem perguntar e pede a lista de novo. |
| `usuario_acao` | 50-89 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32, desconectar: bool` | Desconecta ou faz logoff da sessao, confirmando antes como no C#. |
| `usuario_confirmado` | 92-108 | `ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, usuario: String, desconectar: bool` | Desconecta ou faz logoff depois da confirmacao, com aviso de falha. |
| `inicializacao_alternar` | 111-129 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Alterna o item de inicializacao e pede a lista de novo. |

### `callbacks_dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_callbacks_dialogos` | 18-112 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks de dialogos, menu e acoes de cabecalho. |

### `callbacks.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_config` | 18-22 | `est: &mut EstadoApp` | Grava a configuração atual e registra a falha no diagnóstico. |
| `receber_atualizacao` | 25-113 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de atualização e o progresso do download. |
| `registrar_callbacks` | 116-356 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks do modelo global de dados. |

### `dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 15-17 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `processo_por_pid` | 20-22 | `est: &EstadoApp, pid: u32` | Processo da ultima amostra pelo PID, quando ainda existe. |
| `nome_processo` | 25-31 | `item: &ProcessoLeitura` | Nome exibido do processo, com o executavel de reserva. |
| `fechar_dialogo` | 34-37 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha a caixa de dialogo e limpa a acao guardada. |
| `abrir_confirmar` | 40-55 | `ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str, texto_confirmar: &str, pendente: AcaoPendente` | Abre uma confirmacao com Cancelar e o botao principal pedido. |
| `abrir_aviso` | 58-66 | `ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str` | Abre um aviso simples com botao OK. |
| `abrir_nova_tarefa` | 69-84 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a caixa Criar nova tarefa com o historico da configuracao. |
| `definir_caixas` | 87-96 | `dados: &Dados, caixas: Vec<(String, bool)>` | Troca as caixas marcaveis exibidas na caixa aberta. |
| `ler_caixas` | 99-107 | `dados: &Dados` | Le as caixas marcaveis atuais da interface. |
| `abrir_afinidade` | 110-133 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Abre a caixa de afinidade do processador do processo escolhido. |
| `abrir_colunas` | 136-152 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a selecao de colunas de GPU da pagina Processos. |
| `perguntar_pawnio` | 155-194 | `ui: &MainWindow, est: &mut EstadoApp` | Pergunta se deve instalar ou atualizar o driver PawnIO agora. |
| `confirmar_dialogo` | 197-214 | `ui: &MainWindow, est: &mut EstadoApp` | Executa o botao principal da caixa aberta, como o OK do C#. |
| `confirmar_nova_tarefa` | 217-233 | `ui: &MainWindow, est: &mut EstadoApp` | Executa a nova tarefa digitada e guarda o comando no historico. |
| `confirmar_afinidade` | 236-258 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a mascara de afinidade marcada, recusando mascara vazia. |
| `confirmar_colunas` | 261-270 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica as colunas de GPU marcadas na pagina Processos. |
| `caixa_clicada` | 273-288 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Alterna a caixa marcavel escondida atras de um clique. |
| `abrir_menu` | 291-316 | `ui: &MainWindow, est: &mut EstadoApp, x: f32, y: f32, itens: Vec<LinhaMenu>, acoes: Vec<AcaoPendente>` | Abre o menu de contexto na posicao pedida, sem sair da janela. |
| `fechar_menu` | 319-322 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha o menu de contexto e limpa as acoes guardadas. |
| `menu_item_clicado` | 325-334 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Executa o item clicado do menu de contexto. |

### `estado_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstadoPaginas.novo` | 207-331 | none | Sobe os trabalhadores e prepara os campos de controle. |
| `EstadoPaginas.reiniciar_prazos` | 334-341 | `&mut self, agora: Instant` | Reinicia os prazos das proximas coletas. |

### `estado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `indice_pagina` | 39-52 | `nome: &str` | Indice da pagina a partir do nome gravado na configuracao. |
| `novo` | 55-69 | `config: Configuracao, bandeja: Option<Bandeja>` | Cria o estado com a pagina inicial e a bandeja ja preparada. |
| `test.nomes_das_paginas` | 77-88 | none | Os nomes gravados na configuracao viram os indices das paginas. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 48-63 | none | Abre a janela, liga os callbacks e executa o loop da interface. |
| `alca_da_janela` | 66-74 | `ui: &MainWindow` | Handle nativo da janela, para as chamadas do Windows. |
| `ocultar_para_bandeja` | 77-89 | `ui: &MainWindow, est: &mut EstadoApp` | Esconde a janela minimizada e mostra o icone na bandeja. |
| `restaurar_da_bandeja` | 92-106 | `ui: &MainWindow, est: &mut EstadoApp` | Volta com a janela escondida na bandeja. |
| `fechar` | 109-112 | `ui: &MainWindow` | Fecha o aplicativo e encerra o loop da interface. |
| `executar` | 120-339 | none | Cria a janela principal, liga os callbacks e roda o loop da interface. |

### `menus.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 15-17 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `linha` | 26-36 | `rotulo: &str, habilitado: bool, acao: AcaoPendente` | Linha de menu simples, habilitada ou nao. |
| `linha_marcada` | 39-54 | `rotulo: &str, habilitado: bool, marcado: bool, acao: AcaoPendente` | Linha de menu marcavel, com a marca atual. |
| `separador` | 57-67 | none | Separador horizontal do menu. |
| `Montador.novo` | 71-76 | none | Comeca um menu vazio. |
| `Montador.empurrar` | 79-82 | `&mut self, par: (LinhaMenu, AcaoPendente)` | Acrescenta um par item e acao. |
| `montar_processo` | 86-161 | `est: &EstadoApp, pid: u32` | Menu da pagina Processos para a linha clicada. |
| `montar_detalhe` | 164-237 | `est: &EstadoApp, pid: u32` | Menu da pagina Detalhes para a linha clicada. |
| `abrir_menu_contexto` | 240-367 | `ui: &MainWindow, est: &mut EstadoApp, tipo: &str, id: i32, x: f32, y: f32` | Abre o menu de contexto da pagina pedida na posicao do clique direito. |
| `nome_do_pid` | 370-374 | `est: &EstadoApp, pid: u32` | Nome do processo escolhido, para textos de confirmacao. |

### `modelos_desempenho_cartoes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `temperatura_do_cartao` | 19-27 | `valor: Option<f64>` | Texto e nivel de cor da temperatura de um cartao. |
| `grafico_cpu` | 30-57 | `est: &EstadoApp` | Grafico de frequencia da CPU em GHz. |
| `grafico_gpu` | 60-87 | `est: &EstadoApp` | Grafico de clock da GPU em MHz. |
| `montar_graficos` | 90-96 | `est: &EstadoApp, id: usize` | Graficos de frequencia do cartao escolhido. |
| `definir_desempenho` | 99-198 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza os cartoes, os graficos e o painel lateral do cartao escolhido. |

### `modelos_desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 19-21 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `decimal` | 24-26 | `valor: f64, casas: usize` | Formata um número com casas decimais e vírgula em pt-BR. |
| `linha` | 29-34 | `rotulo: &str, valor: impl Into<String>` | Cria uma linha de rótulo e valor do painel de informações. |
| `arredondar` | 37-39 | `valor: f64` | Formata um número sem casas decimais, arredondando para inteiro. |
| `registrar_amostra` | 42-87 | `est: &mut EstadoApp` | Registra uma amostra nas series de 60 segundos dos graficos. |
| `caminho_grafico` | 90-112 | `serie: &VecDeque<f64>, maximo: f64` | Monta comandos de um grafico de linha de 60 pontos. |
| `tempo_atividade` | 115-133 | `inicio_unix: i64` | Formata o tempo desde o inicio do sistema, como a pagina Desempenho do C#. |
| `informacoes_cartao` | 136-281 | `est: &EstadoApp, id: usize` | Monta as linhas do painel lateral do cartão escolhido. |

### `modelos_listas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 16-18 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `contem` | 21-23 | `valor: &str, busca: &str` | Verdadeiro quando o valor contém a busca, ignorando maiúsculas e minúsculas. |
| `linha` | 26-31 | `rotulo: &str, valor: impl Into<String>` | Cria uma linha de rótulo e valor do painel de informações. |
| `definir_processos` | 34-97 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de processos e os totais do cabecalho. |
| `definir_detalhes` | 100-138 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de detalhes e o painel lateral do processo escolhido. |
| `definir_info_detalhe` | 141-203 | `ui: &MainWindow, est: &mut EstadoApp` | Monta as informacoes do painel lateral do processo selecionado. |
| `definir_historico` | 206-250 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza o historico de aplicativos filtrado pela busca. |
| `definir_inicializacao` | 253-286 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de aplicativos de inicializacao filtrada pela busca. |
| `definir_usuarios` | 289-341 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de sessoes de usuario com uso agregado dos processos. |
| `definir_servicos` | 344-386 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de servicos do Windows filtrada pela busca. |

### `modelos_selecao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `item_inicializacao_at` | 7-28 | `est: &EstadoApp, indice: i32` | Item de inicializacao na posicao da lista filtrada e ordenada exibida. |
| `servico_at` | 31-51 | `est: &EstadoApp, indice: i32` | Servico na posicao da lista filtrada e ordenada exibida. |
| `usuario_at` | 54-66 | `est: &EstadoApp, indice: i32` | Sessao na posicao da lista filtrada exibida, na mesma ordem da coleta. |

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
| `definir_temperaturas` | 86-191 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a pagina Temperaturas com as leituras unificadas. |

### `notas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar` | 15-25 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Registra o callback que abre a janela de notas de atualizacao. |
| `falhar` | 28-32 | `dados: &Dados, mensagem: &str` | Mostra o erro de carga e limpa a lista. |
| `abrir` | 35-56 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a janela e busca as releases quando nao ha pedido em andamento. |
| `modelo_das_notas` | 59-76 | `releases: &[InfoAtualizacao]` | Converte as releases recebidas no modelo exibido pela janela. |
| `receber` | 79-95 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de notas, se houver. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 16-18 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `aplicar_config_dados` | 21-32 | `dados: &Dados, config: &gt_core::configuracao::Configuracao` | Copia os valores da configuração para o modelo da página Configurações. |
| `iniciar` | 35-42 | `ui: &MainWindow, est: &EstadoApp` | Preenche os textos iniciais da pagina de configuracoes. |
| `ciclo` | 45-187 | `ui: &MainWindow, est: &mut EstadoApp` | Processa respostas, prazos e pedidos de coleta. |
| `receber_processos` | 190-207 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de processos na tela atual. |
| `receber_desempenho` | 210-222 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de desempenho e registra a amostra. |
| `receber_sensores` | 225-247 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sensores na tela atual. |
| `receber_pawnio` | 250-281 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica o resultado da instalacao do PawnIO e pede nova leitura. |
| `receber_historico` | 284-305 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de histórico SRUM. |
| `receber_inicializacao` | 308-317 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de inicialização. |
| `receber_servicos` | 320-330 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de serviços. |
| `receber_sessoes` | 333-343 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sessões na página Usuários. |
| `receber_detalhes` | 346-360 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de detalhes do processo escolhido. |
| `ao_buscar` | 363-373 | `ui: &MainWindow, est: &mut EstadoApp` | Reconstroi os modelos visiveis depois de mudar a busca. |

### `tema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `alto_contraste` | 109-143 | none | Monta a paleta de alto contraste com as cores atuais do Windows. |
| `cor` | 146-152 | `rgb: u32` | Converte RGB 0x00RRGGBB em cor do Slint. |
| `aplicar` | 155-196 | `ui: &MainWindow, escuro: bool, contraste: bool` | Aplica a paleta escolhida nas cores globais da interface. |
| `escuro_pela_configuracao` | 199-205 | `tema: &str` | Diz se o tema efetivo deve ser escuro, conforme configuracao e sistema. |
| `test.luminancia` | 212-222 | `rgb: u32` | Luminancia relativa de uma cor RGB. |
| `test.contraste` | 225-229 | `a: u32, b: u32` | Razao de contraste entre duas cores. |
| `test.temperaturas_tem_contraste_no_claro_e_no_escuro` | 233-247 | none | Temperaturas mantem contraste de leitura nos temas claro e escuro. |

### `trabalhadores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Trabalhador.novo` | 14-35 | `criar: C, mut processar: F` | Sobe a thread, cria o estado com `criar` e processa cada pedido em ordem. |
| `Trabalhador.pedir` | 38-40 | `&self, pedido: Req` | Envia um pedido; falso quando a thread ja terminou. |
| `Trabalhador.tentar_receber` | 43-45 | `&self` | Pega uma resposta pronta, se houver. |
<!-- agents-index:end -->
