# Gerenciador de Tarefas com Temperaturas

Aplicativo Windows de tarefas e temperaturas do hardware, em Rust com Slint. A versão é o campo `version` de `gt-app/Cargo.toml` (0.12.0).

## Layout

- `gt-app`: interface Slint (janela, nove páginas, diálogos, menus, bandeja).
- `gt-platform`: leitura e ações do Windows via FFI direto (processos, desempenho, sensores, inicialização, sessões, serviços, SRUM, atualizador, bandeja).
- `gt-core`: modelos e cálculos puros, catálogo de textos e formatação nos quatro idiomas, configuração JSON compatível com a versão C#.
- `gt-probe`: sondas de conferência em tempo real, fora da interface.
- `installer`: roteiro Inno Setup. O AppId é fixo nos dois lados (`installer/taskmanager-temps.iss` e `APP_ID_INSTALADOR` em `gt-core/src/atualizacao.rs`) para a atualização substituir a instalação C# 0.8.1.
- `docs`: comportamento original, instalação e atualização, desempenho, sensores e revisão histórica.

A versão C# 0.8.1 ficou preservada na tag `v0.8.1` e no ramo `legacy/csharp-0.8.1`.

## Compilar e testar

No Windows, na raiz do repositório:

```
cargo build --release -p gt-app
cargo test --release --workspace
```

Build de release de verdade embute o instalador do PawnIO, o driver HAWK e os recursos do Windows (manifesto de administrador, DPI por monitor, ícone e versão do executável) com `GT_PAWNIO_SETUP_EXE` (caminho do `PawnIO_setup.exe` oficial 2.2.0), `GT_HAWK_SYS_FILE` (caminho do `HAWK.sys` oficial 1.0.1) e `GT_EMBUTIR_RECURSOS=1`; sem elas, a build de desenvolvimento sai sem esses recursos. Detalhes em `docs/instalacao-atualizacao.md`.

## Regras do projeto

- Todo arquivo de código-fonte escrito à mão tem no máximo 400 linhas; ao passar disso, dividir por responsabilidade antes de acrescentar código.
- Textos e números da interface seguem o idioma ativo pelo catálogo em `gt-core/src/idioma/` e pelos formatadores de `gt-core/src/formatacao.rs`; a configuração continua em `%LOCALAPPDATA%\GerenciadorTemperaturas\configuracoes.json` e o diagnóstico em `diagnostico.log` na mesma pasta.
- Cada pasta com código tem um `AGENTS.md` de índice gerado pelo script `agents-index.mjs` da skill coding-standards; regenerar na mesma mudança quando funções entrarem, saírem ou mudarem de linha.
- Ao afirmar que algo funciona, repetir a verificação mais direta e mostrar a saída crua com o código de saída; o que não foi observado fica marcado como pendente.

<!-- folder-indexes:begin -->
## Folder indexes

- [gt-app/AGENTS.md](gt-app/AGENTS.md)
- [gt-app/src/AGENTS.md](gt-app/src/AGENTS.md)
- [gt-core/src/AGENTS.md](gt-core/src/AGENTS.md)
- [gt-core/src/idioma/AGENTS.md](gt-core/src/idioma/AGENTS.md)
- [gt-platform/src/AGENTS.md](gt-platform/src/AGENTS.md)
- [gt-platform/src/hawk/AGENTS.md](gt-platform/src/hawk/AGENTS.md)
- [gt-probe/src/AGENTS.md](gt-probe/src/AGENTS.md)
<!-- folder-indexes:end -->
