# src

<!-- agents-index:begin -->
## Index

### `acoes_shell.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `caminho_area_trabalho` | 53-58 | none | Pasta da Area de Trabalho do usuario atual. |
| `executar_shell` | 61-111 | `verbo: Option<&str>, arquivo: &str, parametros: Option<&str>, pasta: Option<&str>` | Executa o ShellExecute com verbo, arquivo, parametros e pasta opcionais. |
| `abrir_local_do_arquivo` | 114-122 | `caminho: &str` | Abre o Explorer mostrando o arquivo selecionado. |
| `abrir_propriedades` | 125-130 | `caminho: &str` | Abre a janela Propriedades do arquivo. |
| `codificar_consulta` | 133-144 | `texto: &str` | Codifica um texto para consulta em URL (percentual em UTF-8). |
| `pesquisar_online` | 147-155 | `item: &ProcessoLeitura` | Pesquisa o processo no Bing e abre no navegador padrao. |
| `alternar_para` | 158-170 | `janela: usize` | Restaura e traz para frente a janela principal do processo. |
| `depurar` | 173-181 | `pid: u32` | Abre o Visual Studio para depurar o processo, como o menu Depurar do C#. |
| `procurar_arquivo` | 216-260 | `titulo: &str, filtro_texto: &str` | Abre o seletor de arquivos do Windows e devolve o caminho escolhido. |
| `abrir_programa_sistema` | 263-268 | `nome: &str` | Abre um programa do sistema pelo Shell, como services.msc ou netplwiz. |
| `pasta_de_trabalho` | 271-280 | `arquivo: &str` | Pasta de trabalho derivada do arquivo pedido, ou a Area de Trabalho. |
| `quotar_se_precisar` | 283-292 | `texto: &str` | Junta os argumentos com aspas quando preciso, como no C#. |
| `ErroNovaTarefa.mensagem` | 309-322 | `&self, idioma: Idioma` | Texto para a interface no idioma pedido. |
| `ErroNovaTarefa.fmt` | 327-329 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a mensagem em portugues para diagnosticos. |
| `executar_nova_tarefa` | 335-369 | `comando: &str, como_administrador: bool` | Executa uma nova tarefa pelo Shell, alta ou nao conforme o pedido. |
| `test.quotar_argumentos` | 378-382 | none | Argumento com espaco ganha aspas e meio vazio vira aspas vazias. |
| `test.nova_tarefa_vazia_recusa` | 385-387 | none | Comando vazio e recusado sem tocar no Shell. |
| `test.depurar_pid_zero_recusa` | 391-393 | none | Depurar o PID zero e recusado sem abrir programa algum. |
| `test.programa_sistema_vazio_recusa` | 396-399 | none | Programa do sistema vazio e recusado sem tocar no Shell. |

### `acoes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ClassePrioridade.codigo` | 57-66 | `&self` | Codigo da classe no Windows. |
| `ClassePrioridade.do_codigo` | 69-79 | `codigo: u32` | Classe a partir do codigo do Windows, quando reconhecida. |
| `obter_descendentes` | 83-107 | `todos: &[ProcessoLeitura], pid_raiz: u32` | Descendentes de uma raiz na amostra, em ordem de travessia. |
| `finalizar` | 110-125 | `pid: u32, arvore_completa: bool` | Finaliza um processo, e a arvore inteira quando pedido. |
| `terminar_um` | 128-135 | `pid: u32` | Termina um processo pelo PID. |
| `definir_prioridade` | 138-145 | `pid: u32, classe: ClassePrioridade` | Define a prioridade de um processo. |
| `obter_prioridade` | 148-150 | `pid: u32` | Prioridade atual de um processo, quando legivel. |
| `obter_afinidade` | 153-167 | `pid: u32` | Mascara de afinidade atual de um processo. |
| `definir_afinidade` | 170-177 | `pid: u32, mascara: usize` | Define a mascara de afinidade de um processo. |
| `alternar_modo_eficiencia` | 180-187 | `item: &ProcessoLeitura` | Alterna entre o modo de eficiencia e a prioridade normal. |
| `nome_seguro_despejo` | 190-202 | `nome_executavel: &str` | Nome seguro de despejo, trocando caracteres invalidos por sublinhado. |
| `criar_despejo_memoria` | 205-235 | `item: &ProcessoLeitura` | Cria o despejo de memoria completo na Area de Trabalho e devolve o caminho. |
| `test.nome_seguro_de_despejo` | 243-248 | none | Nome de despejo troca invalidos e cai no padrao quando fica vazio. |
| `test.descendentes_da_amostra` | 252-277 | none | Descendentes seguem a arvore da amostra e ignoram a raiz repetida. |

### `arquivo_versao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ler_cadeia_versao` | 16-102 | `caminho: &str, nome_campo: &str` | Le uma cadeia do bloco de versoes, ou texto vazio quando nao existe. |
| `obter_descricao_arquivo` | 105-107 | `caminho: &str` | Descricao do arquivo, como aparece na pagina Detalhes. |
| `obter_editor_arquivo` | 110-112 | `caminho: &str` | Empresa do executavel, quando registrada nos dados do arquivo. |
| `obter_versao_arquivo` | 115-117 | `caminho: &str` | Versao do arquivo como texto, por exemplo `2.2.0.0`. |
| `test.arquivo_inexistente_devolve_vazio` | 125-128 | none | Arquivo inexistente ou vazio devolve texto vazio, como no C#. |
| `test.sistema_traz_editor` | 133-138 | none | O proprio executavel de teste em execucao seria opaco aqui; o caminho do sistema no Windows traz empresa conhecida na maquina de referencia. |

### `assinatura.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `cache_assinatura` | 38-41 | none | Cache de assinaturas por caminho, tamanho e data do arquivo. |
| `escrever_u32` | 44-46 | `buffer: &mut [u8], deslocamento: usize, valor: u32` | Escreve um inteiro sem sinal de 32 bits num buffer zerado. |
| `escrever_ponteiro` | 49-51 | `buffer: &mut [u8], deslocamento: usize, valor: usize` | Escreve um ponteiro num buffer zerado (x64). |
| `verificar_assinatura_arquivo` | 54-70 | `caminho: &str` | Resultado cru do `WinVerifyTrust` para um arquivo (0 = assinatura valida). |
| `nome_do_publicador` | 73-81 | `assunto: &str` | Extrai o CN do assunto do certificado, ou o assunto inteiro quando nao ha CN. |
| `verificar_assinatura` | 84-130 | `caminho: &str` | Estado da assinatura digital do arquivo e nome do publicador, com cache. |
| `test.publicador_do_assunto` | 138-144 | none | O CN do assunto vira o publicador; sem CN volta o assunto aparado. |
| `test.kernel32_tem_assinatura_valida` | 148-152 | none | Arquivo do sistema tem assinatura valida e publicador na maquina de referencia. |
| `test.inexistente_nao_disponivel` | 156-160 | none | Arquivo inexistente nao esta disponivel. |

### `atalhos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `vtable` | 82-85 | `objeto: *mut c_void` | Le o primeiro campo da vtable de um objeto COM. |
| `obter_destino_atalho` | 88-102 | `caminho_atalho: &str` | Destino de um atalho `.lnk`, ou `None` quando nao foi possivel resolver. |
| `resolver` | 105-164 | `caminho_atalho: &str` | Resolve o atalho com o COM ja inicializado nesta thread. |
| `test.resolve_atalho_real` | 173-195 | none | Atalho criado pelo Windows e resolvido para o destino escolhido. |
| `test.atalho_inexistente` | 199-201 | none | Atalho inexistente devolve None. |

### `atualizador_download.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `erro_download_conexao` | 14-16 | none | Erro de download quando a conexao ou a escrita falham. |
| `erro_download_http` | 19-21 | `codigo: u16` | Erro de download quando o GitHub responde fora de 2xx. |
| `apagar_se_existir` | 24-26 | `caminho: &Path` | Apaga o arquivo baixado quando a atualizacao falha. |
| `copiar_fluxo` | 29-52 | `caminho: &Path, corpo: &mut R, total: u64, progresso: Option<&dyn Fn(u32)>` | Copia o fluxo para o arquivo avisando a porcentagem quando ha total. |
| `sha256_arquivo` | 55-72 | `caminho: &Path` | SHA-256 do arquivo em hexadecimal maiusculo. |
| `baixar_instalador` | 80-131 | `info: &InfoAtualizacao, destino: Option<&Path>, progresso: Option<&dyn Fn(u32)>` | Baixa o instalador conferindo tamanho e SHA-256; apaga o arquivo se nao conferir. |

