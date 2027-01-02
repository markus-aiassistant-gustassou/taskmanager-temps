# Gerenciador de Tarefas com Temperaturas

Gerenciador de tarefas alternativo para Windows 11, com a aparência do Gerenciador de Tarefas do Windows e uma página a mais de temperaturas do hardware.

## O que faz

- **Processos**: lista ordenada por uso de memória, com o ícone de cada programa ao lado do nome, totais de CPU, memória, disco e rede no cabeçalho, busca (também por caminho, descrição, editor, usuário, grupo e PID), colunas opcionais de memória e motor da GPU, pausa da atualização com coleta avulsa (F5), atalhos de teclado (Ctrl+F, Esc, Espaço e F5), menu de contexto (ver detalhes, alternar para, finalizar tarefa, colunas de GPU, modo de eficiência, depurar, despejo de memória, abrir local, pesquisar e propriedades) e executar nova tarefa.
- **Detalhes**: lista completa por processo, com PID, status, usuário, CPU, memória privada, arquitetura e descrição. Menu de contexto com ver detalhes, finalizar tarefa, finalizar árvore, definir prioridade, definir afinidade, modo de eficiência, depurar, despejo e propriedades. O painel de detalhes (menu ou duplo clique) mostra linha de comando, processo pai, processos filhos, serviços associados, editor do arquivo e estado da assinatura digital com publicador, tudo sob demanda.
- **Acessibilidade**: foco de teclado visível nas listas, nomes em botões de ícone e tema de Alto Contraste quando o Windows está nesse modo.
- **Desempenho**: página no estilo do Gerenciador de Tarefas do Windows, com cartões laterais e mini gráficos de 60 segundos para CPU, memória, cada disco físico, cada adaptador de rede e GPU. O painel do recurso escolhido mostra uso, estatísticas e gráficos de 60 segundos; na CPU há a grade de processadores lógicos e o gráfico de frequência; na memória, a composição e os detalhes; nos discos, atividade, leitura e escrita; na rede, envio e recepção; na GPU, memória e motores. Temperatura, potência, clock e demais leituras opcionais aparecem quando disponíveis.
- **Temperaturas (nova)**: grupos de Processador, Placa-mãe, Placa de vídeo, Armazenamento, Ventoinhas e Outros, com valor atual, faixa mínima e máxima desde a abertura e barra de intensidade.
- **Aplicativos de inicialização**: itens das chaves Run e pastas de inicialização, com o fornecedor resolvido pelo destino dos atalhos, habilitar e desabilitar, propriedades.
- **Usuários**: todas as sessões interativas do Windows com uso por usuário, desconectar e fazer logoff com confirmação.
- **Serviços**: lista com PID, descrição, status, tipo de início, conta e grupo; iniciar, parar, reiniciar e abrir Serviços.
- **Colunas das listas**: nas páginas Processos, Histórico de aplicativos, Aplicativos de inicialização, Usuários, Detalhes e Serviços, arraste a divisória do cabeçalho para redimensionar uma coluna; o duplo clique restaura a largura padrão e as larguras ficam guardadas nas configurações.
- **Configurações**: tema claro, escuro ou do sistema, página inicial, velocidade de atualização, sempre visível e demais opções. A seção Configurações avançadas permite substituir o Gerenciador de Tarefas do Windows pelo aplicativo e ativar a abertura sem pedir permissão de administrador a cada vez, com passo a passo e estado atual.
- **Idiomas**: interface em português (Brasil), inglês, espanhol e chinês simplificado, com troca imediata em Configurações, seção Idioma. Por padrão o app segue o idioma de exibição do Windows e usa inglês quando o idioma do sistema não é um dos quatro. O instalador também oferece os quatro idiomas.
- **Ícone próprio**: marca do aplicativo (quadrado azul com pulso branco) no executável, na janela, na bandeja e nos atalhos.
- **Notas de atualização**: botão ao lado de Verificar atualizações que mostra o histórico de versões com as notas de cada release, das mais novas para as mais antigas.
- **Aviso de atualização**: ao abrir, o app instalado consulta o GitHub uma vez. Se houver versão nova para instalar, uma bolinha azul aparece na engrenagem de Configurações e um banner azul no topo da página oferece Atualizar. Fechar o banner esconde o aviso só daquela versão; a bolinha continua até a atualização. A cópia portátil mantém o aviso apenas no cartão de Atualizações.

