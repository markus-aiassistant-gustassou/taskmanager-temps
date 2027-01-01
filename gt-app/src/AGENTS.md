# src

<!-- agents-index:begin -->
## Index

### `acoes_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `iniciar_download` | 25-45 | `ui: &MainWindow, est: &mut EstadoApp` | Inicia o download da atualizacao ja confirmada. |
| `executar_acao` | 48-164 | `ui: &MainWindow, est: &mut EstadoApp, acao: AcaoPendente` | Executa a acao guardada de um menu, botao ou confirmacao. |
| `atualizar_botoes` | 167-195 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a habilitacao dos botoes de acao do cabecalho. |
| `acao_cabecalho` | 198-253 | `ui: &MainWindow, est: &mut EstadoApp, nome: &str` | Despacha o clique de um botao de acao do cabecalho pelo nome. |

### `acoes_processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `pedir_nova_amostra` | 17-19 | `est: &mut EstadoApp` | Pede uma amostra nova na proxima rodada, mesmo com a janela ativa. |
| `processo_atual` | 22-24 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Abre os detalhes do processo na pagina Detalhes, como o duplo clique. |
| `ver_detalhes` | 27-41 | `ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso` | Abre os detalhes da identidade escolhida. |
| `finalizar` | 44-84 | `ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso, arvore: bool, perguntar: bool` | Finaliza pedindo confirmacao quando o C# pedia. |
| `finalizar_agora` | 87-92 | `est: &mut EstadoApp, identidade: IdentidadeProcesso, arvore: bool` | Finaliza sem perguntar e pede uma amostra nova. |
| `eficiencia` | 95-119 | `ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso` | Alterna o modo de eficiencia, perguntando antes quando a config pede. |
| `eficiencia_agora` | 122-129 | `est: &mut EstadoApp, identidade: IdentidadeProcesso` | Alterna o modo de eficiencia sem perguntar. |
| `prioridade` | 132-157 | `ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso, classe: ClassePrioridade` | Define a prioridade, confirmando antes somente no tempo real. |
| `prioridade_agora` | 160-168 | `est: &mut EstadoApp, identidade: IdentidadeProcesso, classe: ClassePrioridade` | Define a prioridade sem perguntar. |
| `despejo` | 171-193 | `ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso` | Cria o despejo de memoria e avisa onde ele foi salvo. |

### `acoes_sistema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `servico_controlar` | 14-46 | `ui: &MainWindow, est: &mut EstadoApp, exibicao: String, nome: String, acao: String` | Controla o servico, confirmando parar e reiniciar como no C#. |
| `servico_controlar_agora` | 49-75 | `ui: &MainWindow, est: &mut EstadoApp, nome: String, acao: String` | Controla o servico sem perguntar e pede a lista de novo. |
| `usuario_acao` | 78-121 | `ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, desconectar: bool` | Desconecta ou faz logoff da sessao, confirmando antes como no C#. |
| `usuario_confirmado` | 124-166 | `ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, usuario: String, desconectar: bool` | Desconecta ou faz logoff depois da confirmacao, com aviso de falha. |
| `inicializacao_alternar` | 169-192 | `ui: &MainWindow, est: &mut EstadoApp, chave: &str` | Alterna o item de inicializacao e pede a lista de novo. |

### `callbacks_atualizacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_config` | 15-19 | `est: &mut EstadoApp` | Grava a configuração atual e registra a falha no diagnóstico. |
| `receber_atualizacao` | 22-136 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de atualização e o progresso do download. |

### `callbacks_dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_callbacks_dialogos` | 19-120 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks de dialogos, menu e acoes de cabecalho. |
| `montar_filtro_arquivos` | 123-125 | `todos: &str, programas: &str` | Monta os pares descricao e padrao exigidos por `GetOpenFileNameW`. |
| `test.filtro_tem_pares_de_descricao_e_padrao` | 133-139 | none | O filtro precisa alternar descricao e padrao, terminando com zero duplo. |

### `callbacks.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_callbacks` | 18-310 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks do modelo global de dados. |

