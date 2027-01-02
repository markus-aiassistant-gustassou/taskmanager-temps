---
name: taskmanager-temps
description: "Use quando a tarefa envolver o Gerenciador de Tarefas com Temperaturas (taskmanager-temps): código Rust/Slint, coleta do Windows, interface, dados, testes, build, documentação, versão ou release."
---

# Gerenciador de Tarefas com Temperaturas

Aplicativo alternativo do Gerenciador de Tarefas do Windows 11, em Rust com Slint, com uma página própria de Temperaturas. É um projeto independente: não contém código, ícones nem arquivos da Microsoft.

Esta skill guarda o conhecimento durável do projeto e o que só se aprende na sessão de desenvolvimento. Antes de mexer no app, leia esta página, as referências necessárias e os `AGENTS.md` das pastas envolvidas. Os caminhos de repositório citados aqui partem da raiz do repositório. Versão de referência desta atualização: 0.22.0. A fonte da verdade da versão é `gt-app/Cargo.toml`.

## Atualização obrigatória desta skill

Esta skill é documentação viva. Toda vez que for invocada, por `/taskmanager-temps` ou pelo modelo, e a sessão produzir informação pertinente de desenvolvimento, atualize-a antes da resposta final. Informação pertinente inclui mudança de código, decisão, correção, aprendizado, teste, medição, pendência ou publicação.

Ao encerrar a sessão:

1. Acrescente uma entrada ao final de `historico-de-sessoes.md`. Use o modelo de baixo; registre só o que ajuda a próxima sessão, sem despejar log inteiro.
2. Promova para `SKILL.md` ou para `referencias/` todo fato durável descoberto ou alterado. Corrija também o que envelheceu: versão, contagens, pendências, caminhos e decisões.
3. Se a sessão mudou o código, a documentação do app ou o próprio fluxo de desenvolvimento, a skill precisa refletir isso no mesmo commit.
4. Rode `git diff --check` e a varredura de privacidade (`node /root/Ambiente/bin/varredura-privacidade.mjs --repo .`). O repositório é público: nunca grave segredo, token, IP, nome de usuário do Windows ou caminho com dado pessoal.
5. Commite e faça push da skill junto com as mudanças do app. Numa sessão que só atualizou a skill, ela também vai para o GitHub, seguindo a skill `github-markus`. Se não houve nenhum fato pertinente, não invente entrada.

Modelo de entrada do histórico:

```
### AAAA-MM-DD: título curto
- **Pedido:**
- **O que mudou:**
- **Decisões e porquês:**
- **Verificação:** comandos, resultado cru e código de saída
- **Pendências:**
- **Lições:**
```

## Leitura sob demanda

| Situação | Leia |
|---|---|
| Entender o produto, o código, os dados e as decisões | `referencias/codigo-e-decisoes.md` |
| Rodar testes, capturas, build de release, instalador e publicação | `referencias/ambiente-e-release.md` |
| Ver o que as sessões anteriores mudaram ou deixaram pendente | `historico-de-sessoes.md` |
| Mexer numa pasta de código | o `AGENTS.md` daquela pasta, que é o índice de funções e linhas |
| Alterar coleta, gráficos ou medir custo | `docs/desempenho.md` e `gt-core/src/politica.rs` |
| Alterar a página Desempenho | `docs/desempenho.md`, a seção 3 de `referencias/codigo-e-decisoes.md` e os arquivos `gt-app/ui/desempenho_*.slint` |
| Alterar textos, números ou tema | `gt-core/src/idioma/`, `gt-core/src/formatacao.rs`, `gt-app/src/tema.rs` e `gt-app/ui/tema.slint` |
| Entender o comportamento de referência do Windows | `docs/comportamento-original.md` |
| Preparar release | `referencias/ambiente-e-release.md` e a skill `github-markus` |

## Mapa essencial