- **Histórico de aplicativos**: uso dos últimos 30 dias por aplicativo (tempo de CPU, rede e notificações), lido do banco SRUM do Windows pela `srumapi.dll`, a mesma fonte do Gerenciador de Tarefas. Mostra o usuário atual e as contas de sistema quando o programa roda como administrador; a opção "Mostrar histórico de todos os processos" nas Configurações alterna entre todos os aplicativos e somente pacotes, como no original. A leitura depende do serviço de Política de Diagnóstico (DPS) do Windows estar em execução; sem ele, a página mostra um aviso e o restante do programa continua funcionando.

## Instalação

Baixe `taskmanager-temps-setup.exe` da release mais recente e instale. O programa entra em `C:\Program Files\Gerenciador de Temperaturas`, com atalhos na Área de Trabalho e no Menu Iniciar, e aparece em Aplicativos instalados, de onde pode ser desinstalado. A release também traz o `taskmanager-temps.exe` portátil, para quem prefere não instalar, e o arquivo `taskmanager-temps-licencas.zip` com os avisos e as licenças dos drivers de terceiros usados pelo executável.

Com o programa instalado, dá para atualizar por ele mesmo: página Configurações, cartão Atualizações, botão Verificar atualizações. Se houver versão nova, o botão Baixar e instalar ou o banner no topo baixa o instalador pelo app com nome temporário aleatório, confere tamanho e SHA-256 enquanto o arquivo fica travado e instala fechando e reabrindo o programa. Se a instalação registrada for por usuário, a atualização usa `/CURRENTUSER`. Ao lado de Verificar atualizações, o botão Notas de atualização abre o histórico de versões com as notas publicadas em cada release, das mais novas para as mais antigas.

Nomes, descrições e outras informações fornecidas pelo Windows (processos, serviços, arquivos e hardware) aparecem no idioma do sistema operacional. O texto das notas de atualização continua vindo do GitHub no idioma em que foi publicado, normalmente português; os botões e títulos da janela de notas são traduzidos.

## Requisitos

- Windows 11 x64.
- Permissão de administrador para as funções que dependem dela (temperaturas, serviços, histórico de todos os usuários e finalização de processos elevados). O aplicativo abre sem pedir permissão a cada vez: na primeira abertura (ou na instalação) ele registra uma tarefa agendada própria, compreendida pelo Windows sem aviso, que abre o aplicativo com essa permissão. A opção fica em Configurações, seção Configurações avançadas, onde também é possível voltar a pedir permissão a cada abertura. Na cópia portátil fora de Arquivos de Programas a opção não fica disponível, por segurança, e o Windows volta a pedir permissão. A desinstalação remove a tarefa agendada e a substituição do Gerenciador de Tarefas quando são do aplicativo.
- Para temperatura do processador: driver PawnIO. Nas builds de release, o instalador oficial do PawnIO vai embutido dentro de `taskmanager-temps.exe`; se o driver faltar ou estiver abaixo da versão 2.0, o programa pergunta antes de instalar e oferece o botão Instalar PawnIO na página Temperaturas. Também dá para instalar à parte com `winget install namazso.PawnIO`. Se o serviço estiver parado, o programa tenta iniciá-lo; se o driver instalado não abrir o dispositivo, a página oferece o botão Reinstalar PawnIO. A leitura cobre processadores Intel e AMD Ryzen das famílias 17h, 19h e 1Ah; em AMD mais antigo ou outro processador incompatível, a página explica que a temperatura do processador não está disponível e o restante continua funcionando. As ferramentas de apoio são executadas sem janela de console.
- Para temperatura e ventoinhas da placa mãe: driver HAWK 1.0.1 (BlackSharp.Driver, licença MPL-2.0). Nas builds de release, o `HAWK.sys` oficial assinado vai embutido no executável e é gravado em `C:\ProgramData\BlackSharp\HAWK\HAWK.sys` na abertura quando ainda não existe. Sem o driver, ou em placa sem o chip ITE suportado, CPU, GPU e discos continuam funcionando e a página Temperaturas não mostra aviso de erro; o detalhe fica no `diagnostico.log`.

## Onde ficam os dados

