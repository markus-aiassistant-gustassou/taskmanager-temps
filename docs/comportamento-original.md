# Comportamento observado do Gerenciador de Tarefas do Windows 11

Fonte: programa instalado nesta maquina em 27 de dezembro de 2026.
Arquivo analisado: `C:\Windows\System32\Taskmgr.exe`, versao 10.0.26100.10248,
6.134.616 bytes. Capturas e arvores de acessibilidade ficaram na pasta de
analise da ponte de comandos, no Windows. Este documento descreve comportamento
observado. Nao contem codigo nem recursos extraidos do programa da Microsoft.

## Natureza do programa

1. Processo Win32 nativo com casca XAML embutida. A arvore de acessibilidade
   mostra `NavigationView`, `SplitViewPane` e `AutoSuggestBox` do WinUI por
   cima de uma grade DirectUI propria chamada `TaskManagerMain`.
2. Importacoes principais: contadores de desempenho PDH, `NtQuerySystemInformation`,
   `NtQueryInformationProcess`, DXGI e D3DKMT para GPU, SetupAPI para discos,
   WTS para sessoes e servicos do Windows.
3. Nao ha ponto de extensao publico. Por isso este projeto e um programa novo
   que replica o comportamento, em vez de alterar o programa da Microsoft.

## Janela e navegacao

1. Janela padrao de 780 x 590 pixels, com titulo "Gerenciador de Tarefas",
   icone pequeno no canto superior esquerdo e busca centrada no topo com o
   texto "Digite um nome, editor ou PID para pesquisar".
2. Barra lateral esquerda com 230 pixels aproximados quando expandida.
   Item selecionado recebe fundo arredondado mais claro e uma barra azul
   de 3 pixels na borda esquerda. Botao de hamburguer no topo da barra.
3. Itens da barra, nesta ordem: Processos, Desempenho, Historico de
   aplicativos, Aplicativos de inicializacao, Usuarios, Detalhes, Servicos
   e, preso na parte inferior, Configuracoes.
4. Cada pagina tem titulo de 20 pixels semibold no canto superior esquerdo
   da area de conteudo e botoes de acao no canto superior direito, sempre
   iniciando por "Executar nova tarefa" e terminando pelo botao de tres
   pontos.
5. Tema escuro: barra lateral e titulo em cinza bem escuro, area de
   conteudo mais escura, texto branco e secundario cinza. Tema claro:
   fundo cinza muito claro, conteudo branco com borda sutil.

## Pagina Processos

1. Colunas visiveis: Nome, Status, CPU, Memoria, Disco e Rede. O cabecalho
   de CPU, Memoria, Disco e Rede mostra o total do sistema acima do nome,
   por exemplo "23%" sobre "CPU".
2. Ordenacao inicial por Memoria decrescente. Indicador de ordenacao no
   cabecalho ativo.
3. Linhas agrupadas com seta de expandir, icone do programa, nome amigavel
   em portugues quando o Windows fornece, e a contagem entre parenteses,
   por exemplo "(3)". Dentro do grupo aparecem os processos individuais.
4. Mapa de calor nas celulas numericas. No tema escuro o azul vai de quase
   transparente no zero ate azul forte no valor alto da coluna. No tema
   claro o azul vai de azul bem palido ate azul celeste.
5. Botoes do topo: Executar nova tarefa, Finalizar tarefa e Modo de
   eficiencia. Finalizar e Modo de eficiencia ficam apagados sem selecao.
6. Menu de contexto de uma linha: Expandir, Alternar para, Finalizar tarefa,
   Valores de recursos com submenu, Enviar comentarios, Modo de eficiencia,
   Depurar, Criar arquivo de despejo de memoria, Ir para detalhes, Abrir
   local do arquivo, Pesquisar online e Propriedades. Itens sem condicao
   de uso aparecem apagados.
7. Menu de tres pontos: abre o menu de comandos gerais da pagina.
8. Dialogo Executar nova tarefa: programa, pasta ou documento no campo
   Abrir, caixa "Criar esta tarefa com privilegios administrativos" e os
   botoes OK, Cancelar e Procurar.

## Pagina Desempenho

