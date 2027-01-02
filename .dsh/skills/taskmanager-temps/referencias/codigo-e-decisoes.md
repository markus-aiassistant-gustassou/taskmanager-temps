# Código e decisões de desenvolvimento

Mapa durável do app e das escolhas que explicam o código. Caminhos relativos à raiz do repositório. Para a lista completa de funções e linhas, leia o `AGENTS.md` da pasta.

## 1. Produto, origem e compatibilidade

- O Gerenciador de Tarefas com Temperaturas é um app Win32 para Windows 11 x64, escrito em Rust (edition 2024, Rust 1.85 ou mais novo) com interface Slint 1.19. A janela, os nove itens da barra lateral e o comportamento imitam o Gerenciador de Tarefas do Windows 11 observado em `docs/comportamento-original.md`.
- O projeto é independente, sem vínculo com a Microsoft, e não contém código, ícones nem recursos do Gerenciador original. A página Temperaturas, a temperatura da CPU dentro de Desempenho e o Histórico de aplicativos pelo SRUM são diferenças intencionais registradas no fim de `docs/comportamento-original.md`.
- A versão C# 0.8.1 está preservada na tag `v0.8.1` e no ramo `legacy/csharp-0.8.1`. O Rust é a versão vigente. A configuração JSON e o AppId do instalador continuam compatíveis com instalações antigas, inclusive da fase C#.
- A versão do app é um campo único em `gt-app/Cargo.toml`. `gt-core`, `gt-platform` e `gt-probe` estão na versão 2.0.0 e não acompanham a versão do app. O teste `gt-core/tests/versao_projeto.rs` confere a coerência de Cargo, Cargo.lock, instalador, `AGENTS.md`, README e documentos.
- O AppId do instalador é fixo: `{7C4E2A91-5B3D-4E8F-A6C2-1D9B0E3F5A72}` no `.iss` e `APP_ID_INSTALADOR` em `gt-core/src/atualizacao.rs`.
- A versão de referência desta skill é 0.22.0, publicada em 02/01/2027. O estado mais recente fica também no histórico de sessões.

## 2. Mapa dos crates e pastas

| Crate/pasta | Papel | Observações |
|---|---|---|
| `gt-core` | Tipos puros, cálculos, formatação, idiomas, configuração, gráficos, histórico, política de coleta e leitura das respostas de atualização | Não conversa com o Windows. Deve continuar compilando e testando sem FFI. |
| `gt-platform` | Leitura e ação no Windows | FFI direto, PDH, ETW, NVAPI, `nvidia-smi`, PawnIO, HAWK, SRUM, SCM, WTS, registro, bandeja, atualizador, elevação e integração com o Windows. |
| `gt-app` | Interface Slint e ligação com o estado | `src/main.rs` é o ponto de entrada real; `src/lib.rs` é um esqueleto de uma linha. |
| `gt-probe` | Sondas de diagnóstico | Roda no Windows sem abrir janela; útil para confirmar leituras antes de mexer na interface. |
| `installer` | Inno Setup | `taskmanager-temps.iss`, traduções dos quatro idiomas, cópia do `.isl` chinês. |
| `docs` | Referência e registro | Veja a tabela abaixo. |
| `tools` | Medições no Windows | `medir-cpu.ps1` e `medir-abertura.ps1`. `tools/PawnIO_setup.exe` é arquivo local ignorado pelo Git. |
| `licenses`, `THIRD_PARTY_NOTICES.md` | Licenças e avisos de terceiros | PawnIO (GPLv2 com exceção de IOCTL), módulos (LGPL-2.1 ou posterior) e HAWK (MPL-2.0). Vão no instalador e no zip de licenças da release. |

Documentos:

- `docs/desempenho.md`: histórico de medições e decisões de custo. Antes de mexer em coleta, leia o protocolo no começo e a seção mais recente. Registre cada versão com protocolo, números e limites.
- `docs/instalacao-atualizacao.md`: fluxo de instalação, atualização, abertura sem administrador, substituição do Gerenciador e assinatura.
- `docs/comportamento-original.md`: o que foi observado no Gerenciador do Windows e as diferenças intencionais.
- `docs/sensores.md`: sensores confirmados na máquina de referência e decisões sobre PawnIO, HAWK, GPU e discos.
- `docs/revisao-codigo.md`: registro histórico da versão C# 0.6.0, mantido só para consulta. Não é lista de pendências do Rust.
- `README.md`: descrição para quem usa e instruções de compilação e instalador. `AGENTS.md`: regras curtas e índice das pastas.

