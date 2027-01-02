# Uso de CPU do programa

Registro das medições de CPU do taskmanager-temps e das otimizações feitas
para reduzir esse consumo sem perder páginas, colunas, ações ou sensores.

## Como medir

- Sonda por coletor (custo de cada leitura):
  `cargo run --release -p gt-probe -- tempos` mede a primeira amostra, o
  complemento e cada leitura das abas.
- Processo inteiro (no Windows, com o programa aberto):
  `powershell -File tools\medir-cpu.ps1` mede por 10 segundos e informa a
  CPU de um núcleo (100% = um núcleo inteiro; a máquina toda é esse valor
  dividido pelo número de processadores lógicos).
- Outras sondas do `gt-probe`: `cargo run --release -p gt-probe -- desempenho`
  (ou `processos`, `paginas`, `historico`, `sensores`, `atualizacao`,
  `bandeja` e `tempos`); sem argumento, roda a sonda `sensores`.
- Marcos da abertura: com a variável de ambiente `GT_DIAGNOSTICO_TEMPO`
  definida (no PowerShell, `$env:GT_DIAGNOSTICO_TEMPO=1` antes de abrir o
  aplicativo), o aplicativo escreve em stderr os instantes `janela_criada`,
  `janela_mostrada`, `pedido_inicial`, `primeiro_conteudo`,
  `primeira_rapida_aplicada` e `complemento_aplicado`.

As medições históricas abaixo citam a sonda `--perfil`; ela é do projeto
C# do ramo `legacy/csharp-0.8.1` (também na tag `v0.8.1`), não existe na
branch `main` e não é necessária. Para medir o código atual, use os
comandos do `gt-probe` acima.

## Linha de base (versão 0.7.3, antes das otimizações)

Máquina de referência acessível por SSH em 30/12/2026: Intel i5-10400F,
6 núcleos e 12 threads, RTX 4070, 216 processos. Observação: essa máquina
não é o i5-9400F; os resultados finais naquele computador ficam pendentes
de medição direta.

Programa instalado, janela minimizada, página Processos, 10 segundos:
`CPU_UM_NUCLEO_PCT=31,2` (2,6% da máquina com 12 threads), 23 threads,
886 identificadores, 63,9 MB de RAM.

Sonda `--perfil` na mesma máquina (215 processos, 2 discos, 2 redes),
mediana de 8 amostras de 1 segundo:

| Coletor | Chamada (ms) | CPU por segundo | % de um núcleo |
|---|---:|---:|---:|
| ProcessoSampler | 276,6 | 265,6 ms | 26,6% |
| DesempenhoSampler | 467,0 | 281,3 ms | 28,1% |
| SensorSampler completo | 430,0 | 78,1 ms | 7,8% |

Ou seja: páginas como Processos ficam perto de metade do intervalo só
para montar uma amostra, e o Desempenho completo passa de 450 ms.

Causas encontradas na leitura do código:

1. Ao sair de Desempenho para Processos, Detalhes ou Usuários, o
   temporizador de desempenho não era desligado e continuava coletando.
2. Informações de discos e velocidade da CPU eram buscadas no WMI a cada
   segundo, inclusive consultas associativas por letra de disco.
3. GPU por processo lia 415 instâncias de GPU Engine e 33 de GPU Process
   Memory individualmente, a cada segundo, nos dois amostradores.
4. A sessão ETW de rede por processo detalhava cada pacote com busca de
   campo por nome e lista criada por evento; havia 5 sessões ETW de
   execuções antigas ainda ativas no Windows.
5. `nvidia-smi` era executado 5 vezes por segundo para coleta de reserva.
6. As listas escondidas eram reconstruídas a cada amostra e a lista
   visível era apagada e recriada quando a ordem mudava.
7. Pincéis novos eram criados a cada redesenho dos gráficos e o endereço
   IP era consultado a cada segundo na página de rede.

## Depois das otimizações (0.7.4)

O que mudou:

- Uma única agenda (`MainWindow.Agenda` + `PoliticaAtualizacao` no Core)
  decide o que coleta: só a página visível coleta, e minimizar ou esconder
  na bandeja para tudo, inclusive a sessão ETW de rede. Ao restaurar, a
  página atual recomeça na hora. Isso também corrige o temporizador de
  desempenho que nunca desligava ao sair da página.
- Sensores e informações do sistema só são abertos na primeira visita à
  página que os mostra. A página Desempenho lê sensores só de CPU e GPU;
  a página Temperaturas não roda a coleta de desempenho.
