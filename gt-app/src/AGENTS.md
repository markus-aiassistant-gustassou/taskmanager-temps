# src

<!-- agents-index:begin -->
## Index

### `abertura.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `decidir` | 19-33 | `elevado: bool, preferencia: bool, disponivel: bool, tarefa_confere: bool` | Decide a abertura a partir da elevacao, da preferencia, da pasta e da tarefa. |
| `veio_da_tarefa` | 36-40 | none | Verdadeiro quando a janela foi aberta pela tarefa agendada. |
| `limpar_se_pedido` | 43-52 | none | Atende o modo oculto chamado pelo desinstalador, sem abrir janela. |
| `executar_limpeza` | 55-87 | none | Remove a tarefa agendada e a substituicao do Gerenciador de Tarefas quando sao nossas. |
| `preparar` | 90-144 | `config: &Configuracao, idioma: Idioma` | Prepara a abertura: tarefa agendada, criacao da tarefa ou pedido de permissao. |
| `pedir_permissao` | 147-155 | `idioma: Idioma` | Pede ao Windows para reabrir o aplicativo como administrador. |
| `test.elevado_abre_janela` | 163-168 | none | Processo ja elevado abre a janela direto, mesmo com tarefa configurada. |
| `test.nao_elevado_usa_tarefa_quando_tudo_confere` | 172-177 | none | Sem elevacao, com preferencia ligada e tarefa conferindo, a tarefa e iniciada. |
| `test.sem_tarefa_ou_desligado_pede_permissao` | 181-194 | none | Preferencia desligada, pasta portatil ou tarefa ausente pedem permissao. |

### `acoes_paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `iniciar_download` | 24-45 | `ui: &MainWindow, est: &mut EstadoApp` | Inicia o download da atualizacao ja confirmada. |
| `executar_acao` | 48-175 | `ui: &MainWindow, est: &mut EstadoApp, acao: AcaoPendente` | Executa a acao guardada de um menu, botao ou confirmacao. |
| `atualizar_botoes` | 178-258 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a habilitacao dos botoes de acao do cabecalho. |
| `acao_cabecalho` | 261-316 | `ui: &MainWindow, est: &mut EstadoApp, nome: &str` | Despacha o clique de um botao de acao do cabecalho pelo nome. |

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
| `servico_controlar` | 14-49 | `ui: &MainWindow, est: &mut EstadoApp, exibicao: String, nome: String, acao: String` | Controla o servico, confirmando parar e reiniciar como no C#. |
| `despachar_controle_servico` | 52-62 | `est: &mut EstadoApp, nome: String, acao: String` | Despacha o controle do servico ao trabalhador, sem esperar a resposta. |
| `servico_controlar_agora` | 65-74 | `ui: &MainWindow, est: &mut EstadoApp, nome: String, acao: String` | Controla o servico sem perguntar; a resposta chega pelo ciclo da pagina. |
| `aplicar_resposta_controle` | 77-92 | `est: &mut EstadoApp, sucesso: bool` | Aplica a resposta do controle: limpa a pendencia e recarrega a lista no sucesso. |
| `usuario_acao` | 95-138 | `ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, desconectar: bool` | Desconecta ou faz logoff da sessao, confirmando antes como no C#. |
| `usuario_confirmado` | 141-183 | `ui: &MainWindow, est: &mut EstadoApp, sessao_id: u32, usuario: String, desconectar: bool` | Desconecta ou faz logoff depois da confirmacao, com aviso de falha. |
| `inicializacao_alternar` | 186-209 | `ui: &MainWindow, est: &mut EstadoApp, chave: &str` | Alterna o item de inicializacao e pede a lista de novo. |
| `test.despacha_controle_sem_esperar_resposta` | 222-258 | none | Despacho marca pendente, envia ao trabalhador e evita pedido duplicado. |
| `test.resposta_do_controle_limpa_pendente_e_recarrega_lista` | 262-281 | none | A resposta de sucesso limpa a pendencia e pede a lista de servicos de novo. |
| `test.resposta_de_falha_limpa_pendente_sem_recarregar` | 285-294 | none | A resposta de falha limpa a pendencia sem pedir a lista. |

### `alerta_temperatura.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `AlertaTemperatura.avaliar` | 15-35 | `&mut self, limite: Option<i32>, valor: Option<f64>` | Avalia a leitura e diz se deve avisar agora. |
| `AlertaTemperatura.rearmar` | 38-40 | `&mut self` | Permite um novo aviso no próximo cruzamento do limite. |
| `mensagem` | 44-52 | `idioma: Idioma, sensor: &str, valor: f64, limite: i32` | Corpo do aviso da bandeja com sensor, valor e limite. |
| `test.cruza_o_limite_e_avisa_uma_vez` | 61-67 | none | Cruzar o limite avisa uma vez e seguir quente nao repete. |
| `test.rearma_so_abaixo_da_histerese` | 71-77 | none | Rearma somente quando esfria 5 graus abaixo do limite. |
| `test.desligado_e_sem_leitura_nao_avisa` | 81-90 | none | Desligado ou sem leitura nunca avisa. |
| `test.rearma_ao_mudar_limite` | 94-101 | none | Mudar o limite rearma o alerta para o novo valor. |
| `test.rearmar_manual_permite_novo_aviso` | 105-111 | none | Rearmar manualmente permite avisar de novo sem esperar esfriar. |
| `test.mensagem_traz_sensor_valor_e_limite` | 115-120 | none | Mensagem traz sensor, valor arredondado e limite. |

### `callbacks_atualizacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_config` | 16-20 | `est: &mut EstadoApp` | Grava a configuração atual e registra a falha no diagnóstico. |
| `aviso_deve_aparecer` | 23-32 | `disponivel: bool, baixando: bool, versao: Option<&str>, dispensada: &str` | Diz se o banner de atualizacao deve aparecer. |
| `efeito_falha_verificacao` | 35-47 | `manual: bool, disponivel_anterior: bool, status_anterior: &StatusAtualizacao, erro: ErroAtualizacao` | Decide o status e a disponibilidade quando a verificacao falha. |
| `iniciar_verificacao` | 50-72 | `ui: &MainWindow, est: &mut EstadoApp, manual: bool` | Pede uma verificacao no trabalhador, manual pelo botao ou automatica na abertura. |
| `acao_verificacao` | 86-102 | `pendente: bool, baixando: bool, manual: bool` | Decide a acao de um pedido de verificacao conforme o estado atual. |
| `simular_atualizacao_disponivel` | 105-125 | `ui: &MainWindow, est: &mut EstadoApp, versao: &str` | Preenche o estado de atualizacao com uma versao simulada para capturas diagnosticas. |
| `receber_atualizacao` | 128-238 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de atualização e o progresso do download. |
| `estado_verificacao` | 241-267 | `verificacao: &ResultadoVerificacao, instalado: bool` | Decide o status e a disponibilidade do botao a partir da verificacao e do modo da copia. |
| `test.verificacao_com_nova_versao` | 274-286 | none | Resultado sintetico com versao nova disponivel. |
| `test.portatil_nao_oferece_instalacao` | 290-302 | none | A copia portatil recebe o status de portatil e nao ganha botao de instalar. |
| `test.instalada_oferece_instalacao` | 306-316 | none | A copia instalada pode oferecer o botao quando ha versao nova. |
| `test.banner_obedece_disponibilidade_download_e_dispensa` | 320-327 | none | O banner aparece para versao nova, mas nao durante o download nem para versao dispensada. |
| `test.falha_da_verificacao_preserva_aviso_e_respeita_modo` | 331-344 | none | Falha manual mostra erro sem apagar a atualizacao conhecida; automatica fica silenciosa. |
| `test.manual_durante_verificacao_automatica_promove_pedido` | 348-373 | none | Clicar em verificar durante a consulta automatica promove o pedido para manual. |

