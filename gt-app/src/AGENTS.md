# src

<!-- agents-index:begin -->
## Index

### `acoes_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `pedir_nova_amostra` | 21-23 | `est: &mut EstadoApp` | Pede uma amostra nova na proxima rodada, mesmo com a janela ativa. |
| `ver_detalhes` | 26-40 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Abre os detalhes do processo na pagina Detalhes, como o duplo clique. |
| `finalizar` | 43-77 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32, arvore: bool, perguntar: bool` | Finaliza pedindo confirmacao quando o C# pedia. |
| `finalizar_agora` | 80-85 | `est: &mut EstadoApp, pid: u32, arvore: bool` | Finaliza sem perguntar e pede uma amostra nova. |
| `eficiencia` | 88-112 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Alterna o modo de eficiencia, perguntando antes quando a config pede. |
| `eficiencia_agora` | 115-122 | `est: &mut EstadoApp, pid: u32` | Alterna o modo de eficiencia sem perguntar. |
| `prioridade` | 125-150 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32, classe: ClassePrioridade` | Define a prioridade, confirmando antes somente no tempo real. |
| `prioridade_agora` | 153-157 | `est: &mut EstadoApp, pid: u32, classe: ClassePrioridade` | Define a prioridade sem perguntar. |
| `despejo` | 160-182 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Cria o despejo de memoria e avisa onde ele foi salvo. |
| `iniciar_download` | 185-205 | `ui: &MainWindow, est: &mut EstadoApp` | Inicia o download da atualizacao ja confirmada. |
| `executar_acao` | 208-306 | `ui: &MainWindow, est: &mut EstadoApp, acao: AcaoPendente` | Executa a acao guardada de um menu, botao ou confirmacao. |
| `atualizar_botoes` | 309-337 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a habilitacao dos botoes de acao do cabecalho. |
| `acao_cabecalho` | 340-384 | `ui: &MainWindow, est: &mut EstadoApp, nome: &str` | Despacha o clique de um botao de acao do cabecalho pelo nome. |

### `acoes_sistema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `servico_controlar` | 14-46 | `ui: &MainWindow, est: &mut EstadoApp, exibicao: String, nome: String, acao: String` | Controla o servico, confirmando parar e reiniciar como no C#. |
| `servico_controlar_agora` | 49-66 | `ui: &MainWindow, est: &mut EstadoApp, nome: String, acao: String` | Controla o servico sem perguntar e pede a lista de novo. |
| `usuario_acao` | 69-112 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32, desconectar: bool` | Desconecta ou faz logoff da sessao, confirmando antes como no C#. |
| `usuario_confirmado` | 115-144 | `ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, usuario: String, desconectar: bool` | Desconecta ou faz logoff depois da confirmacao, com aviso de falha. |
| `inicializacao_alternar` | 147-166 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Alterna o item de inicializacao e pede a lista de novo. |

### `callbacks_dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_callbacks_dialogos` | 19-121 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks de dialogos, menu e acoes de cabecalho. |

### `callbacks.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_config` | 20-24 | `est: &mut EstadoApp` | Grava a configuração atual e registra a falha no diagnóstico. |
| `receber_atualizacao` | 27-133 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de atualização e o progresso do download. |
| `registrar_callbacks` | 136-392 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks do modelo global de dados. |

### `dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 16-18 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `processo_por_pid` | 21-23 | `est: &EstadoApp, pid: u32` | Processo da ultima amostra pelo PID, quando ainda existe. |
| `nome_processo` | 26-32 | `item: &ProcessoLeitura` | Nome exibido do processo, com o executavel de reserva. |
| `fechar_dialogo` | 35-38 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha a caixa de dialogo e limpa a acao guardada. |
| `abrir_confirmar` | 41-56 | `ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str, texto_confirmar: &str, pendente: AcaoPendente` | Abre uma confirmacao com Cancelar e o botao principal pedido. |
| `abrir_aviso` | 59-70 | `ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str` | Abre um aviso simples com botao OK. |
| `abrir_nova_tarefa` | 73-91 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a caixa Criar nova tarefa com o historico da configuracao. |
| `definir_caixas` | 94-103 | `dados: &Dados, caixas: Vec<(String, bool)>` | Troca as caixas marcaveis exibidas na caixa aberta. |
| `ler_caixas` | 106-114 | `dados: &Dados` | Le as caixas marcaveis atuais da interface. |
| `abrir_afinidade` | 117-142 | `ui: &MainWindow, est: &mut EstadoApp, pid: u32` | Abre a caixa de afinidade do processador do processo escolhido. |
| `abrir_colunas` | 145-167 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a selecao de colunas de GPU da pagina Processos. |
| `perguntar_pawnio` | 170-209 | `ui: &MainWindow, est: &mut EstadoApp` | Pergunta se deve instalar ou atualizar o driver PawnIO agora. |
| `confirmar_dialogo` | 212-229 | `ui: &MainWindow, est: &mut EstadoApp` | Executa o botao principal da caixa aberta, como o OK do C#. |
| `confirmar_nova_tarefa` | 232-253 | `ui: &MainWindow, est: &mut EstadoApp` | Executa a nova tarefa digitada e guarda o comando no historico. |
| `confirmar_afinidade` | 256-278 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a mascara de afinidade marcada, recusando mascara vazia. |
| `confirmar_colunas` | 281-290 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica as colunas de GPU marcadas na pagina Processos. |
| `caixa_clicada` | 293-308 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Alterna a caixa marcavel escondida atras de um clique. |
| `abrir_menu` | 311-336 | `ui: &MainWindow, est: &mut EstadoApp, x: f32, y: f32, itens: Vec<LinhaMenu>, acoes: Vec<AcaoPendente>` | Abre o menu de contexto na posicao pedida, sem sair da janela. |
| `fechar_menu` | 339-342 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha o menu de contexto e limpa as acoes guardadas. |
| `menu_item_clicado` | 345-354 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Executa o item clicado do menu de contexto. |