- Processos usa um retrato único do sistema (`NtQuerySystemInformation`,
  com o caminho antigo de reserva) e contadores PDH em bloco, com uma
  coleta por amostra para GPU, rede e totais.
- Discos: modelo, letra e tipo ficam em cache de 60 segundos (ou até a
  lista de discos mudar). Velocidade da CPU vem da informação de energia
  do Windows, sem WMI por segundo.
- `nvidia-smi` virou uma chamada só, no máximo a cada 5 segundos, e só
  quando faltam temperatura, clock ou potência da GPU.
- Rede por processo: o índice do campo de tamanho é descoberto uma vez
  por tipo de evento e reusado (`PayloadValue`), sem lista nova por pacote.
  Sessões ETW de execuções encerradas à força são encerradas na abertura
  (`logman stop -ets`, só para PIDs que não são de outra cópia viva).
- Serviços: estado e PID vêm do gerenciador de serviços do Windows;
  nome de exibição e descrição ficam em cache de 60 segundos.
- A interface reconstrói só a lista da página visível, com ajuste mínimo
  de linhas (mover, inserir, remover) em vez de apagar e recriar, e
  pincéis, canetas e endereço IP ficam em cache.

Medições na mesma máquina (i5-10400F, 216 processos), programa aberto com
acomodação de 14 segundos antes de medir:

| Página | Antes (0.7.3) | Depois (0.7.4) |
|---|---:|---:|
| Processos (visível) | 31,2% minimizado | 6,6% a 7,0% de um núcleo |
| Desempenho (visível) | coleta de 467 ms por amostra | 4,4% a 5,5% de um núcleo |
| Temperaturas (visível) | coleta de 430 ms por amostra | 6,6% a 7,0% de um núcleo |
| Minimizado | 31,2% de um núcleo | 0,0% de um núcleo |

Sonda `--perfil` depois das otimizações (mediana):

| Coletor | Chamada (ms) | % de um núcleo |
|---|---:|---:|
| ProcessoSampler | cerca de 41 | 4,7% a 6,3% |
| DesempenhoSampler | cerca de 11 | 0,0% a 1,6% |
| SensorSampler completo | cerca de 200 | 4,7% a 6,3% |

Observações honestas:

- Redução de cerca de 75% a 80% nas páginas medidas, sem perder páginas,
  colunas, ações ou sensores. Minimizado, o consumo foi 0,0% na medição.
- A meta de 5% de um núcleo na página Processos não foi atingida nesta
  máquina ocupada (216 processos e tráfego de rede constante da ponte e
  da VPN): ficou entre 6,6% e 7,0%. O restante é a leitura dos 216
  processos e a análise de pacotes de rede por processo a cada segundo,
  que são o trabalho principal da página.
- As 5 sessões ETW órfãs encontradas no Windows foram encerradas pela
  limpeza nova. Encerrar o programa à força ainda deixa a sessão para a
  próxima abertura limpar; fechar normalmente sempre encerra a sessão.
- Falta repetir as medições no i5-9400F, que não é a máquina usada aqui.
  Para comparar, usar sempre "% de um núcleo" (100% = um núcleo), com a
  mesma acomodação de 10 a 15 segundos antes de medir.

## Versão 0.8.0 (sem coleta nova por segundo)

A 0.8.0 acrescenta pausa da atualização, árvore de processos, filtros
rápidos e painel de detalhes. Nada disso roda nas amostras de 1 segundo:

- Linha de comando, assinatura e publicador são lidos só com o painel de
  detalhes aberto, fora da linha da interface, com cache por arquivo.
- Árvore e filtros usam apenas a amostra que a página já leu.
- O ETW de rede passou a ler o campo pelo índice descoberto uma vez por
  tipo de evento, em vez de buscar pelo nome a cada pacote.

Sonda `--perfil` na mesma máquina depois das mudanças: ProcessoSampler
com mediana de 40,7 ms por chamada e 4,7% de um núcleo; DesempenhoSampler
com 10,4 ms e 1,6%; SensorSampler completo com 198 ms e 6,3%. Sem
regressão em relação à 0.7.4.

Divisão de arquivos: estilos e conversores saíram do `MainWindow.xaml`
para `Themes/EstilosBase.xaml`. As páginas ainda vivem na janela
principal porque são 178 controles nomeados usados pelo código atual;
a divisão em controles por página ficou como passo seguinte, com
regressão visual própria, para não misturar a troca de estrutura com
os recursos novos.