### `callbacks_dialogos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_callbacks_dialogos` | 19-120 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks de dialogos, menu e acoes de cabecalho. |
| `montar_filtro_arquivos` | 123-125 | `todos: &str, programas: &str` | Monta os pares descricao e padrao exigidos por `GetOpenFileNameW`. |
| `test.filtro_tem_pares_de_descricao_e_padrao` | 133-139 | none | O filtro precisa alternar descricao e padrao, terminando com zero duplo. |

### `callbacks_lista.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `direcao_padrao` | 14-19 | `coluna: &str` | Direção inicial das colunas numéricas; as demais começam crescentes. |
| `publicar_ordens` | 22-36 | `dados: &Dados, est: &EstadoApp` | Publica no modelo as colunas ativas e as direções de cada lista, para as setas. |
| `aplicar_ordem` | 39-69 | `ui: &MainWindow, est: &mut EstadoApp, pagina: &str, coluna: &str` | Alterna a ordenação da página pedida e reconstrói a lista na tela. |
| `altura_lista` | 72-76 | `ui: &MainWindow` | Altura visível aproximada de uma lista, para rolar até o item escolhido. |
| `rolar_para` | 79-110 | `ui: &MainWindow, est: &EstadoApp, indice: usize` | Rola a lista da página atual até deixar o índice escolhido visível. |
| `mover_processo` | 113-159 | `ui: &MainWindow, est: &mut EstadoApp, descer: bool, detalhes: bool` | Move a seleção de processo para o próximo ou o anterior da lista exibida. |
| `mover_indice` | 162-253 | `ui: &MainWindow, est: &mut EstadoApp, descer: bool` | Move a seleção das páginas baseadas em índice ou chave estável. |
| `copiar_selecionado` | 256-294 | `ui: &MainWindow, est: &mut EstadoApp` | Copia o item selecionado da página atual para a área de transferência. |
| `tratar_tecla` | 297-340 | `ui: &MainWindow, est: &mut EstadoApp, acao: &str` | Trata uma tecla de lista vinda da interface: subir, descer, abrir, finalizar ou copiar. |
| `registrar` | 343-400 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga ordenação pelo cabeçalho, teclado das listas, clique no histórico e redimensionamento das colunas. |

### `callbacks.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_callbacks` | 17-349 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Liga os callbacks do modelo global de dados. |

### `colunas_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `chave_usa_pagina_e_coluna` | 6-9 | none | Chave de coluna junta pagina e coluna com ponto. |
| `largura_positiva_arredonda_e_guarda` | 13-17 | none | Largura positiva e arredondada e guardada na chave da coluna. |
| `largura_e_limitada_ao_minimo_e_ao_maximo` | 21-33 | none | Larguras fora da faixa sao limitadas ao minimo e ao maximo. |
| `zero_ou_negativo_remove_a_personalizacao` | 37-46 | none | Zero ou valor negativo remove a personalizacao; remover de novo nao muda nada. |
| `largura_igual_nao_muda` | 50-54 | none | Repetir a mesma largura nao conta como mudanca. |
| `largura_invalida_e_ignorada` | 58-68 | none | Valores nao finitos sao ignorados sem tocar na configuracao. |

### `colunas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `chave_coluna` | 19-21 | `pagina: &str, coluna: &str` | Chave da largura de uma coluna no mapa de configuracao. |
| `registrar_largura` | 24-41 | `config: &mut Configuracao, pagina: &str, coluna: &str, largura: f32` | Atualiza a largura personalizada de uma coluna e diz se a configuracao mudou. |
| `aplicar_larguras` | 44-91 | `dados: &Dados, config: &Configuracao` | Copia as larguras guardadas para o modelo da interface. |
| `registrar` | 94-104 | `dados: &Dados, estado: &Rc<RefCell<EstadoApp>>` | Liga o callback de redimensionamento das colunas. |

### `config_avancada.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 17-19 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `estado_substituicao` | 22-66 | `idioma: Idioma, exe: Option<&Path>` | Estado, rotulo do botao e disponibilidade da substituicao do Gerenciador de Tarefas. |
| `estado_abertura` | 69-112 | `idioma: Idioma, exe: Option<&Path>, preferencia: bool` | Estado, rotulo do botao e disponibilidade da abertura sem pedido de administrador. |
| `atualizar` | 115-128 | `ui: &MainWindow, est: &EstadoApp` | Atualiza os dois cartoes da secao Configuracoes avancadas. |
| `registrar` | 131-204 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Registra os callbacks dos botoes da secao Configuracoes avancadas. |

### `copiar.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `acrescentar` | 14-18 | `linhas: &mut Vec<String>, rotulo: &str, valor: &str` | Acrescenta uma linha rotulo e valor quando o valor não está vazio. |
| `texto_processo` | 21-37 | `item: &ProcessoLeitura, idioma: Idioma` | Texto copiado de um processo, com nome, PID, caminho quando há e usuário. |
| `texto_historico` | 40-64 | `item: &ItemHistoricoAplicativo, idioma: Idioma` | Texto copiado de um aplicativo do histórico. |
| `texto_inicializacao` | 67-86 | `item: &ItemInicializacao, idioma: Idioma` | Texto copiado de um aplicativo de inicialização. |
| `texto_servico` | 89-122 | `item: &ItemServico, idioma: Idioma` | Texto copiado de um serviço do Windows. |
| `texto_usuario` | 125-138 | `sessao: &SessaoUsuario, idioma: Idioma` | Texto copiado de uma sessão de usuário. |
| `definir_estado_copia` | 141-157 | `dados: &Dados, pagina: usize, idioma: Idioma, copiou: bool` | Grava na linha de estado da página o resultado da cópia pedida. |
| `test.processo_teste` | 166-174 | none | Processo de teste com nome, PID, caminho e usuário preenchidos. |
| `test.texto_processo_contem_dados_principais` | 178-184 | none | Texto copiado do processo traz nome, PID, caminho e usuário. |
| `test.texto_processo_omite_caminho_vazio` | 188-194 | none | Processo sem caminho copiado omite a linha do caminho. |

### `diagnostico_interface.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `preparar_janela` | 13-32 | `ui: &MainWindow` | Abre a pagina e a barra laterais pedidas pelas variaveis de captura. |
| `iniciar_atualizacao` | 35-44 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Usa a versao simulada da captura ou dispara a consulta automatica de atualizacao. |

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
| `perguntar_pawnio` | 166-208 | `ui: &MainWindow, est: &mut EstadoApp` | Pergunta se deve instalar ou atualizar o driver PawnIO agora. |
| `confirmar_dialogo` | 211-228 | `ui: &MainWindow, est: &mut EstadoApp` | Executa o botao principal da caixa aberta, como o OK do C#. |
| `confirmar_nova_tarefa` | 231-252 | `ui: &MainWindow, est: &mut EstadoApp` | Executa a nova tarefa digitada e guarda o comando no historico. |
| `confirmar_afinidade` | 255-280 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a mascara de afinidade marcada, recusando mascara vazia. |
| `confirmar_colunas` | 283-293 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica as colunas de GPU marcadas na pagina Processos. |
| `caixa_clicada` | 296-311 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Alterna a caixa marcavel escondida atras de um clique. |
| `abrir_menu` | 314-342 | `ui: &MainWindow, est: &mut EstadoApp, x: f32, y: f32, itens: Vec<LinhaMenu>, acoes: Vec<AcaoPendente>` | Abre o menu de contexto na posicao pedida, sem sair da janela. |
| `fechar_menu` | 345-348 | `ui: &MainWindow, est: &mut EstadoApp` | Fecha o menu de contexto e limpa as acoes guardadas. |
| `menu_item_clicado` | 351-360 | `ui: &MainWindow, est: &mut EstadoApp, indice: i32` | Executa o item clicado do menu de contexto. |

