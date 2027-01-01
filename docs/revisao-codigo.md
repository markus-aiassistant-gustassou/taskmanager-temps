# Revisão de código (versão 0.6.0)

Revisão feita segundo o coding-standards em 2026-12-29. Sem mudança de comportamento, salvo as correções do Histórico.

> Registro histórico da versão C# 0.6.0, mantido para consulta. A versão vigente é a Rust 0.16.1; nada desta lista é pendência do Rust, e os caminhos `.cs` e `.xaml` abaixo se referem ao código preservado na tag `v0.8.1` e no ramo `legacy/csharp-0.8.1`.

## Corrigido nesta rodada

1. Resumo do Histórico mostrava o horário da filtragem em vez do horário da leitura; agora usa o momento em que a leitura terminou (`_historicoLidoEm`).
2. O resumo sumia quando a busca ou o filtro não retornavam linhas; agora o resumo fica visível nesses casos.
3. Exceção inesperada no carregamento do Histórico mostrava texto técnico cru; agora registra a causa em `diagnostico.log` (pasta local do aplicativo, com trava e rotação em 1 MB) e mostra mensagem genérica em português.
4. Falhas de atualização das páginas e de aquecimento dos sensores eram engolidas com `catch` vazio; agora são registradas com o `Diagnostico`.
5. Método morto `s106()` nos atalhos da pasta Inicialização sempre retornava vazio; removido, com comentário de que o fornecedor desses atalhos ainda não é resolvido.
6. `HistoricoAgregador.Agregar` recalculava o SID do usuário e o mapa de dispositivos (QueryDosDevice) a cada registro; agora calcula uma vez por chamada.
7. A API do SRUM inicializava e finalizava o COM a cada consulta; agora `HistoricoSampler.Ler` inicializa uma vez para as três consultas.
8. Arquivos acima de 400 linhas (limite do coding-standards) divididos em classes parciais por responsabilidade, sem mudar comportamento:

| Arquivo original | Divisão |
|---|---|
| HistoricoSampler.cs (463) | Models/HistoricoAplicativos.cs, Sampling/HistoricoAgregador.cs, Sampling/HistoricoSampler.cs |
| MainWindowPaginas.cs (385) | o Histórico foi para MainWindowHistorico.cs |
| MainWindowListas.cs (727) | MainWindowListas.cs e MainWindowListas.Acoes.cs |
| MainWindowDesempenho.cs (627) | MainWindowDesempenho.cs e MainWindowDesempenho.Graficos.cs |
| MainWindow.xaml.cs (460) | MainWindow.xaml.cs e MainWindow.Config.cs |
| ProcessoNativo.cs (453) | ProcessoNativo.cs e ProcessoNativo.Servicos.cs |
| SensorSampler.cs (439) | SensorSampler.cs e SensorSampler.Coleta.cs |
| ProcessoSampler.cs (421) | ProcessoSampler.cs e ProcessoSampler.Contadores.cs |
| DesempenhoSampler.cs (507) | DesempenhoSampler.cs e DesempenhoSampler.DiscosRedeGpu.cs |

## Backlog

1. Dividir `MainWindow.xaml` (1696 linhas) em dicionários de recursos e UserControls; exige mover code-behind e refazer a regressão visual de todas as páginas.
2. Criar índices `AGENTS.md` por pasta; o script da skill não cobre C#, então precisa de etapa manual ou gerador próprio.
3. Resolver o fornecedor dos atalhos da pasta Inicialização lendo o alvo do arquivo `.lnk`.
4. Revisar os demais `catch` silenciosos dos samplers, com cuidado para não gerar ruído em processos protegidos. Muitos são legítimos (leitura de processo protegido retorna vazio por design).
5. Centralizar a constante de bytes por MB (1048576) usada em FormatacaoPtBr e no desempenho.
6. Separar as sondas (`--vivo`, `--dts`, `--historico`) do arquivo de testes unitários.

## Verificação

- Todos os arquivos `.cs` de `src` e `tests` com no máximo 400 linhas.
- Build, testes e sonda `--historico` no Windows com códigos de saída 0.
- Aplicativo substituído no Windows com backup e hash conferido; release v0.6.0 com hash igual ao compilado.