### `estado_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstadoPaginas.novo` | 234-360 | none | Sobe os trabalhadores e prepara os campos de controle. |
| `EstadoPaginas.reiniciar_prazos` | 363-370 | `&mut self, agora: Instant` | Reinicia os prazos das proximas coletas. |

### `estado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `indice_pagina` | 42-55 | `nome: &str` | Indice da pagina a partir do nome gravado na configuracao. |
| `novo` | 58-73 | `config: Configuracao, bandeja: Option<Bandeja>, idioma: Idioma` | Cria o estado com a pagina inicial e a bandeja ja preparada. |
| `test.nomes_das_paginas` | 81-92 | none | Os nomes gravados na configuracao viram os indices das paginas. |

### `idioma_app.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 11-13 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `registrar` | 16-22 | `ui: &MainWindow` | Registra o callback puro que traduz textos fixos do Slint. |
| `status_texto` | 25-68 | `idioma: Idioma, status: &StatusAtualizacao` | Texto do estado atual da atualizacao no idioma pedido. |
| `aplicar_status` | 71-73 | `dados: &Dados, idioma: Idioma, status: &StatusAtualizacao` | Atualiza a linha de status de atualizacao na tela. |
| `textos_bandeja` | 76-84 | `est: &EstadoApp` | Atualiza os textos do menu e da dica da bandeja. |
| `aplicar_textos_gerais` | 87-105 | `ui: &MainWindow, est: &EstadoApp` | Aplica o idioma efetivo e os textos fixos que o app controla. |
| `reaplicar_pagina` | 108-120 | `ui: &MainWindow, est: &mut EstadoApp` | Refaz os textos da pagina visivel depois de trocar o idioma. |
| `definir_idioma` | 123-134 | `ui: &MainWindow, est: &mut EstadoApp, preferencia: &str` | Salva a preferencia e aplica o novo idioma sem reiniciar. |
| `test.status_em_cada_idioma` | 143-169 | none | Status usa texto traduzido e valores formatados. |
| `test.chaves_da_interface_existem` | 173-198 | none | Toda chave usada nos arquivos .slint precisa existir no catalogo. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 53-84 | none | Abre a janela, liga os callbacks e executa o loop da interface. |
| `alca_da_janela` | 87-95 | `ui: &MainWindow` | Handle nativo da janela, para as chamadas do Windows. |
| `ocultar_para_bandeja` | 98-110 | `ui: &MainWindow, est: &mut EstadoApp` | Esconde a janela minimizada e mostra o icone na bandeja. |
| `restaurar_da_bandeja` | 113-127 | `ui: &MainWindow, est: &mut EstadoApp` | Volta com a janela escondida na bandeja. |
| `fechar` | 130-133 | `ui: &MainWindow` | Fecha o aplicativo e encerra o loop da interface. |
| `executar` | 141-370 | `config: Configuracao, idioma: gt_core::idioma::Idioma` | Cria a janela principal, liga os callbacks e roda o loop da interface. |