- `gt-app`: interface Slint (`ui/*.slint`), ponto de entrada real em `src/main.rs` (o `src/lib.rs` é só um esqueleto), callbacks, modelos, estado, tema e bandeja. Nove páginas: 0 Processos, 1 Desempenho, 2 Temperaturas, 3 Histórico, 4 Inicialização, 5 Usuários, 6 Detalhes, 7 Serviços, 8 Configurações.
- `gt-platform`: leitura e ações do Windows por FFI direto (processos, PDH, ETW, sensores, SRUM, serviços, sessões, atualização, bandeja, elevação, integração com o `taskmgr.exe`).
- `gt-core`: tipos, cálculos, gráficos, formatação, catálogo de textos, configuração, política de coleta e atualização. Não pode depender de Windows nem de FFI.
- `gt-probe`: sondas de linha de comando para conferir leituras reais no Windows sem abrir a janela.
- `installer/taskmanager-temps.iss`: instalador Inno Setup em quatro idiomas. `docs/`: comportamento de referência, instalação e atualização, desempenho, sensores e revisão histórica. `tools/`: medições. `licenses/` e `THIRD_PARTY_NOTICES.md`: avisos de terceiros.
- No Windows, a versão de referência preservada em C# 0.8.1 está na tag `v0.8.1` e no ramo `legacy/csharp-0.8.1`. Não é a versão vigente.

## Regras que não se negociam

- Todo arquivo de código escrito à mão tem no máximo 400 linhas, inclusive Slint. Divida por responsabilidade antes de crescer. Testes numerosos vão para `*_testes.rs`, ligados por `#[path = "..."]`, para não inflar o arquivo de produção.
- Depois de funções entrarem, saírem ou mudarem de linha, regenere os índices `AGENTS.md` das pastas de código com `agents-index.mjs`; detalhes em `referencias/ambiente-e-release.md`.
- Texto visível, título, dica, diálogo e número formatado saem do catálogo em `gt-core/src/idioma/` e dos formatadores de `gt-core/src/formatacao.rs`, nos quatro idiomas. Nunca espalhe texto em português ou formatação fixa no Slint, salvo nome técnico que o Windows fornece. Nomes fornecidos pelo Windows e notas do GitHub permanecem no idioma em que estão.
- Configuração e diagnóstico continuam em `%LOCALAPPDATA%\GerenciadorTemperaturas` (`configuracoes.json` e `diagnostico.log`). O JSON precisa continuar compatível com instalações antigas: chaves em PascalCase, `#[serde(default)]`, tolerância a BOM e testes de ida e volta.
- Nada de telemetria nem envio de dados. A única rede é a consulta ao GitHub na abertura, ao pedir Verificar atualizações ou Notas de atualização, e o download do instalador só depois da confirmação. Não acrescente rastreamento, biblioteca de sensores de terceiros nem servidor.
- Coleta econômica: janela escondida, minimizada, pausada ou em Configurações não coleta nada; cada página visível coleta só o que mostra. Dados novos entram na amostra, no trabalhador e no temporizador que já existem, sem criar coleta paralela. A regra está em `gt-core/src/politica.rs` e explicada em `docs/desempenho.md`.
- Nada de inventar leitura: valor zero, negativo, não finito ou ausente só vira dado se o contador tiver devolvido aquilo de verdade. Lacuna quebra o gráfico, não vira zero. Composição só é desenhada quando fecha com o total. O que não foi lido aparece como traço ou ausência, com o motivo no diagnóstico quando couber.
- Acessibilidade faz parte do pronto: foco visível, nomes em botões de ícone, contraste nos temas claro, escuro e alto contraste, navegação por teclado. Há uma lacuna conhecida de `accessible-action-default` nos botões do app; não a trate como resolvida sem conferir.
- Verificação honesta: só afirme comportamento que foi observado na tela, na execução ou num teste. Teste unitário de uma função não prova que a tecla ou a tela funciona. Capture só cobre o idioma, o tema e a largura que foram vistos. O que faltou fica explicitamente como pendência. Mostre a saída crua e o código de saída.
- Todo código ou ajuste de comportamento pedido vai para o GitHub no fim, sem novo pedido. Trabalhe em `main`, salvo pedido contrário; não misture ramos antigos não integrados. Use a skill `github-markus` para credenciais e publicação e confira que o hash local bate com o remoto antes de declarar enviado.
- O repositório é público e a varredura de privacidade precisa sair com código 0 antes de publicar. Nunca inclua dados pessoais nos arquivos da skill, nas mensagens de commit, nas notas de release ou nos assets.

