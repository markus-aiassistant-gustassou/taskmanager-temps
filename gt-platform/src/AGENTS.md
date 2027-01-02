# src

<!-- agents-index:begin -->
## Index

### `abertura_sem_admin_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `GuardaTarefa.drop` | 12-19 | `&mut self` | Apaga a tarefa temporaria criada pelo teste. |
| `xml_com_escape_usuario_e_privilegio` | 24-38 | none | XML escapa caminhos com caracteres especiais e usa o usuario e o privilegio certos. |
| `comparacao_de_comando_normaliza` | 42-47 | none | Comparacao de comando ignora aspas, maiusculas e barra final. |
| `caminho_protegido_respeita_limite_da_pasta` | 51-69 | none | Pastas protegidas exigem o separador depois do nome, para nao confundir nomes parecidos. |
| `tarefa_temporaria_e_criada_consultada_iniciada_e_apagada` | 73-89 | none | Cria, consulta, inicia e apaga uma tarefa temporaria real no Windows. |

### `abertura_sem_admin.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ErroTarefa.fmt` | 34-45 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a explicacao em portugues para diagnosticos e interface. |
| `normalizar` | 51-57 | `caminho: &str` | Normaliza um caminho para comparacao. |
| `caminho_protegido` | 60-71 | `exe: &Path, pastas: &[&str]` | Verdadeiro quando o executavel esta dentro de uma das pastas protegidas informadas. |
| `disponivel` | 74-85 | `exe: &Path` | Verdadeiro quando o executavel esta em Program Files ou Program Files (x86). |
| `escapar_xml` | 88-101 | `texto: &str` | Escapa caracteres especiais para o XML da tarefa. |
| `desescapar_xml` | 104-111 | `texto: &str` | Desfaz o escape XML de um valor. |
| `gerar_xml_comando` | 114-167 | `comando: &Path, argumentos: &str, pasta: &Path, sid: &str` | Monta o XML de uma tarefa sem gatilhos, de execucao sob demanda e privilegio elevado. |
| `extrair_comando` | 170-174 | `xml: &str` | Extrai o caminho do executavel de uma tarefa exportada em XML. |
| `tarefa_confere_xml` | 177-181 | `xml: &str, exe: &Path` | Verdadeiro quando a tarefa exportada aponta para o executavel informado. |
| `decodificar` | 184-200 | `bytes: &[u8]` | Decodifica a saida do schtasks, que pode vir em UTF-8 ou UTF-16. |
| `schtasks` | 203-228 | `argumentos: &[String]` | Executa o schtasks sem janela e devolve o codigo e a saida. |
| `limitar` | 231-233 | `texto: &str` | Limita o texto de erro guardado e exibido. |
| `consultar_xml_com` | 236-247 | `nome: &str` | Devolve o XML exportado de uma tarefa, ou None quando ela nao existe. |
| `tarefa_existe` | 250-252 | none | Verdadeiro quando a tarefa agendada do aplicativo existe. |
| `tarefa_ativa` | 255-259 | `exe: &Path` | Verdadeiro quando a tarefa existe e aponta para o executavel informado. |
| `caminho_temporario_xml` | 262-291 | none | Cria um caminho temporario unico para o XML da tarefa. |
| `gravar_xml` | 294-307 | `caminho: &Path, xml: &str` | Grava o XML em UTF-16LE com BOM, formato lido pelo schtasks. |
| `registrar_tarefa_com_xml` | 310-331 | `nome: &str, xml: &str` | Registra uma tarefa com o XML informado, substituindo outra de mesmo nome. |
| `criar_tarefa` | 334-345 | `exe: &Path` | Cria ou atualiza a tarefa agendada que abre o executavel informado. |
| `iniciar_tarefa_com` | 348-357 | `nome: &str` | Pede ao Windows para executar a tarefa agendada do aplicativo. |
| `iniciar_tarefa` | 360-362 | none | Pede ao Windows para executar a tarefa agendada do aplicativo. |
| `remover_tarefa_com` | 365-382 | `nome: &str` | Apaga a tarefa agendada, quando existe. |
| `remover_tarefa` | 385-387 | none | Apaga a tarefa agendada do aplicativo, quando existe. |

### `acoes_shell.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `caminho_area_trabalho` | 33-38 | none | Pasta da Area de Trabalho do usuario atual. |
| `executar_shell` | 41-72 | `verbo: Option<&str>, arquivo: &str, parametros: Option<&str>, pasta: Option<&str>` | Executa o ShellExecute com verbo, arquivo, parametros e pasta opcionais. |
| `abrir_local_do_arquivo` | 75-83 | `caminho: &str` | Abre o Explorer mostrando o arquivo selecionado. |
| `abrir_propriedades` | 86-88 | `caminho: &str` | Abre a janela Propriedades do arquivo. |
| `codificar_consulta` | 91-102 | `texto: &str` | Codifica um texto para consulta em URL (percentual em UTF-8). |
| `pesquisar_online` | 105-113 | `item: &ProcessoLeitura` | Pesquisa o processo no Bing e abre no navegador padrao. |
| `alternar_para` | 116-126 | `janela: usize` | Restaura e traz para frente a janela principal do processo. |
| `depurar` | 129-137 | `pid: u32` | Abre o Visual Studio para depurar o processo, como o menu Depurar do C#. |
| `procurar_arquivo` | 154-184 | `titulo: &str, filtro_texto: &str` | Abre o seletor de arquivos do Windows e devolve o caminho escolhido. |
| `abrir_programa_sistema` | 187-189 | `nome: &str` | Abre um programa do sistema pelo Shell, como services.msc ou netplwiz. |
| `pasta_de_trabalho` | 192-199 | `arquivo: &str` | Pasta de trabalho derivada do arquivo pedido, ou a Area de Trabalho. |
| `quotar_se_precisar` | 205-233 | `texto: &str` | Junta os argumentos com aspas quando preciso, seguindo as regras do Windows. |
| `ErroNovaTarefa.mensagem` | 250-263 | `&self, idioma: Idioma` | Texto para a interface no idioma pedido. |
| `ErroNovaTarefa.fmt` | 268-270 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a mensagem em portugues para diagnosticos. |
| `executar_nova_tarefa` | 276-310 | `comando: &str, como_administrador: bool` | Executa uma nova tarefa pelo Shell, alta ou nao conforme o pedido. |
| `test.argumentos_windows` | 325-347 | `linha: &str` | Interpreta a linha com o mesmo parser de argumentos do Windows. |
| `test.ida_e_volta` | 350-355 | `argumento: &str` | Monta uma linha com executavel falso na frente e confere o argumento devolvido. |
| `test.quotar_argumentos` | 359-366 | none | Argumento com espaco ganha aspas e meio vazio vira aspas vazias. |
| `test.quotar_e_interpretado_pelo_windows` | 370-378 | none | A ida e volta pelo parser do Windows cobre barra final, aspas internas e espacos. |
| `test.nova_tarefa_vazia_recusa` | 382-384 | none | Comando vazio e recusado sem tocar no Shell. |
| `test.depurar_pid_zero_recusa` | 387-389 | none | Depurar o PID zero e recusado sem abrir programa algum. |
| `test.programa_sistema_vazio_recusa` | 392-395 | none | Programa do sistema vazio e recusado sem tocar no Shell. |

### `acoes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ClassePrioridade.codigo` | 58-67 | `&self` | Codigo da classe no Windows. |
| `ClassePrioridade.do_codigo` | 70-80 | `codigo: u32` | Classe a partir do codigo do Windows, quando reconhecida. |
| `obter_descendentes` | 84-108 | `todos: &[ProcessoLeitura], pid_raiz: u32` | Descendentes de uma raiz na amostra, em ordem de travessia. |
| `processos_com_inicio` | 111-130 | none | Monta uma amostra com PID, pai e inicio para conferir a arvore. |
| `descendentes_identificados` | 133-163 | `todos: &[ProcessoLeitura], raiz: &IdentidadeProcesso` | Descendentes validados pela identidade e pelo instante de inicio. |
| `finalizar` | 166-179 | `identidade: &IdentidadeProcesso, arvore_completa: bool` | Finaliza um processo, e a arvore inteira quando pedido. |
| `terminar_um` | 182-189 | `identidade: &IdentidadeProcesso` | Termina um processo depois de conferir a identidade no handle aberto. |
| `definir_prioridade` | 192-199 | `identidade: &IdentidadeProcesso, classe: ClassePrioridade` | Define a prioridade de um processo. |
| `obter_prioridade` | 202-204 | `pid: u32` | Prioridade atual de um processo, quando legivel. |
| `obter_afinidade` | 207-210 | `pid: u32` | Mascara de afinidade atual de um processo. |
| `obter_afinidade_identidade` | 213-216 | `identidade: &IdentidadeProcesso` | Mascara de afinidade de um processo da identidade informada. |
| `mascarar_afinidade` | 219-232 | `handle: *mut c_void` | Le a mascara de afinidade de um handle aberto. |
| `definir_afinidade` | 235-242 | `identidade: &IdentidadeProcesso, mascara: usize` | Define a mascara de afinidade de um processo depois de conferir a identidade. |
| `alternar_modo_eficiencia` | 245-252 | `item: &ProcessoLeitura` | Alterna entre o modo de eficiencia e a prioridade normal. |
| `nome_seguro_despejo` | 255-267 | `nome_executavel: &str` | Nome seguro de despejo, trocando caracteres invalidos por sublinhado. |
| `criar_despejo_memoria` | 270-300 | `item: &ProcessoLeitura` | Cria o despejo de memoria completo na Area de Trabalho e devolve o caminho. |
| `depurar_processo` | 303-311 | `identidade: &IdentidadeProcesso` | Abre o Visual Studio para depurar o processo, depois de conferir a identidade. |
| `test.nome_seguro_de_despejo` | 319-324 | none | Nome de despejo troca invalidos e cai no padrao quando fica vazio. |
| `test.descendentes_da_amostra` | 328-353 | none | Descendentes seguem a arvore da amostra e ignoram a raiz repetida. |
| `test.inicio_errado_nao_encerra_filho` | 357-380 | none | Identidade com inicio errado nao pode finalizar outro processo do mesmo PID. |

### `area_transferencia.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `copiar_texto` | 22-51 | `texto: &str` | Copia o texto para a área de transferência; falso quando o Windows recusa. |

### `arquivo_versao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `cache_textos` | 25-28 | none | Cache por caminho, para nao reler o mesmo executavel. |
| `chave_cache` | 31-33 | `caminho: &str` | Chave sem caixa e com barras padronizadas, como o Windows compara caminhos. |
| `ler_textos_arquivo` | 36-130 | `caminho: &str` | Le descricao, empresa e versao de um arquivo numa unica consulta ao bloco. |
| `textos_do_arquivo` | 133-151 | `caminho: &str` | Devolve os textos do arquivo, lendo do disco so na primeira vez. |
| `obter_descricao_arquivo` | 154-156 | `caminho: &str` | Descricao do arquivo, como aparece na pagina Detalhes. |
| `obter_editor_arquivo` | 159-161 | `caminho: &str` | Empresa do executavel, quando registrada nos dados do arquivo. |
| `obter_versao_arquivo` | 164-166 | `caminho: &str` | Versao do arquivo como texto, por exemplo `2.2.0.0`. |
| `test.arquivo_inexistente_devolve_vazio` | 174-177 | none | Arquivo inexistente ou vazio devolve texto vazio, como no C#. |
| `test.sistema_traz_editor` | 182-187 | none | O proprio executavel de teste em execucao seria opaco aqui; o caminho do sistema no Windows traz empresa conhecida na maquina de referencia. |