### `atualizador_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `servidor` | 28-40 | `resposta: Vec<u8>` | Sobe um servidor local que responde uma unica requisicao. |
| `resposta_200` | 43-51 | `corpo: &[u8]` | Monta uma resposta HTTP 200 com corpo binario. |
| `destino_temporario` | 54-60 | `nome: &str` | Caminho temporario unico para o arquivo de teste. |
| `info_para` | 63-76 | `url: &str, tamanho: i64, sha256: &str` | Monta a informacao da release apontando para o servidor local. |
| `verificar_encontra_versao_nova` | 80-88 | none | Verificar encontra versao maior no JSON devolvido pelo servidor local. |
| `verificar_mesma_versao_nao_anuncia` | 92-98 | none | Versao atual igual a publicada nao anuncia atualizacao. |
| `verificar_http_404` | 102-113 | none | Resposta HTTP de erro vira mensagem com o codigo. |
| `verificar_json_invalido` | 117-126 | none | Corpo que nao e JSON vira mensagem de conexao, como no C#. |
| `listar_notas_ordena_da_mais_nova` | 135-143 | none | A lista de notas vem da mais nova para a mais antiga. |
| `listar_notas_http_404` | 147-158 | none | Erro HTTP ao carregar notas usa a mensagem propria com o codigo. |
| `baixar_confere_hash_e_progresso` | 162-181 | none | Download confere hash, grava o conteudo e avisa o progresso ate 100. |
| `baixar_hash_errado_apaga` | 185-198 | none | Hash errado apaga o arquivo e usa a mensagem do C#. |
| `baixar_tamanho_errado_apaga` | 202-216 | none | Tamanho diferente do publicado apaga o arquivo e avisa que esta incompleto. |
| `baixar_http_erro` | 220-234 | none | Erro HTTP no download usa a mensagem com codigo. |
| `baixar_sem_instalador` | 238-246 | none | Release sem instalador recusa o download antes da rede. |
| `compara_pastas_do_instalador` | 250-253 | none | Comparacao de pastas ignora caixa e barra final. |
| `iniciar_instalador_inexistente` | 257-260 | none | Caminho inexistente nao inicia instalador. |
| `sha256_arquivo_de` | 263-270 | `bytes: &[u8]` | SHA-256 de bytes conhecidos, em maiusculas. |

### `atualizador.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ErroAtualizacao.mensagem` | 54-82 | `&self, idioma: Idioma` | Texto da falha no idioma pedido, como mostrado na interface. |
| `ErroAtualizacao.fmt` | 87-89 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a mensagem em portugues para diagnosticos e testes. |
| `erro_verificar_conexao` | 95-97 | none | Erro de verificacao quando a conexao ou o JSON falham. |
| `erro_verificar_http` | 100-102 | `codigo: u16` | Erro de verificacao quando o GitHub responde fora de 2xx. |
| `url_api_ultima_release` | 105-107 | none | URL da ultima release publicada. |
| `url_api_releases` | 110-112 | none | URL da lista de releases publicadas. |
| `erro_notas_conexao` | 115-117 | none | Erro ao carregar as notas quando a conexao falha. |
| `erro_notas_http` | 120-122 | `codigo: u16` | Erro ao carregar as notas quando o GitHub responde fora de 2xx. |
| `versao_atual` | 125-131 | none | Versao do executavel em execucao, com tres partes, como `0.8.1`. |
| `obter_texto` | 134-150 | `url: &str` | Faz um GET na API do GitHub e devolve o corpo como texto. |
| `verificar_em` | 153-174 | `url: &str, versao_atual: &str` | Interpreta a resposta da API e diz se ha versao nova. |
| `verificar` | 182-184 | `versao_atual: &str` | Consulta a ultima release no GitHub e diz se ha versao nova. |
| `listar_notas_em` | 187-197 | `url: &str` | Busca a lista de releases com notas e devolve a mais nova primeiro. |
| `listar_notas` | 205-207 | none | Consulta as releases publicadas no GitHub para mostrar as notas de atualizacao. |
| `mesma_pasta` | 210-218 | `instalada: &str, base: &str` | Compara duas pastas ignorando caixa e barras finais, como no Windows. |
| `pasta_instalada` | 221-238 | none | Pasta de instalacao registrada no Windows, quando existir. |
| `esta_instalado` | 241-252 | none | Diz se o executavel em execucao esta na pasta registrada da instalacao. |
| `iniciar_instalador` | 255-265 | `caminho: &str` | Inicia o instalador em modo silencioso; quem chama fecha o app em seguida. |

### `bandeja.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `comando_do_id` | 23-29 | `id: u32` | Traduz o id do item de menu para a acao correspondente. |
| `nome_classe` | 78-81 | none | Nome da classe da janela de mensagens, mantido vivo em UTF-16. |
| `mostrar_menu` | 84-118 | `janela: *mut c_void, estado: &EstadoBandeja` | Mostra o menu suspenso e envia a acao escolhida. |
| `procedimento_janela` | 121-163 | `janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize` | Procedimento da janela de mensagens da bandeja. |
| `registrar_classe` | 166-187 | `instancia: *mut c_void` | Registra a classe uma unica vez por processo. |
| `carregar_icone` | 190-215 | none | Carrega o icone do proprio executavel; devolve tambem se deve ser destruido. |
| `Bandeja.nova` | 229-273 | none | Cria a janela de mensagens e carrega o icone, ainda sem mostrar. |
| `Bandeja.definir_textos` | 276-291 | `&self, abrir: &str, sair: &str, dica: &str` | Define os textos do menu e da dica no idioma atual. |
| `Bandeja.dados` | 294-325 | `&self` | Estrutura com o texto e o icone usados nas mensagens da bandeja. |
| `Bandeja.mostrar` | 328-336 | `&self` | Mostra o icone na bandeja; falso quando a barra de tarefas nao responde. |
| `Bandeja.ocultar` | 338-344 | `&self` | Esconde o icone da bandeja. |
| `Bandeja.tentar_comando` | 346-348 | `&self` | Comando escolhido no menu desde a ultima consulta, se houver. |
| `Bandeja.drop` | 352-376 | `&mut self` | Remove o icone, destroi a janela e libera o estado. |
| `test.comando_do_menu` | 383-387 | none | Os ids do menu viram as duas acoes da bandeja. |
| `test.cria_mostra_e_destroi` | 390-399 | none | Criar, mostrar (quando houver barra de tarefas) e destruir nao falha. |

### `certificado_nome.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `selecionar_certificado_assinante` | 46-100 | `armazenado: *mut c_void` | Escolhe o certificado assinante (folha) entre os do armazenado. |
| `nome_emissor` | 103-123 | `certificado: *const CertContext, armazenado: *mut c_void` | Nome do assunto do certificado emissor deste certificado, quando no pacote. |
| `nome_simples_assunto` | 126-140 | `certificado: *const CertContext` | Nome simples do assunto do certificado, como a_CN_. |
| `nome_simples_com_flags` | 143-145 | `certificado: *const CertContext, flags: u32` | Nome simples do assunto com as flags informadas. |
| `nome_com_tipo` | 148-187 | `certificado: *const CertContext, tipo: u32, flags: u32` | Nome do certificado num tipo informado (assunto ou emissor), com flags. |
| `nome_rdn` | 190-230 | `certificado: *const CertContext, oid: &str` | Valor de um atributo RDN do assunto pelo OID em texto, como reserva. |
| `cadeia_confiavel` | 233-269 | `certificado: *const CertContext` | Verdadeiro quando a cadeia do certificado monta sem erro de confianca. |

### `certificado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `PacoteCertificado.drop` | 69-88 | `&mut self` | Libera certificado, mensagem e armazenado abertos. |
| `abrir_certificado` | 92-152 | `caminho: &str` | Abre o primeiro certificado do arquivo assinado, quando existir. |
| `diagnostico` | 155-196 | `caminho: &str` | Diagnostico curto de assinatura para sondas: codigo, assunto e cadeia. |