## Comunicação com o mantenedor

O mantenedor não programa. Fale em português do Brasil, com linguagem acessível, sem travessão longo nem curto, e explique o próximo passo de forma concreta. Em cada etapa relevante, diga em uma ou duas frases o que acabou de descobrir ou concluir e o que vem depois. Evite despejar jargão sem explicar. Nos relatórios finais, separe o que foi verificado por teste, o que foi visto na tela e o que ficou pendente.

Se a sessão tiver uma linha do tempo do DSH, atualize-a a cada etapa concluída, não só no início ou no fim. O mantenedor cobrou isso durante a 0.22.0.

## Fluxo padrão de uma mudança

1. Leia esta skill, a referência da área, o `AGENTS.md` da pasta e os documentos ligados ao assunto. Confira `git status` e `git branch --show-current`.
2. Faça a mudança no lugar certo da arquitetura: cálculo puro em `gt-core`, acesso ao Windows em `gt-platform`, interface e ligação em `gt-app`. Reaproveite funções e padrões existentes.
3. Escreva ou ajuste testes junto da mudança. Se o comportamento depende do Windows, confirme por sonda e, se for visual, por captura.
4. Atualize textos nos quatro idiomas, configuração compatível, documentação (`README.md`, `docs/...`) e índices `AGENTS.md` quando for o caso.
5. Rode a verificação no Windows, confira o resultado e registre a evidência. Em mudança de coleta, meça CPU e memória antes e depois, no mesmo protocolo.
6. Atualize esta skill e o histórico de sessão, rode os checks de repositório e publique.
7. Se a mudança for uma nova versão, siga o checklist de versão e release de `referencias/ambiente-e-release.md`; não publique artefato antigo nem tag fora do commit final.

## Armadilhas que mais custam tempo

- O auxiliar de testes do Windows sincroniza só as pastas Rust e os arquivos Cargo. Ele não copia `installer/`, `README.md`, `docs/` nem o `AGENTS.md` da raiz. Antes de gerar o instalador, sincronize esses arquivos à parte e confira o hash do que chegou.
- O `.iss` e o arquivo de idioma chinês precisam de BOM UTF-8. Ferramentas de patch podem remover o BOM sem avisar; verifique os primeiros bytes antes de compilar.
- A build de desenvolvimento não embute PawnIO, HAWK, ícone nem versão do executável. Ela mostra avisos e o `FileVersion` fica vazio; isso não é falha. Release de verdade usa as três variáveis de build e os arquivos oficiais com os hashes certos.
- Automação de janela pelo SSH direto costuma não encontrar a janela ou não minimizar. Use o auxiliar de tela do vigia para capturas, cliques e rolagem; detalhes e variáveis em `referencias/ambiente-e-release.md`.
- A página Desempenho tem capturas e seleção por clique, setas e variável de diagnóstico. Não confunda teste unitário da função de ciclo com a tecla funcionando na janela.
- Números de testes mudam a cada sessão. Conte de novo no log final; não copie contagem antiga para o relatório. Em 0.22.0 foram 420 testes no total.
- Existem ramos antigos e não integrados (`feat/...`, `modulos-opt-out`). Não os misture à `main` sem o mantenedor pedir. O plano local em `.superpowers/` é estado de trabalho descartável, não fonte da verdade.
- Não use `pkill -f`; mate só pelo PID exato. Não baixe arquivo do Windows por `scp`; ele já truncou saída com código 0.

## Referências desta skill

- [Código e decisões](referencias/codigo-e-decisoes.md)
- [Ambiente, verificação e publicação](referencias/ambiente-e-release.md)
- [Histórico de sessões](historico-de-sessoes.md)