### `assinatura.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `cache_assinatura` | 69-72 | none | Cache de assinaturas por caminho, tamanho e data do arquivo. |
| `verificar_assinatura_arquivo` | 75-120 | `caminho: &str` | Resultado cru do `WinVerifyTrust` para um arquivo (0 = assinatura valida). |
| `nome_do_publicador` | 123-134 | `assunto: &str` | Extrai o CN do assunto do certificado, ou o assunto inteiro quando nao ha CN. |
| `verificar_assinatura` | 137-181 | `caminho: &str` | Estado da assinatura digital do arquivo e nome do publicador, com cache. |
| `test.publicador_do_assunto` | 189-195 | none | O CN do assunto vira o publicador; sem CN volta o assunto aparado. |
| `test.publicador_com_acentos_e_cirilico` | 199-205 | none | Assunto acentuado, cirilico ou curto demais nao pode ser cortado no meio. |
| `test.kernel32_tem_assinatura_valida` | 209-213 | none | Arquivo do sistema tem assinatura valida e publicador na maquina de referencia. |
| `test.inexistente_nao_disponivel` | 217-221 | none | Arquivo inexistente nao esta disponivel. |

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
| `sufixo_aleatorio` | 54-75 | none | Sufixo hexadecimal aleatorio de 16 bytes, ou None quando o gerador falha. |
| `erro_download_conexao` | 78-80 | none | Erro de download quando a conexao ou a escrita falham. |
| `erro_download_http` | 83-85 | `codigo: u16` | Erro de download quando o GitHub responde fora de 2xx. |
| `apagar_se_existir` | 88-90 | `caminho: &Path` | Apaga o arquivo baixado quando a atualizacao falha. |
| `sha256_do_digest` | 93-104 | `texto: &str` | Extrai um SHA-256 valido (prefixo `sha256:` opcional) em 64 digitos hex. |
| `abrir_novo` | 107-124 | `caminho: &Path` | Abre um arquivo novo com leitura e escrita, sem escrita nem exclusao alheias. |
| `criar_arquivo` | 127-146 | `destino: Option<&Path>` | Cria o arquivo do instalador com nome aleatorio na pasta temporaria. |
| `copiar_fluxo` | 149-171 | `arquivo: &mut File, corpo: &mut R, total: u64, progresso: Option<&dyn Fn(u32)>` | Copia o fluxo para o arquivo avisando a porcentagem quando ha total. |
| `sha256_arquivo` | 174-191 | `arquivo: &mut File` | SHA-256 do arquivo aberto, em hexadecimal maiusculo, relendo desde o inicio. |
| `reabrir_somente_leitura` | 199-223 | `arquivo: File` | Reabre o mesmo arquivo por handle, somente para leitura, com compartilhamento de leitura. |
| `conferir_arquivo` | 226-263 | `caminho: PathBuf, mut arquivo: File, tamanho_bytes: i64, sha256_esperado: &str` | Confere tamanho e hash do arquivo aberto e devolve o handle somente leitura. |
| `baixar_instalador` | 271-311 | `info: &InfoAtualizacao, destino: Option<&Path>, progresso: Option<&dyn Fn(u32)>` | Baixa o instalador conferindo tamanho e SHA-256; apaga o arquivo se nao conferir. |
| `test.valida_digest_sha256` | 319-328 | none | Digests validos aceitam prefixo e qualquer caixa; ausentes ou invalidos sao recusados. |
| `test.sufixo_aleatorio_e_hexadecimal` | 332-336 | none | Gerador do sistema devolve sufixo hexadecimal de 32 digitos. |

### `atualizador_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `servidor` | 38-50 | `resposta: Vec<u8>` | Sobe um servidor local que responde uma unica requisicao. |
| `resposta_200` | 53-61 | `corpo: &[u8]` | Monta uma resposta HTTP 200 com corpo binario. |
| `destino_temporario` | 64-70 | `nome: &str` | Caminho temporario unico para o arquivo de teste. |
| `info_para` | 73-86 | `url: &str, tamanho: i64, sha256: &str` | Monta a informacao da release apontando para o servidor local. |
| `verificar_encontra_versao_nova` | 90-98 | none | Verificar encontra versao maior no JSON devolvido pelo servidor local. |
| `verificar_mesma_versao_nao_anuncia` | 102-108 | none | Versao atual igual a publicada nao anuncia atualizacao. |
| `verificar_http_404` | 112-123 | none | Resposta HTTP de erro vira mensagem com o codigo. |
| `verificar_json_invalido` | 127-136 | none | Corpo que nao e JSON vira mensagem de conexao, como no C#. |
| `listar_notas_ordena_da_mais_nova` | 145-153 | none | A lista de notas vem da mais nova para a mais antiga. |
| `listar_notas_http_404` | 157-168 | none | Erro HTTP ao carregar notas usa a mensagem propria com o codigo. |
| `baixar_confere_hash_e_progresso` | 172-192 | none | Download confere hash, grava o conteudo e avisa o progresso ate 100. |
| `baixar_mantem_arquivo_travado` | 196-209 | none | Enquanto o instalador conferido esta aberto, outro nao pode escrever nem apagar. |
| `baixar_sem_destino_usa_nome_aleatorio` | 213-231 | none | Sem destino informado, o arquivo baixado recebe nome aleatorio na pasta temporaria. |
| `baixar_hash_errado_apaga` | 235-248 | none | Hash errado apaga o arquivo e usa a mensagem do C#. |
| `baixar_tamanho_errado_apaga` | 252-266 | none | Tamanho diferente do publicado apaga o arquivo e avisa que esta incompleto. |
| `baixar_http_erro` | 270-284 | none | Erro HTTP no download usa a mensagem com codigo. |
| `baixar_sem_instalador` | 288-299 | none | Release sem instalador recusa o download antes da rede. |
| `compara_pastas_do_instalador` | 303-306 | none | Comparacao de pastas ignora caixa e barra final. |
| `verificar_digest_invalido_vira_sem_instalador` | 310-316 | none | Release com digest invalido deixa de oferecer instalador verificavel. |
| `iniciar_instalador_inexistente` | 320-330 | none | Caminho inexistente ou vazio nao inicia instalador. |
| `escolhe_registro_conforme_pasta_do_executavel` | 334-348 | none | Escolhe o registro cuja pasta corresponde ao executavel e preserva o modo por usuario. |
| `ChaveTemporaria.drop` | 357-363 | `&mut self` | Apaga a arvore temporaria de HKCU ao fim do teste. |
| `definir_texto` | 367-375 | `chave: &ChaveRegistro, nome: &str, valor: &str` | Grava um valor REG_SZ na chave aberta, para o teste de HKCU. |
| `detecta_instalacao_por_usuario_em_hkcu_temporaria` | 379-390 | none | Leitura de uma chave temporaria em HKCU devolve pasta e modo por usuario. |
| `sha256_arquivo_de` | 393-400 | `bytes: &[u8]` | SHA-256 de bytes conhecidos, em maiusculas. |

### `atualizador.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ErroAtualizacao.mensagem` | 55-83 | `&self, idioma: Idioma` | Texto da falha no idioma pedido, como mostrado na interface. |
| `ErroAtualizacao.fmt` | 88-90 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a mensagem em portugues para diagnosticos e testes. |
| `InstalacaoRegistrada.modo` | 106-112 | `&self` | Modo de instalacao correspondente a origem do registro. |
| `InstalacaoRegistrada.fmt` | 117-119 | `&self, saida: &mut fmt::Formatter<'_>` | Mostra a pasta registrada, como texto para diagnosticos. |
| `erro_verificar_conexao` | 132-134 | none | Erro de verificacao quando a conexao ou o JSON falham. |
| `erro_verificar_http` | 137-139 | `codigo: u16` | Erro de verificacao quando o GitHub responde fora de 2xx. |
| `url_api_ultima_release` | 142-144 | none | URL da ultima release publicada. |
| `url_api_releases` | 147-149 | none | URL da lista de releases publicadas. |
| `erro_notas_conexao` | 152-154 | none | Erro ao carregar as notas quando a conexao falha. |
| `erro_notas_http` | 157-159 | `codigo: u16` | Erro ao carregar as notas quando o GitHub responde fora de 2xx. |
| `versao_atual` | 162-168 | none | Versao do executavel em execucao, com tres partes, como `0.8.1`. |
| `obter_texto` | 171-187 | `url: &str` | Faz um GET na API do GitHub e devolve o corpo como texto. |
| `verificar_em` | 190-211 | `url: &str, versao_atual: &str` | Interpreta a resposta da API e diz se ha versao nova. |
| `verificar` | 219-221 | `versao_atual: &str` | Consulta a ultima release no GitHub e diz se ha versao nova. |
| `listar_notas_em` | 224-234 | `url: &str` | Busca a lista de releases com notas e devolve a mais nova primeiro. |
| `listar_notas` | 242-244 | none | Consulta as releases publicadas no GitHub para mostrar as notas de atualizacao. |
| `mesma_pasta` | 247-255 | `instalada: &str, base: &str` | Compara duas pastas ignorando caixa e barras finais, como no Windows. |
| `pasta_da_chave` | 258-272 | `raiz: RaizRegistro, subchave: &str, por_usuario: bool` | Le a pasta registrada numa chave da lista de programas instalados. |
| `pasta_do_executavel` | 275-279 | none | Pasta que contem o executavel em execucao, como texto. |
| `escolher_instalacao` | 282-291 | `registros: &[InstalacaoRegistrada], pasta_exe: &str` | Escolhe o registro cuja pasta corresponde a do executavel, ou o primeiro. |
| `pasta_instalada` | 294-314 | none | Pasta de instalacao registrada no Windows, quando existir. |
| `esta_instalado` | 317-325 | none | Diz se o executavel em execucao esta na pasta registrada da instalacao. |
| `caminho_log_instalador` | 328-331 | none | Nome aleatorio do log do instalador dentro da pasta temporaria. |
| `iniciar_instalador` | 334-367 | `instalador: &InstaladorVerificado, modo: ModoInstalacao` | Inicia o instalador em modo silencioso usando o arquivo ainda travado. |