### `contadores_pdh.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ContadoresPdh.new` | 71-84 | none | Abre a consulta PDH vazia. |
| `ContadoresPdh.registrar` | 87-92 | `&mut self, categoria: &str, contador: &str` | Registra um par categoria e contador para a proxima coleta. |
| `ContadoresPdh.coletar` | 95-103 | `&mut self` | Expande instancias quando preciso e coleta todos os contadores. |
| `ContadoresPdh.instancias` | 106-115 | `&self, categoria: &str` | Instancias conhecidas da categoria na ultima expansao. |
| `ContadoresPdh.ler` | 118-143 | `&self, categoria: &str, contador: &str, instancia: &str` | Le o valor formatado de um contador, ou zero quando nao existe. |
| `ContadoresPdh.tentar_pid` | 146-153 | `instancia: &str` | PID de um nome de instancia de GPU (`pid_1234_luid_...`). |
| `ContadoresPdh.atualizar_instancias_se_preciso` | 156-234 | `&mut self` | Atualiza o conjunto de instancias e os contadores de cada categoria. |
| `ContadoresPdh.fechar` | 237-247 | `&mut self` | Fecha a consulta uma unica vez. |
| `ContadoresPdh.default` | 252-254 | none | Consulta PDH nova, como `new`. |
| `ContadoresPdh.drop` | 259-261 | `&mut self` | Fecha a consulta ao descartar o amostrador. |
| `enumerar_instancias` | 265-318 | `categoria: &str` | Enumera as instancias de uma categoria com `PdhEnumObjectItemsW`. |
| `nome_objeto_localizado` | 322-352 | `ingles: &str` | Traduz o nome ingles de um objeto de desempenho para o nome localizado do Windows, consultando as tabelas do Perflib uma unica vez. |
| `dividir_multi_string` | 355-369 | `buffer: &[u16]` | Divide uma cadeia multipla terminada em zero duplo em textos. |
| `test.tenta_pid_da_instancia` | 377-385 | none | Nome de instancia de GPU com PID e sem PID segue o C#. |

### `desempenho_discos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `DesempenhoSampler.ler_discos` | 23-126 | `&mut self` | Discos fisicos com taxas, atividade, letras, tipo e temperatura. |
| `indice_da_instancia` | 130-137 | `instancia: &str` | Numero do disco fisico na primeira parte numerica do nome da instancia. |

### `desempenho_sampler.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `DesempenhoSampler.new` | 29-41 | none | Amostrador novo, sem contadores registrados. |
| `DesempenhoSampler.amostrar` | 44-78 | `&mut self` | Leitura completa da pagina Desempenho em um instante. |
| `DesempenhoSampler.ler_cpu_total` | 81-89 | `&self` | Uso total de CPU em percentual, limitado entre 0 e 100. |
| `DesempenhoSampler.ler_memoria` | 92-114 | `&self, leitura: &mut DesempenhoLeitura` | Preenche os campos de memoria a partir das APIs do Windows. |
| `DesempenhoSampler.ler_velocidade_cpu` | 117-125 | `&mut self` | Velocidade atual da CPU em GHz, com reserva no registro. |
| `DesempenhoSampler.ler_gpu` | 128-213 | `&mut self, leitura: &mut DesempenhoLeitura` | Le GPU pelos contadores PDH e completa pelo nvidia-smi a cada 5 s. |
| `DesempenhoSampler.ler_redes` | 216-235 | `&self` | Adaptadores de rede com taxas de envio e recebimento do PDH. |
| `DesempenhoSampler.default` | 240-242 | none | Amostrador novo, como `new`. |
| `caminho_nvidia_smi` | 246-262 | none | Caminho do `nvidia-smi.exe` no sistema, quando instalado. |
| `executar_nvidia_smi` | 265-268 | `argumentos: &str` | Executa o `nvidia-smi` com os argumentos pedidos e devolve a saida. |

### `diagnostico.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `agora_formatado` | 29-48 | none | Data e hora local no formato do C#, como `2026-12-30 20:15:03`. |
| `caminho_padrao` | 51-56 | none | Caminho padrao do log dentro da pasta de configuracoes do aplicativo. |
| `registrar_em` | 59-85 | `caminho: &Path, contexto: &str, mensagem: &str` | Rotaciona o log quando passou do limite e acrescenta uma linha. |
| `registrar` | 88-90 | `contexto: &str, mensagem: &str` | Registra uma falha; nunca lanca excecao nem derruba o aplicativo. |
| `test.pasta_temporaria` | 98-104 | `nome: &str` | Pasta temporaria unica para cada teste. |
| `test.registra_linha_com_contexto` | 108-116 | none | Registrar cria pasta e arquivo com data, contexto e mensagem. |
| `test.rotaciona_log_grande` | 120-133 | none | Arquivo acima do limite vira .antigo e o novo comeca pequeno. |

### `discos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `abrir_dispositivo` | 35-54 | `caminho: &str` | Abre um caminho de dispositivo com acesso zero e compartilhamento total. |
| `ioctl` | 57-81 | `handle: Handle, codigo: u32, entrada: &[u8], saida: &mut [u8]` | Executa um IOCTL de entrada e saida buffers, devolvendo os bytes lidos. |
| `texto_ansi` | 84-95 | `buffer: &[u8], deslocamento: i32` | Le uma cadeia ANSI terminada em zero dentro de um buffer. |
| `nome_barramento` | 98-111 | `tipo: u32` | Nome do barramento a partir do enum STORAGE_BUS_TYPE. |
| `consultar_propriedade` | 114-119 | `handle: Handle, propriedade: u32, saida: &mut [u8]` | Consulta a propriedade de um dispositivo de armazenamento. |
| `ler_info_disco` | 122-191 | `indice: u32` | Le as informacoes de um disco fisico pelo numero informado. |
| `letras_por_disco` | 194-241 | none | Mapa de numero do disco fisico para as letras de unidade montadas. |
| `test.disco_zero_tem_info` | 249-252 | none | O disco do sistema aparece na tabela real com capacidade e modelo. |
| `test.letras_tem_c` | 256-262 | none | Letras de unidade montadas apontam para algum disco fisico. |
| `test.disco_inexistente` | 266-268 | none | Disco inexistente devolve None sem erro. |

### `elevacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ErroElevacao.fmt` | 72-74 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a explicacao em portugues para diagnosticos. |
| `ErroElevacao.mensagem` | 79-91 | `&self, idioma: Idioma` | Texto para a interface no idioma pedido. |
| `processo_elevado` | 97-121 | none | Verdadeiro quando o token do processo atual esta elevado. |
| `reabrir_elevado` | 129-174 | none | Reabre o executavel atual com o verbo runas, preservando pasta e argumentos. |
| `avisar_erro` | 177-194 | `erro: &ErroElevacao, idioma: Idioma` | Mostra uma caixa de mensagem nativa quando nao e possivel reabrir elevado. |
| `test.cancelamento_tem_mensagem` | 203-212 | none | Erro de cancelamento explica que a elevacao nao foi concluida. |

### `energia_cpu.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `velocidade_cpu_ghz` | 24-52 | none | Frequencia atual da CPU em GHz pelo `CallNtPowerInformation` nivel 11. |
| `frequencia_registro_ghz` | 55-57 | none | Frequencia nominal da CPU gravada no registro, em GHz. |
| `frequencia_registro_mhz` | 60-63 | none | Frequencia nominal da CPU gravada no registro, em MHz. |
| `frequencia_maxima_mhz` | 66-94 | none | Maior frequencia maxima informada pela energia do Windows, em MHz. |
| `test.velocidade_disponivel` | 102-112 | none | A velocidade atual ou a do registro responde na maquina de referencia. |

### `gpu_nvapi.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ThermalSensors.default` | 34-41 | none | Estrutura zerada com a versao de tamanho esperada pelo NVAPI. |
| `fn_sensores_termicos` | 48-56 | none | Resolve o ponteiro da funcao privada de sensores termicos uma unica vez. |
| `GpuNvapi.abrir` | 67-91 | none | Inicializa o NVAPI, abre o primeiro GPU fisico e descobre a mascara termica. |
| `GpuNvapi.nome` | 94-96 | `&self` | Nome completo do GPU informado pelo driver. |
| `GpuNvapi.temperaturas` | 99-159 | `&self` | Lista as temperaturas da GPU com nomes amigaveis. |
| `chamar_sensores_termicos` | 163-174 | `gpu: &PhysicalGpu, mascara: u32, dados: &mut ThermalSensors` | Chama a funcao de sensores termicos com a mascara informada. |
| `test.lista_temperaturas_reais` | 182-193 | none | Na maquina de referencia o NVAPI lista as temperaturas da GPU. |
| `test.funcao_termica_existe` | 197-200 | none | A funcao privada de sensores termicos existe no driver. |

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