1. Lista lateral de 200 pixels aproximados com cartao por componente:
   CPU, Memoria, Disco 0, Disco 1, rede ativa e GPU 0. O cartao mostra
   mini grafico, nome e resumo atual. O cartao da GPU mostra a temperatura,
   por exemplo "0% (40 C)".
2. CPU: titulo do processador no canto superior direito, grafico de 60
   segundos com grade e eixo de 0 a 100%, e rodape com Utilizacao,
   Velocidade, Processos, Threads, Identificadores, Tempo de atividade,
   Velocidade base, Sockets, Nucleos, Processadores logicos, Virtualizacao
   e caches L1, L2 e L3.
3. Memoria: grafico de uso com a linha "Em uso", faixa de composicao e
   rodape com Em uso com compactada, Disponivel, Confirmado, Em cache,
   reservas paginavel e nao paginavel, Velocidade, Slots usados, Fator de
   forma e Reservada para hardware.
4. Disco: grafico de tempo de atividade, grafico de taxa de transferencia
   com leitura e gravacao, rodape com tempo de atividade, tempo medio de
   resposta, velocidades de leitura e gravacao, capacidade, formatado,
   disco do sistema, arquivo de paginacao e tipo. O titulo do cartao e o
   modelo do disco.
5. Rede: titulo do adaptador, envio e recebimento, grafico de 60 segundos.
6. GPU: quatro graficos de motores (3D, Copy, Video Encode, Video Decode),
   faixas de memoria dedicada e compartilhada, rodape com Utilizacao,
   Memoria da GPU, Memoria dedicada, Memoria compartilhada, versao e data
   do driver, versao do DirectX, local fisico, memoria reservada para
   hardware e Temperatura em destaque.

## Paginas restantes

1. Historico de aplicativos: colunas Nome, Tempo de CPU, Rede e
   Notificacoes. Dados do banco SRUM, desde a versao 0.5.0 lidos pela
   srumapi.dll, com validacao defensiva de memoria por ser API interna.
2. Aplicativos de inicializacao: colunas Nome, Fornecedor, Status e
   Impacto na inicializacao. Texto no canto superior direito com a ultima
   hora do BIOS em segundos. Botoes Habilitar, Desabilitar e Propriedades.
3. Usuarios: colunas Usuario, Status, CPU, Memoria, Disco e Rede, com os
   mesmos totais no cabecalho. Linha por sessao com contagem de processos
   e expansao. Botoes Desconectar e Gerenciar contas de usuarios.
4. Detalhes: colunas Nome com o nome do executavel, PID, Status, Nome de
   usuario, CPU, Memoria com o conjunto de trabalho privado ativo,
   Arquitetura e Descricao. Ordenacao inicial por Nome. Botoes Executar
   nova tarefa e Finalizar tarefa.
5. Servicos: colunas Nome, PID, Descricao, Status e Grupo. Botoes Iniciar,
   Parar, Reiniciar e Abrir Servicos, conforme a selecao.
6. Configuracoes: secoes Aparencia com Tema do aplicativo, Geral com
   Pagina inicial padrao, Velocidade de atualizacao em tempo real,
   Gerenciamento de janelas com Sempre visivel, Minimizar em uso e Ocultar
   ao minimizar, Outras opcoes com nome completo da conta, historico de
   todos os processos e perguntar antes do Modo de eficiencia, e Avancado
   com opcoes de despejo de memoria do kernel dinamico.

## Formatacao de numeros em portugues

1. Percentual com virgula decimal e sem espaco, como "3,8%".
2. Memoria em MB com uma casa decimal e separador de milhar, como
   "11.449,4 MB" na pagina Processos e "1.100 K" na pagina Detalhes.
3. Disco em MB/s com uma casa decimal. Rede em Mbps sem casa quando o
   valor e inteiro, como "0 Mbps".
4. Velocidade do processador em GHz com duas casas, como "2,90 GHz".

## Decisoes do nosso programa que diferem do original

1. Nova pagina Temperaturas na barra lateral, entre Desempenho e Historico
   de aplicativos, com icone proprio de termometro.
2. Temperatura do processador no cartao e no rodape da pagina de CPU em
   Desempenho, porque o original so mostra a da GPU.
3. Historico de aplicativos, desde a versao 0.5.0, lido do SRUM pela
   srumapi.dll do Windows, com validacao defensiva de memoria e contagens
   por ser API interna sem interface publica estavel.