### `dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 17-19 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `nome_processo` | 22-28 | `item: &ProcessoLeitura` | Nome exibido do processo, com o executavel de reserva. |
| `fechar_dialogo` | 31-34 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha a caixa de dialogo e limpa a acao guardada. |
| `abrir_confirmar` | 37-52 | `ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str, texto_confirmar: &str, pendente: AcaoPendente` | Abre uma confirmacao com Cancelar e o botao principal pedido. |
| `abrir_aviso` | 55-66 | `ui: &MainWindow, est: &mut EstadoApp, titulo: &str, mensagem: &str` | Abre um aviso simples com botao OK. |
| `abrir_nova_tarefa` | 69-87 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a caixa Criar nova tarefa com o historico da configuracao. |
| `definir_caixas` | 90-99 | `dados: &Dados, caixas: Vec<(String, bool)>` | Troca as caixas marcaveis exibidas na caixa aberta. |
| `ler_caixas` | 102-110 | `dados: &Dados` | Le as caixas marcaveis atuais da interface. |
| `abrir_afinidade` | 113-138 | `ui: &MainWindow, est: &mut EstadoApp, identidade: IdentidadeProcesso` | Abre a caixa de afinidade do processador do processo escolhido. |
| `abrir_colunas` | 141-163 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a selecao de colunas de GPU da pagina Processos. |
| `perguntar_pawnio` | 166-205 | `ui: &MainWindow, est: &mut EstadoApp` | Pergunta se deve instalar ou atualizar o driver PawnIO agora. |
| `confirmar_dialogo` | 208-225 | `ui: &MainWindow, est: &mut EstadoApp` | Executa o botao principal da caixa aberta, como o OK do C#. |
| `confirmar_nova_tarefa` | 228-249 | `ui: &MainWindow, est: &mut EstadoApp` | Executa a nova tarefa digitada e guarda o comando no historico. |
| `confirmar_afinidade` | 252-277 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a mascara de afinidade marcada, recusando mascara vazia. |
| `confirmar_colunas` | 280-289 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica as colunas de GPU marcadas na pagina Processos. |
| `caixa_clicada` | 292-307 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Alterna a caixa marcavel escondida atras de um clique. |
| `abrir_menu` | 310-338 | `ui: &MainWindow, est: &mut EstadoApp, x: f32, y: f32, itens: Vec<LinhaMenu>, acoes: Vec<AcaoPendente>` | Abre o menu de contexto na posicao pedida, sem sair da janela. |
| `fechar_menu` | 341-344 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha o menu de contexto e limpa as acoes guardadas. |
| `menu_item_clicado` | 347-356 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Executa o item clicado do menu de contexto. |

### `estado_paginas_novo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstadoPaginas.novo` | 26-174 | none | Sobe os trabalhadores e prepara os campos de controle. |
| `EstadoPaginas.reiniciar_prazos` | 177-184 | `&mut self, agora: Instant` | Reinicia os prazos das proximas coletas. |
| `EstadoPaginas.encerrar` | 187-193 | `&mut self` | Pede ao trabalhador de processos que encerre a rede e aguarda um pouco. |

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
| `aplicar_textos_gerais` | 87-107 | `ui: &MainWindow, est: &EstadoApp` | Aplica o idioma efetivo e os textos fixos que o app controla. |
| `reaplicar_pagina` | 110-122 | `ui: &MainWindow, est: &mut EstadoApp` | Refaz os textos da pagina visivel depois de trocar o idioma. |
| `definir_idioma` | 125-142 | `ui: &MainWindow, est: &mut EstadoApp, preferencia: &str` | Salva a preferencia e aplica o novo idioma sem reiniciar. |
| `test.status_em_cada_idioma` | 151-177 | none | Status usa texto traduzido e valores formatados. |
| `test.chaves_da_interface_existem` | 181-206 | none | Toda chave usada nos arquivos .slint precisa existir no catalogo. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 58-97 | none | Abre a janela, liga os callbacks e executa o loop da interface. |
| `alca_da_janela` | 100-108 | `ui: &MainWindow` | Handle nativo da janela, para as chamadas do Windows. |
| `ocultar_para_bandeja` | 111-132 | `ui: &MainWindow, est: &mut EstadoApp` | Esconde a janela minimizada e mostra o icone na bandeja. |
| `restaurar_da_bandeja` | 135-149 | `ui: &MainWindow, est: &mut EstadoApp` | Volta com a janela escondida na bandeja. |
| `fechar` | 152-155 | `ui: &MainWindow` | Fecha o aplicativo e encerra o loop da interface. |
| `executar` | 163-400 | `config: Configuracao, idioma: gt_core::idioma::Idioma` | Cria a janela principal, liga os callbacks e roda o loop da interface. |