### `dica_bandeja.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 10-23 | `nome_app: &str, cpu_percentual: Option<f64>, sensor: Option<(&str, f64)>` | Texto da dica: nome do programa e, quando ha leitura, CPU e sensor mais quente. |
| `texto_do_estado` | 26-46 | `est: &EstadoApp` | Texto da dica a partir das ultimas leituras guardadas no estado. |
| `test.estado_vazio` | 57-59 | none | Estado base sem bandeja e sem leituras. |
| `test.dica_traz_nome_cpu_e_sensor_mais_quente` | 63-73 | none | Dica completa traz nome, CPU e sensor mais quente. |
| `test.dica_sem_leitura_mostra_so_o_nome` | 77-87 | none | Sem leitura a dica fica so com o nome do programa. |
| `test.dica_prefere_cpu_do_sistema_dos_sensores` | 91-105 | none | A dica prefere o CPU medido pelos sensores ao CPU da pagina Desempenho. |
| `test.dica_usa_cpu_do_desempenho_como_reserva` | 109-118 | none | Sem a leitura do sistema, a dica cai no CPU da pagina Desempenho. |
| `test.dica_arredonda_temperatura_como_temperaturas` | 122-131 | none | A dica arredonda a temperatura do mesmo jeito que a pagina Temperaturas. |

### `estado_paginas_novo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstadoPaginas.novo` | 26-213 | none | Sobe os trabalhadores e prepara os campos de controle. |
| `EstadoPaginas.reiniciar_prazos` | 216-222 | `&mut self, agora: Instant` | Reinicia os prazos das proximas coletas. |
| `EstadoPaginas.encerrar` | 225-236 | `&mut self` | Pede ao trabalhador de processos que encerre a rede e aguarda um pouco. |
| `test.troca_de_pagina_preserva_prazo_do_historico` | 245-253 | none | Trocar de pagina reinicia os prazos, mas preserva a janela de 60 s do historico. |

### `estado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `indice_pagina` | 44-57 | `nome: &str` | Indice da pagina a partir do nome gravado na configuracao. |
| `novo` | 60-76 | `config: Configuracao, bandeja: Option<Bandeja>, idioma: Idioma` | Cria o estado com a pagina inicial e a bandeja ja preparada. |
| `test.nomes_das_paginas` | 84-95 | none | Os nomes gravados na configuracao viram os indices das paginas. |

### `exportar_csv.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `campo` | 10-25 | `valor: &str` | Um campo do CSV. |
| `csv_historico` | 28-53 | `itens: &[ItemHistoricoAplicativo], idioma: Idioma` | CSV completo do historico exibido, com BOM para abrir bem no Excel. |
| `executar` | 56-84 | `ui: &crate::MainWindow, est: &mut crate::estado::EstadoApp` | Exporta o historico exibido para o arquivo escolhido no seletor do Windows. |
| `test.item` | 93-105 | `nome: &str` | Item sintetico do historico para os testes de CSV. |
| `test.comeca_com_bom_e_cabecalho` | 109-114 | none | CSV vazio comeca com BOM e o cabecalho traduzido. |
| `test.linha_com_aspas_quando_precisa` | 118-122 | none | Nome com aspas e virgula vai entre aspas, dobrando as aspas. |
| `test.primeiro_campo_csv` | 125-146 | `texto: &str` | Primeiro campo da primeira linha de dados, sem as aspas externas. |
| `test.neutraliza_cada_inicio_de_formula` | 150-168 | none | Cada inicio de formula recebe apostrofo e deixa de ser formula no CSV. |
| `test.campo_comum_mantem_o_formato` | 172-179 | none | Campos comuns e com virgula mantem o formato anterior. |

### `historico_desempenho_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `leitura_com_memoria` | 6-16 | none | Leitura sintetica com composicao de memoria disponivel. |
| `motor` | 19-25 | `chave: &str, percentual: f64` | Motor sintetico para as series por motor. |
| `registra_series_e_corta_a_janela` | 29-43 | none | A amostra antiga sai da janela de 60 segundos e a memoria usa a composicao. |
| `acompanha_discos_e_redes_atuais` | 47-86 | none | Discos e adaptadores que somem deixam de ter serie e os novos comecam vazios. |
| `acompanha_motores_e_processadores_logicos` | 90-115 | none | A ordem dos motores segue a leitura atual e processadores logicos crescem juntos. |
| `sensor_ausente_vira_lacuna` | 119-128 | none | Sem sensor, frequencia e clock ficam como lacuna em vez de zero. |

### `historico_desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `HistoricoDesempenho.default` | 56-58 | none | Comeca vazio, como `novo`. |
| `HistoricoDesempenho.novo` | 63-79 | none | Historico vazio, com a origem do tempo comecando agora. |
| `HistoricoDesempenho.agora` | 82-84 | `&self` | Segundos desde a origem do historico, usados nos graficos. |
| `HistoricoDesempenho.registrar` | 87-182 | `&mut self, leitura: &DesempenhoLeitura, sensores: Option<&SensoresLeitura>, agora: f64` | Registra uma amostra em todas as series da pagina. |
| `valor_ou_none` | 186-188 | `valor: f64` | Valor finito e nao negativo vira amostra; o resto fica como lacuna. |
| `empurrar` | 191-204 | `serie: &mut Vec<AmostraFrequencia>, agora: f64, valor: Option<f64>` | Empurra uma amostra e descarta o que passou da janela de 60 segundos. |

### `icones_processos_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `icone_sintetico` | 6-17 | `largura: u32, altura: u32` | Monta uma imagem RGBA sintetica com o preenchimento informado. |
| `imagem_valida_vira_imagem_do_slint` | 21-25 | none | A imagem RGBA valida vira uma imagem do Slint com o mesmo tamanho. |
| `imagem_invalida_e_recusada` | 29-34 | none | Tamanho zero ou quantidade de bytes diferente de largura x altura x 4 e recusado. |
| `caminho_vazio_nao_pede_icone` | 38-45 | none | Caminho vazio ou so espacos nao vira pedido nem entrada no cache. |
| `caminho_repetido_e_pedido_uma_vez` | 49-55 | none | O mesmo executavel em maiusculas diferentes e enfileirado uma unica vez. |
| `icone_carregado_fica_no_cache` | 59-70 | none | Um icone carregado aparece na proxima consulta e sai da lista de pendentes. |
| `falha_fica_guardada_no_cache` | 74-84 | none | Uma falha fica guardada e o mesmo caminho nao e pedido de novo. |
| `imagem_invalida_conta_como_falha` | 88-99 | none | Resultado com imagem invalida tambem conta como falha e nao atualiza a tela. |

### `icones_processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `IconesProcessos.novo` | 27-35 | none | Cria o cache e o trabalhador de icones, que so nasce no primeiro pedido. |
| `IconesProcessos.icone` | 38-54 | `&mut self, caminho: &str` | Devolve o icone do caminho ou uma imagem vazia, pedindo o carregamento uma vez. |
| `IconesProcessos.enviar_pedidos` | 57-75 | `&mut self` | Envia em lotes os caminhos que ainda estao na fila. |
| `IconesProcessos.coletar` | 78-88 | `&mut self` | Recolhe resultados prontos; devolve verdadeiro quando algum icone apareceu. |
| `IconesProcessos.registrar_resultado` | 91-98 | `&mut self, chave_icone: String, icone: Option<ImagemIcone>` | Guarda um resultado vindo do trabalhador e diz se a imagem apareceu. |
| `carregar_lote` | 102-106 | `lote: &[String]` | Carrega os icones de um lote na thread do trabalhador. |
| `imagem_do_icone` | 109-119 | `icone: ImagemIcone` | Converte a imagem RGBA extraida pelo Windows para o formato do Slint. |
| `chave` | 122-124 | `caminho: &str` | Chave do cache: caminho em minusculas, porque o Windows nao diferencia maiusculas. |

