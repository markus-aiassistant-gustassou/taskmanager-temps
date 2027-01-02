# src

<!-- agents-index:begin -->
## Index

### `arvore.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ValorOrdenacao.comparar` | 32-45 | `&self, outra: &Self` | Compara dois valores da mesma coluna. |
| `pai_valido` | 50-54 | `filho: &ProcessoLeitura, pai: &ProcessoLeitura` | O pai so e aceito se existir na amostra e nao tiver comecado depois do filho, o que evita ligar processos a um PID reutilizado. |
| `achatar` | 57-166 | `todos: &[ProcessoLeitura], expandidos: &HashSet<u32>, chave: K, decrescente: bool, filtro: Option<F>` | Achat os processos na ordem da arvore, aplicando o filtro quando houver. |
| `adicionar` | 169-212 | `indice: usize, nivel: usize, todos: &[ProcessoLeitura], filhos_por_pai: &HashMap<u32, Vec<usize>>, expandidos: &HashSet<u32>, chave: &K, resultado: &mut Vec<NoArvore>, caminho: &mut HashSet<u32>` | Acrescenta um no e, quando expandido, os seus filhos em profundidade. |
| `test.fazer` | 219-231 | `pid: u32, pai: u32, inicio: i64, nome: &str` | Monta um processo de teste com pai e instante de inicio conhecidos. |
| `test.amostra` | 234-245 | none | Amostra dos casos de teste da arvore C#: ciclo, orfao e pai tardio. |
| `test.por_pid` | 248-250 | `item: &ProcessoLeitura` | Chave numerica por PID para as comparacoes da arvore. |
| `test.achata_ordem_niveis_e_filhos` | 254-266 | none | A arvore achata na ordem esperada, com niveis e filhos marcados. |
| `test.recolhida_mostra_so_raizes` | 270-281 | none | Arvore recolhida mostra somente as raizes. |
| `test.filtro_mantem_ancestrais` | 285-296 | none | Filtro mantem os ancestrais do processo encontrado. |

### `atualizacao_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `normalizar_e_comparar_versoes` | 25-32 | none | Normalizacao aceita espacos e o prefixo v, e rejeita texto invalido. |
| `interpretar_release_encontra_setup` | 36-46 | none | A release de teste resolve a versao e o asset do instalador. |
| `interpretar_release_sem_setup` | 50-54 | none | Sem o asset do instalador, a release continua valida sem instalador. |
| `interpretar_releases_ordena_da_mais_nova` | 67-73 | none | A lista ignora rascunhos, pre-releases e tags invalidas, e ordena pela versao. |
| `formatar_notas_limpa_marcacao` | 77-83 | none | As notas viram texto legivel, com marcadores e sem marcacao Markdown. |
| `formatar_notas_corta_secao_sha256` | 87-97 | none | A secao de hashes e verificacao nao entra nas notas mostradas no app. |
| `formatar_notas_corta_secao_tecnica_das_releases` | 101-107 | none | O formato usado nas releases publicadas tambem sai das notas. |
| `digest_sha256_invalido_nao_oferece_instalador` | 111-122 | none | Digest valido aceita prefixo e caixa; invalido ou com Unicode nao oferece instalador. |
| `formatar_notas_imagem_aninhada` | 126-129 | none | Imagem dentro de link e imagem simples viram apenas o texto alternativo. |

### `atualizacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `versao_tupla` | 53-82 | `texto: &str` | Converte uma versao em texto para a tupla maior, menor e correcao. |
| `normalizar_versao` | 85-88 | `texto: &str` | Normaliza uma tag como "v0.7.0" para "0.7.0"; None quando nao e versao valida. |
| `tem_atualizacao` | 91-96 | `versao_atual: &str, versao_nova: &str` | Verdadeiro quando a versao nova e maior que a atual. |
| `dados_da_release` | 99-113 | `raiz: &serde_json::Value` | Monta as informacoes basicas de um objeto de release, sem os assets. |
| `digest_sha256` | 116-124 | `texto: &str` | Extrai um SHA-256 valido (prefixo `sha256:` opcional) em 64 digitos hex. |
| `interpretar_release` | 131-162 | `json: &str` | Interpreta o JSON da ultima release; None quando a tag nao e uma versao valida. |
| `interpretar_releases` | 168-180 | `json: &str` | Interpreta a lista de releases do GitHub, sem rascunhos nem pre-releases. |
| `fim_marcacao` | 183-196 | `bytes: &[u8], inicio: usize, abre: u8, fecha: u8` | Acha o fechamento de uma marcacao aberta em `inicio`, respeitando aninhamento. |
| `limpar_trecho` | 199-232 | `linha: &str` | Remove marcacao inline (links, imagens, destaque e codigo) de um trecho. |
| `limpar_marcacao_inline` | 235-237 | `linha: &str` | Remove marcacao Markdown simples, como links, imagens, negrito e codigo inline. |
| `formatar_notas` | 243-280 | `texto: &str` | Converte as notas Markdown da release em texto legivel pela interface. |