### `bandeja_janela.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `EstadoBandeja.novo` | 23-30 | `remetente: Sender<ComandoBandeja>` | Cria o estado inicial da bandeja. |
| `EstadoBandeja.definir_rotulos` | 33-38 | `&self, abrir: &str, sair: &str, dica: &str` | Guarda os textos do menu e da dica. |
| `EstadoBandeja.definir_dica` | 41-44 | `&self, dica: &str` | Guarda so a dica, preservando os textos Abrir e Sair. |
| `EstadoBandeja.esta_visivel` | 47-49 | `&self` | Diz se o icone esta registrado na barra de tarefas. |
| `EstadoBandeja.marcar_visivel` | 52-54 | `&self, visivel: bool` | Atualiza a visibilidade usada no procedimento da janela. |
| `EstadoBandeja.definir_icone` | 57-59 | `&self, icone: *mut c_void` | Registra o manipulador de icone que sera reaplicado no TaskbarCreated. |
| `mensagem_taskbar_criada` | 63-70 | none | Mensagem registrada pelo Windows quando o Explorer recria a barra de tarefas. |
| `nome_classe` | 73-76 | none | Nome da classe da janela de mensagens, mantido vivo em UTF-16. |
| `mostrar_menu` | 79-113 | `janela: *mut c_void, estado: &EstadoBandeja` | Mostra o menu suspenso e envia a acao escolhida. |
| `procedimento_janela` | 116-169 | `janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize` | Procedimento da janela de mensagens da bandeja. |
| `registrar_classe` | 172-193 | `instancia: *mut c_void` | Registra a classe uma unica vez por processo. |
| `carregar_icone` | 196-221 | none | Carrega o icone do proprio executavel; devolve tambem se deve ser destruido. |
| `preencher` | 225-241 | `destino: &mut [u16], texto: &str` | Copia um texto para um campo UTF-16 de tamanho fixo, garantindo o zero final e sem deixar metade de par substituto no corte. |
| `dados_icone` | 244-272 | `janela: *mut c_void, icone: *mut c_void, estado: &EstadoBandeja` | Monta a estrutura de icone da bandeja com os textos atuais. |
| `test.texto_ate_zero` | 279-285 | `destino: &[u16]` | Texto UTF-16 ate o primeiro zero, conferindo que o resultado e valido. |
| `test.preencher_texto_curto_limpa_e_termina` | 289-300 | none | Texto curto limpa o destino, deixa o zero final e nao sobra lixo antigo. |
| `test.preencher_tamanho_exato_e_maior_mantem_zero_final` | 304-324 | none | Texto do tamanho exato e texto maior que o buffer mantem o zero final. |
| `test.preencher_corta_par_substituto_sem_metade_solta` | 328-343 | none | Corte no meio de um par substituto nao deixa metade solta. |

### `bandeja.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `comando_do_id` | 21-27 | `id: u32` | Traduz o id do item de menu para a acao correspondente. |
| `Bandeja.nova` | 81-125 | none | Cria a janela de mensagens e carrega o icone, ainda sem mostrar. |
| `Bandeja.estado` | 128-131 | `&self` | Estado vivo da bandeja. |
| `Bandeja.definir_textos` | 134-143 | `&self, abrir: &str, sair: &str, dica: &str` | Define os textos do menu e da dica no idioma atual. |
| `Bandeja.definir_dica` | 146-155 | `&self, dica: &str` | Define so a dica, preservando os textos do menu. |
| `Bandeja.avisar` | 158-170 | `&self, titulo: &str, texto: &str` | Mostra um balao de aviso com titulo e texto; falso sem icone visivel. |
| `Bandeja.dados` | 173-175 | `&self` | Estrutura com o texto e o icone usados nas mensagens da bandeja. |
| `Bandeja.mostrar` | 178-186 | `&self` | Mostra o icone na bandeja; falso quando a barra de tarefas nao responde. |
| `Bandeja.ocultar` | 189-195 | `&self` | Esconde o icone da bandeja. |
| `Bandeja.tentar_comando` | 198-200 | `&self` | Comando escolhido no menu desde a ultima consulta, se houver. |
| `Bandeja.drop` | 205-229 | `&mut self` | Remove o icone, destroi a janela e libera o estado. |
| `test.comando_do_menu` | 237-241 | none | Os ids do menu viram as duas acoes da bandeja. |
| `test.cria_mostra_e_destroi` | 244-253 | none | Criar, mostrar (quando houver barra de tarefas) e destruir nao falha. |

### `certificado_nome.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `selecionar_certificado_assinante` | 47-94 | `armazenado: *mut c_void` | Escolhe o certificado assinante (folha) entre os do armazenado. |
| `nome_emissor` | 97-117 | `certificado: *const CertContext, armazenado: *mut c_void` | Nome do assunto do certificado emissor deste certificado, quando no pacote. |
| `nome_simples_assunto` | 120-132 | `certificado: *const CertContext` | Nome simples do assunto do certificado, como a_CN_. |
| `nome_com_tipo` | 135-172 | `certificado: *const CertContext, tipo: u32, tipo_para: *const c_void` | Nome do certificado num tipo informado, com o parametro do tipo quando houver. |
| `nome_rdn` | 175-184 | `certificado: *const CertContext, oid: &str` | Valor de um atributo RDN do assunto pelo OID em texto, como reserva. |
| `cadeia_confiavel` | 187-238 | `certificado: *const CertContext` | Verdadeiro quando a cadeia do certificado monta sem erro de confianca. |

### `certificado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `PacoteCertificado.drop` | 94-113 | `&mut self` | Libera certificado, mensagem e armazenado abertos. |
| `abrir_certificado` | 117-177 | `caminho: &str` | Abre o primeiro certificado do arquivo assinado, quando existir. |
| `diagnostico` | 180-243 | `caminho: &str` | Diagnostico curto de assinatura para sondas: codigo, assunto e cadeia. |
| `test.cadeia_de_kernel32_e_confiavel` | 252-256 | none | A cadeia do certificado de um binario assinado do sistema monta sem erro. |

### `contadores_pdh_bloco.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ler_nome` | 38-49 | `ponteiro: *const u16` | Copia um nome de instancia terminado em zero vindo do buffer do PDH. |
| `ler_em_bloco` | 52-121 | `handle: *mut c_void` | Le todas as instancias de um contador em uma chamada ao PDH. |

### `contadores_pdh_instancias.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `enumerar_instancias` | 27-80 | `categoria: &str` | Enumera as instancias de uma categoria com `PdhEnumObjectItemsW`. |
| `nome_objeto_localizado` | 84-114 | `ingles: &str` | Traduz o nome ingles de um objeto de desempenho para o nome localizado do Windows, consultando as tabelas do Perflib uma unica vez. |
| `dividir_multi_string` | 117-131 | `buffer: &[u16]` | Divide uma cadeia multipla terminada em zero duplo em textos. |

### `contadores_pdh_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tenta_pid_da_instancia` | 5-13 | none | Nome de instancia de GPU com PID e sem PID segue o C#. |
| `bloco_com_itens_nao_pede_reserva` | 17-19 | none | Leitura em bloco com itens nao pede o caminho reserva. |
| `bloco_vazio_pede_reserva` | 23-25 | none | Leitura em bloco vazia pede o caminho reserva por instancia. |
| `consulta_em_bloco_abre_e_coleta` | 29-38 | none | A consulta em bloco abre, coleta e le contadores reais sem entrar em panico. |
| `contador_sem_instancia_le_memoria` | 42-54 | none | Contador sem instancias, como a memoria livre, responde com valor valido. |
| `fechar_remove_contador_da_reserva_sem_erro` | 58-75 | none | Fechar com contador na reserva remove o contador antes de fechar a consulta. |

### `contadores_pdh.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `bloco_vazio_pede_reserva` | 37-39 | `quantidade_itens: usize` | Verdadeiro quando a leitura em bloco sem itens pede o caminho reserva. |
| `ContadoresPdh.new` | 65-84 | none | Abre a consulta vazia. |
| `ContadoresPdh.registrar` | 87-92 | `&mut self, categoria: &str, contador: &str` | Registra um par categoria e contador para a proxima coleta. |
| `ContadoresPdh.registrar_sem_instancia` | 95-100 | `&mut self, categoria: &str, contador: &str` | Registra um contador de objeto sem instancias, como os contadores de `Memory`. |
| `ContadoresPdh.preparar_simples` | 103-125 | `&mut self, categoria: &str, contador: &str` | Registra no PDH um contador sem instancias e guarda o handle. |
| `ContadoresPdh.preparar_contador` | 129-151 | `&mut self, categoria: &str, contador: &str` | Registra no PDH um contador ainda nao tentado e guarda o handle. |
| `ContadoresPdh.coletar` | 154-220 | `&mut self` | Coleta todos os contadores e atualiza os valores por instancia. |
| `ContadoresPdh.instancias` | 223-225 | `&self, categoria: &str` | Instancias conhecidas da categoria na ultima coleta. |
| `ContadoresPdh.ler` | 228-235 | `&self, categoria: &str, contador: &str, instancia: &str` | Le o valor formatado de um contador, ou zero quando nao existe. |
| `ContadoresPdh.ler_sem_instancia` | 238-241 | `&self, categoria: &str, contador: &str` | Le um contador sem instancias; `None` quando o contador nao respondeu. |
| `ContadoresPdh.tentar_pid` | 244-251 | `instancia: &str` | PID de um nome de instancia de GPU (`pid_1234_luid_...`). |
| `ContadoresPdh.ler_reserva` | 254-301 | `&mut self, categoria: &str, contador: &str` | Le um contador instancia por instancia, o caminho reserva do bloco. |
| `ContadoresPdh.fechar` | 305-336 | `&mut self` | Fecha a consulta uma unica vez e devolve o primeiro codigo de erro do PDH, ou zero quando tudo fechou bem. |
| `ler_valor_contador` | 340-352 | `handle: Handle` | Le um handle PDH aberto e devolve o valor quando o status permite. |
| `ContadoresPdh.default` | 356-358 | none | Consulta nova, como `new`. |
| `ContadoresPdh.drop` | 363-365 | `&mut self` | Fecha a consulta ao descartar o amostrador. |

### `cpu_info.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `FabricanteCpu.fmt` | 20-26 | `&self, saida: &mut fmt::Formatter<'_>` | Mostra o fabricante em texto curto para diagnostico. |
| `InfoCpu.fmt` | 44-50 | `&self, saida: &mut fmt::Formatter<'_>` | Mostra fabricante, familia e modelo para diagnostico. |
| `interpretar` | 54-79 | `ebx: u32, edx: u32, ecx: u32, leaf1_eax: u32` | Traduz os registradores da CPUID em fabricante, familia e modelo. |
| `nome_marca` | 82-96 | none | Le o nome de marca das folhas estendidas da CPUID, quando existem. |
| `detectar` | 99-110 | none | Detecta fabricante, familia, modelo e nome do processador atual. |
| `test.registrar_fabricante` | 117-122 | `texto: &[u8; 12]` | Monta o fabricante a partir dos registradores EBX, EDX e ECX da folha 0. |
| `test.fabricante_pelos_registradores` | 126-135 | none | Fabricantes conhecidos sao reconhecidos e o resto fica como outro. |
| `test.familia_e_modelo_intel` | 139-143 | none | Intel i5-10400F: familia 6 e modelo A5 com o modelo estendido. |
| `test.familia_e_modelo_amd_ryzen` | 147-151 | none | Ryzen 5 5600G: familia 19 e modelo 50 com familia e modelo estendidos. |
| `test.familia_antiga_nao_estende_modelo` | 155-159 | none | Familia diferente de 6 e F nao usa o modelo estendido. |
| `test.familia_estendida_e_somada` | 163-167 | none | Familia F soma a parte estendida e usa o modelo estendido. |
| `test.deteccao_real_tem_fabricante_conhecido` | 171-175 | none | A deteccao real devolve um nome e um fabricante coerentes. |

### `cpu_sistema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `FileTime.ticks` | 12-14 | `self` | Ticks de 100 ns guardados nos dois campos. |
| `ler_tempos` | 25-35 | none | Le os tempos de processador do sistema. |
| `percentual` | 38-48 | `anterior: Tempos, atual: Tempos` | Percentual ocupado entre duas amostras; o kernel do Windows inclui o ocioso. |
| `CpuSistema.new` | 58-60 | none | Medidor novo, sem amostra anterior. |
| `CpuSistema.medir` | 63-67 | `&mut self` | Uso total desde a chamada anterior; a primeira medicao devolve `None`. |
| `test.percentual_calcula_ocupado_descontando_ocioso` | 76-78 | none | Metade do intervalo ocupada resulta em 50%, descontando o tempo ocioso. |
| `test.percentual_sem_delta_ou_tudo_ocioso_e_zero` | 82-85 | none | Sem intervalo ou com todo o tempo ocioso, o uso e zero. |

