# Gerenciador de Tarefas com Temperaturas

Gerenciador de tarefas alternativo para Windows 11, com a aparência do Gerenciador de Tarefas do Windows e uma página a mais de temperaturas do hardware.

## O que faz

- **Processos**: lista agrupada com contagem, ícones, mapa de calor em CPU, memória, disco, rede e GPU, busca, ordenação por cabeçalho, menu de contexto (finalizar tarefa, modo de eficiência, depurar, despejo de memória, abrir local, pesquisar, propriedades), executar nova tarefa e mapa de calor.
- **Detalhes**: lista completa por processo, com PID, status, usuário, CPU, memória privada, arquitetura e descrição. Menu de contexto com finalizar tarefa, finalizar árvore, definir prioridade, definir afinidade, modo de eficiência, depurar, despejo e propriedades.
- **Desempenho**: cartões laterais com mini gráficos 60 segundos; gráficos e estatísticas de CPU, Memória, cada Disco, Rede e GPU. A CPU e a GPU mostram temperatura no cartão.
- **Temperaturas (nova)**: cartões de Processador, Placa de vídeo, Placa mãe e ventoinhas e Armazenamento, com valor atual, faixa mínima e máxima, barras e calor.
- **Aplicativos de inicialização**: itens das chaves Run e pastas de inicialização, habilitar e desabilitar, propriedades.
- **Usuários**: sessão interativa com uso por usuário.
- **Serviços**: lista com PID, descrição, status e grupo; iniciar, parar, reiniciar e abrir Serviços.
- **Configurações**: tema claro, escuro ou do sistema, página inicial, velocidade de atualização, sempre visível e demais opções.

- **Histórico de aplicativos**: uso dos últimos 30 dias por aplicativo (tempo de CPU, rede e notificações), lido do banco SRUM do Windows pela `srumapi.dll`, a mesma fonte do Gerenciador de Tarefas. Mostra o usuário atual e as contas de sistema quando o programa roda como administrador; a opção "Mostrar histórico de todos os processos" nas Configurações alterna entre todos os aplicativos e somente pacotes, como no original. A leitura depende do serviço de Política de Diagnóstico (DPS) do Windows estar em execução; sem ele, a página mostra um aviso e o restante do programa continua funcionando.

## Requisitos

- Windows 11 x64.
- Administrador para abrir (manifesto exige elevação; o driver de sensores exige para ler processador e placa mãe).
- Para temperatura do processador e da placa mãe: driver PawnIO. Nas builds de release, o instalador oficial do PawnIO vai embutido dentro de `taskmanager-temps.exe`; se o driver faltar ou estiver abaixo da versão 2.0, o programa pergunta antes de instalar e oferece o botão Instalar PawnIO na página Temperaturas. Também dá para instalar à parte com `winget install namazso.PawnIO`. Sem o driver, GPU e discos continuam funcionando; processador e placa mãe aparecem como indisponíveis.

## Onde ficam os dados

- Sensores: LibreHardwareMonitorLib 0.9.6 (contribuição de terceiros; MPL 2.0 e licenças em THIRD-PARTY-NOTICES do projeto original) e nvidia-smi quando existe.
- Configurações: `%LOCALAPPDATA%\GerenciadorTemperaturas\configuracoes.json`.
- Nenhum dado sai do computador.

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

## Estrutura

- `src/GerenciadorTemperaturas`: aplicação WPF.
- `src/GerenciadorTemperaturas.Core`: medição de processos, desempenho, sensores, serviços, inicialização.
- `tests/GerenciadorTemperaturas.Testes`: testes unitários e sonda `--vivo`.
- `docs/comportamento-original.md`: comportamento observado do Gerenciador original.
- `docs/sensores.md`: sensores confirmados na máquina de referência.

## Aviso legal

Projeto independente, sem vínculo com a Microsoft. Não contém arquivos, ícones ou código do Gerenciador de Tarefas do Windows.