### `calculos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `percentual_cpu` | 4-11 | `delta_ticks: i64, segundos_decorridos: f64, processadores: u32` | Percentual de CPU a partir da diferenca de tempo de CPU. |
| `taxa_bytes_por_segundo` | 14-20 | `delta_bytes: u64, segundos_decorridos: f64` | Taxa de bytes por segundo a partir da diferenca acumulada. |
| `fracao_mapa_de_calor` | 23-28 | `valor: f64, maximo: f64` | Intensidade do mapa de calor entre 0 e 1, com reforco visual. |
| `nome_sem_extensao` | 31-38 | `nome_executavel: &str` | Nome sem a extensao do executavel. |
| `nome_do_grupo` | 41-64 | `pid: u32, nome_executavel: &str, nome_amigavel: &str, primeiro_servico: Option<&str>` | Nome do grupo de um processo na pagina Processos. |
| `traduzir_usuario` | 67-82 | `dominio: &str, nome: &str` | Traduz contas conhecidas do NT AUTHORITY para portugues. |
| `nome_conta_exibicao` | 85-99 | `dominio: &str, nome: &str, completo: bool` | Nome da conta para exibicao: contas de sistema sempre traduzidas e curtas. |
| `test.cpu_dois_nucleos_em_doze` | 107-110 | none | CPU de dois nucleos em doze logicos fica perto de 16,67 por cento. |
| `test.cpu_zero_sem_decorrido` | 114-117 | none | Sem tempo decorrido ou sem ticks, o percentual de CPU e zero. |
| `test.grupo_svchost_usa_servico` | 121-131 | none | Grupo do svchost usa o nome do primeiro servico associado. |
| `test.grupo_sistema_pids_especiais` | 135-141 | none | PIDs 0 e 4 viram NT Kernel e System. |
| `test.grupo_amigavel_tem_prioridade` | 145-150 | none | Nome amigavel do processo tem prioridade sobre o executavel. |
| `test.mapa_de_calor_reforca_meio` | 154-158 | none | Fracao do mapa de calor reforca valores do meio da faixa. |
| `test.nome_sem_extensao_com_caminho` | 162-166 | none | Nome sem extensao ignora pasta e mantem nome sem ponto inicial. |
| `test.grupo_pid_um_nao_e_sistema` | 170-172 | none | So PIDs 0 e 4 viram NT Kernel e System, como na versao C#. |
| `test.conta_sistema_traduz` | 176-181 | none | Conta de sistema e sempre traduzida, curta ou completa. |
| `test.conta_comum_curta_e_completa` | 185-189 | none | Conta comum sai curta sem dominio e completa com dominio. |

### `configuracao_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `contar_temporarios` | 7-16 | `pasta: &Path, prefixo: &str` | Conta arquivos temporarios com o prefixo informado na pasta. |
| `padroes_da_versao_anterior` | 20-29 | none | Padroes batem com a versao anterior e intervalo normal e 1000 ms. |
| `velocidade_rapida_e_lenta` | 33-41 | none | Velocidade rapida da 500 ms e lenta da 2000 ms. |
| `ida_e_volta_em_temporario` | 45-73 | none | Configuracao salva, trocada por renomeacao e relida sem sobras temporarias. |
| `falha_ao_trocar_preserva_arquivo_anterior` | 78-104 | none | Falha na troca preserva o arquivo anterior e remove o temporario. |
| `aceita_bom_utf8` | 108-118 | none | O arquivo gravado pela versao C# pode comecar com BOM e ainda assim carrega. |
| `sem_idioma_usa_sistema` | 122-130 | none | Configuracao antiga sem Idioma carrega usando o padrao Sistema. |
| `padroes_da_janela_sem_retangulo` | 134-140 | none | Janela comeca sem retangulo salvo e com a barra lateral normal. |
| `retangulo_janela_exige_tamanho_minimo` | 144-163 | none | Retangulo so e restauravel com tamanho maior ou igual ao minimo novo. |
| `retangulo_da_janela_ida_e_volta` | 167-186 | none | Retangulo salvo volta na releitura com os nomes gravados. |
| `limite_alerta_efetivo` | 190-205 | none | O limite efetivo do alerta exige interruptor ligado e faixa valida. |
| `configuracao_sem_larguras_usa_mapa_vazio` | 209-215 | none | Configuracao sem a chave de larguras continua valendo, com o mapa vazio. |
| `configuracao_sem_abertura_sem_admin_usa_verdadeiro` | 219-235 | none | Configuracao antiga sem a opcao de abertura abre sem pedir administrador por padrao. |
| `larguras_de_colunas_ida_e_volta` | 239-257 | none | As larguras personalizadas das colunas sobrevivem a gravacao e leitura. |

### `configuracao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `criar_temporario` | 14-40 | `caminho: &Path` | Cria um arquivo temporario unico ao lado do destino, sem tocar no destino. |
| `Configuracao.default` | 147-175 | none | Padroes iguais aos da versao anterior. |
| `Configuracao.intervalo_ms` | 180-186 | `&self` | Intervalo de atualização em milissegundos conforme a velocidade. |
| `Configuracao.retangulo_janela` | 189-198 | `&self` | Retangulo salvo da janela como (x, y, largura, altura), quando restauravel. |
| `Configuracao.modulos_efetivos` | 201-203 | `&self` | Retrato efetivo dos módulos a partir do mapa cru gravado. |
| `Configuracao.definir_modulo` | 206-208 | `&mut self, id: crate::modulos::ModuloId, ligado: bool` | Grava só a chave crua do módulo alterado. |
| `Configuracao.salvar_perfil_modulos` | 215-222 | `&mut self, nome: &str` | Salva o conjunto cru atual como perfil nomeado. |
| `Configuracao.aplicar_perfil_modulos` | 225-231 | `&mut self, nome: &str` | Aplica o perfil nomeado gravando só as chaves presentes nele. |
| `Configuracao.restaurar_modulos_padrao` | 234-236 | `&mut self` | Apaga só o mapa cru de módulos, voltando ao padrão de fábrica. |
| `Configuracao.limite_alerta_efetivo` | 239-247 | `&self` | Limite efetivo do alerta de temperatura, quando ligado e valido. |
| `Configuracao.caminho_padrao` | 250-256 | none | Caminho padrão do arquivo de configuração. |
| `Configuracao.carregar` | 263-265 | none | Carrega a configuração do caminho padrão, ou os padrões quando o arquivo não existe. |
| `Configuracao.carregar_de` | 272-279 | `caminho: &Path` | Carrega a configuração de um caminho informado. |
| `Configuracao.salvar` | 286-288 | `&self` | Grava a configuração no caminho padrão. |
| `Configuracao.salvar_em` | 299-320 | `&self, caminho: &Path` | Grava a configuração em um caminho informado. |

