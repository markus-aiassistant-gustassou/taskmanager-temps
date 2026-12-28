# src

<!-- agents-index:begin -->
## Index

### `calculos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `percentual_cpu` | 4-11 | `delta_ticks: i64, segundos_decorridos: f64, processadores: u32` | Percentual de CPU a partir da diferenca de tempo de CPU. |
| `taxa_bytes_por_segundo` | 14-20 | `delta_bytes: u64, segundos_decorridos: f64` | Taxa de bytes por segundo a partir da diferenca acumulada. |
| `fracao_mapa_de_calor` | 23-28 | `valor: f64, maximo: f64` | Intensidade do mapa de calor entre 0 e 1, com reforco visual. |
| `nome_sem_extensao` | 31-37 | `nome_executavel: &str` | Nome sem a extensao do executavel. |
| `nome_do_grupo` | 40-63 | `pid: u32, nome_executavel: &str, nome_amigavel: &str, primeiro_servico: Option<&str>` | Nome do grupo de um processo na pagina Processos. |
| `test.cpu_dois_nucleos_em_doze` | 71-74 | none | CPU de dois nucleos em doze logicos fica perto de 16,67 por cento. |
| `test.cpu_zero_sem_decorrido` | 78-81 | none | Sem tempo decorrido ou sem ticks, o percentual de CPU e zero. |
| `test.grupo_svchost_usa_servico` | 85-95 | none | Grupo do svchost usa o nome do primeiro servico associado. |
| `test.grupo_sistema_pids_especiais` | 99-105 | none | PIDs 0 e 4 viram NT Kernel e System. |
| `test.grupo_amigavel_tem_prioridade` | 109-114 | none | Nome amigavel do processo tem prioridade sobre o executavel. |
| `test.mapa_de_calor_reforca_meio` | 118-122 | none | Fracao do mapa de calor reforca valores do meio da faixa. |

### `configuracao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `Configuracao.default` | 56-69 | none | Padroes iguais aos da versao anterior. |
| `Configuracao.intervalo_ms` | 74-80 | `&self` | Intervalo de atualização em milissegundos conforme a velocidade. |
| `Configuracao.caminho_padrao` | 83-89 | none | Caminho padrão do arquivo de configuração. |
| `Configuracao.carregar` | 96-98 | none | Carrega a configuração do caminho padrão, ou os padrões quando o arquivo não existe. |
| `Configuracao.carregar_de` | 105-111 | `caminho: &std::path::Path` | Carrega a configuração de um caminho informado. |
| `Configuracao.salvar` | 118-120 | `&self` | Grava a configuração no caminho padrão. |
| `Configuracao.salvar_em` | 127-134 | `&self, caminho: &std::path::Path` | Grava a configuração em um caminho informado. |
| `test.padroes_da_versao_anterior` | 143-148 | none | Padroes batem com a versao anterior e intervalo normal e 1000 ms. |
| `test.velocidade_rapida_e_lenta` | 152-160 | none | Velocidade rapida da 500 ms e lenta da 2000 ms. |
| `test.ida_e_volta_em_temporario` | 164-180 | none | Configuracao salva e relida do disco mantendo tema e ultimas tarefas. |

### `formatacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `inteiro_com_milhar` | 4-16 | `valor: i64` | Insere ponto como separador de milhar em pt-BR. |
| `um_decimal` | 19-34 | `valor: f64` | Formata com uma casa decimal e virgula em pt-BR. |
| `percentual_total` | 37-39 | `valor: f64` | Formata um percentual inteiro, como os totais do cabecalho. |
| `percentual_processo` | 42-48 | `valor: f64` | Formata o percentual de um processo com uma casa decimal. |
| `memoria_mb` | 51-57 | `bytes: i64` | Formata bytes como MB com uma casa decimal. |
| `memoria_detalhes` | 60-66 | `bytes: i64` | Formata bytes como K, no padrao da pagina Detalhes. |
| `velocidade_mb_s` | 69-76 | `bytes_por_segundo: f64` | Formata uma taxa em MB/s. |
| `velocidade_mbps` | 79-86 | `bytes_por_segundo: f64` | Formata uma taxa em Mbps. |
| `inteiro` | 89-91 | `valor: i64` | Formata um inteiro com separador de milhar. |
| `test.percentual_um_decimal` | 99-103 | none | Percentual de processo sai com uma casa e sem fracao insignificante. |
| `test.percentual_total_arredonda` | 107-110 | none | Percentual total arredonda para inteiro. |
| `test.memoria_em_mb_e_k` | 114-119 | none | Memoria em MB e em K segue os padroes das paginas correspondentes. |
| `test.velocidades` | 123-127 | none | Velocidades em Mbps e MB por segundo seguem a pagina de desempenho. |
| `test.inteiro_com_milhar_pt` | 131-134 | none | Inteiro ganha ponto de milhar em pt-BR. |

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

### `processo.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ProcessoLeitura.corresponde_busca` | 64-82 | `&self, filtro: &str` | Verdadeiro quando o texto da busca encontra este processo. |
| `test.busca_por_pid_e_nome` | 126-137 | none | Busca encontra por PID e por trecho do nome, sem achar texto ausente. |
<!-- agents-index:end -->