### `menus.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 16-18 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `linha` | 27-37 | `rotulo: &str, habilitado: bool, acao: AcaoPendente` | Linha de menu simples, habilitada ou nao. |
| `linha_marcada` | 40-55 | `rotulo: &str, habilitado: bool, marcado: bool, acao: AcaoPendente` | Linha de menu marcavel, com a marca atual. |
| `separador` | 58-68 | none | Separador horizontal do menu. |
| `Montador.novo` | 72-77 | none | Comeca um menu vazio. |
| `Montador.empurrar` | 80-83 | `&mut self, par: (LinhaMenu, AcaoPendente)` | Acrescenta um par item e acao. |
| `montar_processo` | 87-167 | `est: &EstadoApp, pid: u32` | Menu da pagina Processos para a linha clicada. |
| `montar_detalhe` | 170-248 | `est: &EstadoApp, pid: u32` | Menu da pagina Detalhes para a linha clicada. |
| `abrir_menu_contexto` | 251-379 | `ui: &MainWindow, est: &mut EstadoApp, tipo: &str, id: i32, x: f32, y: f32` | Abre o menu de contexto da pagina pedida na posicao do clique direito. |
| `nome_do_pid` | 382-386 | `est: &EstadoApp, pid: u32` | Nome do processo escolhido, para textos de confirmacao. |

### `modelos_comum.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 8-10 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `linha` | 13-18 | `rotulo: &str, valor: impl Into<String>` | Cria uma linha de rotulo e valor do painel de informacoes. |
| `contem` | 21-23 | `valor: &str, busca: &str` | Verdadeiro quando o valor contem a busca, ignorando maiusculas e minusculas. |

### `modelos_desempenho_cartoes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `temperatura_do_cartao` | 22-30 | `valor: Option<f64>` | Texto e nivel de cor da temperatura de um cartao. |
| `grafico_cpu` | 33-67 | `est: &EstadoApp` | Grafico de frequencia da CPU em GHz. |
| `grafico_gpu` | 70-98 | `est: &EstadoApp` | Grafico de clock da GPU em MHz. |
| `montar_graficos` | 101-107 | `est: &EstadoApp, id: usize` | Graficos de frequencia do cartao escolhido. |
| `definir_desempenho` | 110-249 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza os cartoes, os graficos e o painel lateral do cartao escolhido. |

### `modelos_desempenho_info.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tempo_atividade` | 13-31 | `inicio_unix: i64` | Formata o tempo desde o inicio do sistema, como a pagina Desempenho do C#. |
| `cache` | 33-39 | `kb: f64, idioma: Idioma` | Cache em KB no formato do idioma; zero vira travessao. |
| `linha_info` | 41-43 | `idioma: Idioma, chave: &str, valor: impl Into<String>` | Cria uma linha com rotulo traduzido e valor formatado. |
| `informacoes_cartao` | 45-220 | `est: &EstadoApp, id: usize` | Monta as linhas do painel lateral do cartao escolhido. |