### `desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `temperatura_valida` | 121-123 | `valor: f64` | Diz se uma temperatura pode ser exibida. |
| `temperatura_cpu_exibida` | 126-140 | `sensores: Option<&SensoresLeitura>, desempenho: Option<&DesempenhoLeitura>` | Temperatura da CPU para exibir, com o sensor tendo prioridade. |
| `temperatura_gpu_exibida` | 143-157 | `sensores: Option<&SensoresLeitura>, desempenho: Option<&DesempenhoLeitura>` | Temperatura da GPU para exibir, com o sensor tendo prioridade. |
| `nivel_temperatura` | 160-168 | `celsius: f64` | Nivel de cor da temperatura: 0 normal, 1 media, 2 alta. |
| `maior_temperatura_dos_discos` | 171-179 | `discos: &[DiscoLeitura]` | Maior temperatura valida entre os discos lidos. |
| `tipo_disco_de` | 182-196 | `media_type: &str, bus_type: &str, modelo: &str` | Tipo do disco a partir da midia, do barramento e do modelo. |
| `test.tipo_disco` | 205-211 | none | Classificacao de disco segue as regras do C#. |
| `test.leitura_padrao` | 215-223 | none | Leitura padrao comeca zerada e sem listas. |
| `test.temperatura_cpu_usa_sensor_e_depois_reserva` | 227-247 | none | Temperatura da CPU usa o sensor e cai na leitura de desempenho. |
| `test.temperatura_gpu_usa_sensor_e_depois_reserva` | 251-269 | none | Temperatura da GPU usa o sensor e cai na leitura de desempenho. |
| `test.temperatura_ignora_valor_invalido` | 273-295 | none | Valor zero, negativo ou nao finito e tratado como leitura ausente. |
| `test.nivel_temperatura_por_faixa` | 299-304 | none | Niveis de cor seguem os limiares da versao C#. |
| `test.maior_temperatura_dos_discos_considera_so_validos` | 308-334 | none | Maior temperatura de disco ignora discos sem leitura valida. |

### `diff.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `aplicar` | 4-38 | `destino: &mut Vec<T>, alvo: &[T]` | Ajusta `destino` ao conteudo de `alvo` e devolve `true` quando algo mudou. |
| `test.move_insere_e_remove` | 46-50 | none | O ajuste move, insere e remove mantendo os itens ja presentes. |
| `test.igual_nao_muda_e_vazio_esvazia` | 54-59 | none | Lista igual nao muda, e alvo vazio esvazia o destino. |

### `filtros.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `passa` | 17-35 | `item: &ProcessoLeitura, filtros: &[&str]` | Verdadeiro quando o processo passa em todos os filtros ativos. |
| `test.item_teste` | 43-52 | none | Monta um processo de teste com os campos usados pelos filtros. |
| `test.filtros_rapidos_aceitam` | 56-63 | none | Cada filtro rapido aceita o item que tem a caracteristica correspondente. |
| `test.filtros_combinados_rejeitam` | 67-75 | none | Filtros combinados rejeitam um item comum, e lista vazia aceita tudo. |