## Versão 0.8.1

- As páginas foram divididas em controles próprios em `Views/` e os
  modelos de linha foram para `Themes/Modelos.xaml`. A janela principal
  ficou com 316 linhas. Nenhuma tela mudou de aparência.
- Usuários passou a listar as sessões reais do Windows (WTS), com os
  agregados por sessão. Desconectar e Fazer logoff chamam o Windows com
  revalidação da sessão e confirmação. A ação real em outra sessão
  depende de uma segunda sessão manual para testar sem risco.
- Serviços passou a mostrar tipo de início, conta e grupo lidos do
  registro, em cache de 60 segundos. O grupo por PID foi removido.
- Atalhos de inicialização resolvem o destino pelo `WScript.Shell` e
  mostram o fornecedor do arquivo apontado.
- Novas leituras rodam só nas páginas Usuários (sessões a cada 2
  segundos, com cache) e Serviços (registro a cada 60 segundos). Nada
  novo roda minimizado.

## Versão 0.9.0 (Rust)

Primeira versão Rust, medida na mesma máquina de referência, com o
processo inteiro instalado, página Processos visível, 10 segundos de
acomodação e amostras a cada 5 segundos por 60 segundos:

- CPU estável em torno de 3,1% de um núcleo (1,39 segundo de CPU em 45
  segundos entre as amostras de 15 e 60 segundos). Contando a abertura,
  foram 3,02 segundos de CPU em cerca de 70 segundos.
- Memória de trabalho (Working Set) estável perto de 62 MB, com máximo
  de 62,38 MB nas amostras.
- Comparação: na C# 0.7.4 o processo inteiro na página Processos ficava
  entre 6,6% e 7,0% de um núcleo, e a sonda da 0.8.0 media o
  ProcessoSampler em 40,7 ms por chamada (4,7% de um núcleo só do
  coletor). O Rust inteiro roda, portanto, com menos da metade do uso
  de CPU medido do C# na mesma página, e com memória parecida com os
  63,9 MB registrados na base antiga minimizada.
- A política de coleta continua sem trabalho novo por segundo com a
  janela oculta ou minimizada.

## Versão 0.9.1 (temperaturas e frequência)

- A página Desempenho voltou a mostrar a temperatura da CPU e da GPU nos
  cartões laterais e usa a mesma regra no painel do cartão escolhido.
- A temperatura dos discos entra no cache de discos do amostrador de
  desempenho, reconstruído a cada 60 segundos ou quando a lista de discos
  muda. Não há leitura nova por segundo.
- O painel do cartão escolhido mostra gráficos de 60 segundos reais da
  frequência da CPU, em GHz, e do clock da GPU, em MHz, com escala e
  valor atual. As amostras entram pela direita conforme o horário de
  cada leitura; pausas e lacunas maiores que o intervalo quebram o
  traço e não viram zero.
- Nenhuma mudança na política de coleta: na página Desempenho o
  amostrador de sensores continua lendo apenas CPU e GPU.

## Versão 0.9.2 (janela responsiva e HAWK)

- A janela deixa de ter tamanho fixo em 940x640: o tamanho preferido é
  mantido na abertura, mas maximizar, usar Snap ou arrastar a borda faz o
  conteúdo ocupar toda a janela, sem faixa cinza.
- O driver HAWK 1.0.1 oficial assinado vai embutido no executável e é
  gravado em `C:\ProgramData\BlackSharp\HAWK\HAWK.sys` na abertura quando
  ainda não existe. Com ele, a página Temperaturas volta a ler a placa-mãe
  e as ventoinhas.
- Falhas opcionais do sensor de placa-mãe deixam de aparecer no banner
  amarelo e vão para o `diagnostico.log`; os avisos acionáveis do PawnIO
  continuam na página.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.9.3 (consoles ocultos e PawnIO)

- `nvidia-smi`, `logman` e o instalador do PawnIO passam a ser executados
  com `CREATE_NO_WINDOW`. As janelas pretas que apareciam ao abrir
  Temperaturas ou Desempenho deixam de roubar o foco e de minimizar o
  aplicativo.
- Se o aplicativo abrir sem elevação, ele pede ao Windows para reabrir como
  administrador antes de criar a janela e de ler sensores.
- Quando o PawnIO está instalado mas o serviço está parado, o coletor tenta
  iniciá-lo uma vez. Se o dispositivo continuar sem abrir, a página
  Temperaturas explica o problema e oferece o botão Reinstalar PawnIO.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.9.4 (ícone próprio)