### `idioma_app.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 11-13 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `registrar` | 16-22 | `ui: &MainWindow` | Registra o callback puro que traduz textos fixos do Slint. |
| `status_texto` | 25-68 | `idioma: Idioma, status: &StatusAtualizacao` | Texto do estado atual da atualizacao no idioma pedido. |
| `aplicar_status` | 71-73 | `dados: &Dados, idioma: Idioma, status: &StatusAtualizacao` | Atualiza a linha de status de atualizacao na tela. |
| `texto_aviso_atualizacao` | 76-78 | `idioma: Idioma, versao: &str` | Texto do banner quando existe uma versao nova disponivel. |
| `aplicar_aviso_atualizacao` | 81-98 | `dados: &Dados, est: &EstadoApp` | Atualiza o banner de atualizacao conforme disponibilidade, download e dispensa. |
| `textos_bandeja` | 101-110 | `est: &EstadoApp` | Atualiza os textos do menu e da dica da bandeja. |
| `atualizar_dica_bandeja` | 113-122 | `est: &mut EstadoApp` | Atualiza a dica da bandeja quando o texto com CPU e sensor muda. |
| `verificar_alerta_bandeja` | 125-145 | `est: &mut EstadoApp` | Avalia o sensor mais quente e avisa uma vez por cruzamento do limite. |
| `aplicar_textos_gerais` | 148-169 | `ui: &MainWindow, est: &EstadoApp` | Aplica o idioma efetivo e os textos fixos que o app controla. |
| `reaplicar_pagina` | 172-184 | `ui: &MainWindow, est: &mut EstadoApp` | Refaz os textos da pagina visivel depois de trocar o idioma. |
| `resolver_e_aplicar_idioma` | 188-194 | `est: &mut EstadoApp, tag_sistema: &str` | Resolve o idioma configurado, guarda no estado, atualiza a dica da bandeja e devolve se o idioma efetivo mudou. |
| `definir_idioma` | 197-212 | `ui: &MainWindow, est: &mut EstadoApp, preferencia: &str` | Salva a preferencia e aplica o novo idioma sem reiniciar. |
| `test.status_em_cada_idioma` | 221-247 | none | Status usa texto traduzido e valores formatados. |
| `test.chaves_da_interface_existem` | 251-276 | none | Toda chave usada nos arquivos .slint precisa existir no catalogo. |
| `test.troca_de_idioma_atualiza_dica_guardada` | 280-304 | none | Trocar o idioma atualiza a dica guardada mesmo sem nova leitura de sensores. |

### `janela_app.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `alca_da_janela` | 11-19 | `ui: &MainWindow` | Handle nativo da janela, para as chamadas do Windows. |
| `ocultar_para_bandeja` | 22-46 | `ui: &MainWindow, est: &mut EstadoApp` | Esconde a janela minimizada e mostra o icone na bandeja. |
| `restaurar_da_bandeja` | 49-63 | `ui: &MainWindow, est: &mut EstadoApp` | Volta com a janela escondida na bandeja. |
| `salvar_posicao` | 66-77 | `ui: &MainWindow, est: &mut EstadoApp` | Grava o retângulo atual da janela na configuração para a próxima abertura. |
| `fechar_e_salvar` | 80-83 | `ui: &MainWindow, est: &mut EstadoApp` | Salva a posição da janela e fecha o aplicativo. |
| `fechar` | 86-89 | `ui: &MainWindow` | Fecha o aplicativo e encerra o loop da interface. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 74-111 | none | Abre a janela, liga os callbacks e executa o loop da interface. |
| `executar` | 119-400 | `config: Configuracao, idioma: gt_core::idioma::Idioma` | Cria a janela principal, liga os callbacks e roda o loop da interface. |

### `marcas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ligadas` | 10-15 | none | Verdadeiro quando as marcas foram pedidas pelo ambiente. |
| `iniciar` | 18-21 | none | Guarda o instante inicial do aplicativo. |
| `marcar` | 24-34 | `evento: &str` | Grava uma marca em stderr, quando as marcas estao ligadas. |

### `menus_processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `processo_editavel` | 13-15 | `identidade: &IdentidadeProcesso` | Verdadeiro quando a identidade permite as acoes de edicao do processo. |
| `montar_processo` | 18-103 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Menu da pagina Processos para a linha clicada. |
| `montar_detalhe` | 106-190 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Menu da pagina Detalhes para a linha clicada. |
| `test.estado_com_processo` | 200-213 | `pid: u32, inicio_ticks: i64` | Estado de teste com um processo na amostra. |
| `test.habilitado_menu` | 216-222 | `menu: &Montador, idioma: Idioma, chave: &str` | Habilitacao do item do menu com o rotulo traduzido pedido. |
| `test.menu_desabilita_finalizar_sem_inicio_ticks` | 226-248 | none | Sem inicio_ticks, as acoes de edicao ficam desabilitadas nos dois menus. |
| `test.menu_habilita_finalizar_com_identidade_completa` | 252-278 | none | Com PID editavel e inicio_ticks, as acoes ficam habilitadas. |

### `menus.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 18-20 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `linha` | 29-39 | `rotulo: &str, habilitado: bool, acao: AcaoPendente` | Linha de menu simples, habilitada ou nao. |
| `linha_marcada` | 42-57 | `rotulo: &str, habilitado: bool, marcado: bool, acao: AcaoPendente` | Linha de menu marcavel, com a marca atual. |
| `separador` | 60-70 | none | Separador horizontal do menu. |
| `Montador.novo` | 74-79 | none | Comeca um menu vazio. |
| `Montador.empurrar` | 82-85 | `&mut self, par: (LinhaMenu, AcaoPendente)` | Acrescenta um par item e acao. |
| `Montador.itens` | 89-91 | `&self` | Itens empilhados, para conferencia em testes. |
| `abrir_menu_contexto` | 95-261 | `ui: &MainWindow, est: &mut EstadoApp, tipo: &str, id: i32, x: f32, y: f32` | Abre o menu de contexto da pagina pedida na posicao do clique direito. |
| `nome_do_pid` | 264-268 | `est: &EstadoApp, identidade: IdentidadeProcesso` | Nome do processo escolhido, para textos de confirmacao. |

### `modelos_comum.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 8-10 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `linha` | 13-18 | `rotulo: &str, valor: impl Into<String>` | Cria uma linha de rotulo e valor do painel de informacoes. |
| `contem` | 21-23 | `valor: &str, busca: &str` | Verdadeiro quando o valor contem a busca, ignorando maiusculas e minusculas. |

### `modelos_desempenho_cartoes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `chave_rede` | 25-27 | `nome: &str` | Chave de uma rede na selecao da pagina. |
| `chaves_dos_recursos` | 30-36 | `d: &DesempenhoLeitura` | Chaves dos recursos na ordem dos cartoes laterais. |
| `ajustar_selecao` | 39-64 | `est: &mut EstadoApp` | Mantem uma selecao valida; se o recurso sumiu, volta para CPU. |
| `escolher_valida` | 67-73 | `chaves: &[String], atual: &str` | Escolhe o recurso pedido quando ele existe; senao volta para CPU. |
| `proximo_recurso` | 76-87 | `chaves: &[String], atual: &str, descer: bool` | Proximo ou anterior recurso da lista, dando a volta nas pontas. |
| `montar_cartao` | 90-135 | `est: &EstadoApp, id: &str, titulo: String, valor: String, detalhe: String, cor: i32, serie: Option<&[AmostraFrequencia]>, maximo: f64, selecionado: bool` | Monta um cartao lateral a partir da serie e do valor atual. |
| `montar_cartoes` | 138-264 | `est: &EstadoApp, selecionado: &str` | Monta a lista lateral na ordem CPU, memoria, discos, redes e GPU. |
| `test.selecao_valida_mantem_recurso_ou_volta_para_cpu` | 272-285 | none | Recurso que continua existindo permanece; o que sumiu volta para CPU. |
| `test.setas_percorrem_os_recursos_em_ciclo` | 289-308 | none | As setas trocam de recurso e dao a volta no inicio e no fim da lista. |