### `hawk_instalador.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `erro_arquivo` | 29-34 | `caminho: &Path, motivo: &std::io::Error` | Monta o erro de arquivo com o caminho e o motivo original. |
| `caminho_driver_de` | 37-42 | `valor: Option<OsString>` | Resolve o caminho do driver a partir do valor da variavel. |
| `caminho_driver` | 45-47 | none | Caminho do driver, respeitando a variavel de ambiente GT_HAWK_SYS. |
| `caminho_temporario` | 50-60 | `destino: &Path` | Nome temporario no mesmo diretorio do destino, para troca atomica. |
| `garantir_arquivo` | 68-117 | `caminho: &Path, bytes: &[u8]` | Garante o arquivo do driver no caminho pedido sem sobrescrever um existente. |
| `garantir_driver` | 124-126 | `bytes: &[u8]` | Grava o driver embutido no caminho configurado para esta maquina. |
| `test.pasta_temporaria` | 133-139 | `nome: &str` | Cria uma pasta temporaria unica para o teste. |
| `test.Limpeza.drop` | 146-148 | `&mut self` | Apaga a pasta criada pelo teste. |
| `test.grava_driver_quando_arquivo_nao_existe` | 153-159 | none | O driver e criado com as pastas necessarias e os bytes exatos. |
| `test.nao_sobrescreve_driver_existente` | 163-171 | none | Um arquivo existente nao e substituido. |
| `test.sem_bytes_nao_cria_arquivo` | 175-181 | none | Sem bytes embutidos nada e criado. |
| `test.destino_pasta_e_recusado` | 185-190 | none | Uma pasta no destino e recusada em vez de sobrescrita. |
| `test.caminho_do_driver_usa_variavel_quando_valida` | 194-204 | none | O caminho padrao e usado sem a variavel e a variavel vazia. |

### `historico_sampler.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ComSrum.iniciar` | 49-55 | none | Inicializa o COM multimodelo; so finaliza se esta chamada inicializou. |
| `ComSrum.drop` | 60-67 | `&mut self` | Finaliza o COM quando a inicializacao teve sucesso. |
| `sid_usuario_atual` | 71-120 | none | SID do usuario atual como texto `S-1-...`, ou `None` quando indisponivel. |
| `mapa_dispositivos` | 123-150 | none | Mapa de caminhos de dispositivo (`\Device\HarddiskVolume3`) para letras. |
| `ciclos_por_segundo` | 153-161 | none | Ciclos por segundo do contador de CPU, como o C# calcula. |
| `ler_escopo` | 164-179 | `inicio_unix: i64, fim_unix: i64, escopo: u32, destino: &mut Vec<RegistroUsoSrum>` | Le um escopo do SRUM acrescentando os tres provedores. |
| `ler` | 182-225 | `agora_unix: Option<i64>` | Le os ultimos 30 dias do SRUM e agrega por aplicativo. |
| `test.ciclos_e_sid` | 233-237 | none | Ciclos por segundo e SID atual respondem no Windows real. |
| `test.le_historico_real` | 241-246 | none | Leitura real do SRUM devolve itens com nomes e caminhos. |

### `http.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `agente` | 26-37 | `segundos_total: u64, segundos_leitura: u64` | Agente com limite total, de conexao e de leitura em segundos. |
| `obter` | 40-65 | `url: &str, cabecalhos: &[(&str, &str)], agente: &ureq::Agent` | Faz um GET e devolve a resposta sem consumir o corpo. |

### `icones.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `RecursosIcone.drop` | 109-122 | `&mut self` | Libera os bitmaps e o DC uma unica vez. |
| `cabecalho` | 126-140 | `largura: u32, altura: u32, bits: u16` | Monta o cabecalho de um bitmap de 32 bits ou de mascara de 1 bit. |
| `converter_icone` | 143-261 | `icone: *mut c_void` | Converte um HICON em RGBA usando a cor e a mascara do proprio icone. |
| `carregar_icone` | 264-286 | `arquivo: &str` | Extrai o primeiro icone do arquivo como HICON; quem chama deve destruir. |
| `icone_do_arquivo` | 289-300 | `arquivo: &str` | Extrai o primeiro icone do arquivo em RGBA, sem cache. |
| `cache` | 303-306 | none | Cache de icones por caminho, como o IconeProvider do C#. |
| `obter_icone` | 309-327 | `arquivo: &str` | Extrai o icone do arquivo reaproveitando o resultado em cache. |
| `test.arquivo_vazio_ou_inexistente` | 335-338 | none | Caminho vazio ou inexistente nao produz imagem. |
| `test.icone_real_do_explorer` | 342-362 | none | O Explorer tem icone real com parte transparente e parte visivel. |
| `test.cache_devolve_mesmo_icone` | 366-371 | none | O cache devolve a mesma imagem na segunda leitura. |

### `idioma_sistema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tag_do_idioma_do_windows` | 16-45 | none | Primeira etiqueta da lista de idiomas de exibicao preferidos do Windows. |
| `primeiro_idioma` | 48-51 | `buffer: &[u16]` | Extrai a primeira cadeia terminada em zero de um buffer de idiomas. |
| `test.primeiro_idioma_da_lista` | 59-66 | none | A lista de idiomas do Windows vem separada por zeros e vale a primeira. |

### `info_sistema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `caches_por_nivel` | 25-72 | `buffer: &[u8]` | Bytes de cache por nivel presentes na maquina (10 = nucleos, 20 = L2, 30 = L3). |
| `caches_sistema` | 75-92 | none | Le os registros de cache do Windows e devolve (L1, L2, L3) em KB. |
| `contar_nucleos_fisicos` | 95-127 | none | Conta os nucleos fisicos pelos registros de processador do Windows. |
| `adaptador_video` | 130-147 | none | Nome e versao do driver da placa de video pela classe de adaptadores. |
| `versao_windows` | 150-170 | none | Versao do Windows como o C# mostrava: nome, edicao e build. |
| `ler` | 173-228 | none | Le todas as informacoes estaticas do sistema. |
| `test.info_real_preenchida` | 236-247 | none | Leitura real preenche CPU, GPU, placa e Windows na maquina de referencia. |

### `inicializacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `expandir_ambiente` | 24-39 | `texto: &str` | Expande variaveis de ambiente como `%SystemRoot%` num caminho. |
| `extrair_caminho` | 42-54 | `comando: &str` | Extrai o executavel de uma linha de comando, expandindo variaveis. |
| `ler_aprovados` | 57-79 | none | Valores aprovados lidos das chaves StartupApproved (true = habilitado). |
| `habilitado` | 82-91 | `nome: &str, aprovados: &HashMap<String, bool>` | Verdadeiro quando o item esta habilitado segundo o mapa de aprovados. |
| `ler_run` | 94-125 | `raiz: RaizRegistro, subchave: &str, origem: &str, aprovados: &HashMap<String, bool>, itens: &mut Vec<ItemInicializacao>` | Le uma chave Run e acrescenta os itens encontrados. |
| `ler_pasta_inicio` | 128-169 | `pasta: &Path, origem: &str, aprovados: &HashMap<String, bool>, itens: &mut Vec<ItemInicializacao>` | Le os atalhos `.lnk` de uma pasta de inicializacao. |
| `pasta_inicio` | 172-183 | `comum: bool` | Pasta de inicializacao do usuario ou de todos os usuarios. |
| `ler_inicializacao` | 186-200 | none | Le todos os aplicativos de inicializacao, ordenados por nome. |
| `valor_aprovado` | 203-207 | `habilitado_atualmente: bool` | Bytes gravados em StartupApproved para inverter a decisao atual. |
| `alternar_inicializacao` | 210-228 | `item: &ItemInicializacao` | Habilita ou desabilita um item de inicializacao pela chave StartupApproved. |
| `test.extrai_caminho` | 236-241 | none | Caminho com aspas e sem aspas e extraido como no C#. |
| `test.bytes_aprovados` | 245-249 | none | Bytes de aprovacao: 3 para desabilitar e 2 para habilitar. |
| `test.le_inicializacao_real` | 253-264 | none | A leitura real devolve itens coerentes e ordenados. |