- O executável passa a ter ícone próprio, com lista de tarefas e termômetro,
  embutido em tamanhos de 16 a 256 px. O mesmo ícone aparece na janela, na
  barra de tarefas, na bandeja, nos atalhos e no instalador.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.9.5 (ícone igual à marca do aplicativo)

- O ícone do executável, da janela, da bandeja, dos atalhos e do instalador
  passa a ser a mesma marca exibida ao lado do nome no canto superior
  esquerdo da janela: quadrado azul `#2D7DD2` com uma linha branca de pulso.
- O desenho anterior, com lista de tarefas e termômetro, foi substituído.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.10.0 (notas de atualização)

- O cartão Atualizações da página Configurações ganha o botão Notas de
  atualização ao lado de Verificar atualizações.
- O botão abre uma janela com título, a frase de introdução do app Android e o
  histórico de versões, das mais novas para as mais antigas, com as notas de
  cada release publicada no GitHub, sem a seção técnica de SHA-256 nem a linha
  de verificação. A janela permite rolar o conteúdo e tem estados de
  carregamento, erro com Tentar novamente e lista vazia.
- Em janela estreita, o botão Baixar e instalar passa para a linha de baixo
  para não sobrepor os outros dois botões.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.10.1 (alinhamento do ícone de nova tarefa)

- O ícone do botão Executar nova tarefa, no cabeçalho, passa a ficar
  centralizado na mesma linha do texto, como o ícone de Pausar.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.11.0 (idiomas no aplicativo e no instalador)

- O aplicativo passa a oferecer português (Brasil), inglês, espanhol e chinês
  simplificado, com troca imediata na seção Idioma de Configurações, sem
  reiniciar. Por padrão segue o idioma de exibição do Windows e usa inglês
  quando o idioma do sistema não é atendido.
- O assistente de instalação também oferece os quatro idiomas, com mensagens,
  nomes de atalhos e nome em Aplicativos instalados localizados. O AppId e a
  pasta padrão de instalação continuam os mesmos.
- Números, datas e plurais seguem o idioma ativo; valores internos da
  configuração continuam iguais. Textos fornecidos pelo Windows e o conteúdo
  das notas publicadas no GitHub não são traduzidos pelo aplicativo.
- Nenhuma mudança na política de coleta de sensores.

## Versão 0.12.0 (correções de coleta e interface)

- O `nvidia-smi` passou a usar os campos na ordem correta da consulta e a
  descartar valores antigos quando a leitura falha ou falta um campo.
- A topologia da CPU usa os núcleos físicos e processadores lógicos reais do
  Windows, e a tensão lida do MSR usa os bits corretos. A reserva paginável
  não desconta mais a memória não paginável.
- Memória confirmada, compactada e reservada para hardware só aparecem quando
  há leitura confiável; sem ela, a interface mostra indisponível em vez de um
  número inventado. A potência da GPU pode vir do `nvidia-smi` quando o NVAPI
  não a fornece.
- A lista de processos preenche o título da janela também no caminho que usa
  o retrato único do sistema.
- A sessão ETW de rede é encerrada quando a janela fica oculta, a atualização
  é pausada ou a página não mostra processos; ela é recriada ao voltar. O
  encerramento normal confirma a parada da sessão.
- Os gráficos guardam o instante de cada amostra e desenham a janela real de
  60 segundos, quebrando o traço em lacunas. A data do Histórico usa o fuso
  local do Windows, com UTC como reserva.

## Versão 0.13.0 (troca de abas sem carregamento)

- Ao abrir o aplicativo, cada fonte de dados das abas é lida uma vez em
  segundo plano, sem trocar a página visível. A primeira visita a Desempenho,
  Temperaturas, Histórico, Inicialização, Usuários e Serviços passa a mostrar
  o conteúdo já pronto, e as visitas seguintes continuam usando o último dado
  em memória enquanto a atualização acontece por trás.
- O Histórico deixa de forçar uma nova leitura do SRUM a cada entrada na aba;
  ele respeita o intervalo de 60 segundos e o botão Atualizar uma vez.
- Serviços, Usuários e Inicialização mostram o aviso de carregamento correto
  até a primeira leitura terminar, em vez de exibir por instantes um estado de
  lista vazia.

## Versão 0.14.0 (abertura e listas mais rápidas)

