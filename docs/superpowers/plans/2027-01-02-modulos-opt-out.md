# Modularização com opt-out: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (inline, chosen because the prompt already specifies the design in full) or superpowers:subagent-driven-development. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Cada página, ação, coleta, sensor, bandeja, menu e comportamento automático do Gerenciador de Tarefas com Temperaturas ganha interruptor próprio, com valor cru preservado sob pai desligado, efeito imediato e economia real de coleta ao desligar.

**Architecture:** Espelha o dsh-android-app: tabela única `ModuloId` em gt-core (chave estável, padrão, pai), estado efetivo recursivo, retrato `Copy` em memória recalculado só na mudança de configuração, catálogo de tela separado (`modulos_catalogo.rs`) que gera a página Configurações, campo `Modulos` em `Configuracao` sem tocar campos existentes, `politica::para` recebendo o retrato.

**Tech Stack:** Rust + Slint, serde JSON, testes `*_testes.rs`, build/teste no Windows via `taskmanager-rust-test.mjs`.

**Spec:** o prompt da tarefa (seções 1 a 11); base medida em `docs/desempenho.md`, seção "Base da modularização com opt-out (02/01/2027)".

## Global Constraints

- Arquivo escrito à mão com no máximo 400 linhas; dividir antes de acrescentar em arquivo perto do teto (`main.rs` 397, `servicos.rs` 398, `atualizador_testes.rs` 400).
- Textos de interface só pelo catálogo `gt-core/src/idioma/`, quatro idiomas (pt-BR, en, es, zh-CN), sem vazio nem marcador diferente; teste `catalogo_completo` é veto.
- Configuração continua em `%LOCALAPPDATA%\GerenciadorTemperaturas\configuracoes.json`; nomes de campo atuais preservados; só acrescentar campos novos; leitura tolerante a BOM e campo ausente; escrita atômica existente.
- Índices internos de página 0 a 8 estáveis; visibilidade é camada sobre o índice.
- PawnIO/HAWK e recursos do Windows embutidos na release continuam; módulo só deixa de usar em tempo de execução.
- AppId do instalador fixo e igual; não mudar `installer/`.
- `gt-probe` continua binário separado, fora do executável.
- Cada pasta com código tem `AGENTS.md` de índice gerado; regenerar na mesma mudança.
- Desempenho: retrato `Copy` calculado na abertura e só recalculado quando a configuração muda; tick de 100 ms e ciclo de coleta só leem `bool` copiado; proibido reler JSON, registro, driver ou mapa por nome no ciclo. Nenhuma mediana pode regredir mais de 10% contra a base em `docs/desempenho.md`.
- Pelo menos um entre Processos e Detalhes sempre efetivo; validação pura em gt-core testada.

## Review Focus

- JSON antigo ou editado à mão com chave desconhecida ou valor não booleano em `Modulos`: ignorar a chave, nunca derrubar o programa.
- Página atual desligada em Configurações: cair para a primeira página efetiva na ordem de fallback, sem reescrever `PaginaInicial` salva.
- Filho com pai desligado: tela mostra valor cru desabilitado; religar o pai restaura a escolha anterior sem refazer.
- Consumidor cruzado de sensor (dica da bandeja, alerta, gráficos de Desempenho) com a fonte desligada por outra página: manda o módulo da fonte; consumidor usa a última leitura sem acordar a fonte.
- Tudo desligável desligado (sobra Configurações): abre em Configurações, sem trabalhadores acordados, sem bandeja, sem erro de índice.

---

### Task 1 (Fase 1): Núcleo puro em gt-core

**Files:**
- Create: `gt-core/src/modulos.rs`, `gt-core/src/modulos_testes.rs`
- Modify: `gt-core/src/lib.rs`, `gt-core/src/configuracao.rs` (campo `Modulos`), `gt-core/src/configuracao_testes.rs` se preciso

**Interfaces:**
- Produces: `ModuloId` (variantes na ordem de leitura, `chave()`, `padrao()`, `pai()`, `TODOS`), estado efetivo puro a partir do mapa cru, retrato `ModulosEfetivos` (`Copy`, `ligado(id)` por índice sem alocação), validação do núcleo duplo (Processos/Detalhes), `Configuracao.modulos: BTreeMap<String, bool>` JSON `"Modulos"`.

- [ ] Step 1: testes puros falhando (efetivo com pai desligado preserva cru; desconhecida/não booleana ignorada; ambos Processos+Detalhes desligados inválido)
- [ ] Step 2: rodar e ver falhar no Windows (`--core`)
- [ ] Step 3: implementar mínimo
- [ ] Step 4: rodar testes verdes
- [ ] Step 5: regenerar índice `gt-core/src/AGENTS.md`; commit