### `janela.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `escuro_pelo_valor` | 105-107 | `valor: Option<u32>` | Interpreta o valor de AppsUseLightTheme: zero e tema escuro. |
| `tema_do_sistema_escuro` | 110-117 | none | Verdadeiro quando o Windows esta no tema escuro para aplicativos. |
| `aplicar_modo_escuro_na_moldura` | 120-135 | `janela: isize, escuro: bool` | Aplica a moldura escura (ou clara) na janela; falha nao quebra o aplicativo. |
| `carregar_icone_do_recurso` | 138-157 | `largura: i32, altura: i32` | Carrega um dos tamanhos do icone embutido no executavel (recurso 1). |
| `icones_da_janela` | 160-176 | none | Carrega os icones grande e pequeno uma unica vez por processo. |
| `aplicar_icone_na_janela` | 179-201 | `janela: isize` | Aplica o icone do proprio executavel na barra de tarefas e no Alt+Tab. |
| `primeiro_plano_e_do_processo_atual` | 206-220 | none | Diz se a janela em primeiro plano pertence a este processo. |
| `rgb_de_colorref` | 240-245 | `valor: u32` | Converte um COLORREF (0x00BBGGRR) em RGB (0x00RRGGBB). |
| `cores_do_sistema` | 248-260 | none | Le as cores de sistema usadas quando o alto contraste esta ativo. |
| `alto_contraste_ativo` | 270-286 | none | Verdadeiro quando o Windows esta no modo de alto contraste. |
| `trazer_para_frente` | 289-298 | `janela: isize` | Restaura e traz para frente uma janela pelo handle nativo. |
| `procedimento_minimo` | 301-330 | `janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize` | Trata o tamanho minimo da janela e repassa o resto ao procedimento anterior. |
| `limitar_tamanho_minimo` | 333-353 | `janela: isize, largura: i32, altura: i32` | Garante que a janela nao fique menor que o tamanho informado em pixels logicos. |
| `test.interpreta_tema_pelo_registro` | 361-365 | none | Zero no registro significa tema escuro; ausente ou diferente e claro. |
| `test.moldura_sem_janela_nao_falha` | 369-374 | none | Sem janela, aplicar a moldura apenas devolve falso. |
| `test.consultas_reais_respondem` | 378-384 | none | As consultas reais respondem sem entrar em panico. |
| `test.converte_cor_de_sistema` | 388-391 | none | COLORREF (0x00BBGGRR) vira RGB (0x00RRGGBB). |

### `linha_comando.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `obter_linha_comando` | 25-88 | `pid: u32` | Linha de comando do processo, ou `None` quando o Windows nega o acesso. |
| `test.linha_do_processo_atual` | 96-99 | none | A linha de comando do proprio processo de teste esta disponivel. |
| `test.linha_de_pid_inexistente` | 103-105 | none | PID inexistente devolve None sem erro. |

### `nvidia_smi.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `executar` | 15-50 | none | Uma chamada ao nvidia-smi com temperatura, clocks e potencia. |

### `pawnio_instalador.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ErroInstalacaoPawnio.mensagem` | 28-43 | `&self, idioma: Idioma` | Texto para a interface no idioma pedido. |
| `ErroInstalacaoPawnio.fmt` | 48-50 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a mensagem em portugues para diagnosticos. |
| `gravar_temporario` | 56-82 | `bytes: &[u8]` | Grava os bytes em arquivo temporario unico e devolve o caminho. |
| `instalar` | 85-99 | `bytes_setup: &[u8]` | Instala o PawnIO a partir dos bytes embutidos e devolve o codigo de saida. |
| `test.sem_bytes_embutidos_recusa` | 107-111 | none | Sem bytes embutidos, a instalacao falha com a orientacao do winget. |

### `pawnio.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ultimo_erro_windows` | 65-71 | none | Le o ultimo erro do Windows na thread atual. |
| `para_wide` | 74-76 | `texto: &str` | Converte um texto para UTF-16 terminado em zero. |
| `PawnIo.abrir` | 89-108 | none | Abre o dispositivo do driver. |
| `PawnIo.carregar_modulo` | 115-134 | `&self, binario: &[u8]` | Carrega um binario de modulo no executor. |
| `PawnIo.executar` | 141-191 | `&self, nome: &str, entrada: &[i64], saida_len: usize` | Executa uma funcao do modulo carregado. |
| `PawnIo.drop` | 196-204 | `&mut self` | Fecha o handle do PawnIO uma unica vez. |
| `caminho_do_driver` | 219-226 | `image_path: &str` | Converte `\SystemRoot\...` no caminho completo do arquivo do driver. |
| `detectar_pawnio` | 229-247 | none | Detecta instalacao, versao e execucao do driver PawnIO. |
| `precisa_instalar_pawnio` | 250-268 | `instalado: bool, versao: &str` | Verdadeiro quando o PawnIO esta ausente ou abaixo da versao 2.0. |
| `precisa_reparar_pawnio` | 271-273 | `instalado: bool, falhou_abertura: bool` | Verdadeiro quando o PawnIO esta instalado mas nao abriu o dispositivo. |
| `erro_indica_reparo` | 276-278 | `erro: &ErroSensor` | Verdadeiro quando a falha indica que o dispositivo do PawnIO nao abriu. |
| `test.regra_de_instalacao` | 286-291 | none | Regras do C# para precisar instalar o PawnIO. |
| `test.regra_de_reparo` | 295-300 | none | Instalado e sem abrir o dispositivo pede reparo; ausente nao. |
| `test.erro_de_abertura_indica_reparo` | 304-311 | none | So a falha ao abrir o dispositivo pede reinstalacao do driver. |
| `test.deteccao_real` | 315-320 | none | Na maquina de referencia o driver esta instalado e com versao 2.x. |

### `placa_hawk.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SensorPlacaHawk.abrir` | 52-122 | `caminho_sys: &Path` | Sobe o servico, abre o dispositivo, inicializa a sessao e registra o chip. |
| `SensorPlacaHawk.handle_chip` | 125-127 | `&self` | Handle do transporte registrado para este chip. |
| `SensorPlacaHawk.inicializacao` | 130-132 | `&self` | Resultado devolvido pela inicializacao da sessao. |
| `SensorPlacaHawk.hawk` | 135-137 | `&self` | Acesso ao cliente do driver, para diagnostico. |
| `SensorPlacaHawk.ler_registrador_cru` | 140-144 | `&self, registrador: u8` | Le um registrador cru do endereco base, para diagnostico. |
| `SensorPlacaHawk.ler` | 147-212 | `&self` | Le o instante atual de temperaturas e ventoinhas. |

### `processo_amostragem.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ProcessoSampler.amostrar` | 20-298 | `&mut self, nome_completo: bool` | Leitura completa dos processos e dos totais do sistema. |

### `processo_conta.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `obter_conta` | 32-98 | `pid: u32` | Dominio e nome crus da conta do processo, sem traducao. |
| `obter_usuario` | 101-104 | `pid: u32` | Usuario do processo ja traduzido para os nomes conhecidos. |
| `obter_arquitetura` | 107-134 | `pid: u32` | Arquitetura do processo, como `x64` ou `x86`. |
| `test.conta_especial_e_caminho_atual` | 142-146 | none | A conta dos PIDs especiais e o caminho do processo atual seguem o C#. |

### `processo_detalhes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ler` | 47-137 | `pid: u32, inicio_ticks: i64, amostra: &[ProcessoLeitura]` | Le linha de comando, pai, filhos, servicos e assinatura de um processo. |
| `test.detalhes_do_processo_atual` | 145-150 | none | Detalhes do processo atual trazem caminho e assinatura do sistema. |
| `test.detalhes_de_pid_inexistente` | 154-156 | none | PID inexistente devolve None. |

### `processo_externo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `comando_oculto` | 13-17 | `programa: impl AsRef<OsStr>` | Monta um comando que nao abre janela de console no Windows. |
| `executar` | 20-65 | `caminho: &str, argumentos: &str, tempo_limite_ms: u32` | Devolve a saida padrao aparada, ou `None` em erro ou estouro de tempo. |
| `dividir_comando` | 68-93 | `comando: &str` | Divide uma linha de comando respeitando aspas, como o `DividirComando` do C#. |
| `test.executa_e_le_saida` | 104-107 | none | Processo externo rapido devolve a saida aparada. |
| `test.respeita_limite_de_tempo` | 111-116 | none | Processo externo lento e encerrado no limite, sem esperar o fim. |
| `test.divide_respeitando_aspas` | 120-127 | none | A divisao de comando respeita aspas e espacos. |