### `modelos_desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `arredondar` | 13-15 | `valor: f64` | Formata um numero sem casas decimais, arredondando para inteiro. |
| `registrar_amostra` | 18-63 | `est: &mut EstadoApp` | Registra uma amostra nas series de 60 segundos dos graficos. |
| `caminho_grafico` | 66-88 | `serie: &VecDeque<f64>, maximo: f64` | Monta comandos de um grafico de linha de 60 pontos. |

### `modelos_listas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `definir_historico` | 18-73 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza o historico de aplicativos filtrado pela busca. |
| `definir_inicializacao` | 76-112 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de aplicativos de inicializacao filtrada pela busca. |
| `definir_usuarios` | 115-172 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de sessoes de usuario com uso agregado dos processos. |
| `definir_servicos` | 175-225 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de servicos do Windows filtrada pela busca. |

### `modelos_processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `definir_processos` | 13-84 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de processos e os totais do cabecalho. |
| `definir_detalhes` | 87-126 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de detalhes e o painel lateral do processo escolhido. |
| `definir_info_detalhe` | 129-279 | `ui: &MainWindow, est: &mut EstadoApp` | Monta as informacoes do painel lateral do processo selecionado. |

### `modelos_selecao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `item_inicializacao_at` | 7-28 | `est: &EstadoApp, indice: i32` | Item de inicializacao na posicao da lista filtrada e ordenada exibida. |
| `servico_at` | 31-51 | `est: &EstadoApp, indice: i32` | Servico na posicao da lista filtrada e ordenada exibida. |
| `usuario_at` | 54-66 | `est: &EstadoApp, indice: i32` | Sessao na posicao da lista filtrada exibida, na mesma ordem da coleta. |

### `modelos_temperaturas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `arredondar` | 13-15 | `valor: f64` | Formata um numero sem casas decimais, arredondando para inteiro. |
| `grupo_chave` | 18-27 | `grupo: GrupoSensor` | Chave do nome exibido do grupo de sensores. |
| `sensores_do_grupo` | 30-43 | `leitura: &'a SensoresLeitura, grupo: GrupoSensor` | Sensores da leitura que pertencem ao grupo pedido. |
| `valor_sensor` | 46-60 | `sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma` | Formata o valor atual do sensor com a unidade. |
| `fracao_barra` | 63-72 | `sensor: &LeituraSensor` | Fracao de preenchimento da barra de um sensor. |
| `minmax_sensor` | 75-84 | `sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma` | Monta o texto de minimo e maximo do sensor, quando medidos. |
| `definir_temperaturas` | 87-205 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a pagina Temperaturas com as leituras unificadas. |

### `notas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar` | 16-26 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Registra o callback que abre a janela de notas de atualizacao. |
| `falhar` | 29-33 | `dados: &Dados, mensagem: &str` | Mostra o erro de carga e limpa a lista. |
| `abrir` | 36-57 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a janela e busca as releases quando nao ha pedido em andamento. |
| `modelo_das_notas` | 60-77 | `releases: &[InfoAtualizacao], idioma: gt_core::idioma::Idioma` | Converte as releases recebidas no modelo exibido pela janela. |
| `receber` | 80-97 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de notas, se houver. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 17-19 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `aplicar_config_dados` | 22-34 | `dados: &Dados, config: &gt_core::configuracao::Configuracao` | Copia os valores da configuração para o modelo da página Configurações. |
| `iniciar` | 37-41 | `ui: &MainWindow, est: &EstadoApp` | Preenche os textos iniciais da pagina de configuracoes. |
| `ciclo` | 44-187 | `ui: &MainWindow, est: &mut EstadoApp` | Processa respostas, prazos e pedidos de coleta. |
| `receber_processos` | 190-207 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de processos na tela atual. |
| `receber_desempenho` | 210-222 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de desempenho e registra a amostra. |
| `receber_sensores` | 225-247 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sensores na tela atual. |
| `receber_pawnio` | 250-281 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica o resultado da instalacao do PawnIO e pede nova leitura. |
| `receber_historico` | 284-303 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de histórico SRUM. |
| `receber_inicializacao` | 306-315 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de inicialização. |
| `receber_servicos` | 318-328 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de serviços. |
| `receber_sessoes` | 331-341 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sessões na página Usuários. |
| `receber_detalhes` | 344-358 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de detalhes do processo escolhido. |
| `ao_buscar` | 361-371 | `ui: &MainWindow, est: &mut EstadoApp` | Reconstroi os modelos visiveis depois de mudar a busca. |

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