### `formatacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `separador_milhar` | 6-11 | `idioma: Idioma` | Separador de milhar de cada idioma. |
| `separador_decimal` | 14-19 | `idioma: Idioma` | Separador decimal de cada idioma. |
| `inteiro_com_milhar` | 22-34 | `valor: i64, separador: char` | Insere o separador de milhar escolhido. |
| `um_decimal` | 37-48 | `valor: f64, idioma: Idioma` | Formata com uma casa decimal e o separador do idioma. |
| `arredondar_meio_par` | 51-63 | `valor: f64` | Arredonda para inteiro com meio para par, como o Math.Round padrao do C#. |
| `percentual_total` | 66-68 | `valor: f64` | Formata um percentual inteiro, como os totais do cabecalho. |
| `percentual_processo` | 71-77 | `valor: f64, idioma: Idioma` | Formata o percentual de um processo com uma casa decimal. |
| `memoria_mb` | 80-86 | `bytes: i64, idioma: Idioma` | Formata bytes como MB com uma casa decimal. |
| `memoria_detalhes` | 89-95 | `bytes: i64, idioma: Idioma` | Formata bytes como K, no padrao da pagina Detalhes. |
| `velocidade_mb_s` | 98-105 | `bytes_por_segundo: f64, idioma: Idioma` | Formata uma taxa em MB/s. |
| `velocidade_mbps` | 108-115 | `bytes_por_segundo: f64, idioma: Idioma` | Formata uma taxa em Mbps. |
| `inteiro` | 118-120 | `valor: i64, idioma: Idioma` | Formata um inteiro com separador de milhar. |
| `decimal` | 123-131 | `valor: f64, casas: usize, idioma: Idioma` | Formata um numero com a quantidade pedida de casas decimais. |
| `tempo_cpu` | 134-143 | `segundos: f64` | Formata um tempo de CPU como horas:minutos:segundos. |
| `uso_mb` | 146-152 | `bytes: u64, idioma: Idioma` | Formata bytes de uso (sem sinal) como MB com uma casa decimal. |
| `cache_kb` | 155-161 | `kb: f64, idioma: Idioma` | Formata um tamanho de cache informado em KB: MB com uma casa acima de 1024 KB. |
| `temperatura_c` | 164-166 | `valor: f64` | Formata uma temperatura em Celsius arredondada para inteiro. |
| `rpm` | 169-171 | `valor: f64` | Formata uma rotacao em RPM arredondada para inteiro com meio para par. |
| `data` | 174-180 | `dia: u8, mes: u8, ano: u16, idioma: Idioma` | Formata uma data numerica na ordem do idioma. |
| `test.percentual_um_decimal` | 193-199 | none | Percentual de processo sai com uma casa e sem fracao insignificante. |
| `test.percentual_total_arredonda` | 203-208 | none | Percentual total arredonda para inteiro com meio para par. |
| `test.memoria_em_mb_e_k` | 212-220 | none | Memoria em MB e em K segue os separadores do idioma. |
| `test.velocidades` | 224-229 | none | Velocidades em Mbps e MB por segundo seguem o idioma. |
| `test.inteiro_com_milhar_por_idioma` | 233-238 | none | Inteiro ganha o separador de milhar do idioma. |
| `test.abaixo_de_um_mantem_zero` | 242-248 | none | Valores abaixo de um mantem o zero antes do separador. |
| `test.decimal_por_idioma` | 252-257 | none | Decimal com casas fixas respeita o separador. |
| `test.tempo_cpu_formata` | 261-266 | none | Tempo de CPU segue horas:minutos:segundos, inclusive horas longas. |
| `test.uso_mb_formata` | 270-275 | none | Uso em MB sem sinal segue o idioma. |
| `test.cache_formata` | 279-284 | none | Cache abaixo de 1024 KB sai em KB e acima sai em MB com uma casa. |
| `test.temperatura_formata` | 288-292 | none | Temperatura em Celsius sai arredondada para inteiro com meio para par. |
| `test.rpm_formata` | 296-300 | none | Rotacao em RPM sai arredondada para inteiro com meio para par. |
| `test.data_por_idioma` | 304-309 | none | A data segue a ordem do idioma. |

### `grafico_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `frequencia_cpu_prefere_sensor_e_cai_na_velocidade` | 7-30 | none | Frequencia da CPU prefere o sensor e cai na velocidade do Windows. |
| `clock_gpu_ausente_quando_sem_leitura` | 34-42 | none | Clock da GPU so aparece quando o sensor informa valor valido. |
| `limite_escala_arredonda_para_cima_com_folga` | 46-52 | none | Escala arredonda para cima com folga e respeita o minimo. |
| `amostra` | 55-57 | `instante: f64, valor: Option<f64>` | Cria uma amostra de frequencia para os testes. |
| `caminho_serie_usa_janela_de_sessenta_segundos` | 61-67 | none | O caminho usa a janela de 60 segundos reais, nao 60 amostras. |
| `lacuna_maior_que_intervalo_quebra_linha` | 71-78 | none | Lacuna maior que o intervalo esperado quebra o traco sem virar zero. |
| `amostra_none_quebra_linha` | 82-93 | none | Amostra sem leitura quebra o seguimento e nao vira zero. |
| `intervalo_rapido_define_o_limite_da_lacuna` | 97-102 | none | Intervalo rapido liga pontos proximos e separa pontos distantes. |
| `amostras_fora_da_janela_sao_ignoradas` | 106-119 | none | Amostras fora da janela nao aparecem nem contam para atual e maximo. |
| `media_e_menor_da_janela_ignoram_invalidas_e_fora_da_janela` | 123-133 | none | Media e menor valor da janela ignoram amostra sem leitura e fora da janela. |
| `media_e_menor_sem_valido_na_janela_sao_none` | 137-143 | none | Sem amostra valida na janela, media e menor valor nao existem. |
| `ultimo_ponto_usa_ultima_amostra_valida_da_janela` | 147-159 | none | Ultimo ponto valido usa a mesma caixa 60x100 do caminho da serie. |
| `serie_tem_linha_exige_par_seguido` | 163-169 | none | Duas amostras validas seguidas formam linha; isoladas nao. |

### `grafico.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `valor_positivo` | 19-21 | `valor: f64` | Diz se um valor de frequencia pode ser desenhado. |
| `janela_valida` | 24-30 | `janela: f64` | Usa a janela padrao quando o valor recebido nao serve. |
| `limiar_lacuna` | 33-39 | `intervalo: f64` | Intervalo maximo entre duas amostras para ligar o traco. |
| `amostras_visiveis` | 42-58 | `serie: &[AmostraFrequencia], agora: f64, janela: f64` | Amostras dentro da janela de tempo, em ordem de coleta. |
| `valor_atual` | 61-70 | `serie: &[AmostraFrequencia], agora: f64, janela: f64` | Ultimo valor valido dentro da janela de tempo. |
| `maior_valor` | 73-79 | `serie: &[AmostraFrequencia], agora: f64, janela: f64` | Maior valor valido dentro da janela de tempo. |
| `media_janela` | 82-96 | `serie: &[AmostraFrequencia], agora: f64, janela: f64` | Media dos valores validos dentro da janela de tempo. |
| `menor_valor` | 99-107 | `serie: &[AmostraFrequencia], agora: f64, janela: f64` | Menor valor valido dentro da janela de tempo. |
| `frequencia_cpu_para_grafico` | 110-122 | `sensores: Option<&SensoresLeitura>, desempenho: Option<&DesempenhoLeitura>` | Frequencia da CPU para o grafico, com o sensor tendo prioridade. |
| `clock_gpu_para_grafico` | 125-129 | `sensores: Option<&SensoresLeitura>` | Clock da GPU para o grafico, quando o sensor informa valor valido. |
| `limite_escala_frequencia` | 132-142 | `maximo_observado: f64, passo: f64, minimo: f64` | Limite superior da escala, com folga e arredondado pelo passo. |
| `serie_tem_linha` | 145-169 | `serie: &[AmostraFrequencia], agora: f64, janela: f64, intervalo: f64` | Diz se ha um par seguido de amostras validas dentro da janela. |
| `caminho_serie` | 172-206 | `serie: &[AmostraFrequencia], agora: f64, janela: f64, intervalo: f64, maximo: f64` | Monta o caminho SVG do grafico na janela de tempo, quebrando lacunas. |
| `ultimo_ponto` | 209-230 | `serie: &[AmostraFrequencia], agora: f64, janela: f64, maximo: f64` | Ultimo ponto valido da janela, nas mesmas coordenadas do caminho da serie. |