### `desempenho_discos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `DesempenhoSampler.ler_discos` | 23-127 | `&mut self` | Discos fisicos com taxas, atividade, letras, tipo e temperatura. |
| `indice_da_instancia` | 131-138 | `instancia: &str` | Numero do disco fisico na primeira parte numerica do nome da instancia. |

### `desempenho_motores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tipo_do_motor` | 8-12 | `instancia: &str` | Extrai o tipo de motor de uma instancia como `pid_1_luid_..._engtype_3D`. |
| `chave_e_nome` | 15-24 | `tipo: &str` | Chave estavel e nome de exibicao de um tipo de motor. |
| `ordem` | 27-35 | `chave: &str` | Ordem dos motores: os quatro conhecidos primeiro, depois os demais por nome. |
| `agrupar_motores` | 38-64 | `itens: I` | Soma o uso de cada tipo de motor e devolve a lista ordenada. |
| `uso_total` | 67-74 | `motores: &[MotorGpuLeitura]` | Uso total da GPU como o motor mais ocupado, sem somar motores diferentes. |
| `test.instancia` | 81-83 | `pedaco: &str, tipo: &str` | Instancia sintetica de GPU Engine com o tipo informado. |
| `test.extrai_tipo_do_motor` | 87-91 | none | O tipo e o trecho depois de engtype_, e instancia sem tipo e ignorada. |
| `test.agrupa_e_soma_processos_do_mesmo_motor` | 95-107 | none | Processos diferentes no mesmo motor somam; motores diferentes nao se somam. |
| `test.total_usa_o_motor_mais_ocupado` | 111-117 | none | O total segue o motor mais ocupado, como no Gerenciador de Tarefas. |
| `test.motor_e_limitado_a_cem` | 121-127 | none | Dois processos podem passar de 100% juntos, mas o motor para em 100%. |
| `test.junta_aliases_e_ordena_os_desconhecidos` | 131-144 | none | Aliases conhecidos se juntam e os desconhecidos aparecem com o nome bruto. |
| `test.ignora_instancias_sem_tipo_e_valores_invalidos` | 148-156 | none | Instancia sem tipo e valor invalido nao criam motor. |

### `desempenho_sampler.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `DesempenhoSampler.new` | 23-30 | none | Amostrador novo, sem contadores registrados. |
| `DesempenhoSampler.amostrar` | 33-70 | `&mut self` | Leitura completa da pagina Desempenho em um instante. |
| `DesempenhoSampler.ler_cpu_total` | 73-81 | `&self` | Uso total de CPU em percentual, limitado entre 0 e 100. |
| `DesempenhoSampler.ler_memoria` | 84-105 | `&self, leitura: &mut DesempenhoLeitura` | Preenche os campos de memoria a partir das APIs do Windows. |
| `DesempenhoSampler.ler_cpu_por_logico` | 108-119 | `&self` | Uso de cada processador logico, na ordem numerica das instancias. |
| `DesempenhoSampler.ler_velocidade_cpu` | 122-130 | `&mut self` | Velocidade atual da CPU em GHz, com reserva no registro. |
| `DesempenhoSampler.ler_gpu` | 133-193 | `&mut self, leitura: &mut DesempenhoLeitura` | Le GPU pelos contadores PDH e completa pelo nvidia-smi a cada 5 s. |
| `DesempenhoSampler.ler_redes` | 196-215 | `&self` | Adaptadores de rede com taxas de envio e recebimento do PDH. |
| `processadores_logicos_ordenados` | 219-233 | `instancias: &[String]` | Nomes das instancias numericas de `Processor`, em ordem de numero. |
| `DesempenhoSampler.default` | 237-239 | none | Amostrador novo, como `new`. |
| `aplicar_performance_sistema` | 243-258 | `leitura: &mut DesempenhoLeitura, performance: Option<processo_recursos::PerformanceSistema>` | Aplica os contadores de `GetPerformanceInfo` sem inventar ausentes. |
| `test.performance` | 267-277 | none | Contadores de performance sinteticos com paginavel maior que o nao paginavel. |
| `test.performance_ausente_nao_inventa_memoria` | 281-289 | none | Sem GetPerformanceInfo a leitura fica indisponivel, sem inventar 75% da RAM. |
| `test.performance_paginavel_nao_subtrai_nao_paginavel` | 293-304 | none | KernelPaged ja e a reserva paginavel, sem subtrair KernelNonpaged. |
| `test.processadores_logicos_ficam_em_ordem_numerica` | 308-321 | none | Os processadores logicos ficam em ordem numerica, sem _Total nem repetidos. |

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
| `converter_erro_srum` | 164-169 | `erro: ErroSrum` | Converte o erro do SRUM no tipo de erro do historico. |
| `ler_escopo` | 172-189 | `inicio_unix: i64, fim_unix: i64, escopo: u32, destino: &mut Vec<RegistroUsoSrum>` | Le um escopo do SRUM acrescentando os tres provedores. |
| `ler` | 192-240 | `agora_unix: Option<i64>` | Le os ultimos 30 dias do SRUM e agrega por aplicativo. |
| `test.ciclos_e_sid` | 248-252 | none | Ciclos por segundo e SID atual respondem no Windows real. |
| `test.le_historico_real` | 256-261 | none | Leitura real do SRUM devolve itens com nomes e caminhos. |
| `test.erro_do_srum_vira_tipo_do_historico` | 265-274 | none | Recurso ausente e falha de consulta viram tipos diferentes do historico. |

### `http.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `agente` | 26-37 | `segundos_total: u64, segundos_leitura: u64` | Agente com limite total, de conexao e de leitura em segundos. |
| `obter` | 40-65 | `url: &str, cabecalhos: &[(&str, &str)], agente: &ureq::Agent` | Faz um GET e devolve a resposta sem consumir o corpo. |

### `icones_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `arquivo_vazio_ou_inexistente` | 7-10 | none | Caminho vazio ou inexistente nao produz imagem. |
| `icone_real_do_explorer` | 14-34 | none | O Explorer tem icone real com parte transparente e parte visivel. |
| `cache_devolve_mesmo_icone` | 38-43 | none | O cache devolve a mesma imagem na segunda leitura. |
| `executavel_sem_icone_embutido_recebe_generico` | 47-55 | none | Executavel sem icone embutido recebe o icone generico do Windows. |
| `executaveis_sem_icone_embutido_usam_mesmo_generico` | 59-64 | none | Dois executaveis sem icone proprio recebem o mesmo generico. |

### `icones.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `RecursosIcone.drop` | 114-127 | `&mut self` | Libera os bitmaps e o DC uma unica vez. |
| `cabecalho` | 131-145 | `largura: u32, altura: u32, bits: u16` | Monta o cabecalho de um bitmap de 32 bits ou de mascara de 1 bit. |
| `converter_icone` | 148-266 | `icone: *mut c_void` | Converte um HICON em RGBA usando a cor e a mascara do proprio icone. |
| `carregar_icone` | 269-291 | `arquivo: &str` | Extrai o primeiro icone embutido do arquivo como HICON; quem chama deve destruir. |
| `icone_associado` | 294-309 | `arquivo: &str` | Extrai o icone que o Windows associa ao arquivo, igual ao Explorer. |
| `icone_do_arquivo` | 313-324 | `arquivo: &str` | Extrai o primeiro icone do arquivo em RGBA, sem cache, usando o generico do Windows quando o executavel nao tem icone embutido. |
| `cache` | 327-330 | none | Cache de icones por caminho, como o IconeProvider do C#. |
| `obter_icone` | 333-351 | `arquivo: &str` | Extrai o icone do arquivo reaproveitando o resultado em cache. |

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
| `aplicar_performance` | 173-184 | `info: &mut InfoSistema, performance: Option<processo_recursos::PerformanceSistema>` | Aplica os contadores de `GetPerformanceInfo` sem inventar ausentes. |
| `ler` | 187-240 | none | Le todas as informacoes estaticas do sistema. |
| `test.info_real_preenchida` | 250-261 | none | Leitura real preenche CPU, GPU, placa e Windows na maquina de referencia. |
| `test.performance_ausente_nao_inventa_memoria` | 265-273 | none | Sem contadores de performance a memoria fica zerada e sem inventar reserva. |
| `test.performance_paginavel_nao_subtrai_nao_paginavel` | 277-293 | none | KernelPaged ja e a reserva paginavel, sem subtrair KernelNonpaged. |

### `inicializacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `nome_valor_aprovado` | 43-48 | `categoria: CategoriaAprovado, nome: &str` | Nome do valor StartupApproved de um item: atalhos levam a extensao .lnk. |
| `chave_aprovado` | 51-61 | `raiz: RaizAprovado, categoria: CategoriaAprovado, nome: &str` | Chave normalizada (sem caixa) usada para consultar o mapa de aprovados. |
| `origem_aprovado` | 64-78 | `item: &ItemInicializacao` | Raiz e categoria de aprovados correspondentes a origem e ao tipo do item. |
| `expandir_ambiente` | 85-100 | `texto: &str` | Expande variaveis de ambiente como `%SystemRoot%` num caminho. |
| `extrair_caminho` | 103-115 | `comando: &str` | Extrai o executavel de uma linha de comando, expandindo variaveis. |
| `ler_aprovados` | 119-146 | none | Valores aprovados lidos das chaves StartupApproved (true = habilitado), indexados por raiz, categoria e nome em minusculas. |
| `habilitado` | 149-151 | `chave: &ChaveAprovado, aprovados: &HashMap<ChaveAprovado, bool>` | Verdadeiro quando o item esta habilitado segundo a propria chave no mapa. |
| `ler_run` | 154-190 | `raiz: RaizRegistro, categoria: CategoriaAprovado, subchave: &str, origem: &str, aprovados: &HashMap<ChaveAprovado, bool>, itens: &mut Vec<ItemInicializacao>` | Le uma chave Run e acrescenta os itens encontrados. |
| `ler_pasta_inicio` | 193-236 | `pasta: &Path, raiz: RaizAprovado, origem: &str, aprovados: &HashMap<ChaveAprovado, bool>, itens: &mut Vec<ItemInicializacao>` | Le os atalhos `.lnk` de uma pasta de inicializacao. |
| `pasta_inicio` | 239-250 | `comum: bool` | Pasta de inicializacao do usuario ou de todos os usuarios. |
| `ler_inicializacao` | 253-274 | none | Le todos os aplicativos de inicializacao, ordenados por nome. |
| `valor_aprovado` | 277-281 | `habilitado_atualmente: bool` | Bytes gravados em StartupApproved para inverter a decisao atual. |
| `alternar_inicializacao` | 284-301 | `item: &ItemInicializacao` | Habilita ou desabilita um item de inicializacao pela chave StartupApproved. |
| `test.extrai_caminho` | 309-314 | none | Caminho com aspas e sem aspas e extraido como no C#. |
| `test.bytes_aprovados` | 318-322 | none | Bytes de aprovacao: 3 para desabilitar e 2 para habilitar. |
| `test.le_inicializacao_real` | 326-337 | none | A leitura real devolve itens coerentes e ordenados. |
| `test.aprovados_separam_raiz_categoria_e_nome` | 341-368 | none | Nomes homonimos em origens e categorias diferentes nao trocam de estado. |
| `test.origem_do_item_escolhe_raiz_e_categoria` | 372-391 | none | Origem e tipo do item definem a raiz e a categoria consultadas. |