Medições feitas em 31/12/2026 na mesma máquina de referência (Intel i5-10400F,
6 núcleos e 12 threads, RTX 4070, cerca de 230 processos), na build final
instalada da 0.14.0:

- A janela ficou visível em 70 a 91 ms nas três aberturas. O primeiro conteúdo
  entrou entre 120 e 138 ms, e o complemento dos dados, entre 213 e 215 ms.
  Na 0.13.0, capturas da tela mostravam "Carregando processos..." em 600 ms e
  a lista completa em 1.200 ms.
- A primeira amostra enxuta de processos levou cerca de 52 a 58 ms, e o
  complemento dos campos de detalhe, cerca de 43 a 46 ms. A leitura do PDH em
  bloco substituiu a
  criação de um contador por instância; a primeira coleta de PDH ainda gasta
  cerca de 500 ms de CPU e foi mantida fora do caminho do primeiro conteúdo.
  A GPU por processo só é lida quando uma coluna de GPU está ligada.
- A abertura da sessão de rede deixou de chamar `logman query -ets` antes da
  primeira lista. A limpeza de sessões antigas roda uma vez em segundo plano,
  depois de 1,5 s.
- A descrição e a empresa dos executáveis são lidas uma vez por caminho e
  ficam em cache. A conta, a arquitetura, o processo pai e a empresa entram
  numa segunda passada, depois que a lista já está na tela.
- O histórico de aplicativos lê cerca de 88 mil registros do SRUM. O tempo de
  CPU da leitura caiu de cerca de 719 ms para cerca de 438 ms com cache de
  regiões de memória, cache de SID, campos sem vetor temporário e cache de
  chaves na agregação; a passagem final de agregação ficou em cerca de 90 ms.
- As seis listas grandes usam `ListView`, que só cria as linhas visíveis, e os
  modelos são persistentes: só as linhas mudadas são atualizadas. A ordenação
  usa uma chave calculada uma vez por item e os botões do cabeçalho só são
  gravados quando o estado muda.
- A janela continuou com o mesmo desenho, as mesmas colunas e os mesmos textos.
  A rolagem pela roda do mouse, o clique em linha, o painel de Detalhes e a
  primeira visita às seis abas foram conferidos no Windows.

O que ainda não bateu a meta:

- A meta de CPU dos primeiros 2,5 s era de até 1.000 ms. Ficou entre 1.250 e
  1.375 ms nas três aberturas medidas, contra 2.031 ms na 0.13.0. O que ainda
  pesa dentro dessa janela é o trabalho em segundo plano que deixa as abas
  prontas: a primeira coleta do PDH (cerca de 500 ms de CPU), a leitura do
  histórico SRUM (cerca de 440 ms de CPU e 1,6 s de tempo total) e a leitura
  dos serviços do registro (cerca de 150 ms). Adiar o histórico e os serviços
  para depois dos 2,5 s reduziria esse número, mas faria essas duas abas
  mostrarem carregamento em quem clicasse nelas logo depois de abrir.
- A conferência posterior do instalador nos quatro idiomas e das
  pendências antigas de observação ao vivo está na seção seguinte.

## Observações confirmadas depois da 0.14.0

Testes feitos em 31/12/2026 na mesma máquina de referência, na build final
instalada, cobrindo o que a seção da 0.14.0 deixou sem observação:

- CPU da abertura repetida em 5 corridas: janela visível entre 58 e 71 ms,
  primeiro conteúdo entre 122 e 129 ms, e CPU dos primeiros 2,5 s entre
  1.172 e 1.359 ms (mediana das corridas quentes de 1.305 ms). A meta de
  1.000 ms continuou não atingida. A sonda por fonte decompondo o gasto:
  primeira coleta do PDH com cerca de 531 ms de CPU, histórico SRUM com
  cerca de 375 ms de CPU e serviços com cerca de 141 ms de CPU.
- CPU em uso contínuo, com 15 s de acomodação e 3 medições de 10 s por
  página: Processos com mediana de 1,6% de um núcleo (a linha de base
  0.7.4 era de 6,6 a 7,0%), Desempenho com 0,9%, Temperaturas com 1,6% e
  minimizado com 0,0%.
- Páginas iniciais uma a uma: Inicialização, Usuários, Detalhes e
  Configurações abriram com conteúdo imediato. Temperaturas mostrou
  "Lendo sensores..." no começo e o conteúdo chegou aos 397 ms; Serviços
  mostrou o carregamento no começo e o conteúdo aos 520 ms; Histórico
  chegou aos 1.727 ms. Nenhuma página exibiu estado vazio falso, e a
  página gravada na configuração permaneceu a mesma ao fechar.
