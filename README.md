# Gerenciador de Tarefas com Temperaturas

Gerenciador de tarefas alternativo para Windows 11, com a aparência do Gerenciador de Tarefas do Windows e uma página a mais de temperaturas do hardware.

## O que faz

- **Processos**: lista agrupada com contagem, ícones, mapa de calor em CPU, memória, disco, rede e GPU, busca (também por caminho, usuário e grupo), filtros rápidos (sem resposta, usando rede, GPU ou disco, sem editor identificado), ordenação por cabeçalho, modo árvore de processos pai e filho, pausa da atualização com coleta avulsa (F5), opção de seguir o processo selecionado, atalhos de teclado (Ctrl+F, Esc, Espaço e F5) e menu de contexto (ver detalhes, finalizar tarefa, modo de eficiência, depurar, despejo de memória, abrir local, pesquisar, propriedades), executar nova tarefa e mapa de calor.
- **Detalhes**: lista completa por processo, com PID, status, usuário, CPU, memória privada, arquitetura e descrição. Menu de contexto com ver detalhes, finalizar tarefa, finalizar árvore, definir prioridade, definir afinidade, modo de eficiência, depurar, despejo e propriedades. O painel de detalhes (menu ou duplo clique) mostra linha de comando, processo pai, processos filhos, serviços associados, editor do arquivo e estado da assinatura digital com publicador, tudo sob demanda.
- **Acessibilidade**: foco de teclado visível nas listas, nomes em botões de ícone e tema de Alto Contraste quando o Windows está nesse modo.
- **Desempenho**: cartões laterais com mini gráficos 60 segundos; gráficos e estatísticas de CPU, Memória, cada Disco, Rede e GPU. A CPU e a GPU mostram temperatura no cartão.
- **Temperaturas (nova)**: cartões de Processador, Placa de vídeo, Placa mãe e ventoinhas e Armazenamento, com valor atual, faixa mínima e máxima, barras e calor.
- **Aplicativos de inicialização**: itens das chaves Run e pastas de inicialização, com o fornecedor resolvido pelo destino dos atalhos, habilitar e desabilitar, propriedades.
- **Usuários**: todas as sessões interativas do Windows com uso por usuário, desconectar e fazer logoff com confirmação.
- **Serviços**: lista com PID, descrição, status, tipo de início, conta e grupo; iniciar, parar, reiniciar e abrir Serviços.
- **Configurações**: tema claro, escuro ou do sistema, página inicial, velocidade de atualização, sempre visível e demais opções.

- **Histórico de aplicativos**: uso dos últimos 30 dias por aplicativo (tempo de CPU, rede e notificações), lido do banco SRUM do Windows pela `srumapi.dll`, a mesma fonte do Gerenciador de Tarefas. Mostra o usuário atual e as contas de sistema quando o programa roda como administrador; a opção "Mostrar histórico de todos os processos" nas Configurações alterna entre todos os aplicativos e somente pacotes, como no original. A leitura depende do serviço de Política de Diagnóstico (DPS) do Windows estar em execução; sem ele, a página mostra um aviso e o restante do programa continua funcionando.

## Instalação

Baixe `taskmanager-temps-setup.exe` da release mais recente e instale. O programa entra em `C:\Program Files\Gerenciador de Temperaturas`, com atalhos na Área de Trabalho e no Menu Iniciar, e aparece em Aplicativos instalados, de onde pode ser desinstalado. A release também traz o `taskmanager-temps.exe` portátil, para quem prefere não instalar.

Com o programa instalado, dá para atualizar por ele mesmo: página Configurações, cartão Atualizações, botão Verificar atualizações. Se houver versão nova, o botão Baixar e instalar baixa o instalador pelo app, confere o arquivo e instala fechando e reabrindo o programa.

## Requisitos

- Windows 11 x64.
- Administrador para abrir (manifesto exige elevação; o driver de sensores exige para ler processador e placa mãe).
- Para temperatura do processador e da placa mãe: driver PawnIO. Nas builds de release, o instalador oficial do PawnIO vai embutido dentro de `taskmanager-temps.exe`; se o driver faltar ou estiver abaixo da versão 2.0, o programa pergunta antes de instalar e oferece o botão Instalar PawnIO na página Temperaturas. Também dá para instalar à parte com `winget install namazso.PawnIO`. Sem o driver, GPU e discos continuam funcionando; processador e placa mãe aparecem como indisponíveis.

## Onde ficam os dados

- Sensores: LibreHardwareMonitorLib 0.9.6 (contribuição de terceiros; MPL 2.0 e licenças em THIRD-PARTY-NOTICES do projeto original) e nvidia-smi quando existe.
- Configurações: `%LOCALAPPDATA%\GerenciadorTemperaturas\configuracoes.json`.
- Nenhum dado pessoal sai do computador. Ao verificar atualizações, o programa consulta a página de releases no GitHub e baixa o instalador da versão nova, somente quando você clica em Verificar atualizações ou Baixar e instalar.

## Compilar

Requer SDK do .NET 10 no Windows:

```
dotnet build src\GerenciadorTemperaturas\GerenciadorTemperaturas.csproj -c Release
```

Pacote para outra máquina (exige o .NET 10 Desktop Runtime na máquina, ou use `--self-contained`):

```
dotnet publish src\GerenciadorTemperaturas\GerenciadorTemperaturas.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o publicacao
```

Para embutir o instalador oficial do PawnIO na build de release (como faz o LibreHardwareMonitor), baixe `PawnIO_setup.exe` do release oficial (2.2.0, sha256 `1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032`), confira o hash e publique passando o caminho:

```
dotnet publish src\GerenciadorTemperaturas\GerenciadorTemperaturas.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -p:PawnIoSetupPath=C:\caminho\PawnIO_setup.exe -o publicacao
```

O instalador embutido é o PawnIO oficial (GPLv2 com exceção de ligação via IOCTL; código-fonte em github.com/namazso/PawnIO e github.com/namazso/PawnIO.Setup). Sem a propriedade, a compilação sai sem o recurso embutido e o programa orienta instalar pelo winget.

## Gerar o instalador

Requer o Inno Setup (`winget install --id JRSoftware.InnoSetup --exact`). A versão do instalador precisa ser a mesma do `<Version>` em `src/GerenciadorTemperaturas/GerenciadorTemperaturas.csproj` e da tag da release:

```
copy publicacao\taskmanager-temps.exe installer\app\
iscc.exe /DMyAppVersion=0.7.0 installer\taskmanager-temps.iss
```

A saída é `dist\taskmanager-temps-setup.exe`. Publicar esse arquivo e o `taskmanager-temps.exe` portátil como assets da release. Detalhes em `docs/instalacao-atualizacao.md`.

## Estrutura

- `src/GerenciadorTemperaturas`: aplicação WPF.
- `src/GerenciadorTemperaturas.Core`: medição de processos, desempenho, sensores, serviços, inicialização.
- `tests/GerenciadorTemperaturas.Testes`: testes unitários e sonda `--vivo`.
- `docs/comportamento-original.md`: comportamento observado do Gerenciador original.
- `docs/sensores.md`: sensores confirmados na máquina de referência.

## Aviso legal

Projeto independente, sem vínculo com a Microsoft. Não contém arquivos, ícones ou código do Gerenciador de Tarefas do Windows.