### `inicio_windows.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `comando` | 13-15 | `exe: &Path` | Linha de comando do executavel, entre aspas para caminhos com espaco. |
| `definir_em` | 18-36 | `raiz: RaizRegistro, subchave: &str, nome: &str, comando: &str, ligar: bool` | Liga ou desliga o valor na subchave informada. |
| `definir` | 39-50 | `ligar: bool` | Liga ou desliga a entrada do executavel atual na inicializacao do Windows. |
| `test.ChaveTemporaria.drop` | 69-75 | `&mut self` | Apaga a subchave temporaria de HKCU ao sair do teste. |
| `test.comando_vem_entre_aspas` | 80-85 | none | Comando do exe vem entre aspas para caminhos com espaco. |
| `test.liga_e_desliga_em_chave_temporaria` | 89-116 | none | Ligar grava o valor e desligar apaga na chave temporaria. |

### `janela_geometria.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `retangulo_atual` | 40-67 | `janela: isize` | Retângulo atual da janela como (x, y, largura, altura); None quando maximizada. |
| `ponto_em_monitor` | 70-73 | `x: i32, y: i32` | Verdadeiro quando o ponto cai dentro de algum monitor ligado. |
| `restaurar` | 76-93 | `janela: isize, x: i32, y: i32, largura: i32, altura: i32` | Move e redimensiona a janela para o retângulo salvo, se ele estiver visível. |

### `janela_titulo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `fator_dpi` | 72-80 | `janela: *mut c_void` | Fator de escala da janela (96 DPI equivale a 1.0). |
| `zona_titulo` | 86-88 | `x: i32, y: i32, largura: i32` | Verdadeiro quando o ponto cai na barra de titulo fora da busca e dos botoes. |
| `zona_titulo_em` | 91-114 | `x: i32, y: i32, largura: i32, fator: f64` | Como `zona_titulo`, convertendo coordenadas e largura fisicas pelo fator de DPI. |
| `eh_duplo_clique` | 117-123 | `x: i32, y: i32, agora: u64, anterior: (i32, i32, u64)` | Verdadeiro quando dois cliques seguidos contam como duplo clique. |
| `procedimento_minimo` | 126-196 | `janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize` | Trata o tamanho minimo da janela e repassa o resto ao procedimento anterior. |
| `limitar_tamanho_minimo` | 199-219 | `janela: isize, largura: i32, altura: i32` | Garante que a janela nao fique menor que o tamanho informado em pixels logicos. |
| `test.zona_titulo_exclui_busca_e_botoes` | 227-233 | none | A zona do duplo clique cobre a barra fora da busca e dos botoes. |
| `test.zona_titulo_aplica_fator_de_dpi` | 237-253 | none | Em 125% e 150%, a classificacao usa o fator de DPI e nao as medidas fisicas. |
| `test.duplo_clique_exige_proximidade` | 257-263 | none | Dois cliques contam como duplo clique so perto no tempo e no lugar. |

### `janela.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `escuro_pelo_valor` | 74-76 | `valor: Option<u32>` | Interpreta o valor de AppsUseLightTheme: zero e tema escuro. |
| `tema_do_sistema_escuro` | 79-86 | none | Verdadeiro quando o Windows esta no tema escuro para aplicativos. |
| `aplicar_modo_escuro_na_moldura` | 89-104 | `janela: isize, escuro: bool` | Aplica a moldura escura (ou clara) na janela; falha nao quebra o aplicativo. |
| `carregar_icone_do_recurso` | 107-126 | `largura: i32, altura: i32` | Carrega um dos tamanhos do icone embutido no executavel (recurso 1). |
| `icones_da_janela` | 129-145 | none | Carrega os icones grande e pequeno uma unica vez por processo. |
| `aplicar_icone_na_janela` | 148-170 | `janela: isize` | Aplica o icone do proprio executavel na barra de tarefas e no Alt+Tab. |
| `primeiro_plano_e_do_processo_atual` | 175-189 | none | Diz se a janela em primeiro plano pertence a este processo. |
| `rgb_de_colorref` | 209-214 | `valor: u32` | Converte um COLORREF (0x00BBGGRR) em RGB (0x00RRGGBB). |
| `cores_do_sistema` | 217-229 | none | Le as cores de sistema usadas quando o alto contraste esta ativo. |
| `alto_contraste_ativo` | 239-255 | none | Verdadeiro quando o Windows esta no modo de alto contraste. |
| `trazer_para_frente` | 258-267 | `janela: isize` | Restaura e traz para frente uma janela pelo handle nativo. |
| `test.interpreta_tema_pelo_registro` | 275-279 | none | Zero no registro significa tema escuro; ausente ou diferente e claro. |
| `test.moldura_sem_janela_nao_falha` | 283-288 | none | Sem janela, aplicar a moldura apenas devolve falso. |
| `test.consultas_reais_respondem` | 292-298 | none | As consultas reais respondem sem entrar em panico. |
| `test.converte_cor_de_sistema` | 302-305 | none | COLORREF (0x00BBGGRR) vira RGB (0x00RRGGBB). |

### `linha_comando.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `obter_linha_comando` | 20-76 | `pid: u32` | Linha de comando do processo, ou `None` quando o Windows nega o acesso. |
| `decodificar_unicode_string` | 79-102 | `bytes: &[u8]` | Decodifica a UNICODE_STRING e a cadeia contida no mesmo buffer da consulta. |
| `test.linha_do_processo_atual` | 110-113 | none | A linha de comando do proprio processo de teste esta disponivel. |
| `test.linha_de_pid_inexistente` | 117-119 | none | PID inexistente devolve None sem erro. |
| `test.le_unicode_string_no_buffer` | 123-135 | none | A UNICODE_STRING aponta para a cadeia dentro do proprio buffer. |

### `nvidia_smi.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Cache.obter` | 46-60 | `&mut self, agora: Instant, consultar: impl FnOnce() -> Option<LeituraGpu>` | Reaproveita a consulta dentro do prazo; fora dele, consulta de novo. |
| `cache` | 64-67 | none | Cache compartilhado pelos amostradores de desempenho e de sensores. |
| `ausente` | 70-73 | `texto: &str` | Texto do nvidia-smi que representa campo ausente. |
| `campo_numerico` | 76-88 | `texto: &str` | Numero de um campo CSV; ausente vira None e texto invalido vira erro. |
| `campo_nome` | 91-97 | `texto: &str` | Nome de GPU; ausente vira None. |
| `campos` | 100-104 | `texto: &str, minimo: usize` | Campos da primeira linha nao vazia da saida do nvidia-smi. |
| `interpretar_gpu` | 107-119 | `texto: &str` | Interpreta a primeira linha da consulta unica. |
| `caminho_nvidia_smi` | 122-134 | none | Caminho do `nvidia-smi.exe` no sistema, quando instalado. |
| `consultar` | 137-140 | `argumentos: &str` | Executa o nvidia-smi com a consulta e devolve a saida, ou None em falha. |
| `consultar_leitura` | 143-145 | none | Executa a consulta unica no nvidia-smi e interpreta a linha. |
| `ler` | 148-154 | none | Leitura do nvidia-smi, reaproveitando a consulta feita ha menos de 5 s. |
| `test.linha_valida_le_todos_os_campos` | 163-176 | none | Linha valida da consulta unica le todos os campos na ordem. |
| `test.campos_na_ou_mensagem_de_erro_nao_viram_numero` | 180-197 | none | Campos [N/A] viram None e mensagem de erro nao vira leitura. |
| `test.cache_reaproveita_consulta_por_cinco_segundos` | 201-228 | none | Consulta feita ha menos de 5 s e reaproveitada sem chamar de novo. |
| `test.falha_fica_em_cache_por_cinco_segundos` | 232-258 | none | Falha tambem fica em cache e nao repete a consulta dentro de 5 s. |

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

### `processo_amostragem_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `procedimento_vazio` | 47-55 | `j: *mut c_void, m: u32, w: usize, l: isize` | Procedimento minimo que repassa mensagens ao Windows. |
| `para_wide` | 58-60 | `texto: &str` | Texto UTF-16 terminado em zero para as chamadas do Windows. |
| `JanelaTeste.drop` | 70-76 | `&mut self` | Destroi a janela e desregistra a classe do teste. |
| `criar_janela` | 80-126 | `titulo: &str` | Cria uma janela visivel com titulo para o teste de amostragem. |
| `mapa_preenche_titulo_e_janela` | 130-150 | none | O mapa de janelas preenche titulo e handle mesmo no caminho com retrato. |
| `amostra_preenche_titulo_da_janela` | 154-178 | none | Com area de trabalho interativa, a amostra completa traz a janela e o titulo. |

### `processo_amostragem.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `aplicar_janelas` | 21-35 | `janelas: &HashMap<u32, usize>, pid: u32, janela: &mut usize, titulo_janela: &mut String, status: &mut String` | Preenche janela, titulo e estado de travada a partir do mapa de janelas. |
| `ProcessoSampler.amostrar` | 39-338 | `&mut self, opcoes: OpcoesAmostra` | Leitura dos processos e dos totais do sistema. |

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
| `ler` | 48-151 | `pid: u32, inicio_ticks: i64, amostra: &[ProcessoLeitura]` | Le linha de comando, pai, filhos, servicos e assinatura de um processo. |
| `test.detalhes_do_processo_atual` | 159-164 | none | Detalhes do processo atual trazem caminho e assinatura do sistema. |
| `test.detalhes_de_pid_inexistente` | 168-170 | none | PID inexistente devolve None. |
| `test.identidade_errada_recusa_detalhes` | 174-178 | none | Inicio diferente do processo atual recusa os detalhes antes de ler dados. |

### `processo_externo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `comando_oculto` | 14-18 | `programa: impl AsRef<OsStr>` | Monta um comando que nao abre janela de console no Windows. |
| `executar` | 21-89 | `caminho: &str, argumentos: &str, tempo_limite_ms: u32` | Devolve a saida padrao aparada, ou `None` em erro ou estouro de tempo. |
| `dividir_comando` | 92-117 | `comando: &str` | Divide uma linha de comando respeitando aspas, como o `DividirComando` do C#. |
| `test.executa_e_le_saida` | 128-131 | none | Processo externo rapido devolve a saida aparada. |
| `test.respeita_limite_de_tempo` | 135-140 | none | Processo externo lento e encerrado no limite, sem esperar o fim. |
| `test.neto_com_pipes_nao_ultrapassa_prazo` | 145-150 | none | Um neto que herdou os pipes nao segura a funcao alem do prazo; o ping em segundo plano termina sozinho em cerca de 5 segundos. |
| `test.divide_respeitando_aspas` | 154-161 | none | A divisao de comando respeita aspas e espacos. |