## 3. Como o app roda

### Interface e estado

- A interface fica em `gt-app/ui/*.slint` e é compilada por `slint-build` em `gt-app/build.rs`. O componente raiz é `MainWindow`, em `ui/main.slint`, que importa as nove páginas e os componentes compartilhados.
- As páginas são filhas condicionais de `MainWindow`, pelo índice `pagina-atual`: 0 Processos, 1 Desempenho, 2 Temperaturas, 3 Histórico, 4 Inicialização, 5 Usuários, 6 Detalhes, 7 Serviços, 8 Configurações. O mesmo índice vale em `gt-app/src/estado.rs` e na coleta.
- `ui/dados.slint` é o modelo global `Dados`: propriedades, listas, textos traduzidos e callbacks que os `.slint` chamam. Os callbacks Slint em kebab-case viram métodos `on_...` em snake_case no Rust (`on_cartao_clicado`, por exemplo).
- O estado Rust vive em `EstadoApp` (`gt-app/src/estado.rs`), dentro de `Rc<RefCell<...>>` (`Estado`). O estado das páginas, dos trabalhadores, prazos e respostas fica em `EstadoPaginas` (`estado_paginas.rs` e `estado_paginas_novo.rs`).
- O app não usa runtime assíncrono. Trabalho demorado roda em `Trabalhador<Req, Resp>` (`trabalhadores.rs`), que cria a thread e o estado exclusivo no primeiro pedido e troca mensagens por `mpsc`. A linha de comando principal chama `paginas::ciclo` a cada 100 ms; outro temporizador de 1500 ms atualiza o tema conforme o Windows.
- `paginas::ciclo` recebe respostas (`paginas_respostas.rs`), decide prazos e pede coleta conforme a página e a política (`gt-core/src/politica.rs`). `precarga.rs` faz a abertura em duas etapas: pede primeiro uma amostra enxuta de processos e depois o complemento; serviços e Histórico esperam 2,5 s para não competir com a abertura.
- Modelos de tela ficam em `gt-app/src/modelos_*.rs`; ações em `acoes_*.rs`; callbacks em `callbacks*.rs`; menus em `menus*.rs`; diálogos em `dialogos.rs`; textos de apoio em `textos.rs`; tema em `tema.rs`. Consulte o índice de `gt-app/src/AGENTS.md` antes de criar arquivo novo.
- A janela é sem moldura (`no-frame`), com título próprio, botões de legenda e barra lateral. Em janela estreita a barra recolhe sozinha, a menos que o usuário escolha mantê-la aberta (`GT_BARRA_ABERTA` simula isso em captura).
- A captura de diagnóstico (`GT_CAPTURA=<arquivo.ppm>`, `GT_CAPTURA_MS=<ms>`) usa `take_snapshot` do Slint e fecha o app. Outras variáveis de diagnóstico estão listadas em `referencias/ambiente-e-release.md`.

### Política de coleta

A regra está em `gt-core/src/politica.rs` e vale mais que qualquer otimização local:

- Janela escondida, minimizada, na bandeja, pausada pelo usuário ou na página Configurações: nada é coletado.
- Processos e Detalhes: amostra de processos e totais. Usuários: processos mais sessões WTS.
- Desempenho: amostra de desempenho mais sensores restritos de CPU e GPU. Temperaturas: sensores completos, sem a amostra de Desempenho.
- Inicialização: leitura uma vez. Serviços e Histórico: leitura periódica. Serviços e Histórico só entram na fila depois dos primeiros segundos de abertura.
- O intervalo de atualização vem de `Configuracao::intervalo_ms`: Normal 1000 ms, Rápida 500 ms, Lenta 2000 ms.
- Novos campos ou páginas não podem ganhar temporizador, thread ou leitura própria se puderem pegar carona na amostra existente. Mudança de coleta exige medir antes e depois (veja `referencias/ambiente-e-release.md`) e registrar em `docs/desempenho.md`.

### Páginas e dados