### `historico_agregador.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `periodo_inicio` | 13-15 | `agora_unix: i64` | Inicio do periodo de 30 dias para um instante informado. |
| `segundos_de_cpu` | 18-24 | `ciclos: u64, ciclos_por_segundo: f64` | Segundos de CPU a partir dos ciclos e da frequencia informada. |
| `valor_de_campo` | 27-39 | `campos: &[(u32, u32, u64)], id_procurado: u32` | Valor de um campo do registro: tipo 1 guarda 64 bits, tipo 0 guarda 32 bits. |
| `familia_do_pacote` | 42-49 | `nome_completo: &str` | Familia de um pacote no formato nome_versao_arquitetura_recurso_publicador. |
| `nome_curto` | 52-62 | `tipo: TipoAplicativoHistorico, nome_app: &str` | Nome curto de um aplicativo a partir do nome bruto do registro. |
| `chave_do_aplicativo` | 65-73 | `tipo: TipoAplicativoHistorico, nome_app: &str` | Chave estavel do aplicativo: programas ignoram pastas de versao, pacotes usam a familia. |
| `chave_programa` | 76-93 | `caminho_nt: &str` | Chave de programa sem as pastas intermediarias de versao. |
| `eh_pasta_versao` | 96-102 | `parte: &str` | Verdadeiro quando a pasta parece ser uma versao ou um hash de build. |
| `eh_sid_incluido` | 105-118 | `sid: Option<&str>, usuario_atual: Option<&str>` | Verdadeiro quando o SID entra no historico exibido. |
| `corresponde_busca` | 121-127 | `nome: &str, filtro: &str` | Verdadeiro quando o nome corresponde ao texto de busca. |
| `converter_com_mapa` | 130-151 | `caminho_nt: &str, mapa: &HashMap<String, String>` | Converte um caminho NT do SRUM para letra de unidade usando o mapa informado. |
| `Acumulador.somar` | 168-182 | `&mut self, registro: &RegistroUsoSrum, curto: &str, curto_tem_maiuscula: bool` | Soma um registro e guarda o caminho mais recente de programas. |
| `agregar` | 187-275 | `registros: &[RegistroUsoSrum], ciclos_por_segundo: f64, filtro_sid: F, resolver_caminho: R, obter_descricao: D` | Soma os registros em uma linha por aplicativo, resolvendo nome e caminho pelas funcoes injetadas. |
| `test.registro` | 282-293 | `tipo: TipoAplicativoHistorico, nome: &str, sid: Option<&str>, momento: i64` | Monta um registro SRUM de teste com SID informado. |
| `test.periodo_ciclos_e_campos` | 297-306 | none | Periodo, conversao de ciclos e leitura de campo seguem o C#. |
| `test.chaves_de_aplicativo` | 310-324 | none | Chaves ignoram pasta de versao, usam familia no pacote e ignoram caixa no servico. |
| `test.sid_incluido` | 328-335 | none | SID ausente, do usuario e de sistema entram; o de outro usuario nao. |
| `test.converte_caminho_nt` | 339-348 | none | Conversao de caminho NT usa o mapa de dispositivos informado. |
| `test.agregar_soma_e_filtra` | 352-390 | none | Registros de teste do C#: soma programa, exclui outro usuario e mantem sistema. |

### `historico_aplicativos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ItemHistoricoAplicativo.bytes_rede` | 63-65 | `&self` | Total de rede enviada e recebida. |
| `test.bytes_rede_soma` | 96-109 | none | Total de rede soma enviado e recebido com saturacao. |

### `historico.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `HistoricoSimples.new` | 14-19 | `capacidade: usize` | Cria um histórico com a capacidade informada. |
| `HistoricoSimples.capacidade` | 22-24 | `&self` | Capacidade máxima do histórico. |
| `HistoricoSimples.quantidade` | 27-29 | `&self` | Quantidade atual de valores guardados. |
| `HistoricoSimples.is_empty` | 32-34 | `&self` | Verdadeiro quando não há valores guardados. |
| `HistoricoSimples.ultimo` | 37-39 | `&self` | Último valor guardado, ou zero quando está vazio. |
| `HistoricoSimples.adicionar` | 42-47 | `&mut self, valor: f64` | Acréscimo de um novo valor, descartando o mais antigo se estiver cheio. |
| `HistoricoSimples.limpar` | 50-52 | `&mut self` | Apaga todos os valores guardados. |
| `HistoricoSimples.para_vetor` | 55-57 | `&self` | Valores em ordem cronológica, do mais antigo ao mais recente. |
| `HistoricoSimples.media` | 60-66 | `&self` | Média dos valores guardados. |
| `HistoricoSimples.maximo` | 69-71 | `&self` | Maior valor guardado, ou zero quando está vazio. |
| `HistoricoSimples.default` | 76-78 | none | Capacidade padrao de 60 amostras. |
| `test.circular_descarta_mais_antigo` | 87-95 | none | Historico circular descarta o valor mais antigo ao encher. |
| `test.vazio_retorna_zero` | 99-104 | none | Historico vazio devolve zero em ultimo, media e maximo. |

