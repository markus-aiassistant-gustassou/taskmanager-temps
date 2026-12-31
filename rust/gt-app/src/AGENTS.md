# src

<!-- agents-index:begin -->
## Index

### `estado.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `indice_pagina` | 29-42 | `nome: &str` | Indice da pagina a partir do nome gravado na configuracao. |
| `novo` | 45-55 | `config: Configuracao, bandeja: Option<Bandeja>` | Cria o estado com a pagina inicial e a bandeja ja preparada. |
| `test.nomes_das_paginas` | 63-74 | none | Os nomes gravados na configuracao viram os indices das paginas. |

### `main.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `main` | 23-29 | none | Abre a janela, liga os callbacks e executa o loop da interface. |
| `alca_da_janela` | 32-40 | `ui: &MainWindow` | Handle nativo da janela, para as chamadas do Windows. |
| `ocultar_para_bandeja` | 43-55 | `ui: &MainWindow, est: &mut EstadoApp` | Esconde a janela minimizada e mostra o icone na bandeja. |
| `restaurar_da_bandeja` | 58-72 | `ui: &MainWindow, est: &mut EstadoApp` | Volta com a janela escondida na bandeja. |
| `fechar` | 75-78 | `ui: &MainWindow` | Fecha o aplicativo e encerra o loop da interface. |
| `executar` | 86-258 | none | Cria a janela principal, liga os callbacks e roda o loop da interface. |

### `tema.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `alto_contraste` | 100-131 | none | Monta a paleta de alto contraste com as cores atuais do Windows. |
| `cor` | 134-140 | `rgb: u32` | Converte RGB 0x00RRGGBB em cor do Slint. |
| `aplicar` | 143-181 | `ui: &MainWindow, escuro: bool, contraste: bool` | Aplica a paleta escolhida nas cores globais da interface. |
| `escuro_pela_configuracao` | 184-190 | `tema: &str` | Diz se o tema efetivo deve ser escuro, conforme configuracao e sistema. |
<!-- agents-index:end -->