### `processo_identidade.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tempo_criacao_handle` | 28-41 | `processo: Handle` | Inicio do processo em ticks de 100 ns, lido do handle informado. |
| `abrir_identificado` | 44-60 | `identidade: &IdentidadeProcesso, acesso: u32` | Abre o processo e confere se o inicio e o mesmo da identidade esperada. |
| `identidade_confere` | 63-65 | `identidade: &IdentidadeProcesso` | Verdadeiro quando o PID ainda pertence a identidade informada. |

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
| `dispositivo_cobre` | 198-208 | `caminho: &str, dispositivo: &str` | Verdadeiro quando o dispositivo cobre o inicio do caminho e o prefixo termina no fim do texto ou antes de uma barra invertida. |
| `converter_caminho_dispositivo` | 211-242 | `caminho: &str` | Converte um caminho de dispositivo `\Device\...` para `C:\...` quando possivel. |
| `obter_quantidade_identificadores` | 245-256 | `pid: u32` | Quantidade de identificadores abertos pelo processo. |
| `obter_processo_pai` | 259-270 | `pid: u32` | Identificador do processo pai. |
| `obter_io` | 273-284 | `pid: u32` | Bytes lidos e escritos acumulados pelo processo. |
| `test.caminho_dos_nao_muda` | 292-294 | none | Caminho DOS ja convertido nao muda. |
| `test.volumes_1_e_10_nao_se_confundem` | 298-309 | none | O volume 1 nao pode casar com o inicio do volume 10 nem com outro sufixo. |
| `test.volume_real_da_unidade_c` | 313-326 | none | O dispositivo real da unidade C: vira C:\ e um volume parecido nao casa. |

### `processo_recursos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `FileTime.para_i64` | 16-18 | `self` | Valor como inteiro de 64 bits. |
| `FileTime.de_ticks` | 21-27 | `ticks: i64` | Monta um `FILETIME` a partir dos ticks. |
| `obter_tempos` | 132-158 | `pid: u32` | Inicio em FILETIME e ticks de CPU (kernel + usuario) do processo. |
| `obter_memorias` | 161-195 | `pid: u32` | Conjunto de trabalho e memoria privada do processo. |
| `obter_sessao` | 198-207 | `pid: u32` | Sessao do Windows do processo. |
| `obter_classe_prioridade` | 210-219 | `pid: u32` | Classe de prioridade crua do Windows, quando legivel. |
| `totais_memoria_fisica` | 222-243 | none | Memoria fisica total e em uso, do `GlobalMemoryStatusEx`. |
| `performance_sistema` | 246-278 | none | Contadores globais de memoria, processo e threads do sistema. |
| `memoria_instalada_kb` | 281-289 | none | Memoria fisica instalada em KB informada pelo firmware, quando disponivel. |
| `componentes_agora_local` | 292-306 | none | Componentes da hora local atual: ano, mes, dia, hora, minuto e segundo. |
| `formatar_filetime_local` | 309-330 | `ticks: i64` | Formata um FILETIME como data e hora locais `dd/MM/aaaa HH:mm:ss`. |
| `test.arquivo_zero_e_agora_local` | 338-343 | none | FILETIME zero formata vazio e a hora local atual tem ano plausivel. |

### `processo_sampler_contadores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ProcessoSampler.ler_gpu_por_pid` | 13-40 | `&self` | Memoria dedicada e motor de GPU somados por PID. |
| `ProcessoSampler.ler_rede_total` | 43-54 | `&self, itens: &[ProcessoLeitura]` | Taxa total de rede pelo PDH, ou a soma das linhas quando ele nao responde. |
| `ProcessoSampler.ler_totais_pdh` | 57-65 | `&self` | Totais de CPU e disco ja coletados nesta amostra. |

### `processo_sampler_info.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `prioridade_texto_base` | 12-21 | `prioridade_base: i32` | Texto de prioridade a partir da prioridade base do retrato. |
| `classe_prioridade_texto` | 24-34 | `classe: u32` | Texto e modo de eficiencia a partir da classe do Windows. |
| `nome_conta` | 37-40 | `pid: u32, completo: bool` | Nome de conta exibido para o processo, curto ou completo. |
| `ProcessoSampler.obter_info` | 45-134 | `&mut self, registro: &ProcessoSnapshot, inicio_ticks: i64, nome_completo: bool, completo: bool` | Informacoes estaveis do processo, com cache por PID, inicio e modo de conta. |

### `processo_sampler.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ms_desde` | 77-79 | `inicio: Instant` | Milissegundos decorridos desde um instante. |
| `etapas_ligadas` | 82-86 | none | Verdadeiro quando o diagnostico por etapas esta ligado por GT_DEBUG_ETAPAS. |
| `registrar_etapa` | 89-93 | `mensagem: std::fmt::Arguments<'_>` | Escreve uma marca de etapa quando o diagnostico esta ligado. |
| `ProcessoSampler.new` | 97-116 | none | Amostrador novo, sem abrir a sessao ETW ate a primeira amostra. |
| `ProcessoSampler.rede_disponivel` | 119-121 | `&self` | Verdadeiro quando a rede por processo esta disponivel. |
| `ProcessoSampler.pausar_rede` | 124-131 | `&mut self` | Encerra a sessao ETW de rede; a proxima amostra a recria. |
| `ProcessoSampler.default` | 138-140 | none | Amostrador novo, como `new`. |
| `test.amostra_contem_processo_atual` | 149-164 | none | A amostra real contem o processo de teste e totais coerentes. |

### `rede_etw.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `tentar_tipos` | 39-65 | `parser: &Parser, nome: &str` | Tenta ler o campo nos tipos inteiros suportados, como o `ParaLong` do C#. |
| `ler_campo` | 68-80 | `parser: &Parser, campo: CampoEscolhido` | Le o campo ja descoberto no tipo conhecido. |
| `ler_pid_payload` | 83-93 | `parser: &Parser` | PID do payload do evento de rede (`PID`), com reserva para variantes de nome. |
| `acumular` | 96-163 | `bytes: &Arc<Mutex<HashMap<u32, i64>>>, cache: &Arc<Mutex<HashMap<String, Option<CampoEscolhido>>>>, registro: &EventRecord, localizador: &SchemaLocator` | Acumula os bytes de um evento de rede no mapa compartilhado. |
| `RedePorProcessoEtw.new` | 176-226 | none | Abre a sessao ETW de rede. |
| `RedePorProcessoEtw.ler_bytes_por_segundo` | 229-239 | `&mut self, segundos: f64` | Bytes por segundo por PID desde a ultima leitura, esvaziando a fila. |
| `RedePorProcessoEtw.parar` | 242-247 | `&mut self` | Encerra a sessao ETW (janela minimizada ou escondida). |
| `RedePorProcessoEtw.default` | 252-254 | none | Sessao ETW nova, como `new`. |
| `RedePorProcessoEtw.drop` | 259-261 | `&mut self` | Encerra a sessao ao descartar o amostrador. |
| `eh_sessao_orfa` | 265-276 | `nome_sessao: &str, pid_atual: u32, pids_vivos: &HashSet<u32>` | Verdadeiro para sessao deste programa cujo PID nao esta vivo. |
| `limpar_sessoes_orfas` | 279-314 | none | Encerra sessoes ETW deixadas por execucoes encerradas a forca. |
| `agendar_limpeza_de_sessoes_orfas` | 317-328 | none | Agenda uma unica limpeza de sessoes antigas, fora do caminho da abertura. |
| `test.sessao_orfa` | 336-348 | none | Sessao orfa: PID morto e este programa, nao a sessao propria nem outro nome. |

### `registro_valores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ChaveRegistro.texto` | 14-54 | `&self, nome: &str` | Le um valor de texto da chave, sem expandir variaveis de ambiente. |
| `ChaveRegistro.dword` | 57-78 | `&self, nome: &str` | Le um valor DWORD da chave. |
| `ChaveRegistro.qword` | 81-102 | `&self, nome: &str` | Le um valor QWORD da chave. |
| `ChaveRegistro.multi_string` | 105-155 | `&self, nome: &str` | Le um valor REG_MULTI_SZ da chave, como as tabelas do Perflib. |
| `ChaveRegistro.binario` | 158-197 | `&self, nome: &str` | Le um valor binario da chave. |
| `ChaveRegistro.definir_binario` | 200-214 | `&self, nome: &str, dados: &[u8]` | Grava um valor binario na chave. |
| `ChaveRegistro.definir_texto` | 217-232 | `&self, nome: &str, texto: &str` | Grava um valor de texto na chave. |
| `ChaveRegistro.apagar_valor` | 235-240 | `&self, nome: &str` | Apaga um valor da chave; valor ausente tambem conta como sucesso. |
| `ChaveRegistro.valores_nomes` | 243-291 | `&self` | Lista os nomes dos valores da chave, em ordem de enumeracao. |

### `registro.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `RaizRegistro.handle` | 32-37 | `self` | Handle nativo da raiz. |
| `para_wide` | 100-102 | `texto: &str` | Converte um texto para UTF-16 terminado em zero. |
| `ChaveRegistro.abrir` | 111-113 | `subchave: &str` | Abre uma subchave de HKLM com acesso de leitura. |
| `ChaveRegistro.abrir_em` | 116-134 | `raiz: RaizRegistro, subchave: &str` | Abre uma subchave de uma raiz com acesso de leitura. |
| `ChaveRegistro.abrir_escrita_em` | 137-155 | `raiz: RaizRegistro, subchave: &str` | Abre uma subchave existente com acesso de escrita. |
| `ChaveRegistro.criar_em` | 158-182 | `raiz: RaizRegistro, subchave: &str` | Cria ou abre uma subchave com acesso de leitura e escrita. |
| `ChaveRegistro.subchaves` | 185-232 | `&self` | Lista os nomes das subchaves diretas, em ordem de enumeracao. |
| `ChaveRegistro.drop` | 237-245 | `&mut self` | Fecha a chave aberta uma unica vez. |
| `ler_texto` | 249-251 | `subchave: &str, nome: &str` | Le um texto direto de uma subchave de HKLM. |
| `ler_dword` | 254-256 | `subchave: &str, nome: &str` | Le um DWORD direto de uma subchave de HKLM. |
| `test.le_nome_do_processador` | 264-268 | none | O registro real traz o nome do processador da maquina de referencia. |
| `test.subchave_inexistente` | 272-274 | none | Subchave inexistente devolve None sem erro. |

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

### `salvar_arquivo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_arquivo` | 40-89 | `titulo: &str, filtro_texto: &str, nome_sugerido: &str` | Abre o seletor de salvar com nome sugerido e devolve o caminho escolhido. |

### `sampler_sensores_grupos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SensorSampler.ler_cpu` | 13-81 | `&mut self, leitura: &mut SensoresLeitura` | Sensores de temperatura, potencia e frequencia da CPU. |
| `SensorSampler.ler_placa` | 84-121 | `&mut self, leitura: &mut SensoresLeitura` | Temperaturas e ventoinhas da placa mae pelo driver Hawk. |
| `SensorSampler.ler_gpu` | 124-213 | `&mut self, leitura: &mut SensoresLeitura` | Temperaturas, clocks e potencia da GPU pelo NVAPI e nvidia-smi. |
| `SensorSampler.ler_discos` | 216-235 | `&mut self, leitura: &mut SensoresLeitura` | Temperaturas dos discos NVMe e SATA. |