- Processos e Detalhes usam o amostrador de processos (`gt-platform/src/processo_sampler.rs` e módulos `processo_*`). CPU, memória, disco, rede e GPU por processo vêm de contadores e ETW; ícones são carregados sob demanda e ficam em cache. A busca cobre nome, caminho, descrição, editor, usuário, grupo, PID e texto traduzido.
- Histórico de aplicativos lê o SRUM pela `srumapi.dll` (`gt-platform/src/srum*.rs`), a mesma fonte do Gerenciador. Precisa do serviço de Política de Diagnóstico (DPS); sem ele, a página avisa e o restante do app segue. O CSV exportado começa com BOM e neutraliza inícios de fórmula.
- Inicialização lê chaves Run e pastas de inicialização; Serviços usa SCM; Usuários usa WTS. Ações que mudam o sistema pedem confirmação quando a versão anterior pedia e registram falha no diagnóstico.
- Temperaturas lê CPU Intel por PawnIO/MSR, CPU AMD Ryzen (famílias 17h, 19h e 1Ah) por PawnIO/SMN, placa-mãe com chip ITE via HAWK, GPU por NVAPI mais `nvidia-smi`, e discos por NVMe/SMART. Sensores ACPI genéricos não são usados. Sensor sem nome vira “Temperatura 1”, “Temperatura 2” e assim por diante; nada é renomeado por palpite. Sem PawnIO, a página explica e oferece instalar; sem HAWK ou chip ITE, a placa-mãe some da tela e o motivo vai para o diagnóstico; CPU AMD anterior ao Ryzen avisa incompatibilidade sem sugerir reinstalar o PawnIO.
- `nvidia-smi`, `logman` e o instalador do PawnIO são chamados sem abrir janela de console.
- Configurações: tema, idioma, página inicial, velocidade, sempre visível, minimizar em uso, ocultar ao minimizar, nome completo da conta, histórico de todos os processos, pergunta do modo de eficiência, seguir selecionado, iniciar com Windows, alerta de temperatura, larguras de colunas, posição e tamanho da janela, versão dispensada do banner, além das opções avançadas.

### Página Desempenho (0.22.0)

- Layout: lista de cartões à esquerda, com mini gráfico de 60 s, e painel do recurso à direita. Componentes em `gt-app/ui/desempenho_lista.slint`, `desempenho_graficos.slint` (`GraficoArea` e `Sparkline`), `desempenho_partes.slint` (`ListaLinhas`, `BarraComposicao`) e `desempenho_detalhe.slint`; `pagina_desempenho.slint` virou contêiner. Modelos em `gt-app/src/modelos_desempenho*.rs` e histórico em `historico_desempenho.rs`.
- Ordem e chaves dos recursos: CPU (`cpu`), memória (`memoria`), cada disco (`disco:<indice>`), cada rede (`rede:<nome>`) e GPU (`gpu`). A seleção fica em `est.paginas.recurso_selecionado`; se o recurso sumir, volta para CPU. O clique no cartão e as setas cima/baixo trocam o recurso; a página 1 entrou em `callbacks_lista.rs::tratar_tecla`.
- Histórico: cada série é uma janela de tempo real de 60 s, não 60 amostras fixas. Leitura ausente vira lacuna e quebra a linha; valor zero é válido e fica na linha de base. O gráfico de área fecha cada trecho no fundo e também quebra nas lacunas. As funções puras ficam em `gt-core/src/grafico.rs` (`caminho_serie`, `caminho_area_serie`, `ultimo_ponto`, `serie_tem_linha`), com testes em `grafico_testes.rs`.
- CPU: uso por processador lógico vem das instâncias numéricas do contador `Processor`/`% Processor Time`, em ordem, limitado entre 0 e 100; o uso total continua vindo de `_Total`. A grade de lógicos e o gráfico de frequência em GHz ficam no painel da CPU.
- GPU: `gt-platform/src/desempenho_motores.rs` agrupa as instâncias de `GPU Engine` pelo tipo informado pelo Windows (`engtype_...`). A soma de cada motor é limitada a 100% e o uso total da GPU é o motor mais ocupado, não a soma de motores diferentes. O `nvidia-smi` completa memória, temperatura e potência; o uso dele também cobre a primeira amostra ou qualquer amostra em que o PDH devolva zero. Motores conhecidos são traduzidos; os desconhecidos mantêm o nome do Windows.
- Memória: `gt-core/src/desempenho.rs` calcula composição a partir de contadores sem instância do objeto `Memory` (`Modified Page List Bytes` e `Free & Zero Page List Bytes`, lidos por `PdhAddEnglishCounterW`): em uso = total menos disponível menos modificada; em espera = disponível menos livre. A barra só é desenhada quando as quatro partes fecham com o total. O percentual e a memória em uso do cartão seguem a parte ativa quando há composição. Cache zero de CPU, sem leitura, aparece como traço.
- Discos: `gt-platform/src/desempenho_discos.rs` usa o índice físico na chave e ordena por índice, não pela letra da unidade. A letra pode mudar sem perder seleção nem histórico. Cada disco mostra atividade, leitura e escrita; cada rede mostra envio e recepção; a GPU mostra memória dedicada e compartilhada, motores, clock e temperatura quando houver.
- Gráficos e cartões usam `AmostraFrequencia` com instante e valor. O histórico por recurso descarta o que passou da janela e remove séries de discos, redes, núcleos ou motores que desapareceram; leitura de sensor ausente vira lacuna.
- Decisões visuais da versão: título do recurso em 24 px, linhas de estatística em 12 px com rótulo em 55%, coluna de estatísticas com 300 px para caber o chinês, painel lado a lado a partir de 590 px, gráfico principal com 224 px, mini gráficos com 108 px, cartões laterais com 88 px, mini gráfico do cartão com 62x34 px. A grade do gráfico fica em 25%, 50% e 75%; o cartão selecionado usa `Tema.selecionado` e borda de destaque. Ajustes de largura devem ser conferidos em chinês também.
- Diagnóstico: `GT_DESEMPENHO_RECURSO=<indice>` escolhe o recurso pela ordem acima, mas só vale quando `GT_CAPTURA` está definida. `GT_PAGINA_TESTE=1` abre Desempenho na captura.
- Acessibilidade: os cartões têm `accessible-role: button`, rótulo e troca por setas, mas ainda não têm `accessible-action-default` nem foco/teclado completo; essa lacuna é do app inteiro, não só da página nova.