### `idioma.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Idioma.codigo` | 36-43 | `self` | Codigo salvo e usado pela interface Slint. |
| `Idioma.nome_nativo` | 46-53 | `self` | Nome do idioma escrito no proprio idioma. |
| `Idioma.fonte` | 56-61 | `self` | Nome da familia de fonte para o idioma. |
| `idioma_por_tag` | 68-84 | `tag: &str` | Converte uma etiqueta de idioma, como `pt-BR` ou `zh-Hans-CN`, no idioma suportado. |
| `resolver_sistema` | 87-89 | `tag_sistema: &str` | Idioma para uma etiqueta do Windows, com ingles como reserva. |
| `resolver` | 92-98 | `preferencia: &str, tag_sistema: &str` | Resolve a preferencia salva usando a etiqueta do idioma do Windows. |
| `normalizar_preferencia` | 101-119 | `preferencia: &str` | Normaliza a preferencia salva para um dos valores canonicos. |
| `texto` | 122-131 | `idioma: Idioma, chave: &str` | Texto do catalogo para a chave. |
| `chave_existe` | 134-136 | `chave: &str` | Verdadeiro quando a chave existe em algum grupo do catalogo. |
| `grupos` | 139-149 | none | Lista as funcoes de consulta de cada grupo do catalogo. |
| `texto_plural` | 152-163 | `idioma: Idioma, quantidade: usize, singular: &'a str, plural: &'a str` | Escolhe o texto singular ou plural conforme a quantidade. |
| `preencher` | 166-196 | `template: &str, argumentos: &[&str]` | Troca os marcadores `{0}`, `{1}` e assim por diante pelos argumentos. |
| `formatar` | 199-201 | `idioma: Idioma, chave: &str, argumentos: &[&str]` | Monta uma frase do catalogo substituindo os marcadores pelos argumentos. |
| `test.marcadores` | 210-227 | `texto: &str` | Extrai os marcadores de posicao presentes no texto. |
| `test.resolve_preferencia_e_sistema` | 231-243 | none | O idioma explicito vence; Sistema usa o Windows; desconhecido cai em ingles. |
| `test.normaliza_preferencia` | 247-255 | none | Preferencia salva e normalizada para os codigos canonicos. |
| `test.catalogo_completo` | 259-289 | none | Todos os grupos tem as quatro traducoes, sem vazios nem marcadores diferentes. |
| `test.preenche_marcadores` | 293-299 | none | A substituicao de marcadores aceita ordem trocada e ignora texto solto. |
| `test.chave_desconhecida` | 303-307 | none | Chave existente e conhecida; chave inventada fica visivel para detectar erro. |
| `test.plural_seleciona_forma` | 311-336 | none | Plural usa singular apenas para uma unidade. |

### `modulos_catalogo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `m` | 55-64 | `id: ModuloId, titulo: &'static str, resumo: &'static str` | Linha de interruptor de módulo. |
| `p` | 67-81 | `campo: &'static str, titulo: &'static str, resumo: &'static str, pai: Option<ModuloId>` | Linha de interruptor de campo fino, com pai opcional só para desabilitar. |
| `e` | 84-98 | `campo: &'static str, titulo: &'static str, resumo: &'static str, pai: Option<ModuloId>` | Linha de escolha cíclica de valor existente. |
| `a` | 101-115 | `campo: &'static str, titulo: &'static str, resumo: &'static str, pai: Option<ModuloId>` | Linha de ação, desabilitada quando o pai está desligado. |
| `test.catalogo_completo_e_sem_modulo_repetido` | 260-277 | none | Toda linha do catálogo tem textos nos quatro idiomas e módulo único. |

### `modulos_testes.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `mapa` | 8-10 | `pares: &[(&str, bool)]` | Monta um mapa cru com os pares informados. |
| `padrao_vazio_usa_padrao_de_cada_modulo` | 14-22 | none | Mapa vazio liga tudo no padrão de fábrica. |
| `pai_desligado_preserva_valor_cru_do_filho` | 26-42 | none | Pai desligado desliga o filho efetivo sem apagar o valor cru guardado. |
| `nucleo_exige_uma_lista_de_processos` | 46-60 | none | Pelo menos uma das duas listas de processos fica efetiva. |
| `json_com_chave_desconhecida_e_valor_invalido_carrega` | 64-75 | none | Chave desconhecida e valor nao booleano no JSON nao derrubam a leitura. |
| `modulos_ida_e_volta_no_json` | 79-89 | none | O campo Modulos volta na gravacao com a chave crua de cada modulo. |
| `pagina_reserva_segue_a_ordem_de_fallback` | 93-115 | none | Pagina salva desligada cai para a primeira efetiva na ordem de reserva. |
| `chaves_sao_unicas_e_roundtrip` | 119-130 | none | Cada modulo tem chave estavel unica e indice proprio no retrato. |