- Sensores: leitura direta feita pelo programa, sem biblioteca de terceiros de sensor: PawnIO/MSR para processador Intel e PawnIO/SMN para processador AMD Ryzen, chip ITE via HAWK para a placa-mãe, NVAPI e nvidia-smi para a GPU e NVMe/SMART para os discos.
- Configurações: `%LOCALAPPDATA%\GerenciadorTemperaturas\configuracoes.json`.
- Nenhum dado pessoal sai do computador. Ao abrir, ao clicar em Verificar atualizações ou em Notas de atualização, o programa consulta a página de releases no GitHub; o instalador só é baixado quando você confirma em Atualizar ou Baixar e instalar.

## Compilar

Requer Rust no Windows (o workspace usa edition 2024 e pede Rust 1.85 ou mais novo). Na raiz do repositório:

```
cargo build --release -p gt-app
cargo test --release --workspace
```

O executável sai em `target\release\gt-app.exe`, sem dependência de runtime para levar para outra máquina.

Para a build de release, embuta o instalador oficial do PawnIO, o driver HAWK e os recursos do Windows (manifesto de execução, ícone e versão do executável) com as três variáveis de ambiente. Baixe `PawnIO_setup.exe` do release oficial (2.2.0, sha256 `1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032`) e o `HAWK.sys` do release oficial do BlackSharp.Driver 1.0.1 (arquivo `HAWK/HAWK.sys` do pacote `BlackSharp.Driver-x64-microsoft.7z`, versão 1.0.1.0, sha256 `52bbb0da719ca46d84d51b0c387b5fe71f3547f1c2482c408bd8f083142a77d0`), confira a versão e a assinatura Microsoft e compile assim:

```
$env:GT_PAWNIO_SETUP_EXE = 'C:\caminho\PawnIO_setup.exe'
$env:GT_HAWK_SYS_FILE = 'C:\caminho\HAWK.sys'
$env:GT_EMBUTIR_RECURSOS = '1'
cargo build --release -p gt-app
```

O instalador embutido é o PawnIO oficial (GPLv2 com exceção de ligação via IOCTL; código-fonte em github.com/namazso/PawnIO e github.com/namazso/PawnIO.Setup), os módulos assinados são os oficiais de github.com/namazso/PawnIO.Modules (LGPL-2.1 ou posterior, texto em `licenses/LGPL-2.1.txt`), e o driver HAWK é o oficial (MPL-2.0; origem e aviso em `THIRD_PARTY_NOTICES.md`, licença em `licenses/MPL-2.0.txt`). Sem as variáveis, a compilação sai sem os recursos embutidos (modo de desenvolvimento), e o programa orienta instalar o PawnIO pelo winget.

## Gerar o instalador

Requer o Inno Setup (`winget install --id JRSoftware.InnoSetup --exact`). A versão do instalador precisa ser a mesma do campo `version` em `gt-app/Cargo.toml` e da tag da release:

```
copy target\release\gt-app.exe installer\app\taskmanager-temps.exe
iscc.exe /DMyAppVersion=0.22.0 installer\taskmanager-temps.iss
```

A saída é `installer\dist\taskmanager-temps-setup.exe`. Publicar esse arquivo e o `taskmanager-temps.exe` portátil (o mesmo executável da build de release, com outro nome) como assets da release. Detalhes em `docs/instalacao-atualizacao.md`.

## Estrutura

- `gt-app`: interface Slint (janela, nove páginas, diálogos, menus e bandeja).
- `gt-platform`: leitura e ações do Windows (processos, desempenho, sensores, serviços, sessões, SRUM, SHELL e atualizador).
- `gt-core`: modelos e cálculos puros, formatação pt-BR, configuração e testes sem Windows.
- `gt-probe`: sondas de conferência em tempo real, fora da interface.
- `installer`: roteiro Inno Setup do instalador.
- `docs/comportamento-original.md`: comportamento observado do Gerenciador original.
- `docs/sensores.md`: sensores confirmados na máquina de referência.

A versão C# 0.8.1 ficou preservada na tag `v0.8.1` e no ramo `legacy/csharp-0.8.1`.

## Aviso legal

Projeto independente, sem vínculo com a Microsoft. Não contém arquivos, ícones ou código do Gerenciador de Tarefas do Windows. O PawnIO e o HAWK são projetos de terceiros e mantêm suas próprias licenças; o HAWK está descrito em `THIRD_PARTY_NOTICES.md`.