### `modelos_desempenho_detalhe_outros.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `detalhe_disco` | 20-87 | `est: &EstadoApp, disco: &DiscoLeitura` | Monta o painel de um disco fisico, com atividade e transferencia. |
| `detalhe_rede` | 90-151 | `est: &EstadoApp, _d: &DesempenhoLeitura, rede: &AdaptadorRedeLeitura` | Monta o painel de um adaptador de rede, com envio e recepcao. |

### `modelos_desempenho_detalhe.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `resumo_percentual` | 37-39 | `est: &EstadoApp, serie: &[AmostraFrequencia]` | Media e pico percentuais de uma serie. |
| `grafico_percentual` | 42-70 | `est: &EstadoApp, titulo: String, valor: String, serie: &[AmostraFrequencia], cor: i32, resumo: String` | Monta um grafico de percentual de 0 a 100 com uma serie. |
| `texto_em` | 73-75 | `idioma: idioma::Idioma, chave: &str` | Texto traduzido da chave informada. |
| `detalhe_cpu` | 78-118 | `est: &EstadoApp, d: &DesempenhoLeitura` | Monta o painel da CPU, com processadores logicos e frequencia. |
| `grafico_frequencia_cpu` | 121-158 | `est: &EstadoApp, d: &DesempenhoLeitura` | Grafico secundario da frequencia atual da CPU em GHz. |
| `detalhe_memoria` | 161-199 | `est: &EstadoApp, d: &DesempenhoLeitura` | Monta o painel da memoria, com uso e composicao. |
| `detalhe_gpu` | 202-246 | `est: &EstadoApp, d: &DesempenhoLeitura` | Monta o painel da GPU, com motores, memoria e clock. |
| `grafico_memoria_gpu` | 249-298 | `est: &EstadoApp, d: &DesempenhoLeitura` | Grafico secundario da memoria dedicada e compartilhada da GPU. |
| `grafico_clock_gpu` | 301-336 | `est: &EstadoApp` | Grafico secundario do clock da GPU em MHz. |
| `montar_detalhe` | 339-359 | `est: &EstadoApp, d: &DesempenhoLeitura, selecionado: &str` | Escolhe o painel do recurso selecionado, com CPU como reserva. |
| `definir_detalhe` | 362-384 | `ui: &MainWindow, est: &EstadoApp, selecionado: &str` | Atualiza o painel do recurso escolhido na interface. |

### `modelos_desempenho_graficos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `montar` | 41-99 | `est: &EstadoApp, definicao: GraficoParaMontar<'_>` | Monta o grafico a partir das series reais, sem ligar lacunas. |
| `resumo_serie` | 102-117 | `est: &EstadoApp, serie: &[AmostraFrequencia], formatar: &dyn Fn(f64) -> String` | Media e pico de uma serie formatados como no rodape do grafico. |
| `rotulos_percentuais` | 120-126 | none | Rotulos de uma escala percentual fixa de 0 a 100. |
| `escala_percentual` | 129-131 | none | Escala de percentual usada em CPU, GPU, motores e tempo ativo. |
| `rotulo_motor` | 134-142 | `idioma: Idioma, chave: &str, nome: &str` | Traduz o identificador de um motor da GPU para o nome exibido. |
| `test.rotulos_dos_motores_conhecidos_e_desconhecidos` | 150-160 | none | Os motores conhecidos sao traduzidos e os demais mantem o nome do Windows. |

### `modelos_desempenho_info_outros.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `informacoes_disco` | 17-80 | `idioma: Idioma, disco: &DiscoLeitura` | Informacoes de um disco fisico, com titulo, atividade e capacidade. |
| `informacoes_rede` | 83-117 | `idioma: Idioma, rede: &AdaptadorRedeLeitura` | Informacoes de um adaptador de rede. |
| `informacoes_gpu` | 120-198 | `idioma: Idioma, d: &DesempenhoLeitura, info: Option<&InfoSistema>, sensores: Option<&SensoresLeitura>` | Informacoes da GPU: uso, memoria, temperatura, potencia e driver. |
| `test.disco_tem_titulo_com_numero_e_letra` | 206-223 | none | Nome do disco, tipo e capacidade aparecem no painel do disco. |
| `test.gpu_mostra_directx_no_lugar_de_interrogacao` | 227-247 | none | O rotulo DirectX e um nome fixo, nunca uma chave sem traducao. |

### `modelos_desempenho_info_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `leitura_memoria` | 4-13 | none | Leitura sintetica com memoria total, disponivel e composicao. |
| `composicao_da_memoria_tem_quatro_segmentos` | 17-26 | none | A composicao tem as quatro partes e cada fracao comeca onde a anterior terminou. |
| `composicao_ausente_nao_vira_barra` | 30-35 | none | Sem os contadores auxiliares a barra nao e inventada. |
| `textos_de_rede_nao_repetem_o_mesmo_nome` | 39-58 | none | Nome de rede curto vira titulo e o maior fica no subtitulo, sem repetir igual. |
| `cache_zero_aparece_como_traco` | 62-82 | none | Cache sem leitura vira traco, em vez de zero KB. |

### `modelos_desempenho_info.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `InformacoesRecurso.nova` | 27-36 | `titulo: impl Into<String>, cor: i32` | Comeca o painel com titulo e cor e listas vazias. |
| `linha_info` | 40-42 | `idioma: Idioma, chave: &str, valor: impl Into<String>` | Cria uma linha com rotulo traduzido e valor formatado. |
| `traco` | 45-47 | none | Traco usado quando uma leitura opcional nao existe. |
| `ou_traco` | 50-56 | `valor: &str` | Texto nao vazio ou traco. |
| `tempo_atividade` | 59-79 | `inicio_unix: i64` | Tempo desde o inicio do sistema, como horas:minutos:segundos. |
| `memoria_opcional` | 82-86 | `valor: Option<i64>, idioma: Idioma` | Memoria opcional formatada, ou traco quando nao houve leitura. |
| `textos_rede` | 89-108 | `rede: &AdaptadorRedeLeitura, idioma: Idioma` | Nome curto e o nome completo de um adaptador de rede, sem repetir o mesmo texto. |
| `informacoes_cpu` | 111-226 | `idioma: Idioma, d: &DesempenhoLeitura, info: Option<&InfoSistema>, sensores: Option<&SensoresLeitura>` | Informacoes do processador: uso, velocidade, contagens e hardware. |
| `montar_composicao` | 229-265 | `idioma: Idioma, d: &DesempenhoLeitura` | Segmentos da barra de composicao da memoria, quando os contadores fecham. |
| `informacoes_memoria` | 268-349 | `idioma: Idioma, d: &DesempenhoLeitura, info: Option<&InfoSistema>` | Informacoes da memoria: uso, cache, reservas, composicao e hardware. |

### `modelos_desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar_amostra` | 13-22 | `est: &mut EstadoApp` | Registra a leitura atual nas series de 60 segundos da pagina. |
| `limpar` | 25-38 | `dados: &Dados, idioma: idioma::Idioma` | Deixa os modelos vazios com o aviso de leitura. |
| `definir_desempenho` | 41-56 | `ui: &MainWindow, est: &mut EstadoApp` | Monta cartoes e painel do recurso escolhido. |

### `modelos_estado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ModelosListas.novo` | 25-34 | none | Cria todos os modelos vazios. |
| `publicar_inicial` | 38-46 | `ui: &MainWindow, est: &EstadoApp` | Entrega os modelos persistentes para a interface uma unica vez. |
| `atualizar` | 49-63 | `modelo: &Rc<VecModel<T>>, novos: Vec<T>` | Atualiza um modelo: troca so as linhas mudadas ou todo o vetor se o tamanho mudar. |
| `test.atualiza_linhas_sem_trocar_o_tamanho` | 71-79 | none | Com o mesmo tamanho, so as linhas diferentes sao trocadas. |

