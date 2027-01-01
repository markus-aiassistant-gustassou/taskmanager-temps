# gt-app

<!-- agents-index:begin -->
## Index

### `build.rs`

| Function | Lines | Parameters | Description |
| --- | --- | --- | --- |
| `encontrar_rc` | 44-69 | none | Encontra o rc.exe do Windows SDK ou do PATH, quando existe. |
| `hash_hex` | 72-81 | `caminho: &Path` | SHA-256 de um arquivo em hexadecimal maiusculo. |
| `embutir_recursos` | 84-133 | `saida: &Path, obrigatorio: bool` | Gera o .rc de versao e icone e compila os recursos do Windows para o executavel. |
| `embutir_arquivo` | 139-180 | `variavel: &str, obrigatorio: bool, hash_esperado: &str` | Monta a expressao Rust que embute o arquivo indicado pela variavel. |
| `main` | 183-204 | none | Compila a interface, gera os arquivos embutidos e os recursos do Windows. |
<!-- agents-index:end -->

<!-- folder-indexes:begin -->
## Folder indexes

- [gt-app/src/AGENTS.md](src/AGENTS.md)
<!-- folder-indexes:end -->