### `processo_nativo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `HandleGuard.novo` | 38-40 | `handle: Handle` | Envolve um handle recem-aberto. |
| `HandleGuard.bruto` | 43-45 | `&self` | Handle cru para as chamadas seguintes. |
| `HandleGuard.drop` | 50-58 | `&mut self` | Fecha o handle uma unica vez. |
| `abrir_processo` | 62-70 | `pid: u32, acesso: u32` | Abre um processo com o acesso pedido, se o Windows permitir. |
| `u16_inicio` | 73-75 | `buffer: &[u8]` | Le um `u16` do inicio do buffer. |
| `u32_em` | 78-85 | `buffer: &[u8], deslocamento: usize` | Le um `u32` na posicao informada. |
| `u64_em` | 88-92 | `buffer: &[u8], deslocamento: usize` | Le um `u64` na posicao informada. |
| `decodificar_bytes_utf16` | 95-101 | `bytes: &[u8]` | Decodifica bytes UTF-16 (2 por unidade) em texto. |
| `decodificar_cstring` | 104-107 | `unidades: &[u16]` | Decodifica unidades UTF-16 ate o primeiro zero. |
| `consultar_processo` | 110-121 | `handle: Handle, classe: i32, tamanho: usize` | Consulta `NtQueryInformationProcess` num buffer novo. |
| `obter_caminho_imagem` | 124-164 | `pid: u32` | Caminho completo da imagem do processo, convertido para letra de unidade. |
| `obter_caminho_completo` | 167-194 | `pid: u32` | Caminho DOS direto por `QueryFullProcessImageNameW`. |
| `converter_caminho_dispositivo` | 197-228 | `caminho: &str` | Converte um caminho de dispositivo `\Device\...` para `C:\...` quando possivel. |
| `obter_quantidade_identificadores` | 231-242 | `pid: u32` | Quantidade de identificadores abertos pelo processo. |
| `obter_processo_pai` | 245-256 | `pid: u32` | Identificador do processo pai. |
| `obter_io` | 259-270 | `pid: u32` | Bytes lidos e escritos acumulados pelo processo. |
| `test.caminho_dos_nao_muda` | 278-280 | none | Caminho DOS ja convertido nao muda. |

### `processo_recursos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `FileTime.para_i64` | 16-18 | `self` | Valor como inteiro de 64 bits. |
| `FileTime.de_ticks` | 21-27 | `ticks: i64` | Monta um `FILETIME` a partir dos ticks. |
| `obter_tempos` | 131-157 | `pid: u32` | Inicio em FILETIME e ticks de CPU (kernel + usuario) do processo. |
| `obter_memorias` | 160-194 | `pid: u32` | Conjunto de trabalho e memoria privada do processo. |
| `obter_sessao` | 197-206 | `pid: u32` | Sessao do Windows do processo. |
| `obter_classe_prioridade` | 209-218 | `pid: u32` | Classe de prioridade crua do Windows, quando legivel. |
| `totais_memoria_fisica` | 221-242 | none | Memoria fisica total e em uso, do `GlobalMemoryStatusEx`. |
| `performance_sistema` | 245-277 | none | Contadores globais de memoria, processo e threads do sistema. |
| `componentes_agora_local` | 280-294 | none | Componentes da hora local atual: ano, mes, dia, hora, minuto e segundo. |
| `formatar_filetime_local` | 297-318 | `ticks: i64` | Formata um FILETIME como data e hora locais `dd/MM/aaaa HH:mm:ss`. |
| `test.arquivo_zero_e_agora_local` | 326-331 | none | FILETIME zero formata vazio e a hora local atual tem ano plausivel. |

### `processo_sampler_contadores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ProcessoSampler.ler_gpu_por_pid` | 12-42 | `&mut self` | Memoria dedicada e motor de GPU somados por PID. |
| `ProcessoSampler.ler_rede_total` | 45-56 | `&self, itens: &[ProcessoLeitura]` | Taxa total de rede pelo PDH, ou a soma das linhas quando ele nao responde. |
| `ProcessoSampler.ler_totais_pdh` | 59-67 | `&self` | Totais de CPU e disco ja coletados nesta amostra. |

### `processo_sampler_info.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `prioridade_texto_base` | 12-21 | `prioridade_base: i32` | Texto de prioridade a partir da prioridade base do retrato. |
| `classe_prioridade_texto` | 24-34 | `classe: u32` | Texto e modo de eficiencia a partir da classe do Windows. |
| `nome_conta` | 37-40 | `pid: u32, completo: bool` | Nome de conta exibido para o processo, curto ou completo. |
| `ProcessoSampler.obter_info` | 45-107 | `&mut self, registro: &ProcessoSnapshot, inicio_ticks: i64, nome_completo: bool` | Informacoes estaveis do processo, com cache por PID, inicio e modo de conta. |

### `processo_sampler.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ms_desde` | 63-65 | `inicio: Instant` | Milissegundos decorridos desde um instante. |
| `etapas_ligadas` | 68-72 | none | Verdadeiro quando o diagnostico por etapas esta ligado por GT_DEBUG_ETAPAS. |
| `registrar_etapa` | 75-79 | `mensagem: std::fmt::Arguments<'_>` | Escreve uma marca de etapa quando o diagnostico esta ligado. |
| `ProcessoSampler.new` | 83-102 | none | Amostrador novo, sem abrir a sessao ETW ate a primeira amostra. |
| `ProcessoSampler.rede_disponivel` | 105-107 | `&self` | Verdadeiro quando a rede por processo esta disponivel. |
| `ProcessoSampler.pausar_rede` | 110-117 | `&mut self` | Encerra a sessao ETW de rede; a proxima amostra a recria. |
| `ProcessoSampler.default` | 124-126 | none | Amostrador novo, como `new`. |
| `test.amostra_contem_processo_atual` | 135-145 | none | A amostra real contem o processo de teste e totais coerentes. |

### `rede_etw.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tentar_tipos` | 39-65 | `parser: &Parser, nome: &str` | Tenta ler o campo nos tipos inteiros suportados, como o `ParaLong` do C#. |
| `ler_campo` | 68-80 | `parser: &Parser, campo: CampoEscolhido` | Le o campo ja descoberto no tipo conhecido. |
| `ler_pid_payload` | 83-93 | `parser: &Parser` | PID do payload do evento de rede (`PID`), com reserva para variantes de nome. |
| `acumular` | 96-163 | `bytes: &Arc<Mutex<HashMap<u32, i64>>>, cache: &Arc<Mutex<HashMap<String, Option<CampoEscolhido>>>>, registro: &EventRecord, localizador: &SchemaLocator` | Acumula os bytes de um evento de rede no mapa compartilhado. |
| `RedePorProcessoEtw.new` | 175-225 | none | Limpa sessoes orfas e abre a sessao ETW de rede. |
| `RedePorProcessoEtw.ler_bytes_por_segundo` | 228-238 | `&mut self, segundos: f64` | Bytes por segundo por PID desde a ultima leitura, esvaziando a fila. |
| `RedePorProcessoEtw.parar` | 241-246 | `&mut self` | Encerra a sessao ETW (janela minimizada ou escondida). |
| `RedePorProcessoEtw.default` | 251-253 | none | Sessao ETW nova, como `new`. |
| `RedePorProcessoEtw.drop` | 258-260 | `&mut self` | Encerra a sessao ao descartar o amostrador. |
| `eh_sessao_orfa` | 264-275 | `nome_sessao: &str, pid_atual: u32, pids_vivos: &HashSet<u32>` | Verdadeiro para sessao deste programa cujo PID nao esta vivo. |
| `limpar_sessoes_orfas` | 278-313 | none | Encerra sessoes ETW deixadas por execucoes encerradas a forca. |
| `test.sessao_orfa` | 321-333 | none | Sessao orfa: PID morto e este programa, nao a sessao propria nem outro nome. |

### `registro_valores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ChaveRegistro.texto` | 10-50 | `&self, nome: &str` | Le um valor de texto da chave, sem expandir variaveis de ambiente. |
| `ChaveRegistro.dword` | 53-74 | `&self, nome: &str` | Le um valor DWORD da chave. |
| `ChaveRegistro.qword` | 77-98 | `&self, nome: &str` | Le um valor QWORD da chave. |
| `ChaveRegistro.multi_string` | 101-151 | `&self, nome: &str` | Le um valor REG_MULTI_SZ da chave, como as tabelas do Perflib. |
| `ChaveRegistro.binario` | 154-193 | `&self, nome: &str` | Le um valor binario da chave. |
| `ChaveRegistro.definir_binario` | 196-210 | `&self, nome: &str, dados: &[u8]` | Grava um valor binario na chave. |
| `ChaveRegistro.valores_nomes` | 213-261 | `&self` | Lista os nomes dos valores da chave, em ordem de enumeracao. |

### `registro.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `RaizRegistro.handle` | 31-36 | `self` | Handle nativo da raiz. |
| `para_wide` | 98-100 | `texto: &str` | Converte um texto para UTF-16 terminado em zero. |
| `ChaveRegistro.abrir` | 109-111 | `subchave: &str` | Abre uma subchave de HKLM com acesso de leitura. |
| `ChaveRegistro.abrir_em` | 114-132 | `raiz: RaizRegistro, subchave: &str` | Abre uma subchave de uma raiz com acesso de leitura. |
| `ChaveRegistro.criar_em` | 135-159 | `raiz: RaizRegistro, subchave: &str` | Cria ou abre uma subchave com acesso de leitura e escrita. |
| `ChaveRegistro.subchaves` | 162-209 | `&self` | Lista os nomes das subchaves diretas, em ordem de enumeracao. |
| `ChaveRegistro.drop` | 214-222 | `&mut self` | Fecha a chave aberta uma unica vez. |
| `ler_texto` | 226-228 | `subchave: &str, nome: &str` | Le um texto direto de uma subchave de HKLM. |
| `ler_dword` | 231-233 | `subchave: &str, nome: &str` | Le um DWORD direto de uma subchave de HKLM. |
| `test.le_nome_do_processador` | 241-245 | none | O registro real traz o nome do processador da maquina de referencia. |
| `test.subchave_inexistente` | 249-251 | none | Subchave inexistente devolve None sem erro. |