### `menus_processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `montar_processo` | 13-94 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Menu da pagina Processos para a linha clicada. |
| `montar_detalhe` | 97-176 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Menu da pagina Detalhes para a linha clicada. |

### `menus.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 18-20 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `linha` | 29-39 | `rotulo: &str, habilitado: bool, acao: AcaoPendente` | Linha de menu simples, habilitada ou nao. |
| `linha_marcada` | 42-57 | `rotulo: &str, habilitado: bool, marcado: bool, acao: AcaoPendente` | Linha de menu marcavel, com a marca atual. |
| `separador` | 60-70 | none | Separador horizontal do menu. |
| `Montador.novo` | 74-79 | none | Comeca um menu vazio. |
| `Montador.empurrar` | 82-85 | `&mut self, par: (LinhaMenu, AcaoPendente)` | Acrescenta um par item e acao. |
| `abrir_menu_contexto` | 89-234 | `ui: &MainWindow, est: &mut EstadoApp, tipo: &str, id: i32, x: f32, y: f32` | Abre o menu de contexto da pagina pedida na posicao do clique direito. |
| `nome_do_pid` | 237-241 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Nome do processo escolhido, para textos de confirmacao. |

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
| `definir_desempenho` | 110-276 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza os cartoes, os graficos e o painel lateral do cartao escolhido. |

### `modelos_desempenho_info.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tempo_atividade` | 13-31 | `inicio_unix: i64` | Formata o tempo desde o inicio do sistema, como a pagina Desempenho do C#. |
| `cache` | 33-39 | `kb: f64, idioma: Idioma` | Cache em KB no formato do idioma; zero vira travessao. |
| `memoria_opcional` | 42-47 | `valor: Option<i64>, idioma: Idioma` | Memoria opcional formatada, ou indicador de leitura indisponivel. |
| `linha_info` | 50-52 | `idioma: Idioma, chave: &str, valor: impl Into<String>` | Cria uma linha com rotulo traduzido e valor formatado. |
| `informacoes_cartao` | 54-232 | `est: &EstadoApp, id: usize` | Monta as linhas do painel lateral do cartao escolhido. |

### `modelos_desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `arredondar` | 13-15 | `valor: f64` | Formata um numero sem casas decimais, arredondando para inteiro. |
| `registrar_amostra` | 18-57 | `est: &mut EstadoApp` | Registra uma amostra nas series de 60 segundos dos graficos. |
| `caminho_grafico` | 60-75 | `serie: &VecDeque<AmostraFrequencia>, agora: f64, intervalo: f64, maximo: f64` | Monta o traco de um cartao usando o instante real de cada amostra. |
| `test.caminho_respeita_instantes_das_amostras` | 85-96 | none | Amostras separadas por mais de um intervalo nao viram linha continua. |

### `modelos_listas_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `item` | 9-21 | `nome: &str, exibicao: &str, tipo: TipoAplicativoHistorico` | Item sintetico com nome curto e nome de exibicao. |
| `filtro_por_tipo_respeita_a_opcao` | 25-34 | none | Opcao desligada deixa so pacotes; ligada inclui programas e servicos. |
| `busca_olha_nome_e_exibicao` | 38-43 | none | A busca considera o nome curto e o nome de exibicao. |