### `sampler_sensores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `FalhasLeitura.acrescentar_obrigatoria` | 27-32 | `&mut self, texto: &str` | Acrescenta uma falha que deve aparecer para o usuario. |
| `FalhasLeitura.registrar_placa` | 35-40 | `&mut self, texto: &str` | Guarda a falha da placa mae apenas para o diagnostico. |
| `FalhasLeitura.marcar_cpu_nao_suportada` | 43-45 | `&mut self` | Marca que o processador nao tem leitura de temperatura compativel. |
| `FalhasLeitura.cpu_nao_suportada` | 48-50 | `&self` | Verdadeiro quando o processador nao tem leitura compativel. |
| `FalhasLeitura.publica` | 53-64 | `&self, pawnio_instalado: bool` | Texto publico, sem as falhas opcionais da placa mae. |
| `FalhasLeitura.placa` | 67-69 | `&self` | Texto das falhas da placa mae para o log. |
| `agora_unix` | 90-95 | none | Segundos Unix atuais. |
| `nome_cpu_curto` | 98-104 | `nome: &str` | Nome curto da CPU, sem marcas e sem a frequencia anexada. |
| `nome_placa_curto` | 107-125 | none | Nome curto da placa mae: fabricante resumido e produto. |
| `SensorSampler.new` | 129-145 | none | Amostrador novo, sem abrir drivers ate a primeira leitura. |
| `SensorSampler.recarregar` | 148-158 | `&mut self` | Fecha sensores e reserva de driver; a proxima leitura reabre tudo. |
| `SensorSampler.deteccao_pawnio` | 161-170 | `&mut self` | Deteccao do PawnIO em cache de 60 segundos. |
| `SensorSampler.criar_sensor` | 173-208 | `&mut self, id: &str, grupo: GrupoSensor, nome: &str, hardware: &str, valor: f64, unidade: &str, fonte: &str` | Monta uma leitura de sensor atualizando minimos e maximos. |
| `SensorSampler.cpu_curta` | 211-223 | `&mut self` | Nome curto da CPU lido uma vez do registro. |
| `SensorSampler.hardware_placa` | 226-238 | `&mut self` | Nome do hardware da placa mae para os sensores SuperIO. |
| `SensorSampler.ler` | 241-266 | `&mut self, somente_cpu_e_gpu: bool` | Leitura completa ou, com `somente_cpu_e_gpu`, apenas CPU e GPU. |
| `SensorSampler.default` | 271-273 | none | Amostrador novo, como `new`. |
| `test.nome_cpu` | 282-287 | none | Nome curto da CPU tira marcas e frequencia. |
| `test.falha_da_placa_nao_vira_mensagem_publica` | 291-305 | none | Falha opcional da placa mae nao aparece na mensagem publica. |
| `test.pawnio_ausente_continua_na_mensagem_publica` | 309-314 | none | PawnIO ausente continua sendo a mensagem publica principal. |
| `test.cpu_nao_suportada_nao_vira_erro_obrigatorio` | 318-325 | none | Processador sem leitura compativel nao vira falha obrigatoria nem reparo. |
| `test.reparo_pawnio_persiste_na_leitura` | 329-336 | none | O aviso de reparo continua presente nas leituras seguintes. |
| `test.leitura_real_completa_e_restrita` | 340-373 | none | Leitura real completa e leitura restrita deixam grupos de fora. |

### `sensores_cpu_amd_calculos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `temperatura_tctl` | 17-24 | `raw: u32` | Le a temperatura Tctl do SMN, ja sem o deslocamento de 49 graus quando presente. |
| `offset_por_nome` | 27-41 | `nome: &str` | Deslocamento de Tdie em relacao a Tctl pelos nomes de modelo conhecidos. |
| `temperatura_principal` | 44-71 | `raw: u32, nome_processador: &str` | Monta os sensores de temperatura do processador e a temperatura principal. |
| `config_ccd` | 74-98 | `familia: u32, modelo: u32` | Configuração de CCDs suportados conforme familia e modelo. |
| `temperatura_ccd` | 101-112 | `raw: u32, bit_validade: bool` | Converte um registrador de CCD em temperatura; None quando ausente ou fora da faixa. |
| `frequencia_ghz` | 115-128 | `familia: u32, msr: u32` | Frequencia aproximada em GHz pelo MSR de status do P-state. |
| `tensao_v` | 131-135 | `msr: u32` | Tensao do nucleo em volts pelo CurCpuVid do MSR de status do P-state. |
| `fator_energia` | 138-141 | `msr_pwr_unit: u32` | Fator em joules por incremento a partir do MSR de unidades de energia. |
| `delta_potencia_w` | 144-156 | `energia_anterior: u32, energia_atual: u32, segundos: f64, fator_joules: f64` | Potencia em watts pela diferenca de energia entre duas amostras. |
| `sensor` | 159-166 | `id: &str, nome: &str, valor: f64` | Cria um sensor de temperatura com o identificador e o nome informados. |
| `test.raw_temperatura` | 173-175 | `graus_brutos: u32, extras: u32` | Monta o campo de temperatura do SMN com os bits baixos informados. |
| `test.temperatura_tctl_com_flags` | 179-184 | none | Temperatura Tctl usa bits 31:21 e desconta 49 graus com as flags ligadas. |
| `test.offset_por_nome_conhecido` | 188-202 | none | Nomes conhecidos aplicam os deslocamentos de Tdie; Ryzen comum nao tem. |
| `test.temperatura_principal_com_e_sem_offset` | 206-222 | none | Sem offset sai um unico sensor Tctl/Tdie; com offset saem Tctl e Tdie. |
| `test.temperatura_principal_ignora_fora_da_faixa` | 226-230 | none | Valor invalido nao vira sensor nem temperatura principal. |
| `test.configuracao_de_ccd_por_modelo` | 234-249 | none | Modelos conhecidos escolhem base, quantidade e regra de presenca dos CCDs. |
| `test.temperatura_ccd_por_registrador` | 253-260 | none | CCD presente precisa de temperatura plausivel; ausente ou fora da faixa vira None. |
| `test.frequencia_por_familia` | 264-270 | none | Frequencia usa fid/dfs nas familias 17h e 19h e fid direto na 1Ah. |
| `test.tensao_pelo_vid` | 274-278 | none | Tensao usa VID de bits 21:14 e descarta valores fora de 0,3 a 2,0 V. |
| `test.energia_e_potencia` | 282-293 | none | Fator de energia segue 2^-ESU e a potencia usa delta com estouro de 32 bits. |

### `sensores_cpu_amd.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `TravaPci.travar` | 45-62 | `espera_ms: u32` | Trava o mutex global por ate a espera informada em milissegundos. |
| `TravaPci.drop` | 67-75 | `&mut self` | Solta a trava do mutex e fecha o handle uma unica vez. |
| `CpuAmd.novo` | 91-101 | `pawn: PawnIo, info: InfoCpu` | Cria o leitor com o modulo AMDFamily17 ja carregado no PawnIO. |
| `CpuAmd.ler_msr` | 104-108 | `&self, msr: i64` | Le um MSR e devolve os 32 bits baixos. |
| `CpuAmd.ler_smn` | 111-118 | `&self, endereco: u32` | Le um registrador SMN e devolve os 32 bits baixos. |
| `CpuAmd.logar_falha_smn` | 121-126 | `&mut self, motivo: &str` | Registra uma falha de SMN apenas na primeira vez. |
| `CpuAmd.ler_temperaturas` | 129-165 | `&mut self, leitura: &mut LeituraCpu` | Preenche os sensores de temperatura do processador e dos CCDs. |
| `CpuAmd.ler_frequencia` | 168-171 | `&self` | Le a frequencia atual em GHz pelo status do P-state. |
| `CpuAmd.ler_tensao` | 174-177 | `&self` | Le a tensao do nucleo em volts pelo status do P-state. |
| `CpuAmd.ler_potencia` | 180-204 | `&mut self` | Calcula a potencia do pacote pela energia acumulada entre amostras. |
| `CpuAmd.ler` | 207-214 | `&mut self` | Le o instante atual do processador. |
| `test.modulo_embutido_nao_esta_vazio` | 225-227 | none | Modulo AMDFamily17 embutido nao esta vazio. |
| `test.modulo_amd_recusa_intel_com_erro_50` | 231-239 | none | O modulo AMD recusa processador Intel com erro 50, causa do erro relatado. |

### `sensores_cpu_intel_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `registro_relacao` | 6-15 | `relacao: u32, mascara: usize` | Monta um registro de relacao do Windows com um grupo e a mascara informada. |
| `topologia_conta_nucleos_sem_duplicar_ht` | 20-55 | none | Sem Hyper-Threading todos os nucleos aparecem; com HT nao ha duplicacao. |
| `tensao_de_perf_status_usa_vid_em_edx` | 59-72 | none | Tensao do MSR_PERF_STATUS usa VID em EDX[15:0] em unidades de 1/8192 V. |
| `topologia_real_conta_nucleos` | 76-82 | none | A topologia real traz pelo menos um nucleo e nao mais nucleos que logicos. |
| `modulo_embutido_nao_esta_vazio` | 86-88 | none | Modulo IntelMSR embutido nao esta vazio. |
| `monta_sensores_com_pacote_e_distancias` | 92-114 | none | A lista preserva ids, nomes, ordem e a temperatura principal do pacote. |
| `monta_sensores_sem_pacote_usa_maior_nucleo` | 118-123 | none | Sem pacote, a temperatura principal vira o maior nucleo valido. |
| `monta_sensores_ignora_valores_invalidos` | 127-131 | none | Nucleo ausente ou acima de 125 nao gera sensor nem temperatura principal. |

### `sensores_cpu_intel.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `NucleoFisico.processador_logico` | 40-46 | `&self` | Primeiro processador logico do nucleo, ou None quando a mascara e zero. |
| `ler_usize` | 64-71 | `bytes: &[u8], deslocamento: usize` | Le um `usize` little-endian do buffer na posicao informada. |
| `ler_u16` | 74-77 | `bytes: &[u8], deslocamento: usize` | Le um `u16` little-endian do buffer na posicao informada. |
| `ler_u32` | 80-83 | `bytes: &[u8], deslocamento: usize` | Le um `u32` little-endian do buffer na posicao informada. |
| `interpretar_topolologia` | 86-113 | `bytes: &[u8]` | Interpreta os registros de `RelationProcessorCore` e devolve um nucleo por registro. |
| `nucleos_fisicos_sistema` | 116-142 | none | Nucleos fisicos do sistema com grupo e mascara de cada um. |
| `AfinidadeAnterior.definir` | 151-157 | `afinidade: GroupAffinity` | Fixa a thread em um processador logico; None quando o Windows recusa. |
| `AfinidadeAnterior.drop` | 162-167 | `&mut self` | Restaura a afinidade anterior da thread. |
| `afinidade_do_nucleo` | 171-179 | `nucleo: NucleoFisico` | Afinidade de um unico processador logico do nucleo, se a mascara existir. |
| `frequencia_de_perf_status` | 182-187 | `valor: u64` | Frequencia aproximada em GHz a partir do MSR_PERF_STATUS. |
| `tensao_de_perf_status` | 191-195 | `valor: u64` | Tensao em volts a partir do MSR_PERF_STATUS: VID em EDX[15:0] (bits 47:32), em unidades de 1/8192 V, com filtro de plausibilidade. |
| `montar_sensores` | 198-255 | `tj_max: f64, nucleos: &[Option<f64>], pacote: Option<f64>` | Monta os sensores de temperatura do Intel na ordem exibida. |
| `CpuIntel.novo` | 267-274 | `pawn: PawnIo` | Cria o leitor com o modulo IntelMSR ja carregado no PawnIO. |
| `CpuIntel.ler_msr` | 277-282 | `&self, nucleo: NucleoFisico, indice: i64` | Le um MSR em um processador logico de um nucleo fisico. |
| `CpuIntel.ler` | 285-327 | `&mut self` | Le o instante atual do processador. |
| `CpuIntel.ler_potencia_pacote` | 330-353 | `&mut self, primeiro: Option<NucleoFisico>` | Calcula a potencia do pacote pela energia acumulada do RAPL. |