### `modelos_listas_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `item` | 13-25 | `nome: &str, exibicao: &str, tipo: TipoAplicativoHistorico` | Item sintetico com nome curto e nome de exibicao. |
| `filtro_por_tipo_respeita_a_opcao` | 29-38 | none | Opcao desligada deixa so pacotes; ligada inclui programas e servicos. |
| `indice_historico_acompanha_a_chave` | 42-61 | none | O indice exibido do historico acompanha a chave do aplicativo ao reordenar. |
| `busca_olha_nome_e_exibicao` | 65-70 | none | A busca considera o nome curto e o nome de exibicao. |
| `historico_indisponivel_mostra_recurso_ausente` | 74-90 | none | Recurso ausente no Windows mostra a mensagem de indisponivel, nao a de falha. |
| `historico_falha_ao_consultar_mostra_falha` | 94-110 | none | Falha ao consultar o SRUM mostra a mensagem de falha, nao a de recurso ausente. |
| `inicializacao_estados_nos_quatro_idiomas` | 114-130 | none | Inicializacao distingue carregando, base vazia, busca sem resultado e lista com itens. |
| `inicializacao_distingue_base_vazia_de_busca_sem_resultado` | 134-172 | none | Base carregada vazia e base filtrada do zero produzem mensagens diferentes. |
| `historico_estados_de_lista` | 176-202 | none | Historico cobre carregando, base vazia, busca sem resultado e erro. |

### `modelos_listas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto_estado_historico` | 17-42 | `leitura: Option<&HistoricoAplicativosLeitura>, erro: Option<&ErroHistorico>, exibidos: usize, idioma: Idioma` | Texto de estado da lista de historico conforme a leitura, o erro e a busca. |
| `definir_historico` | 45-99 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza o historico de aplicativos filtrado pela busca. |
| `texto_estado_inicializacao` | 102-118 | `carregada: bool, base_vazia: bool, exibidos: usize, idioma: Idioma` | Texto de estado da lista de inicializacao conforme carga, base e filtro. |
| `definir_inicializacao` | 121-152 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de aplicativos de inicializacao filtrada pela busca. |
| `definir_usuarios` | 155-208 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de sessoes de usuario com uso agregado dos processos. |
| `definir_servicos` | 211-254 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de servicos do Windows filtrada pela busca. |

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
| `definir_processos` | 53-135 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de processos e os totais do cabecalho. |
| `definir_detalhes` | 138-191 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a lista de detalhes e o painel lateral do processo escolhido. |
| `definir_info_detalhe` | 194-366 | `ui: &MainWindow, est: &mut EstadoApp` | Monta as informacoes do painel lateral do processo selecionado. |

### `modelos_selecao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `inicializacao_visivel` | 16-30 | `item: &ItemInicializacao, busca: &str, idioma: Idioma` | Verdadeiro quando o item de inicializacao aparece com a busca e o idioma atuais. |
| `servico_visivel` | 33-46 | `item: &ItemServico, busca: &str, idioma: Idioma` | Verdadeiro quando o servico aparece com a busca e o idioma atuais. |
| `usuario_visivel` | 49-60 | `sessao: &SessaoUsuario, busca: &str, idioma: Idioma` | Verdadeiro quando a sessao aparece com a busca e o idioma atuais. |
| `inicializacoes_exibidas` | 63-72 | `est: &EstadoApp` | Lista de inicializacao filtrada e ordenada como e exibida. |
| `servicos_exibidos` | 75-84 | `est: &EstadoApp` | Lista de servicos filtrada e ordenada como e exibida. |
| `agregados_sessoes` | 87-98 | `est: &EstadoApp` | Uso agregado dos processos por sessao, para a pagina Usuarios e sua ordenacao. |
| `usuarios_exibidos` | 101-111 | `est: &EstadoApp` | Lista de sessoes filtrada e ordenada como e exibida. |
| `processos_exibidos` | 114-126 | `itens: &'a [ProcessoLeitura], busca: &str, idioma: Idioma, ordem: &ordenacao::OrdenacaoPagina` | Processos filtrados pela busca e ordenados como a pagina Processos exibe. |
| `detalhes_exibidos` | 129-141 | `itens: &'a [ProcessoLeitura], busca: &str, idioma: Idioma, ordem: &ordenacao::OrdenacaoPagina` | Processos filtrados pela busca e ordenados como a pagina Detalhes exibe. |
| `historico_visivel` | 144-151 | `item: &ItemHistoricoAplicativo, mostrar_todos: bool, busca: &str` | Verdadeiro quando o historico aparece com o filtro e a busca atuais. |
| `historico_exibidos` | 154-167 | `est: &EstadoApp` | Historico filtrado pela busca e ordenado como a pagina Historico exibe. |
| `indice_historico` | 170-175 | `est: &EstadoApp, chave: &str` | Indice exibido do historico com a chave estavel informada. |
| `item_inicializacao_at` | 178-188 | `est: &EstadoApp, indice: i32` | Item de inicializacao na posicao da lista filtrada e ordenada exibida. |
| `servico_at` | 191-198 | `est: &EstadoApp, indice: i32` | Servico na posicao da lista filtrada e ordenada exibida. |
| `usuario_at` | 201-208 | `est: &EstadoApp, indice: i32` | Sessao na posicao da lista filtrada exibida, na mesma ordem da coleta. |
| `indice_inicializacao` | 211-216 | `est: &EstadoApp, chave: &str` | Indice exibido do item de inicializacao com a chave informada. |
| `indice_servico` | 219-224 | `est: &EstadoApp, nome: &str` | Indice exibido do servico com o nome interno informado. |
| `indice_usuario` | 227-232 | `est: &EstadoApp, sessao_id: u32` | Indice exibido da sessao com o identificador informado. |
| `item_inicializacao_por_chave` | 235-244 | `est: &EstadoApp, chave: &str` | Item de inicializacao pela chave estavel. |
| `servico_selecionado` | 247-250 | `est: &EstadoApp` | Servico escolhido pelo nome interno estavel. |
| `servico_por_nome` | 253-259 | `est: &EstadoApp, nome: &str` | Servico pelo nome interno estavel. |
| `usuario_por_id` | 262-268 | `est: &EstadoApp, id: u32` | Sessao pelo identificador estavel. |
| `processo_por_identidade` | 271-281 | `est: &EstadoApp, identidade: Option<IdentidadeProcesso>` | Processo da amostra atual que ainda pertence a identidade escolhida. |
| `identidade_por_pid` | 284-290 | `est: &EstadoApp, pid: u32` | Identidade atual de um PID na ultima amostra, para acoes de interface. |

### `modelos_temperaturas_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sensor` | 7-13 | `nome: &str, valor: f64, unidade: &str` | Monta um sensor com os campos que cada teste varia. |
| `nivel_sensor_por_faixa_unidade_e_leitura` | 17-26 | none | Nivel segue a faixa de temperatura; RPM e neutro; sem leitura e -1. |
| `valor_sensor_sem_leitura_vira_travessao` | 30-42 | none | Sensor sem leitura vira travessao, nunca um zero falso. |
| `minmax_sensor_parcial_mostra_so_o_lado_que_existe` | 46-61 | none | Minimo ou maximo sozinho aparece; os dois juntos seguem o texto atual. |
| `mais_quente_escolhe_o_maior_e_ignora_sem_leitura` | 65-82 | none | Mais quente e o maior em °C com leitura, ignorando sensor sem leitura. |
| `valor_sensor_arredonda_meio_par` | 86-100 | none | Celsius e RPM arredondam com meio para par, como a dica da bandeja. |
| `cpu_nao_suportada_mostra_aviso_e_esconde_instalar` | 104-121 | none | CPU incompativel mostra o aviso proprio, esconde o botao e nunca pede reinstalar. |
| `avisos_de_pawnio_continuam_iguais` | 125-153 | none | PawnIO ausente, desatualizado ou com dispositivo fechado mantem aviso e botao. |

