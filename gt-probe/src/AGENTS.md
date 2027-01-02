# src

<!-- agents-index:begin -->
## Index

### `atualizacao.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sondar` | 6-40 | none | Consulta a ultima release e imprime o resultado no formato do C#. |

### `bandeja.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sondar` | 8-26 | none | Cria a bandeja, mostra por quatro segundos e oculta. |

### `desempenho.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `dec` | 10-12 | `valor: f64` | Formata um numero com uma casa decimal e virgula, como na tela. |
| `sondar` | 15-148 | none | Roda a sonda de desempenho e imprime as leituras. |

### `historico.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sondar` | 11-56 | none | Roda a sonda do historico e imprime os dez maiores por CPU. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 14-30 | none | Ponto de entrada da sonda: escolhe o tema pelo primeiro argumento. |

### `paginas.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sondar` | 8-69 | none | Roda a sonda das paginas do Windows e imprime as leituras. |

### `processos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sondar` | 4-167 | none | Roda a sonda de processos e imprime as leituras. |

### `sensores_unificados.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `imprimir_grupo` | 7-24 | `titulo: &str, sensores: &[LeituraSensor]` | Imprime um grupo de sensores. |
| `sondar` | 27-61 | none | Roda a sonda de sensores unificados e imprime as leituras. |

### `sensores.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `sondar` | 11-144 | none | Roda a sonda de sensores e imprime as leituras. |

### `tempos.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `ms` | 14-16 | `inicio: Instant` | Milissegundos decorridos desde um instante, com uma casa decimal. |
| `FileTime.ticks` | 26-28 | `&self` | Ticks de 100 ns como inteiro de 64 bits. |
| `cpu_ms` | 44-63 | none | Tempo de CPU do processo, em milissegundos. |
| `sondar` | 66-71 | none | Roda a bateria de tempos e imprime uma linha por fonte. |
| `medir_processos` | 74-155 | none | Processos: amostra rapida, complemento, GPU em bloco e uma coleta fria. |
| `medir_desempenho` | 158-176 | none | Desempenho: informacao estatica do sistema e primeira amostra. |
| `medir_listas` | 179-205 | none | Listas das outras abas e leitura completa de sensores. |
<!-- agents-index:end -->