- Clique imediato durante a pré-carga: três ciclos clicando nas abas aos
  150, 300 e 600 ms terminaram com o programa respondendo e o Histórico
  pronto, sem texto de carregamento permanente.
- Instalador nos quatro idiomas: os quatro ciclos terminaram com a mesma
  pasta, a versão 0.14.0.0 e o SHA da release. O nome em Aplicativos
  instalados é localizado e leva o sufixo de versão no idioma (" version",
  " versão", " versión", " 版本"), os atalhos do Menu Iniciar e da Área
  de Trabalho pública levam o nome localizado, e os textos do assistente
  aparecem no idioma escolhido. Um atalho antigo na Área de Trabalho do
  usuário permaneceu por vários ciclos de troca de idioma, porque o
  instalador atual escreve na Área de Trabalho pública.
- Atualização pelo botão do app: a partir da 0.13.0 instalada, Verificar
  atualizações anunciou a versão 0.14.0, o diálogo Baixar e instalar foi
  confirmado e o programa fechou, instalou em silêncio com a conferência
  de SHA-256 e reabriu já na 0.14.0. O fluxo foi confirmado na instalação
  HKLM e na instalação por usuário (HKCU), com o registro preservado no
  lugar certo em cada caso.
- Alto contraste real do Windows: com o esquema Preto de alto contraste
  ligado, a janela usou fundo preto com texto branco e destaques legíveis
  em captura, e o tema foi restaurado ao fim do teste.
- Seguir processo selecionado: com a opção ligada, a linha escolhida
  voltou à vista depois de rolar para longe; desligada, ficou fora da
  vista. Mostrar histórico de todos: ligada mostrou 417 aplicativos com
  programas como o Firefox; desligada mostrou 28 aplicativos, só pacotes.

O que continuou sem observação direta:

- Rolagem, clique e digitação com mouse e teclado físicos, e a digitação
  no campo inicial do diálogo Nova tarefa: a sessão do Windows estava
  bloqueada e não aceitou cursor nem teclas reais. A captura mostra o
  cursor dentro do campo Abrir ao abrir o diálogo, ou seja, o foco
  inicial está certo; falta só confirmar a digitação com a sessão
  desbloqueada.
- Toque: esta máquina não tem dispositivo de toque.
- Medição no i5-9400F: segue pendente, agora com kit de medição
  preparado fora do repositório (scripts de abertura e de CPU contínua e
  a sonda `gt-probe` de release, com roteiro de uso) para rodar quando
  essa máquina estiver acessível.

## Versão 0.15.0 (fechando as pendências da abertura)

Medições feitas em 31/12/2026 e 01/01/2027 na mesma máquina de referência,
com a build de desenvolvimento para a CPU da abertura e a build final
instalada para a conferência das abas:

- Meta de CPU da abertura batida. Os passos Serviços e Histórico da fila
  de pré-carga agora só disparam depois de 2,5 segundos de abertura; o
  clique numa dessas abas continua disparando a leitura na hora. Em 5
  aberturas, a janela ficou visível entre 65 e 74 ms nas corridas quentes
  e o primeiro conteúdo entre 121 e 134 ms. A CPU dos primeiros 2,5 s
  ficou entre 734 e 766 ms nas corridas quentes, mediana de 750 ms,
  contra 1.305 ms na 0.14.0 e 2.031 ms na 0.13.0. Com um clique no
  Histórico aos 600 ms da abertura, o aviso de carregamento apareceu e o
  conteúdo chegou aos 2.520 ms, sem tela vazia permanente. A troca é
  essa: abas clicadas nos primeiros segundos mostram o carregamento
  correto em vez de conteúdo pré-pronto.
- Fechamento rápido também no começo: fechar com Usuários ou Detalhes
  como página inicial aos 400 ms da abertura levava 2.039 e 2.023 ms,
  estourando a espera de 2 segundos pela parada da sessão ETW de rede.
  A espera caiu para 400 ms, porque a sessão esquecida é limpa na
  próxima abertura. Depois da correção, o mesmo fechamento levou 451 e
  460 ms, e os fechamentos posteriores continuaram em torno de 125 ms.
  Consulta ao `logman` depois dos testes mostrou só a sessão do programa
  em execução, nenhuma órfã dos fechamentos rápidos.