### `modelos_temperaturas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sensor_legivel` | 21-23 | `sensor: &LeituraSensor` | Diz se o sensor tem leitura que pode ser exibida. |
| `nivel_sensor` | 27-36 | `sensor: &LeituraSensor` | Faixa de cor de um sensor: 0 baixa, 1 media, 2 alta, 3 neutro, -1 sem leitura. |
| `nivel_grupo` | 39-52 | `sensores: &[&LeituraSensor]` | Faixa do cabecalho do grupo, pela maior temperatura legivel do grupo. |
| `status_nivel` | 55-61 | `idioma: idioma::Idioma, nivel: i32` | Rotulo textual da faixa, vazio quando normal, neutro ou sem leitura. |
| `mais_quente` | 64-85 | `leitura: &SensoresLeitura` | Sensor em °C mais quente da leitura, com grupo, nome e valor. |
| `grupo_chave` | 88-97 | `grupo: GrupoSensor` | Chave do nome exibido do grupo de sensores. |
| `sensores_do_grupo` | 100-113 | `leitura: &'a SensoresLeitura, grupo: GrupoSensor` | Sensores da leitura que pertencem ao grupo pedido. |
| `valor_sensor` | 116-133 | `sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma` | Formata o valor atual do sensor com a unidade. |
| `fracao_barra` | 136-148 | `sensor: &LeituraSensor` | Fracao de preenchimento da barra de um sensor. |
| `minmax_sensor` | 151-168 | `sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma` | Monta o texto de minimo e/ou maximo do sensor, quando medidos. |
| `aviso_temperatura` | 179-206 | `idioma: Idioma, leitura: &SensoresLeitura` | Decide o aviso e os botoes de PawnIO conforme a leitura atual. |
| `definir_temperaturas` | 209-331 | `ui: &MainWindow, est: &mut EstadoApp` | Atualiza a pagina Temperaturas com as leituras unificadas. |

### `notas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registrar` | 16-26 | `ui: &MainWindow, estado: &Rc<RefCell<EstadoApp>>` | Registra o callback que abre a janela de notas de atualizacao. |
| `falhar` | 29-33 | `dados: &Dados, mensagem: &str` | Mostra o erro de carga e limpa a lista. |
| `abrir` | 36-57 | `ui: &MainWindow, est: &mut EstadoApp` | Abre a janela e busca as releases quando nao ha pedido em andamento. |
| `modelo_das_notas` | 60-77 | `releases: &[InfoAtualizacao], idioma: gt_core::idioma::Idioma` | Converte as releases recebidas no modelo exibido pela janela. |
| `receber` | 80-97 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de notas, se houver. |

### `ordenacao_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `processo` | 10-16 | `nome: &str, pid: u32` | Processo de teste com o campo escolhido preenchido. |
| `processo_detalhe` | 19-25 | `nome: &str, descricao: &str, pid: u32` | Processo de teste da página Detalhes com nome, descrição e PID. |
| `proxima_ordem_estreia_e_alterna` | 29-42 | none | Primeira escolha usa a direção padrão da coluna; repetir na mesma coluna alterna. |
| `ordenar_processos_por_cpu` | 46-59 | none | Processos ordenam por CPU descendente, com o nome desempatando. |
| `ordenar_servicos_por_pid` | 63-77 | none | Serviços ordenam por PID quando o cabeçalho de PID é escolhido. |
| `ordenar_historico_por_rede` | 81-107 | none | Histórico ordena pela soma de rede enviada e recebida. |
| `ordenar_usuarios_usa_agregado` | 111-139 | none | Usuários ordenam pelo uso agregado da sessão, não pela ordem da coleta. |
| `ordenar_usuarios_sem_coluna_mantem_ordem` | 143-159 | none | Sem clique no cabeçalho, usuários ficam na ordem da coleta, como antes. |
| `ordenar_detalhes_por_nome_usa_texto_traduzido` | 163-172 | none | O nome dos Detalhes ordena pelo texto traduzido que aparece na tela. |
| `ordenar_detalhes_por_descricao_usa_texto_traduzido` | 176-189 | none | A descrição dos Detalhes ordena pelo texto traduzido que aparece na tela. |
| `ordenar_detalhes_desempata_pelo_nome_traduzido` | 193-202 | none | Empate na descrição desempata pelo nome traduzido, como a tela mostra. |

### `ordenacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `OrdenacaoPagina.padrao` | 23-28 | `coluna: &str, decrescente: bool` | Ordem inicial de uma página, igual ao comportamento sem clique no cabeçalho. |
| `OrdenacaoPagina.alternar` | 31-36 | `&mut self, coluna: &str, padrao_decrescente: bool` | Alterna para a coluna clicada, invertendo a direção quando ela já é a ativa. |
| `proxima_ordem` | 40-51 | `atual: &str, atual_decrescente: bool, clicada: &str, padrao_decrescente: bool` | Próxima coluna e direção ao clicar num cabeçalho. |
| `nome_processo` | 69-75 | `item: &ProcessoLeitura` | Nome de comparação de um processo, amigável com reserva para o executável. |
| `aplicar_direcao` | 78-84 | `principal: std::cmp::Ordering, decrescente: bool` | Aplica a direção escolhida à comparação principal da coluna. |
| `ordenar_processos` | 87-106 | `itens: &mut [&ProcessoLeitura], ordem: &OrdenacaoPagina, idioma: Idioma` | Ordena os processos exibidos pela coluna escolhida. |
| `nome_detalhe` | 109-111 | `item: &ProcessoLeitura, idioma: Idioma` | Nome de comparação de um processo na página Detalhes, já traduzido como a tela mostra. |
| `descricao_detalhe` | 114-116 | `item: &ProcessoLeitura, idioma: Idioma` | Descrição de comparação de um processo na página Detalhes, já traduzida. |
| `ordenar_detalhes` | 119-138 | `itens: &mut [&ProcessoLeitura], ordem: &OrdenacaoPagina, idioma: Idioma` | Ordena os detalhes exibidos pela coluna escolhida. |
| `nome_historico` | 141-147 | `item: &ItemHistoricoAplicativo` | Nome de comparação de um aplicativo do histórico. |
| `ordenar_historico` | 150-161 | `itens: &mut [&ItemHistoricoAplicativo], ordem: &OrdenacaoPagina` | Ordena o histórico exibido pela coluna escolhida. |
| `ordenar_inicializacao` | 164-180 | `itens: &mut [&ItemInicializacao], ordem: &OrdenacaoPagina, idioma: Idioma` | Ordena a inicialização exibida pela coluna escolhida. |
| `ordenar_servicos` | 183-199 | `itens: &mut [&ItemServico], ordem: &OrdenacaoPagina, idioma: Idioma` | Ordena os serviços exibidos pela coluna escolhida. |
| `ordenar_usuarios` | 202-225 | `itens: &mut [&SessaoUsuario], agregados: &HashMap<i32, AgregadoUso>, ordem: &OrdenacaoPagina, idioma: Idioma` | Ordena as sessões exibidas pelo uso agregado da sessão. |

