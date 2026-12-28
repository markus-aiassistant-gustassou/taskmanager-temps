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

O **Histórico de aplicativos** ainda está como página informativa: o Windows guarda esses dados no banco SRUM, sem interface pública estável.

## Requisitos

- Windows 11 x64.
- Administrador para abrir (manifesto exige elevação; o driver de sensores exige para ler processador e placa mãe).
- Para temperatura do processador e da placa mãe: driver PawnIO, instalado à parte com `winget install namazso.PawnIO`. Sem o driver, GPU e discos continuam funcionando; processador e placa mãe aparecem como indisponíveis.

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

## Estrutura

- `src/GerenciadorTemperaturas`: aplicação WPF.
- `src/GerenciadorTemperaturas.Core`: medição de processos, desempenho, sensores, serviços, inicialização.
- `tests/GerenciadorTemperaturas.Testes`: testes unitários e sonda `--vivo`.
- `docs/comportamento-original.md`: comportamento observado do Gerenciador original.
- `docs/sensores.md`: sensores confirmados na máquina de referência.

## Aviso legal

Projeto independente, sem vínculo com a Microsoft. Não contém arquivos, ícones ou código do Gerenciador de Tarefas do Windows.