- Caminho reserva do PDH reposto: quando a leitura em bloco de um
  contador volta sem nenhum item, a coleta enumera as instâncias da
  categoria e lê uma a uma, como antes da 0.14.0, uma única vez por
  contador. A sonda de tempos não mudou (primeira coleta do PDH em
  cerca de 483 ms de tempo e 484 ms de CPU, com os itens normais). A
  falha real do caminho curinga não ocorre nesta máquina, então o ramo
  reserva foi conferido pelo teste da decisão e pela suíte, não por
  falha real observada.
- Suíte completa no Windows: 254 testes sem falhas (22 do aplicativo, 91
  do núcleo, 140 da plataforma e 1 de integração).

O que continuou sem observação direta:

- Mouse, teclado e digitação físicos: a sessão do Windows estava
  bloqueada nas duas conferências e não aceitou cursor real
  (`SetCursorPos` retornou falso), então rolagem, clique, navegação por
  teclado e digitação no foco inicial seguem pendentes justificados,
  para quando a sessão estiver desbloqueada.
- Toque: esta máquina não tem dispositivo de toque.
- Medição no i5-9400F: segue pendente, com o kit de medição preparado
  fora do repositório.

## Medição lado a lado com o Gerenciador de Tarefas do Windows (0.21.1)

Medição feita na máquina de referência (Intel i5, 12 threads, cerca de 200
processos) entre 23h58 de 01/01/2027 e 00h02 de 02/01/2027, com a versão
0.21.1 de release (a mesma do instalador, com PawnIO e HAWK embutidos).
Protocolo igual para os dois programas: janela visível de 1100x700,
configuração isolada do nosso aplicativo com atualização normal (1 s),
15 segundos de acomodação e 3 janelas de 10 segundos de CPU, valendo a
mediana. O Gerenciador do Windows foi medido na página da abertura padrão
dele, sem clique nas abas. Como a substituição do Gerenciador está ligada
no registro (chave de depuração de imagem do `taskmgr.exe`), ela foi
desligada só durante a medição do programa do Windows e religada em
seguida, com o valor conferido idêntico ao anterior.

Página de processos, janela visível:

| Programa | CPU de um núcleo (mediana) | Memória de trabalho | Memória privada |
|---|---:|---:|---:|
| taskmanager-temps 0.21.1 | 1,41% (1,09 / 1,41 / 1,41) | 69,0 MB | 27,4 MB |
| Gerenciador do Windows | 7,81% (7,97 / 7,81 / 7,50) | 163,5 MB | 125,3 MB |

Nesta página, o nosso aplicativo gastou cerca de 5,5 vezes menos CPU e
cerca de 4,6 vezes menos memória privada do que o Gerenciador do Windows,
mostrando o mesmo conjunto de dados.

Outras páginas do nosso aplicativo (sem equivalente direto no outro):

- Desempenho: mediana de 1,72% de um núcleo, 54,7 MB de memória de
  trabalho e 26,2 MB de memória privada.
- Temperaturas: mediana de 1,09% de um núcleo, 56,2 MB de memória de
  trabalho e 26,7 MB de memória privada.

Minimizado, por 10 segundos: o nosso ficou em 0,00% de um núcleo
(24,9 MB de memória privada) e o Gerenciador do Windows em 6,56%
(126,0 MB). CPU do processo até a janela aparecer: nosso aplicativo
entre 78 ms e 219 ms conforme a página inicial; Gerenciador do Windows,
1.297 ms.

Sonda por coletor na mesma sessão (`gt-probe tempos`, sem janela): a
primeira amostra completa de processos levou 735 ms de tempo de relógio
(46,9 ms de CPU) e a segunda, já aquecida, 31 ms de laço; a leitura
completa de sensores levou 100,4 ms de tempo e 31,2 ms de CPU; o histórico
SRUM levou 6.634,9 ms de tempo e 359,4 ms de CPU, mas ele só roda sob
demanda na aba dele, nunca por segundo. A leitura de sensores só de CPU e
GPU reaproveitou a leitura completa feita antes na mesma sonda (1,4 ms),
então esse número não vale como custo isolado.

Conclusão registrada: em CPU e memória, o taskmanager-temps já é mais
eficiente do que o Gerenciador do Windows na página de processos, nas
condições medidas acima. Por isso as fases de ajuste fino previstas no
plano (temporizadores, cópias por segundo do amostrador, ritmo de
sensores lentos e teto de caches) não foram executadas: ficam como
candidatas futuras, a revisitar se alguma dessas medições piorar.