### `paginas_respostas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `limpar_pendencias_mortas` | 17-63 | `est: &mut EstadoApp` | Limpa pendencias de trabalhadores que encerraram por erro. |
| `receber_processos` | 66-97 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de processos na tela atual. |
| `receber_desempenho` | 100-115 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de desempenho e registra a amostra. |
| `receber_sensores` | 118-143 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sensores na tela atual. |
| `receber_pawnio` | 146-173 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica o resultado da instalacao do PawnIO e pede nova leitura. |
| `agendar_recarga_sensores` | 176-180 | `est: &mut EstadoApp, agora: Instant` | Agenda a reabertura dos drivers para a proxima leitura, mesmo se houver uma em andamento. |
| `receber_historico` | 183-202 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de histórico SRUM. |
| `receber_inicializacao` | 205-223 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de inicialização. |
| `receber_servicos` | 226-245 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de serviços. |
| `receber_controle_servico` | 248-260 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do controle de servico e mostra o aviso em falha. |
| `receber_sessoes` | 263-282 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de sessões na página Usuários. |
| `receber_detalhes` | 285-302 | `ui: &MainWindow, est: &mut EstadoApp` | Aplica a resposta do trabalhador de detalhes do processo escolhido. |
| `ao_buscar` | 305-315 | `ui: &MainWindow, est: &mut EstadoApp` | Reconstroi os modelos visiveis depois de mudar a busca. |
| `test.instalar_pawnio_agenda_recarga_mesmo_com_leitura_pendente` | 326-335 | none | O resultado do PawnIO agenda a recarga mesmo com uma leitura ja pendente. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `texto` | 21-23 | `valor: impl Into<String>` | Converte um texto comum em texto compartilhado da interface. |
| `aplicar_config_dados` | 26-41 | `dados: &Dados, config: &gt_core::configuracao::Configuracao` | Copia os valores da configuração para o modelo da página Configurações. |
| `iniciar` | 44-53 | `ui: &MainWindow, est: &EstadoApp` | Preenche os textos iniciais da pagina de configuracoes. |
| `ciclo` | 56-235 | `ui: &MainWindow, est: &mut EstadoApp` | Processa respostas, prazos e pedidos de coleta. |
| `pedidos_da_pagina` | 249-267 | `pagina: usize` | Temperaturas nao pede desempenho; Desempenho pede sensores so de CPU e GPU. |
| `test.temperaturas_nao_pede_desempenho` | 275-280 | none | Temperaturas pede so sensores completos, nunca o desempenho. |
| `test.desempenho_pede_sensores_restritos` | 284-289 | none | Desempenho pede a amostra e os sensores restritos de CPU e GPU. |
| `test.demais_paginas_nao_pedem_desempenho_nem_sensores` | 293-299 | none | As demais paginas nao pedem desempenho nem sensores. |

### `precarga_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `passos_servicos_e_historico_esperam_2_5_segundos` | 17-22 | none | Servicos e Historico so liberam depois de 2,5 s de abertura. |
| `demais_passos_liberados_desde_o_inicio` | 26-30 | none | Os demais passos da fila liberam desde o instante zero. |
| `recarga_pendente_pede_recarregar` | 34-60 | none | Recarga pendente vence o pedido restrito da pagina e reabre os drivers. |
| `receber_mensagens` | 63-75 | `rx: &mpsc::Receiver<&'static str>, total: usize` | Espera ate `total` mensagens dos trabalhadores falsos dentro de 2 s. |
| `sensores_e_desempenho_nao_esperam_servicos_e_historico` | 79-149 | none | Antes de 2,5 s, sensores e desempenho disparam; servicos e historico esperam. |

### `precarga.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `passo_liberado` | 16-22 | `passo: usize, desde_inicio: Duration` | Verdadeiro quando o passo da fila pode disparar neste instante da abertura. |
| `intervalo` | 25-27 | `est: &EstadoApp` | Intervalo configurado de atualizacao, em duracao. |
| `incluir_gpu` | 30-32 | `est: &EstadoApp` | Diz se as colunas de GPU da pagina Processos estao ligadas. |
| `pedir_processos` | 35-65 | `est: &mut EstadoApp, agora: Instant, completa: bool, gpu: bool, pdh: bool` | Pede uma amostra de processos, se nao houver pedido em andamento. |
| `pedir_sensores` | 68-90 | `est: &mut EstadoApp, agora: Instant, restrito: bool` | Pede uma leitura de sensores, reabrindo os drivers quando ha recarga pendente. |
| `pedir_desempenho` | 93-103 | `est: &mut EstadoApp, agora: Instant` | Pede uma amostra de desempenho. |
| `pedir_inicializacao` | 106-115 | `est: &mut EstadoApp, _agora: Instant` | Pede a lista de inicializacao. |
| `pedir_servicos` | 118-128 | `est: &mut EstadoApp, agora: Instant` | Pede a lista de servicos. |
| `pedir_sessoes` | 131-145 | `est: &mut EstadoApp, agora: Instant` | Pede a lista de sessoes de usuario. |
| `pedir_historico` | 148-159 | `est: &mut EstadoApp, agora: Instant` | Pede o historico de aplicativos do SRUM. |
| `preparar_inicio` | 162-195 | `est: &mut EstadoApp` | Dispara os pedidos da pagina inicial, antes de a janela aparecer. |
| `pagina_pronta` | 198-209 | `est: &EstadoApp` | Verdadeiro quando a pagina inicial ja tem dados para mostrar. |
| `verificar_primeiro_conteudo` | 212-219 | `est: &mut EstadoApp` | Libera a fila de pre-carga depois que a primeira pagina mostrou conteudo. |
| `avancar_precarga` | 222-284 | `est: &mut EstadoApp, agora: Instant` | Avanca um passo da fila, quando chega a vez e a janela esta ativa. |

### `teclas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `pagina_do_digito` | 4-9 | `tecla: &str` | Página (0 a 8) para um texto de tecla de dígito, quando ele é de 1 a 9. |
| `proximo_indice` | 12-25 | `atual: i32, total: usize, descer: bool` | Próximo índice da lista ao descer ou subir, sem passar dos limites. |
| `test.digito_vira_pagina` | 33-39 | none | Dígito de 1 a 9 vira o índice da página; outro texto não vira nada. |
| `test.proximo_indice_limitado` | 43-50 | none | Índice seguinte respeita os limites da lista e começa do primeiro ou do último. |

### `tema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `alto_contraste` | 154-203 | none | Monta a paleta de alto contraste com as cores atuais do Windows. |
| `cor` | 206-212 | `rgb: u32` | Converte RGB 0x00RRGGBB em cor do Slint. |
| `aplicar` | 215-271 | `ui: &MainWindow, escuro: bool, contraste: bool` | Aplica a paleta escolhida nas cores globais da interface. |
| `escuro_pela_configuracao` | 274-280 | `tema: &str` | Diz se o tema efetivo deve ser escuro, conforme configuracao e sistema. |
| `test.luminancia` | 287-297 | `rgb: u32` | Luminancia relativa de uma cor RGB. |
| `test.contraste` | 300-304 | `a: u32, b: u32` | Razao de contraste entre duas cores. |
| `test.temperaturas_tem_contraste_no_claro_e_no_escuro` | 308-333 | none | Temperaturas mantem contraste de leitura nos temas claro e escuro. |
| `test.texto_selecionado_tem_contraste` | 337-347 | none | Texto sobre selecao e hover mantem contraste de leitura nos dois temas. |
| `test.cores_dos_graficos_tem_contraste_nos_dois_temas` | 351-372 | none | As cores dos graficos se distinguem do fundo do grafico e do cartao. |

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
| `Trabalhador.novo` | 25-70 | `criar: C, mut processar: F` | Guarda o trabalho para iniciar a thread no primeiro pedido. |
| `Trabalhador.novo.AvisoFim.drop` | 44-46 | `&mut self` | Registra que a thread nao esta mais ativa. |
| `Trabalhador.pedir` | 73-76 | `&self, pedido: Req` | Sobe a thread e o estado na primeira chamada, e envia o pedido. |
| `Trabalhador.tentar_receber` | 79-81 | `&self` | Pega uma resposta pronta, se houver. |
| `Trabalhador.vivo` | 84-86 | `&self` | Verdadeiro enquanto a thread do trabalhador continua ativa ou ainda vai nascer. |
| `Trabalhador.iniciado` | 89-91 | `&self` | Verdadeiro quando a thread e o estado ja foram criados. |
| `Trabalhador.garantir_inicio` | 94-104 | `&self` | Cria a thread e entrega os canais uma unica vez. |
| `test.esperar` | 113-121 | `worker: &Trabalhador<u32, Resp>` | Espera uma resposta do trabalhador dentro de um prazo curto. |
| `test.nasce_no_primeiro_pedido_e_responde_em_ordem` | 125-144 | none | A thread e o estado so nascem no primeiro pedido e os pedidos sao atendidos em ordem. |
<!-- agents-index:end -->