### `textos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `mapear` | 7-14 | `idioma: Idioma, valor: &str, pares: &[(&str, &str)]` | Traduz um valor conhecido; valor desconhecido passa direto. |
| `status_processo` | 17-26 | `idioma: Idioma, valor: &str` | Estado de um processo. |
| `prioridade` | 29-42 | `idioma: Idioma, valor: &str` | Prioridade de um processo ou rotulo do menu de contexto. |
| `status_servico` | 45-60 | `idioma: Idioma, valor: &str` | Estado de um servico do Windows. |
| `tipo_inicio` | 63-77 | `idioma: Idioma, valor: &str` | Tipo de inicio de um servico. |
| `conta` | 80-90 | `idioma: Idioma, valor: &str` | Conta de execucao de um servico. |
| `status_sessao` | 93-110 | `idioma: Idioma, valor: &str` | Estado de uma sessao do Windows. |
| `habilitado` | 113-122 | `idioma: Idioma, valor: &str` | Habilitado ou desabilitado, usado em inicializacao e virtualizacao. |
| `impacto_inicio` | 125-134 | `idioma: Idioma, valor: &str` | Impacto na inicializacao. |
| `assinatura` | 137-148 | `idioma: Idioma, valor: &str` | Estado da assinatura digital de um arquivo. |
| `tipo_disco` | 151-157 | `idioma: Idioma, valor: &str` | Tipo do disco; SSD, HDD e NVMe sao siglas e ficam iguais. |
| `usuario` | 160-170 | `idioma: Idioma, valor: &str` | Conta de usuario de um processo. |
| `grupo` | 173-181 | `idioma: Idioma, valor: &str` | Grupo de um processo; o prefixo de host de servico recebe traducao propria. |
| `nome_especial` | 184-190 | `idioma: Idioma, valor: &str` | Nome especial de processo gerado pelo proprio aplicativo. |
| `descricao_especial` | 193-202 | `idioma: Idioma, valor: &str` | Descricao especial de processo gerada pelo proprio aplicativo. |
| `detalhe_sensor` | 205-230 | `idioma: Idioma, texto: &str` | Traduz um detalhe de erro do driver PawnIO quando reconhecido. |
| `mensagem_sensor` | 233-253 | `idioma: Idioma, mensagem: &str` | Traduz a mensagem de falha do amostrador de sensores. |
| `processo_corresponde_busca` | 256-278 | `item: &ProcessoLeitura, busca: &str, idioma: Idioma` | Busca em processo considerando tambem o texto exibido ja traduzido. |
| `test.mapeia_status_e_prioridade` | 286-295 | none | Estado e prioridade conhecidos recebem traducao; outro valor passa direto. |
| `test.mapeia_servico_inicio_conta_e_sessao` | 299-312 | none | Servico, inicio, conta e sessao seguem o mesmo mapa. |
| `test.mapeia_usuario_grupo_e_especiais` | 316-331 | none | Usuario, grupo e nomes especiais do proprio app. |
| `test.mensagem_de_sensor` | 335-350 | none | Falha de hardware traduz o texto principal e o erro conhecido do PawnIO. |
| `test.busca_usa_texto_traduzido` | 354-366 | none | A busca encontra pelo texto traduzido, como Running em ingles. |

### `trabalhadores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Trabalhador.novo` | 14-35 | `criar: C, mut processar: F` | Sobe a thread, cria o estado com `criar` e processa cada pedido em ordem. |
| `Trabalhador.pedir` | 38-40 | `&self, pedido: Req` | Envia um pedido; falso quando a thread ja terminou. |
| `Trabalhador.tentar_receber` | 43-45 | `&self` | Pega uma resposta pronta, se houver. |
<!-- agents-index:end -->