### Atualização, abertura e integração com o Windows

- A versão exibida e enviada à consulta vem de `CARGO_PKG_VERSION`; `gt-platform/src/atualizador.rs` consulta as releases do GitHub e `gt-core/src/atualizacao.rs` interpreta o JSON, compara versões e formata notas. O repositório de releases é `markus-aiassistant-gustassou/taskmanager-temps`.
- Ao abrir, a consulta acontece uma vez, em segundo plano, tanto na cópia instalada como na portátil. A portátil usa a informação no cartão de Atualizações, mas não mostra bolinha nem banner e não instala sozinha. Na cópia instalada, se houver versão nova instalável, aparece a bolinha na engrenagem e o banner azul no topo. Fechar o banner grava aquela versão em `AtualizacaoDispensada`; versão mais nova faz o banner voltar.
- Falha na consulta automática é silenciosa; falha na consulta manual aparece na tela. Se uma consulta manual for clicada durante a automática pendente, o pedido é promovido a manual. O pedido manual mostra “Verificando” e erro quando falha.
- O download só é oferecido se a release tiver o asset `taskmanager-temps-setup.exe` com `digest` SHA-256 válido; sem digest, o app informa que a release não tem instalador em vez de baixar sem conferir. O instalador é baixado com nome aleatório em `%TEMP%`, fica travado durante a conferência, e só instala depois de conferir tamanho e SHA-256. A instalação silenciosa usa `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS` e acrescenta `/CURRENTUSER` quando a instalação registrada é por usuário. O registro é procurado em HKLM, WOW6432Node e HKCU, casando a pasta com o executável em uso.
- O manifesto do executável é `asInvoker` e tem DPI por monitor (`PerMonitorV2`); o app não pede elevação no manifesto. Para abrir elevado sem o aviso do Windows, ele cria uma tarefa agendada própria, somente quando o executável está instalado em Arquivos de Programas; na cópia portátil a opção não fica disponível. O instalador é que exige administrador para instalar.
- Configurações avançadas permitem ativar ou desativar essa tarefa e substituir o Gerenciador de Tarefas gravando o valor `Debugger` em `Image File Execution Options\taskmgr.exe`. A substituição nunca sobrescreve outro programa sem confirmação. Desinstalar remove tarefa e substituição somente quando apontam para o executável instalado, pelo modo oculto `--limpar-integracao`.
- O instalador é Inno Setup, com quatro idiomas e a mesma pasta `C:\Program Files\Gerenciador de Temperaturas`; a pasta de dados do usuário não é apagada na desinstalação.
- Assinatura Authenticode ainda é pendência: o executável e o instalador saem `NotSigned`, e o SmartScreen pode avisar. O certificado e a senha ficam fora do repositório. Quando houver certificado, assinar o exe antes do instalador e o instalador depois, com carimbo de tempo; ainda não há etapa de assinatura.