### `modulos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ModuloId.chave` | 157-204 | `self` | Chave estável persistida no mapa de módulos; nunca renomear. |
| `ModuloId.padrao` | 207-209 | `self` | Comportamento de fábrica: ligado, salvo as colunas de GPU. |
| `ModuloId.pai` | 212-234 | `self` | Pai do qual este módulo depende, quando existe. |
| `ModuloId.indice` | 237-239 | `self` | Posição do módulo na ordem de leitura, usada como índice do retrato. |
| `ModuloId.de_chave` | 242-244 | `chave: &str` | Módulo da chave informada, quando a chave é conhecida. |
| `valor_cru` | 251-253 | `mapa: &BTreeMap<String, bool>, id: ModuloId` | Valor cru guardado para o módulo, ou o padrão quando a chave não existe. |
| `efetivo` | 256-258 | `mapa: &BTreeMap<String, bool>, id: ModuloId` | Estado efetivo: valor cru ligado e todos os pais efetivamente ligados. |
| `nucleo_ok` | 261-263 | `mapa: &BTreeMap<String, bool>` | Verdadeiro quando ao menos uma lista de processos fica efetiva. |
| `nome_da_pagina` | 266-278 | `id: ModuloId` | Nome da página correspondente ao módulo, quando o módulo é uma página. |
| `pagina_reserva` | 282-301 | `retrato: &ModulosEfetivos, nome: &str` | Página pedida quando efetiva; senão a primeira efetiva na ordem de reserva (Processos, Detalhes, Desempenho, Configurações). |
| `desserializar_mapa` | 305-319 | `deserializer: D` | Desserializa o mapa de módulos ignorando valores que não são booleanos. |
| `ModulosEfetivos.montar` | 330-336 | `mapa: &BTreeMap<String, bool>` | Calcula o retrato efetivo a partir do mapa cru persistido. |
| `ModulosEfetivos.padrao` | 339-341 | none | Retrato com tudo no padrão de fábrica. |
| `ModulosEfetivos.ligado` | 344-346 | `&self, id: ModuloId` | Verdadeiro quando o módulo está efetivamente ligado. |
| `ModulosEfetivos.default` | 351-353 | none | Retrato padrão de fábrica. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ItemInicializacao.default` | 30-43 | none | Valores iniciais iguais aos da versao C#. |
| `traduzir_estado_servico` | 120-131 | `estado: u32` | Traduz o estado de um servico do Windows. |
| `traduzir_tipo_inicio` | 134-149 | `inicio: i32, atraso: i32` | Traduz o tipo de inicio de um servico a partir de Start e DelayedAutostart. |
| `traduzir_conta` | 152-173 | `conta: Option<&str>` | Traduz a conta de execucao de um servico. |
| `traduzir_estado_sessao` | 176-189 | `codigo: u32` | Traduz o estado de uma sessao WTS. |
| `capitalizar_primeira` | 192-202 | `texto: &str` | Deixa a primeira letra maiuscula e o resto como veio. |
| `nome_usuario_sessao` | 205-210 | `dominio: &str, usuario: &str, nome_completo: bool` | Usuario exibido na pagina Usuarios, curto ou completo conforme a configuracao. |
| `test.tipo_inicio` | 218-226 | none | Traducoes de tipo de inicio seguem o C#. |
| `test.contas` | 230-243 | none | Traducoes de conta de servico seguem o C#. |
| `test.estados` | 247-252 | none | Estados de sessao e de servico seguem o C#. |
| `test.usuario_exibido` | 256-261 | none | Nome de usuario curto capitaliza a primeira letra. |

### `perfis_modulos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `salvar_perfil` | 38-64 | `lista: &[PerfilModulos], nome: &str, atual: &BTreeMap<String, bool>` | Valida e acrescenta um perfil com o retrato atual. |
| `aplicar_perfil` | 67-71 | `atual: &mut BTreeMap<String, bool>, perfil: &PerfilModulos` | Grava no mapa atual só as chaves presentes no perfil. |
| `test.mapa` | 80-82 | `pares: &[(&str, bool)]` | Mapa cru rápido para os casos. |
| `test.salvar_e_aplicar_so_o_presente` | 86-97 | none | Salvar e aplicar devolvem o conjunto, sem apagar chaves ausentes. |
| `test.recusas_de_salvamento` | 101-130 | none | Nome inválido, repetido, limite e conjunto idêntico são recusados. |
| `test.restaurar_limpa_so_modulos` | 134-142 | none | Restaurar padrões limpa só o mapa de módulos. |
| `test.perfis_ida_e_volta_no_json` | 146-158 | none | O campo de perfis volta na gravacao com nome e mapa. |

### `politica.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ModoSensores.restrito` | 54-56 | `self` | Verdadeiro quando a leitura é restrita a CPU e GPU. |
| `ModoSensores.grupos` | 59-64 | `self` | Grupos da leitura completa; nenhum grupo na restrita. |
| `modulo_da_pagina` | 91-103 | `pagina: PaginaColeta` | Módulo da página, quando a página pode ser desligada. |
| `para` | 107-162 | `pagina: PaginaColeta, janela_visivel: bool, pausado: bool, modulos: &ModulosEfetivos` | Calcula a politica de coleta para a pagina, a visibilidade, a pausa e o retrato de módulos. |
| `test.padrao` | 172-174 | none | Retrato de fábrica para os casos sem desligamento. |
| `test.desligando` | 177-181 | `pares: &[ModuloId]` | Retrato com os pares desligados informados. |
| `test.paginas_visiveis_coletam_o_que_mostram` | 185-201 | none | Cada pagina visivel coleta apenas o que a propria tela mostra. |
| `test.escondido_pausado_ou_configuracoes_nao_coleta` | 205-214 | none | Minimizado, pausado ou em Configuracoes, nada e coletado. |
| `test.pagina_desligada_nao_coleta` | 218-229 | none | Pagina desligada devolve politica vazia, igual a janela escondida. |
| `test.grupo_desligado_zera_o_grupo` | 233-241 | none | Grupo de sensor desligado zera so o pedido daquele grupo. |
| `test.desempenho_mantem_restrito_com_video_desligado` | 245-249 | none | Desempenho mantem a coleta restrita mesmo com SensoresVideo desligado. |
| `test.usuarios_sem_nucleo_nao_pede_processos` | 253-257 | none | Usuarios sem nenhuma lista de processos nao pede processos. |