### `sensores_cpu.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `modulo_para` | 63-71 | `info: &InfoCpu` | Escolhe o modulo conforme o fabricante e a familia do processador. |
| `erro_de_carga` | 74-79 | `erro: ErroSensor, info: &InfoCpu` | Converte erro 50 do carregamento em processador nao suportado. |
| `SensorCpu.abrir` | 101-123 | none | Detecta o processador, carrega o modulo oficial e abre a leitura. |
| `SensorCpu.fonte` | 126-131 | `&self` | Nome da fonte usado nos sensores do processador. |
| `SensorCpu.ler` | 134-139 | `&mut self` | Le o instante atual do processador. |
| `carregar_modulo` | 143-146 | `pawn: &PawnIo, modulo: &[u8], info: &InfoCpu` | Carrega o modulo no PawnIO traduzindo o erro de compatibilidade. |
| `test.info` | 153-160 | `fabricante: FabricanteCpu, familia: u32, modelo: u32` | Monta a identificacao de processador usada nos testes. |
| `test.escolhe_modulo_por_processador` | 164-178 | none | Intel usa o modulo Intel e AMD Ryzen das familias 17h, 19h e 1Ah usa o AMD. |
| `test.erro_50_de_carga_vira_processador_nao_suportado` | 182-188 | none | Erro 50 no carregamento significa processador nao suportado pelo modulo. |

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
| `ler_cadeia_do_buffer` | 61-78 | `buffer: &[u8], ponteiro: usize` | Le uma cadeia UTF-16 terminada em zero dentro do buffer da enumeracao. |
| `ler_registro` | 81-92 | `buffer: &[u8], deslocamento: usize` | Le um registro do buffer sem exigir alinhamento. |
| `obter_todos_servicos` | 95-161 | none | Todos os servicos do SCM (nome, exibicao, estado e PID) numa enumeracao so. |
| `obter_servicos_por_pid` | 164-176 | none | Servicos agrupados pelo PID hospedeiro, so com nome de exibicao. |
| `test.layout_do_registro` | 184-193 | none | O layout do registro e do status segue o x64 do Windows. |
| `test.le_registro_desalinhado` | 197-211 | none | A leitura de um registro em endereco desalinhado funciona. |
| `test.enumera_servicos_reais` | 215-219 | none | A enumeracao real do SCM traz servicos com nome de exibicao na maquina de referencia. |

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
| `normalizar_conta` | 154-156 | `texto: &str` | Normaliza um nome de conta para comparacao: sem espacos nas pontas e em minusculas Unicode. |
| `identidade_confere` | 162-173 | `dominio: &str, usuario: &str, esperado: &str` | Verdadeiro quando o texto esperado identifica a conta crua da sessao. |
| `sessao_confere` | 176-187 | `sessao_id: u32, usuario_esperado: &str` | Verdadeiro quando a sessao existe e pertence ao usuario esperado. |
| `desconectar` | 190-202 | `sessao_id: u32, usuario_esperado: &str` | Desconecta uma sessao depois de conferir o usuario bruto esperado (`usuario` ou `dominio\usuario`). |
| `fazer_logoff` | 205-217 | `sessao_id: u32, usuario_esperado: &str` | Faz logoff de uma sessao depois de conferir o usuario bruto esperado (`usuario` ou `dominio\usuario`). |
| `ler_sessoes_para_ui` | 220-251 | `nome_completo: bool` | Linhas da pagina Usuarios a partir das sessoes WTS, com reserva local. |
| `test.sessoes_reais` | 259-268 | none | Sessoes reais nao incluem a sessao 0 e tem usuario. |
| `test.acoes_recusam_sessao_inexistente` | 272-275 | none | Sessao inexistente e recusada nas duas acoes. |
| `test.identidade_crua_compara_sem_depender_do_nome_exibido` | 279-291 | none | Comparacao usa a identidade crua, sem caixa, com dominio opcional e conta de sistema. |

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
| `memoria` | 170-207 | `estruturas: &[EstruturaSmbios]` | Extrai slots e modulos de memoria das estruturas SMBIOS. |
| `placa_mae` | 210-218 | `estruturas: &[EstruturaSmbios]` | Nome da placa mae: fabricante e produto separados por espaco. |
| `contagem` | 221-223 | `estruturas: &[EstruturaSmbios]` | Ventilador e temperatura do SMBIOS nao sao usados; funcao so para testes. |
| `test.tabela_sintetica` | 230-267 | none | Monta uma tabela SMBIOS sintetica no formato RawSMBIOSData. |
| `test.interpreta_tabela_sintetica` | 271-280 | none | Parser le placa, slots, velocidade e formato da tabela sintetica. |
| `test.tabela_com_modulo` | 283-296 | `formato: u8` | Monta uma tabela crua com um unico modulo de memoria do formato informado. |
| `test.formato_sodimm_usa_codigo_correto` | 300-307 | none | O codigo 0x0D do SMBIOS e SODIMM; 0x0B e Row of chips, nunca SODIMM. |
| `test.tabela_real_tem_placa_e_memoria` | 311-318 | none | A tabela real do computador de referencia traz placa e memoria. |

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
| `erro_dados_invalidos` | 20-22 | none | Erro de dados invalidos, como o Win32Exception(13) do C#. |
| `MemoriaLegivel.new` | 58-62 | none | Estado inicial: nenhuma regiao conhecida. |
| `MemoriaLegivel.cobre` | 65-117 | `&mut self, endereco: *const c_void, tamanho: usize` | Verdadeiro quando todo o intervalo esta em paginas legiveis. |
| `MemoriaLegivel.comprimento_texto` | 120-132 | `&mut self, texto: *const u16, maximo: usize` | Caracteres ate o zero final, ou -1 se ilegivel ou maior que o maximo. |
| `sid_valido` | 136-145 | `bytes: &[u8]` | Confere revisao 1 e contagem de subautoridades coerente com o tamanho. |
| `sid_para_texto` | 148-170 | `bytes: &[u8]` | Converte um SID binario valido para o texto `S-1-...`. |
| `ler_sid` | 173-196 | `registro: &RegistroSrum, memoria: &mut MemoriaLegivel, cache: &mut HashMap<(usize, [u8; 68]), Option<String>>` | Le o SID de um registro com as conferencias de memoria do C#. |
| `converter` | 199-301 | `provedor: u32, conjunto: &ConjuntoRegistrosSrum` | Converte os registros crus do conjunto em usos prontos para agregacao. |

### `srum.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `SystemTimeSrum.de_unix` | 52-64 | `segundos: i64` | SystemTime a partir de segundos Unix UTC. |
| `SystemTimeSrum.para_unix` | 67-78 | `self` | Segundos Unix UTC correspondentes, ou None se a data for invalida. |
| `normalizar_pasta` | 143-149 | `texto: &str` | Normaliza uma pasta para comparacao sem caixa, sem barra final e sem prefixo verbatim. |
| `modulo_na_pasta` | 152-161 | `caminho_modulo: &str, pasta_sistema: &str` | Verdadeiro quando o caminho do modulo fica diretamente dentro da pasta informada. |
| `caminho_do_modulo` | 164-181 | `modulo: *mut c_void` | Caminho completo do modulo carregado, quando o Windows informa. |
| `pasta_sistema` | 184-198 | none | Pasta System32 informada pelo Windows, sem barra final. |
| `modulo_na_system32` | 201-209 | `modulo: *mut c_void` | Confere que o modulo carregado fica dentro da pasta System32 do Windows. |
| `carregar_api` | 212-253 | none | Carrega a srumapi.dll uma unica vez por processo. |
| `SrumApi.drop` | 257-264 | `&mut self` | Descarrega a DLL ao fim da vida da API estatica. |
| `tamanhos_corretos` | 268-273 | none | Confere os tamanhos das estruturas no x64, como o teste do C#. |
| `mensagem_erro` | 276-278 | `codigo: u32` | Mensagem de erro do Windows para um codigo. |
| `ConjuntoGuard.drop` | 288-293 | `&mut self` | Chama SruFreeRecordSet uma unica vez. |
| `consultar` | 297-324 | `provedor: u32, inicio_unix: i64, fim_unix: i64, escopo: u32` | Consulta um provedor do SRUM e devolve os registros ja reduzidos. |
| `test.tamanhos_das_estruturas` | 332-334 | none | Tamanhos das estruturas batem com o layout do x64. |
| `test.valida_sid` | 338-348 | none | Validacao de SID igual aos casos do teste C#. |
| `test.system_time_ida_e_volta` | 352-356 | none | Conversao de data UTC ida e volta pelo SystemTime do SRUM. |
| `test.dll_em_pasta_temporaria_e_recusada` | 360-372 | none | DLL em pasta temporaria e recusada pelo caminho, sem carregar a biblioteca. |

### `substituto_taskmgr_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ChaveTemporaria.drop` | 21-27 | `&mut self` | Apaga a subchave temporaria criada pelo teste. |
| `valor_do_debugger_vem_entre_aspas` | 32-38 | none | O valor Debugger guarda o caminho entre aspas. |
| `comparacao_normaliza_aspas_maiusculas_e_barra_final` | 42-50 | none | A comparacao ignora aspas, maiusculas e barra final. |
| `ativa_desativa_e_preserva_outros_valores` | 54-102 | none | Chave temporaria: ativa, confere conflito de outro programa e preserva valores vizinhos. |

### `substituto_taskmgr.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ErroSubstituicao.fmt` | 34-38 | `&self, saida: &mut fmt::Formatter<'_>` | Escreve a explicacao em portugues para diagnosticos. |
| `formatar_debugger` | 44-46 | `exe: &Path` | Texto gravado no valor Debugger: caminho completo entre aspas. |
| `normalizar` | 49-55 | `caminho: &str` | Normaliza um caminho para comparacao: sem aspas, sem barra final e em minusculas. |
| `mesmo_caminho` | 58-60 | `valor: &str, exe: &Path` | Verdadeiro quando o valor aponta para o executavel informado. |
| `estado_em` | 63-72 | `subchave: &str, exe: &Path` | Le o estado da substituicao em uma subchave informada. |
| `estado` | 75-77 | `exe: &Path` | Le o estado da substituicao do Gerenciador de Tarefas do Windows. |
| `ativar_em` | 80-89 | `subchave: &str, exe: &Path` | Ativa a substituicao em uma subchave informada, preservando os demais valores. |
| `ativar` | 92-94 | `exe: &Path` | Ativa a substituicao do Gerenciador de Tarefas do Windows. |
| `desativar_em` | 99-117 | `subchave: &str, exe: &Path` | Remove a substituicao somente quando ela aponta para o executavel informado. |
| `desativar` | 120-122 | `exe: &Path` | Remove a substituicao do Gerenciador de Tarefas quando ela e deste executavel. |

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

### `tempo_local.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `data_local_de_unix` | 33-54 | `segundos: i64` | Data local (dia, mes, ano) de um instante em segundos Unix UTC. |
| `test.devolve_data_plausivel_para_agora` | 62-71 | none | O relogio atual vira uma data valida no fuso local. |
<!-- agents-index:end -->

<!-- folder-indexes:begin -->
## Folder indexes

- [gt-platform/src/hawk/AGENTS.md](hawk/AGENTS.md)
<!-- folder-indexes:end -->