## 4. Textos, formatos, configurações e tema

- Quatro idiomas: português do Brasil (`pt-BR`), inglês (`en`), espanhol (`es`) e chinês simplificado (`zh-CN`). A preferência `Sistema` segue o idioma de exibição do Windows; qualquer outro valor não reconhecido cai em inglês. `normalizar_preferencia` aceita os códigos canônicos.
- O catálogo fica em `gt-core/src/idioma/` (`base`, `telas`, `config`, `dialogo`, `acoes`, `erros`, `dominio`). O teste de catálogo exige as quatro traduções para cada chave, sem texto vazio e com os mesmos marcadores `{0}`, `{1}`. O teste de interface confere as chaves usadas nos `.slint`.
- O app troca o idioma na hora, sem reiniciar: `idioma_app::definir_idioma` salva a preferência, reaplica textos gerais e reconstrói a página visível. Nomes, descrições e textos fornecidos pelo Windows não são traduzidos; nomes de processos e serviços recebem tradução só quando o app conhece o valor (veja `textos.rs`).
- Formatos ficam em `gt-core/src/formatacao.rs`: percentual total inteiro com arredondamento meio para par; percentual de processo com uma casa; memória em MB com uma casa e separador do idioma; detalhes em K; taxa em MB/s ou Mbps; tamanho em GB a partir de 1 GiB e MB abaixo; cache em KB até 1024 KB e MB acima; temperatura inteira em °C; RPM inteiro; data na ordem do idioma; tempo de CPU em horas:minutos:segundos. Use esses formatadores em vez de `format!` com separador fixo.
- Configuração: `Configuracao` em `gt-core/src/configuracao.rs`, com `#[serde(default)]`, chaves PascalCase, carregamento tolerante a BOM e gravação atômica por arquivo temporário único, `sync_all` e renomeação. Campo novo precisa de valor padrão compatível com arquivo antigo e teste de leitura de arquivo sem a chave. `Configuracao::caminho_padrao` usa `%LOCALAPPDATA%\GerenciadorTemperaturas\configuracoes.json`.
- Tema: paletas Claro, Escuro e Alto Contraste em `gt-app/src/tema.rs`, aplicadas nas propriedades do tema Slint (`ui/tema.slint`). O app segue o tema do Windows ou a preferência do usuário; o alto contraste é ativado quando o Windows está nesse modo. Cores de gráfico têm conjunto próprio (`CoresGraficos`) e testes de contraste. Use tokens de `Tema` em vez de cores fixas no Slint; ao criar cor de gráfico ou de aviso, inclua-a nas três paletas e no teste de contraste. No alto contraste, memória e recepção de rede usam cores distintas.
- Acessibilidade: listas com foco visível, botões de ícone com nome acessível, diálogos com papel e rótulo, gráficos com descrição textual (`acessivel`) e rótulos de progresso. Ao criar controle clicável, defina papel e rótulo. A ausência de `accessible-action-default` é uma lacuna conhecida; setas de teclado não substituem a ação padrão em leitores de tela.

## 5. Testes, sondas e contrato de qualidade