### `retrato.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `u32_em` | 65-72 | `buffer: &[u8], deslocamento: usize` | Le um inteiro sem sinal de 32 bits do buffer na posicao informada. |
| `u64_em` | 75-79 | `buffer: &[u8], deslocamento: usize` | Le um inteiro sem sinal de 64 bits do buffer na posicao informada. |
| `ler_do_buffer` | 82-108 | `buffer: &[u8]` | Interpreta um buffer de `SystemProcessInformation` em registros por PID. |
| `tentar_ler` | 111-119 | none | Retrato atual do sistema, ou `None` quando a leitura nativa falha. |
| `tentar_ler_buffer` | 122-152 | none | Buffer cru do retrato atual, ou `None` quando a leitura nativa falha. |
| `primeiros_u32` | 155-157 | `buffer: &[u8], pid_procurado: u32, total: usize` | Primeiros inteiros de 32 bits da entrada de um PID, para diagnostico de sonda. |
| `primeiros_u32_deslocamento` | 160-189 | `buffer: &[u8], pid_procurado: u32, deslocamento_pid: usize, total: usize` | Primeiros inteiros de 32 bits da entrada de um PID num deslocamento informado. |
| `test.escrever_u32` | 196-198 | `buffer: &mut [u8], deslocamento: usize, valor: u32` | Escreve um inteiro sem sinal de 32 bits no buffer de teste. |
| `test.escrever_u64` | 201-203 | `buffer: &mut [u8], deslocamento: usize, valor: u64` | Escreve um inteiro sem sinal de 64 bits no buffer de teste. |
| `test.dois_processos_do_buffer` | 207-253 | none | O buffer sintético com dois processos produz os mesmos campos do C#. |

### `sampler_sensores_grupos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SensorSampler.ler_cpu` | 18-105 | `&mut self, leitura: &mut SensoresLeitura` | Sensores de temperatura, potencia e frequencia da CPU. |
| `SensorSampler.ler_placa` | 108-145 | `&mut self, leitura: &mut SensoresLeitura` | Temperaturas e ventoinhas da placa mae pelo driver Hawk. |
| `SensorSampler.ler_gpu` | 148-221 | `&mut self, leitura: &mut SensoresLeitura` | Temperaturas, clocks e potencia da GPU pelo NVAPI e nvidia-smi. |
| `SensorSampler.ler_discos` | 224-243 | `&mut self, leitura: &mut SensoresLeitura` | Temperaturas dos discos NVMe e SATA. |

### `sampler_sensores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `FalhasLeitura.acrescentar_obrigatoria` | 26-31 | `&mut self, texto: &str` | Acrescenta uma falha que deve aparecer para o usuario. |
| `FalhasLeitura.registrar_placa` | 34-39 | `&mut self, texto: &str` | Guarda a falha da placa mae apenas para o diagnostico. |
| `FalhasLeitura.publica` | 42-53 | `&self, pawnio_instalado: bool` | Texto publico, sem as falhas opcionais da placa mae. |
| `FalhasLeitura.placa` | 56-58 | `&self` | Texto das falhas da placa mae para o log. |
| `agora_unix` | 80-85 | none | Segundos Unix atuais. |
| `nome_cpu_curto` | 88-94 | `nome: &str` | Nome curto da CPU, sem marcas e sem a frequencia anexada. |
| `nome_placa_curto` | 97-115 | none | Nome curto da placa mae: fabricante resumido e produto. |
| `SensorSampler.new` | 119-136 | none | Amostrador novo, sem abrir drivers ate a primeira leitura. |
| `SensorSampler.recarregar` | 139-151 | `&mut self` | Fecha sensores e reserva de driver; a proxima leitura reabre tudo. |
| `SensorSampler.deteccao_pawnio` | 154-163 | `&mut self` | Deteccao do PawnIO em cache de 60 segundos. |
| `SensorSampler.criar_sensor` | 166-201 | `&mut self, id: &str, grupo: GrupoSensor, nome: &str, hardware: &str, valor: f64, unidade: &str, fonte: &str` | Monta uma leitura de sensor atualizando minimos e maximos. |
| `SensorSampler.cpu_curta` | 204-216 | `&mut self` | Nome curto da CPU lido uma vez do registro. |
| `SensorSampler.hardware_placa` | 219-231 | `&mut self` | Nome do hardware da placa mae para os sensores SuperIO. |
| `SensorSampler.ler` | 234-257 | `&mut self, somente_cpu_e_gpu: bool` | Leitura completa ou, com `somente_cpu_e_gpu`, apenas CPU e GPU. |
| `SensorSampler.default` | 262-264 | none | Amostrador novo, como `new`. |
| `test.nome_cpu` | 273-278 | none | Nome curto da CPU tira marcas e frequencia. |
| `test.falha_da_placa_nao_vira_mensagem_publica` | 282-296 | none | Falha opcional da placa mae nao aparece na mensagem publica. |
| `test.pawnio_ausente_continua_na_mensagem_publica` | 300-305 | none | PawnIO ausente continua sendo a mensagem publica principal. |
| `test.reparo_pawnio_persiste_na_leitura` | 309-316 | none | O aviso de reparo continua presente nas leituras seguintes. |
| `test.leitura_real_completa_e_restrita` | 320-353 | none | Leitura real completa e leitura restrita deixam grupos de fora. |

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

### `servicos_scm.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ler_cadeia_do_buffer` | 53-70 | `buffer: &[u8], ponteiro: usize` | Le uma cadeia UTF-16 terminada em zero dentro do buffer da enumeracao. |
| `obter_todos_servicos` | 73-144 | none | Todos os servicos do SCM (nome, exibicao, estado e PID) numa enumeracao so. |
| `obter_servicos_por_pid` | 147-159 | none | Servicos agrupados pelo PID hospedeiro, so com nome de exibicao. |
| `test.enumera_servicos_reais` | 167-171 | none | A enumeracao real do SCM traz servicos com nome de exibicao na maquina de referencia. |

### `servicos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `resolver_texto` | 67-89 | `texto: &str` | Resolve textos indiretos como `@%SystemRoot%\...,-1234` pelo Windows. |
| `cache_detalhes` | 92-96 | none | Cache dos detalhes de servico do registro. |
| `obter_detalhes` | 99-145 | none | Le os detalhes de todos os servicos do registro, em cache de 60 segundos. |
| `ler_servicos` | 148-178 | none | Lista os servicos com estado e PID do SCM e detalhes do registro. |
| `abrir_servico` | 181-205 | `nome: &str` | Abre o servico no SCM com os acessos necessarios para controle. |
| `iniciar` | 208-211 | `servico: Handle` | Inicia um servico. |
| `parar` | 214-226 | `servico: Handle` | Para um servico. |
| `esperar_parado` | 229-251 | `servico: Handle, limite_ms: u64` | Espera o servico parar, ate o limite em milissegundos. |
| `esperar_iniciado` | 254-276 | `servico: Handle, limite_ms: u64` | Espera o servico ficar em execucao, ate o limite em milissegundos. |
| `controlar_servico` | 279-303 | `nome: &str, acao: &str` | Controla um servico: iniciar, parar ou reiniciar. |
| `servico_em_execucao` | 306-340 | `nome: &str` | Verdadeiro quando o servico existe e esta em execucao. |
| `iniciar_servico` | 348-372 | `nome: &str` | Tenta iniciar um servico parado e devolve o codigo do Windows em caso de falha. |
| `test.ler_servicos_reais` | 380-389 | none | Servicos reais trazem tipo de inicio, conta, grupo e descricao. |
| `test.servico_inexistente_recusa` | 393-397 | none | Servico inexistente recusa o controle sem erro. |