### `processo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ProcessoLeitura.identidade` | 77-82 | `&self` | Identidade da instancia descrita por esta leitura. |
| `ProcessoLeitura.tem_identidade` | 85-87 | `&self, identidade: &IdentidadeProcesso` | Verdadeiro quando a leitura pertence a mesma instancia de processo. |
| `ProcessoLeitura.cpu_texto` | 90-92 | `&self, idioma: Idioma` | Percentual de CPU formatado para exibição. |
| `ProcessoLeitura.memoria_texto` | 95-97 | `&self, idioma: Idioma` | Memória formatada para a página Processos. |
| `ProcessoLeitura.memoria_privada_texto` | 100-102 | `&self, idioma: Idioma` | Memória privada formatada para a página Detalhes. |
| `ProcessoLeitura.disco_texto` | 105-107 | `&self, idioma: Idioma` | Disco formatado para exibição. |
| `ProcessoLeitura.rede_texto` | 110-112 | `&self, idioma: Idioma` | Rede formatada para exibição. |
| `ProcessoLeitura.gpu_memoria_texto` | 115-117 | `&self, idioma: Idioma` | Memória de GPU formatada para exibição. |
| `ProcessoLeitura.gpu_motor_texto` | 120-122 | `&self, idioma: Idioma` | Motor de GPU formatado para exibição. |
| `ProcessoLeitura.copiar_de` | 125-127 | `&mut self, outro: &Self` | Copia todos os campos de outra leitura, preservando a identidade da linha. |
| `ProcessoLeitura.corresponde_busca` | 130-145 | `&self, filtro: &str` | Verdadeiro quando o texto da busca encontra este processo. |
| `test.busca_por_pid_e_nome` | 189-200 | none | Busca encontra por PID e por trecho do nome, sem achar texto ausente. |
| `test.busca_por_caminho_usuario_e_grupo` | 204-216 | none | Busca tambem encontra por caminho, usuario e grupo. |
| `test.textos_e_copia` | 220-234 | none | Textos formatados e copia entre amostras seguem os campos medidos. |

### `sensores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `LeituraSensor.default` | 53-69 | none | Leitura vazia em graus Celsius, como o padrao da versao C#. |
| `reserva_paginavel_bytes` | 193-195 | `kernel_paginavel_bytes: i64` | Reserva paginavel em bytes: o `KernelPaged` do Windows ja e essa reserva. |
| `reserva_hardware_bytes` | 198-201 | `instalada_kb: i64, utilizavel_bytes: i64` | Reserva de hardware: instalada em KB menos a utilizavel em bytes, com piso zero. |
| `reserva_hardware_disponivel` | 204-211 | `instalada_kb: Option<i64>, utilizavel_bytes: Option<i64>` | Reserva de hardware quando as duas leituras existem e sao positivas. |
| `test.padrao_de_leitura_sensor` | 219-224 | none | Padrao da leitura de sensor mantem unidade em graus e fonte conhecida. |
| `test.padrao_de_sensores_leitura` | 228-234 | none | Leitura completa comeca sem sensores e sem temperatura conhecida. |
| `test.reserva_de_hardware_indisponivel_vira_none` | 238-247 | none | A reserva de hardware so existe quando instalada e utilizavel respondem. |
| `test.reserva_de_hardware_desconta_utilizavel_com_piso_zero` | 251-259 | none | Reserva de hardware desconta a memoria utilizavel com piso zero. |
| `test.reserva_paginavel_nao_subtrai_nao_paginavel` | 263-266 | none | KernelPaged ja e a reserva paginavel, sem subtrair a parte nao paginavel. |
| `test.info_sistema_padrao_sem_reserva_de_hardware` | 270-273 | none | Informacoes do sistema comecam sem reserva de hardware conhecida. |

### `tempo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `dias_desde_civil` | 4-12 | `ano: i64, mes: i64, dia: i64` | Dias desde 1970-01-01 para uma data civil (algoritmo de Howard Hinnant). |
| `civil_desde_dias` | 15-30 | `dias: i64` | Data civil (ano, mes, dia) a partir dos dias desde 1970-01-01. |
| `unix_para_data_utc` | 52-66 | `segundos: i64` | Converte segundos Unix em data e hora UTC. |
| `data_utc_para_unix` | 72-83 | `data: &DataUtc` | Converte data e hora UTC em segundos Unix; devolve `None` se a data ou a hora forem invalidas. |
| `validar_data` | 86-107 | `ano: i64, mes: i64, dia: i64` | Confere ano, mes e dia dentro dos limites do calendario gregoriano. |
| `test.conversoes_conhecidas` | 115-135 | none | Epoch zero e quinta-feira; o exemplo do C# volta igual. |
| `test.datas_invalidas` | 139-152 | none | Datas impossiveis sao recusadas e a bissexta aceita 29 de fevereiro. |
| `test.horas_invalidas` | 156-175 | none | Horas, minutos e segundos fora da faixa sao recusados sem enganar o cast. |
<!-- agents-index:end -->

<!-- folder-indexes:begin -->
## Folder indexes

- [gt-core/src/idioma/AGENTS.md](idioma/AGENTS.md)
<!-- folder-indexes:end -->
