# Configurações legíveis no tema escuro Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deixar todos os textos e controles da tela Configurações legíveis e coerentes no tema escuro, sem quebrar o claro.

**Architecture:** Chaves de cor novas nos dois temas (DynamicResource), dicionário único `Controles.xaml` com modelos próprios de ComboBox, CheckBox e botões, e redesenho dos cartões da tela usando esses estilos. Um teste de contraste/paridade protege os temas.

**Tech Stack:** WPF (.NET 10, net10.0-windows), XAML, temas Dark/Light por ResourceDictionary mesclado.

## Global Constraints

- Nenhuma opção muda de nome, comportamento ou forma de salvar (`MainWindow.Config.cs` intocado).
- Todos os pincéis novos usam `DynamicResource` e existem com as mesmas chaves nos dois temas.
- Estilos novos são por chave, nunca implícitos, para não afetar diálogos.
- Versão final 0.7.2 no csproj e no instalador.

## Arquivos

- Modificar: `src/GerenciadorTemperaturas/Themes/Dark.xaml`, `Light.xaml`
- Criar: `src/GerenciadorTemperaturas/Themes/Controles.xaml`
- Modificar: `src/GerenciadorTemperaturas/App.xaml` (mesclar Controles.xaml como 2º dicionário)
- Modificar: `src/GerenciadorTemperaturas/MainWindow.xaml` (remover ComboTema/ScrollDiscreto antigos; redesenhar seção Configurações linhas 1616-1701)
- Criar: `tests/GerenciadorTemperaturas.Testes/TemaTestes.cs`; chamar em `Program.cs`

## Cores novas (mesmas chaves nos dois temas)

| Chave | Escuro | Claro |
|---|---|---|
| CardBorderColor | #3A3A3A | #DEDEDE |
| ControlBgColor | #2B2B2B | #FFFFFF |
| ControlBorderColor | #757575 | #8A8A8A |
| ControlHoverColor | #353535 | #F0F0F0 |
| ControlPressedColor | #3F3F3F | #E4E4E4 |
| ControlSelectedColor | #3A3A3A | #E6E6E6 |
| AccentTextColor | #000000 | #FFFFFF |
| ScrollThumbColor | #6E6E6E | #8A8A8A |
| PrimaryHoverColor | #66CDFF | #005A9E |
| PrimaryPressedColor | #33B5F8 | #004E87 |

Pincel = nome sem sufixo Color.

## Tarefas

1. Teste vermelho `TemaTestes` (paridade de chaves + contraste WCAG >=4,5 texto, >=3,0 bordas) rodando no Windows.
2. Cores novas nos temas + Controles.xaml (CartaoConfiguracao, TituloSecao, TituloOpcao, DescricaoOpcao, ComboTema+item, CheckBoxTema, BotaoSecundario, BotaoPrimario, ScrollDiscreto movido) + App.xaml.
3. Redeseno da seção Configurações (estilos, quebra de linha, ScrollViewer com ScrollDiscreto, AutomationProperties.Name, nomes de controle preservados.
4. Build/testes/publish/instalador 0.7.2 no Windows via ponte (espelho novo gt-src-v115), captura UIA/CopyFromScreen antes/depois, troca de tema ao vivo, restaura configuracoes.json.
5. Substituir app instalado com hash conferido; merge para main; push com paridade de hash local/remoto; release v0.7.2 com setup+portatil e hashes conferidos.