### Task 2 (Fase 2): Coleta pelo retrato

**Files:**
- Modify: `gt-core/src/politica.rs` (`para` recebe retrato), `gt-app/src/precarga.rs`, `gt-app/src/paginas.rs`, `gt-app/src/estado_paginas_novo.rs`, pontos de sensor/bandeja mapeados na Fase 0

**Interfaces:**
- Consumes: `ModulosEfetivos` da Task 1.
- Produces: `politica::para(pagina, visivel, pausado, modulos)`; página ou grupo desligado devolve política vazia; pré-carga pula passo desligado; `PausarRede` equivalente para SRUM/serviços/sensores por grupo.

- [ ] Step 1: testes de política falhando
- [ ] Step 2: ver falhar
- [ ] Step 3: implementar
- [ ] Step 4: suíte verde + medição sem regressão (configuração de fábrica)
- [ ] Step 5: commit

### Task 3 (Fase 3): Casca no app

**Files:**
- Create: `gt-app/src/modulos_ui.rs`
- Modify: `gt-app/src/main.rs` (dividir se passar de 400), `gt-app/src/callbacks_atualizacao.rs` (`salvar_config` recalcula retrato), `gt-app/src/idioma_app.rs`, `gt-app/src/estado_paginas_novo.rs`, `gt-app/ui/navegacao.slint`, `gt-app/ui/main.slint`, `gt-app/ui/dados.slint`

**Interfaces:**
- Consumes: retrato da Task 1.
- Produces: estado guarda retrato; recomputo só nos pontos de `salvar_config`; propriedades `mostrar-pagina-*`; página desligada não instanciada (`if`); bandeja não criada se desligada; redireciona página atual desligada; chama `reiniciar_prazos` ao trocar módulo.

- [ ] Step 1: testes de modelo falhando onde aplicável
- [ ] Step 2: ver falhar
- [ ] Step 3: implementar
- [ ] Step 4: testes verdes; conferir tela no Windows
- [ ] Step 5: commit

### Task 4 (Fase 4): Tela gerada pelo catálogo

**Files:**
- Create: `gt-core/src/modulos_catalogo.rs` (dividir por seção se perto de 400)
- Modify: `gt-core/src/idioma/config.rs`, `gt-app/ui/pagina_configuracoes.slint`, `gt-app/ui/dados.slint`

**Interfaces:**
- Consumes: `ModuloId`, `Configuracao`.
- Produces: `Secao`, `Linha` (tipos `Modulo`, `Preferencia`, `Escolha`, `Acao`); modelo Slint montado só na abertura da página ou na mudança; título e resumo de cada linha nos quatro idiomas; aplicação imediata.

- [ ] Step 1: teste de completude do catálogo falhando sem os textos
- [ ] Step 2: ver falhar
- [ ] Step 3: implementar catálogo + textos + tela
- [ ] Step 4: testes verdes; conferir na tela cada interruptor, filho desabilitado e tudo desligado
- [ ] Step 5: commit

### Task 5 (Fase 5): Perfis de módulos

**Files:**
- Modify: `gt-core/src/configuracao.rs` (campo `PerfisModulos`), `gt-core/src/modulos_catalogo.rs`, `gt-app/src/modulos_ui.rs`, `gt-core/src/idioma/config.rs`

**Interfaces:**
- Produces: perfil = nome (1 a 30 caracteres, sem repetir, máximo 20, conjunto idêntico a outro recusado) + mapa cru; aplicar grava só chaves presentes; perfil Padrão de fábrica; `RestaurarPadroesModulos` limpa só o mapa `Modulos`.

- [ ] Step 1: testes puros falhando
- [ ] Step 2: ver falhar
- [ ] Step 3: implementar
- [ ] Step 4: testes verdes; conferir entrada/saída de perfil na tela
- [ ] Step 5: commit

### Task 6 (Fase 6): Fechamento

**Files:**
- Modify: `docs/desempenho.md`, índices `AGENTS.md` gerados

- [ ] Step 1: repetir medição da seção 4.4 do prompt com o mesmo método da base; tabela antes/depois
- [ ] Step 2: build release no Windows com recursos embutidos oficiais, só para conferir o executável
- [ ] Step 3: varredura de privacidade; commit por fase já feito; push e conferência de hash local x remoto
- [ ] Step 4: relatório final módulo a módulo, desempenho, pendências e hash