- Testes de unidade ficam junto do código ou em arquivos `*_testes.rs` ligados por `#[cfg(test)] #[path = "..."] mod test;`. Testes que dependem de Windows ficam em `gt-platform` (inclusive `gt-platform/tests/desempenho.rs`). `gt-core` deve testar sem Windows.
- A suíte é rodada com `cargo test --release --workspace` no Windows. Os testes cobrem, entre outros: catálogo completo e marcadores; contraste de temas; gráficos com janela de 60 s, lacunas e zero; composição da memória e total da GPU; chaves de disco por índice; seleção e setas; configuração ida e volta e arquivo antigo sem campos novos; versão e AppId; atualização e formato das notas; abertura, tarefa agendada e substituição do `taskmgr`.
- Em 0.22.0, a suíte final fechou em 420 testes: 111 de `gt-core`, 110 de `gt-app`, 193 de `gt-platform`, 5 de integração de desempenho e 1 de versão. Contagens mudam; confira no log da sessão.
- Testes que leem hardware/Windows de verdade podem variar com a máquina (por exemplo `amostra_real_completa`). Não os desative para "consertar" falha de ambiente; descubra se o Windows e os drivers estão disponíveis.
- Sondas em `gt-probe`: `cargo run --release -p gt-probe -- tempos` mostra custo de abertura e cada leitura; `desempenho`, `processos`, `paginas`, `historico`, `sensores`, `atualizacao`, `bandeja`; sem argumento roda a sonda de sensores. No Windows, o helper de testes tem atalhos para algumas delas.
- A abertura pode ser medida com `tools/medir-abertura.ps1` (tempo até a janela, CPU, marcas internas com `GT_DIAGNOSTICO_TEMPO`) e o consumo com `tools/medir-cpu.ps1`. O protocolo de comparação está em `docs/desempenho.md`.
- Em 0.22.0, a página Desempenho visível mediu 0,94% de um núcleo (0,94 / 0,94 / 0,62 em três janelas de 10 s, mediana), 53,5 MB de memória de trabalho e 27,3 MB privada; a 0.21.1 tinha 1,72%, 54,7 MB e 26,2 MB. A medição minimizada dessa rodada não foi considerada válida. Os números vivem em `docs/desempenho.md`; não os reuse como se fossem da versão atual sem medir de novo.
- O teste de versão é o portão do bump: ele falha se Cargo, Cargo.lock, `.iss`, teste, `AGENTS.md`, README e documentos de instalação/sensores/revisão não combinarem.

## 6. Receitas curtas

- Nova página: acrescente o componente `.slint`, importe e posicione em `ui/main.slint`; ajuste `indice_pagina` em `estado.rs`, a lista de páginas de `teclado`/`teclas` e o título em `main.slint`; crie modelo e respostas; acrescente o caso em `gt-core/src/politica.rs` e nos testes de `paginas.rs`; adicione textos nos quatro idiomas; confirme se a página precisa de coleta nova ou se usa uma existente. Atualize o README.
- Nova métrica ou campo de tela: calcule/formatar em `gt-core` quando for puro, colete em `gt-platform` na mesma amostra já existente, exponha em `Dados` e modele em `gt-app`; testes nas duas pontas; se for opcional, o ausente mostra traço e não zero.
- Novo texto: escolha o grupo certo em `gt-core/src/idioma/`, acrescente a chave nos quatro idiomas, use `idioma::texto`/`formatar` ou `Dados.traduzir`. Nunca deixe string de interface direto no `.slint` ou no Rust.
- Nova opção de configuração: campo em `Configuracao` com `#[serde(rename = "NomePascal")]` e padrão; teste de arquivo antigo sem a chave; UI em Configurações; aplicar no estado onde a opção vale; ajustar `Configuracao::default` e os testes de configuração.
- Nova cor de gráfico: acrescente em `CoresGraficos`, nas paletas claro, escuro e alto contraste, e no teste de contraste.
- Nova ação administrativa: implemente em `gt-platform`, confirme quando a versão anterior pedia, registre falhas no diagnóstico e não abra console. Não coloque FFI em `gt-core`.
- Nova captura visual: use `LOCALAPPDATA` isolado, `GT_CAPTURA`, `GT_CAPTURA_MS`, `GT_PAGINA_TESTE`; veja a receita em `referencias/ambiente-e-release.md`.

## 7. Pendências e limites conhecidos (estado em 02/01/2027)

- Não houve comparação lado a lado com o Gerenciador de Tarefas do Windows nesta versão; as tentativas de abrir e capturar o `taskmgr` pelo vigia falharam. A fonte de dados é a mesma (PDH e sonda), mas isso não substitui a observação lado a lado.
- A medição da página Desempenho com a janela minimizada não foi refeita de forma válida; a política de coleta continua coberta por testes. Repetir no i5-9400F segue pendente.
- A página Desempenho não foi observada em máquina sem GPU NVIDIA. A leitura de GPU tem fallback, mas o comportamento visual sem NVIDIA não foi visto.
- `accessible-action-default` não foi implementado nos cartões nem nos demais botões; só as setas de teclado na página 1 foram acrescentadas.
- Assinatura Authenticode está pendente; o certificado e a senha não estão no repositório.
- O Histórico de aplicativos depende do serviço de Política de Diagnóstico (DPS); sem ele, a página mostra aviso.
- Existem ramos antigos (`feat/...`, `modulos-opt-out`) fora da `main`. Não os integre por conta própria.
- O agente deve atualizar esta lista a cada sessão; o que deixar de ser verdade sai daqui e vai para o histórico.