### `sessoes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `cache` | 46-49 | none | Cache curto da enumeracao, como o cache de 2 segundos do C#. |
| `invalidar_cache` | 52-56 | none | Invalida o cache depois de desconectar ou fazer logoff. |
| `consultar_texto` | 59-91 | `sessao_id: u32, classe: i32` | Consulta um texto de sessao (usuario ou dominio) pela API WTS. |
| `ler_todas` | 94-136 | none | Enumeracao completa das sessoes, sem cache. |
| `ler_sessoes` | 139-151 | none | Sessoes do Windows com cache curto de 2 segundos. |
| `sessao_confere` | 154-172 | `sessao_id: u32, usuario_esperado: &str` | Verdadeiro quando a sessao existe e pertence ao usuario esperado. |
| `desconectar` | 175-187 | `sessao_id: u32, usuario_esperado: &str` | Desconecta uma sessao depois de conferir o usuario esperado. |
| `fazer_logoff` | 190-202 | `sessao_id: u32, usuario_esperado: &str` | Faz logoff de uma sessao depois de conferir o usuario esperado. |
| `ler_sessoes_para_ui` | 205-232 | `nome_completo: bool` | Linhas da pagina Usuarios a partir das sessoes WTS, com reserva local. |
| `test.sessoes_reais` | 240-249 | none | Sessoes reais nao incluem a sessao 0 e tem usuario. |
| `test.acoes_recusam_sessao_inexistente` | 253-256 | none | Sessao inexistente e recusada nas duas acoes. |

### `smbios.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstruturaSmbios.u8_em` | 30-32 | `&self, deslocamento: usize` | Valor de um byte da parte formatada, ou zero quando fora do limite. |
| `EstruturaSmbios.u16_em` | 35-43 | `&self, deslocamento: usize` | Valor de um inteiro de 16 bits da parte formatada. |
| `EstruturaSmbios.u32_em` | 46-55 | `&self, deslocamento: usize` | Valor de um inteiro de 32 bits da parte formatada. |
| `EstruturaSmbios.texto` | 58-66 | `&self, indice: u8` | Texto pelo indice de string do SMBIOS, com zero ou fora da lista vazios. |
| `ler_tabela_crua` | 70-86 | none | Le a tabela SMBIOS crua do firmware; vazia quando o Windows nao a oferece. |
| `interpretar` | 89-139 | `dados: &[u8]` | Interpreta todos os registros SMBIOS de uma tabela crua. |
| `ler` | 142-144 | none | Le e interpreta a tabela SMBIOS do computador. |
| `primeira` | 147-149 | `estruturas: &[EstruturaSmbios], tipo: u8` | Primeira estrutura de um tipo, quando existir. |
| `todas` | 152-154 | `estruturas: &[EstruturaSmbios], tipo: u8` | Todas as estruturas de um tipo, na ordem da tabela. |
| `memoria` | 170-206 | `estruturas: &[EstruturaSmbios]` | Extrai slots e modulos de memoria das estruturas SMBIOS. |
| `placa_mae` | 209-217 | `estruturas: &[EstruturaSmbios]` | Nome da placa mae: fabricante e produto separados por espaco. |
| `contagem` | 220-222 | `estruturas: &[EstruturaSmbios]` | Ventilador e temperatura do SMBIOS nao sao usados; funcao so para testes. |
| `test.tabela_sintetica` | 229-266 | none | Monta uma tabela SMBIOS sintetica no formato RawSMBIOSData. |
| `test.interpreta_tabela_sintetica` | 270-279 | none | Parser le placa, slots, velocidade e formato da tabela sintetica. |
| `test.tabela_real_tem_placa_e_memoria` | 283-290 | none | A tabela real do computador de referencia traz placa e memoria. |

### `snapshot.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `decodificar_nome_fixo` | 63-66 | `unidades: &[u16]` | Decodifica o nome fixo do snapshot ate o primeiro zero. |
| `listar_processos` | 69-105 | none | Lista todos os processos com PID, pai e nome do executavel. |
| `contar_threads` | 108-137 | none | Conta threads por processo em uma passada pelo snapshot de threads. |
| `ao_enumerar_janela` | 145-168 | `janela: *mut c_void, parametro: isize` | Recebe cada janela visivel e guarda a primeira com titulo de cada processo. |
| `mapear_janelas` | 171-180 | none | Mapa PID para a primeira janela visivel com titulo, numa enumeracao so. |
| `janela_travada` | 183-190 | `janela: usize` | Verdadeiro quando a janela nao respondeu (travada). |
| `texto_janela` | 193-216 | `janela: usize` | Titulo atual da janela. |
| `test.lista_contem_processo_atual` | 224-230 | none | A lista real do sistema contem o processo atual com nome de executavel. |

### `srum_registros.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `erro_dados_invalidos` | 19-21 | none | Erro de dados invalidos, como o Win32Exception(13) do C#. |
| `MemoriaLegivel.new` | 58-60 | none | Estado inicial: nenhuma regiao conhecida. |
| `MemoriaLegivel.cobre` | 63-98 | `&mut self, endereco: *const c_void, tamanho: usize` | Verdadeiro quando todo o intervalo esta em paginas legiveis. |
| `MemoriaLegivel.comprimento_texto` | 101-113 | `&mut self, texto: *const u16, maximo: usize` | Caracteres ate o zero final, ou -1 se ilegivel ou maior que o maximo. |
| `sid_valido` | 117-126 | `bytes: &[u8]` | Confere revisao 1 e contagem de subautoridades coerente com o tamanho. |
| `sid_para_texto` | 129-151 | `bytes: &[u8]` | Converte um SID binario valido para o texto `S-1-...`. |
| `ler_sid` | 154-165 | `registro: &RegistroSrum, memoria: &mut MemoriaLegivel` | Le o SID de um registro com as conferencias de memoria do C#. |
| `converter` | 168-251 | `provedor: u32, conjunto: &ConjuntoRegistrosSrum` | Converte os registros crus do conjunto em usos prontos para agregacao. |

### `srum.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SystemTimeSrum.de_unix` | 44-56 | `segundos: i64` | SystemTime a partir de segundos Unix UTC. |
| `SystemTimeSrum.para_unix` | 59-70 | `self` | Segundos Unix UTC correspondentes, ou None se a data for invalida. |
| `carregar_api` | 131-159 | none | Carrega a srumapi.dll uma unica vez por processo. |
| `SrumApi.drop` | 163-170 | `&mut self` | Descarrega a DLL ao fim da vida da API estatica. |
| `tamanhos_corretos` | 174-179 | none | Confere os tamanhos das estruturas no x64, como o teste do C#. |
| `mensagem_erro` | 182-184 | `codigo: u32` | Mensagem de erro do Windows para um codigo. |
| `ConjuntoGuard.drop` | 194-199 | `&mut self` | Chama SruFreeRecordSet uma unica vez. |
| `consultar` | 203-230 | `provedor: u32, inicio_unix: i64, fim_unix: i64, escopo: u32` | Consulta um provedor do SRUM e devolve os registros ja reduzidos. |
| `test.tamanhos_das_estruturas` | 238-240 | none | Tamanhos das estruturas batem com o layout do x64. |
| `test.valida_sid` | 244-254 | none | Validacao de SID igual aos casos do teste C#. |
| `test.system_time_ida_e_volta` | 258-262 | none | Conversao de data UTC ida e volta pelo SystemTime do SRUM. |

### `temperatura_disco.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `abrir_disco` | 23-57 | `indice: u32` | Abre o disco fisico com acesso apenas de leitura de propriedades. |
| `ioctl_no_buffer` | 60-81 | `handle: Handle, codigo: u32, buffer: &mut [u8]` | Executa um IOCTL com o mesmo buffer de entrada e saida. |
| `temperatura_nvme` | 84-111 | `handle: Handle, propriedade: u32` | Le a temperatura composta de um NVMe pelo log page de saude (0x02). |
| `ler_smart_sata` | 114-139 | `handle: Handle` | Executa o comando SMART READ DATA (0xB0) via IOCTL_ATA_PASS_THROUGH. |
| `temperatura_smart` | 142-166 | `dados: &[u8]` | Extrai a temperatura dos atributos SMART 194 ou 190. |
| `ler_temperatura` | 169-186 | `indice: u32, interface: &str` | Temperatura de um disco fisico, pelo protocolo indicado na interface. |
| `ler_todos` | 189-203 | none | Le a temperatura de todos os discos fisicos conhecidos. |
| `test.parse_smart` | 211-225 | none | Atributos SMART: 194 vence 190 e valores fora da faixa sao ignorados. |
| `test.temperaturas_reais` | 229-236 | none | Na maquina de referencia os dois discos respondem a temperatura. |
<!-- agents-index:end -->

<!-- folder-indexes:begin -->
## Folder indexes

- [gt-platform/src/hawk/AGENTS.md](hawk/AGENTS.md)
<!-- folder-indexes:end -->