### `modelos_listas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `historico_visivel` | 19-26 | `item: &ItemHistoricoAplicativo, mostrar_todos: bool, busca: &str` | Verdadeiro quando o historico aparece com o filtro e a busca atuais. |
| `definir_historico` | 29-89 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza o historico de aplicativos filtrado pela busca. |
| `definir_inicializacao` | 92-124 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de aplicativos de inicializacao filtrada pela busca. |
| `definir_usuarios` | 127-185 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de sessoes de usuario com uso agregado dos processos. |
| `definir_servicos` | 188-231 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de servicos do Windows filtrada pela busca. |

### `modelos_processos_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `item_visivel_nao_muda_rolagem` | 7-9 | none | Item ja visivel nao muda a rolagem. |
| `item_acima_sobe_ate_o_topo` | 13-15 | none | Item acima do topo visivel encosta no topo. |
| `item_abaixo_desce_o_necessario` | 19-22 | none | Item abaixo da base visivel desce apenas o necessario. |
| `rolagem_nunca_fica_negativa` | 26-28 | none | Lista curta nao produz rolagem negativa. |

### `modelos_processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `rolagem_para_manter_visivel` | 15-26 | `indice: usize, rolagem: f32, altura_lista: f32` | Calcula a rolagem que mantem o item escolhido dentro da janela visivel. |
| `seguir_selecao` | 29-50 | `ui: &MainWindow, est: &EstadoApp, indice: usize, detalhes: bool` | Mantem o item selecionado visivel na lista quando a opcao esta ligada. |
| `definir_processos` | 53-134 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de processos e os totais do cabecalho. |
| `definir_detalhes` | 137-196 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de detalhes e o painel lateral do processo escolhido. |
| `definir_info_detalhe` | 199-371 | `ui: &MainWindow, est: &mut EstadoApp` | Monta as informacoes do painel lateral do processo selecionado. |

### `modelos_selecao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `inicializacao_visivel` | 12-23 | `item: &ItemInicializacao, busca: &str, idioma: Idioma` | Verdadeiro quando o item de inicializacao aparece com a busca e o idioma atuais. |
| `servico_visivel` | 26-36 | `item: &ItemServico, busca: &str, idioma: Idioma` | Verdadeiro quando o servico aparece com a busca e o idioma atuais. |
| `usuario_visivel` | 39-47 | `sessao: &SessaoUsuario, busca: &str, idioma: Idioma` | Verdadeiro quando a sessao aparece com a busca e o idioma atuais. |
| `inicializacoes_exibidas` | 50-59 | `est: &EstadoApp` | Lista de inicializacao filtrada e ordenada como e exibida. |
| `servicos_exibidos` | 62-71 | `est: &EstadoApp` | Lista de servicos filtrada e ordenada como e exibida. |
| `usuarios_exibidos` | 74-80 | `est: &EstadoApp` | Lista de sessoes filtrada como e exibida. |
| `item_inicializacao_at` | 83-93 | `est: &EstadoApp, indice: i32` | Item de inicializacao na posicao da lista filtrada e ordenada exibida. |
| `servico_at` | 96-103 | `est: &EstadoApp, indice: i32` | Servico na posicao da lista filtrada e ordenada exibida. |
| `usuario_at` | 106-113 | `est: &EstadoApp, indice: i32` | Sessao na posicao da lista filtrada exibida, na mesma ordem da coleta. |
| `indice_inicializacao` | 116-121 | `est: &EstadoApp, chave: &str` | Indice exibido do item de inicializacao com a chave informada. |
| `indice_servico` | 124-129 | `est: &EstadoApp, nome: &str` | Indice exibido do servico com o nome interno informado. |
| `indice_usuario` | 132-137 | `est: &EstadoApp, sessao_id: u32` | Indice exibido da sessao com o identificador informado. |
| `item_inicializacao_selecionado` | 140-143 | `est: &EstadoApp` | Item de inicializacao escolhido pela chave estavel. |
| `item_inicializacao_por_chave` | 146-155 | `est: &EstadoApp, chave: &str` | Item de inicializacao pela chave estavel. |
| `servico_selecionado` | 158-161 | `est: &EstadoApp` | Servico escolhido pelo nome interno estavel. |
| `servico_por_nome` | 164-170 | `est: &EstadoApp, nome: &str` | Servico pelo nome interno estavel. |
| `usuario_selecionado` | 173-176 | `est: &EstadoApp` | Sessao escolhida pelo identificador estavel. |
| `usuario_por_id` | 179-185 | `est: &EstadoApp, id: u32` | Sessao pelo identificador estavel. |
| `processo_por_identidade` | 188-198 | `est: &EstadoApp, identidade: Option<IdentidadeProcesso>` | Processo da amostra atual que ainda pertence a identidade escolhida. |
| `identidade_por_pid` | 201-207 | `est: &EstadoApp, pid: u32` | Identidade atual de um PID na ultima amostra, para acoes de interface. |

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