O que continuou sem observação: a página exata do Gerenciador do Windows
durante a medição dele (foi a da abertura padrão, sem clique nas abas) e
a repetição desta comparação no i5-9400F, que segue pendente.

## Versão 0.22.0 (página Desempenho no estilo do Gerenciador de Tarefas)

A página Desempenho passou a seguir a organização do Gerenciador de
Tarefas do Windows 11: lista de recursos à esquerda, gráfico principal de
uso com preenchimento, estatísticas ao lado e blocos próprios para cada
recurso. Toda a leitura nova entra na mesma amostra que a página já pedia,
sem temporizador nem trabalhador novo:

- CPU por processador lógico: as instâncias numéricas do contador
  `Processor`/`% Processor Time`, em ordem, limitadas entre 0 e 100%; o uso
  total continua vindo de `_Total`, a mesma fonte das outras páginas.
- GPU: as instâncias de `GPU Engine` passam a ser agrupadas pelo tipo de
  motor informado pelo Windows (`engtype_...`). A soma de cada motor fica
  limitada a 100% e o uso total da GPU é o motor mais ocupado, não a soma
  de motores diferentes. O `nvidia-smi` só completa o uso quando o PDH não
  devolve nenhum motor ou devolve zero na amostra; memória, temperatura e
  potência continuam vindo da mesma leitura.
- Composição da memória: dois contadores sem instância do objeto `Memory`
  (`Modified Page List Bytes` e `Free & Zero Page List Bytes`), lidos por
  `PdhAddEnglishCounterW` sem curinga. Em uso é total menos disponível
  menos modificada; em espera é disponível menos livre. A barra só é
  desenhada quando as quatro partes fecham com a memória total.
- Histórico: as séries de 60 segundos passam a existir por disco e por
  adaptador (chave estável), por processador lógico e por motor, além das
  séries gerais. Discos, adaptadores, núcleos ou motores que somem deixam
  de ter série; leitura ausente vira lacuna, sem zero inventado. Uso igual
  a zero é desenhado na linha de base do gráfico.
- O gráfico com área fecha cada trecho no fundo e quebra nas lacunas. Os
  gráficos por recurso, o clique no cartão, a rolagem do painel e as
  capturas nos quatro idiomas usam componentes Slint novos; a barra lateral
  e o cabeçalho do aplicativo não mudaram.

Medição na máquina de referência (i5-10400F, 12 threads, 02/01/2027):
executável 0.22.0 em `target\release`, janela visível de 1100x700, página
Desempenho, atualização normal de 1 s, 15 s de acomodação e três janelas de
10 s, valendo a mediana.

| Versão | CPU de um núcleo (mediana) | Memória de trabalho | Memória privada |
|---|---:|---:|---:|
| 0.21.1 | 1,72% | 54,7 MB | 26,2 MB |
| 0.22.0 | 0,94% (0,94 / 0,94 / 0,62) | 53,5 MB | 27,3 MB |

A página nova ficou na mesma faixa baixa da anterior nesta medição
pontual, agora com a grade de processadores lógicos, os motores da GPU, a
composição da memória e os gráficos secundários. Não foi acrescentada
coleta com a janela minimizada: a política de coleta não mudou e continua
coberta pelos testes de `politica`. A tentativa de medir a janela
minimizada nesta rodada não encontrou a janela pelo SSH e, por isso, o
número obtido não foi usado.

Verificação desta versão:

- Suíte completa no Windows: 111 testes do núcleo, 110 do aplicativo, 193
  da plataforma, 5 de integração de desempenho e 1 de versão, todos sem
  falha.
- Sonda `desempenho` no Windows: 12 processadores lógicos lidos na ordem,
  9 tipos de motor devolvidos pelo Windows e composição da memória fechando
  com o total (ativa + modificada + em espera + livre = total).
- Capturas: inglês, espanhol, chinês e português; temas claro e escuro;
  larguras de 760, 1100 e 1200; cartões, gráficos e estatísticas sem
  sobreposição. Clique por mensagem no cartão Memória trocou o painel; roda
  do mouse rolou o painel até os detalhes do hardware, mantendo a lista
  lateral parada.

O que não foi observado nesta versão: uma comparação lado a lado com o
Gerenciador de Tarefas do Windows (os dados vieram da mesma fonte PDH e
foram conferidos pela sonda), a repetição no i5-9400F e o uso de um
hardware sem GPU NVIDIA. A página foi medida só com a janela visível; a
minimizada continua protegida pelos testes de política, sem medição nova.