### `paginas_respostas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `limpar_pendencias_mortas` | 18-60 | `est: &mut EstadoApp` | Limpa pendencias de trabalhadores que encerraram por erro. |
| `receber_processos` | 63-82 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de processos na tela atual. |
| `receber_desempenho` | 85-97 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de desempenho e registra a amostra. |
| `receber_sensores` | 100-122 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sensores na tela atual. |
| `receber_pawnio` | 125-156 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica o resultado da instalacao do PawnIO e pede nova leitura. |
| `receber_historico` | 159-178 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de histórico SRUM. |
| `receber_inicializacao` | 181-199 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de inicialização. |
| `receber_servicos` | 202-221 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de serviços. |
| `receber_sessoes` | 224-243 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sessões na página Usuários. |
| `receber_detalhes` | 246-263 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de detalhes do processo escolhido. |
| `ao_buscar` | 266-276 | `ui: &MainWindow, est: &mut EstadoApp` | Reconstroi os modelos visiveis depois de mudar a busca. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 20-22 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `aplicar_config_dados` | 25-37 | `dados: &Dados, config: &gt_core::configuracao::Configuracao` | Copia os valores da configuração para o modelo da página Configurações. |
| `precarregar_abas` | 40-83 | `est: &mut EstadoApp, agora: Instant, intervalo: Duration` | Dispara uma primeira leitura de todas as fontes em segundo plano. |
| `iniciar` | 86-90 | `ui: &MainWindow, est: &EstadoApp` | Preenche os textos iniciais da pagina de configuracoes. |
| `ciclo` | 93-271 | `ui: &MainWindow, est: &mut EstadoApp` | Processa respostas, prazos e pedidos de coleta. |

### `tema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `alto_contraste` | 112-147 | none | Monta a paleta de alto contraste com as cores atuais do Windows. |
| `cor` | 150-156 | `rgb: u32` | Converte RGB 0x00RRGGBB em cor do Slint. |
| `aplicar` | 159-201 | `ui: &MainWindow, escuro: bool, contraste: bool` | Aplica a paleta escolhida nas cores globais da interface. |
| `escuro_pela_configuracao` | 204-210 | `tema: &str` | Diz se o tema efetivo deve ser escuro, conforme configuracao e sistema. |
| `test.luminancia` | 217-227 | `rgb: u32` | Luminancia relativa de uma cor RGB. |
| `test.contraste` | 230-234 | `a: u32, b: u32` | Razao de contraste entre duas cores. |
| `test.temperaturas_tem_contraste_no_claro_e_no_escuro` | 238-252 | none | Temperaturas mantem contraste de leitura nos temas claro e escuro. |
| `test.texto_selecionado_tem_contraste` | 256-266 | none | Texto sobre selecao e hover mantem contraste de leitura nos dois temas. |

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
| `Trabalhador.novo` | 17-50 | `criar: C, mut processar: F` | Sobe a thread, cria o estado com `criar` e processa cada pedido em ordem. |
| `Trabalhador.novo.AvisoFim.drop` | 32-34 | `&mut self` | Registra que a thread nao esta mais ativa. |
| `Trabalhador.pedir` | 53-55 | `&self, pedido: Req` | Envia um pedido; falso quando a thread ja terminou. |
| `Trabalhador.tentar_receber` | 58-60 | `&self` | Pega uma resposta pronta, se houver. |
| `Trabalhador.vivo` | 63-65 | `&self` | Verdadeiro enquanto a thread do trabalhador continua ativa. |
<!-- agents-index:end -->
