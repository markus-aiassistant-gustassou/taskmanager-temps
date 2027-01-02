# Ambiente, verificação e publicação

Receitas que não estão no código do app. Este ambiente tem uma estação Linux, onde fica o repositório de trabalho, e o Windows, onde o app é compilado, testado, capturado e instalado.

## 1. Onde o código roda e como sincronizar

- O repositório local fica em `/root/taskmanager-temps`. O Windows tem uma cópia de trabalho separada, usada para compilar e testar. Não presuma que editou o Windows: a cópia só muda quando algum helper ou script copia os arquivos.
- Auxiliares em `/root/Ambiente/bin` (fora do Git; não vão para o repositório):
  - `node /root/Ambiente/bin/taskmanager-rust-test.mjs`: empacota e envia o workspace, espelha os quatro crates e os dois arquivos Cargo para o Windows, compila em release e roda a suíte. Opções: `--somente-compilar`, `--core`, `--plataforma`, `--desempenho`, `--processos`, `--sonda`, `--limpar`, `--ajuda`. Usa uma trava; não rode duas execuções ao mesmo tempo.
  - O `taskmanager-win-test.mjs` que aparece em instruções antigas do workspace é o auxiliar do app C# (usa `MainWindow.xaml` e `dotnet build`). Para o Rust, use `taskmanager-rust-test.mjs`.
  - `win-ssh <script.ps1> [timeout]`: executa PowerShell no Windows por SSH e devolve a saída ao vivo. Bom para comandos e arquivos.
  - `win-exec <script.ps1> [timeout] [--tela]`: envia o script pela pasta compartilhada e espera o vigia. `--tela` marca o teste como exclusivo. Use este para janela, captura, clique, tela e qualquer coisa que dependa da área de trabalho.
- O helper de testes espelha **somente** `gt-core`, `gt-platform`, `gt-app`, `gt-probe`, `Cargo.toml` e `Cargo.lock`. Ele preserva o `target` do Windows, mas não copia `installer/`, `README.md`, `docs/`, o `AGENTS.md` da raiz, `tools/`, `licenses/`, `THIRD_PARTY_NOTICES.md`, `.dsh/` nem arquivos novos da raiz. Antes de rodar a suíte de versão ou um build de release, sincronize à parte tudo o que o teste de versão e o instalador usam (`installer/`, `licenses/`, `THIRD_PARTY_NOTICES.md`, `README.md`, `docs/` e `AGENTS.md` da raiz) e confira o hash do que chegou. Sem os arquivos de versão atualizados no Windows, o teste de versão compara com o conteúdo antigo ou falha.
- Para sincronizar arquivos fora do helper, copie para a pasta compartilhada da ponte (no Linux, `/root/Ambiente/entregas`; no Windows, `%USERPROFILE%\DSH`) e rode um script no Windows que copie de lá para a cópia de trabalho, conferindo SHA-256 dos dois lados. Caminho da cópia de trabalho: `%USERPROFILE%\taskmanager-rust-trabalho\repo`.
- O helper completo demora cerca de 5 a 6 minutos (o build frio leva perto de 3 minutos). Avise o mantenedor antes de rodar. Salve a saída em log e confira o código de saída e as linhas finais; não olhe só o build.

### Checagens de repositório

- Índices `AGENTS.md`: `node /root/.dsh/skills/coding-standards/scripts/agents-index.mjs <pasta> --write` e `--check` nas pastas de código (`gt-app/src`, `gt-core/src`, `gt-platform/src`, `gt-probe/src`). Regenere quando funções entrarem, saírem ou mudarem de linha; confira descrições faltantes nos avisos.
- Limite de 400 linhas:

```bash
find gt-app gt-core gt-platform gt-probe \( -name '*.rs' -o -name '*.slint' \) -print0 | xargs -0 wc -l | awk '$1 > 400 && $2 != "total" {print}'
```

- `git diff --check` antes de commitar. Confira o BOM do `.iss` e do `.isl` chinês com Python; `apply_patch` remove o BOM do `.iss` silenciosamente e o Inno Setup precisa dele.
- Antes de publicar: `node /root/Ambiente/bin/varredura-privacidade.mjs --repo .` precisa sair com código 0 e zero achados. O repositório é público.
- Variáveis de ambiente para git/gh: toda shell nova perde os exports. Use o cabeçalho da skill `github-markus` na mesma chamada antes de qualquer comando `git` ou `gh`. Sem isso, aparecem falhas de host key ou conta.

## 2. Testes, sondas e medição

### Suíte no Windows

- Comando direto no Windows, na raiz da cópia de trabalho: `cargo build --release -p gt-app` e `cargo test --release --workspace`.
- Pelo helper: `node /root/Ambiente/bin/taskmanager-rust-test.mjs`. Guarde a saída; procure as linhas `test result: ok. N passed`, `BUILD_EXIT=0`, `TEST_EXIT=0`, `FIM exit=0`.
- A build de desenvolvimento mostra avisos `GT_PAWNIO_SETUP_EXE nao definido` e `GT_HAWK_SYS_FILE nao definido`; isso é esperado fora da release. Não confunda com falha de teste.
- Em 0.22.0 a suíte passou com 111 testes em `gt-core`, 110 em `gt-app`, 193 em `gt-platform`, 5 em `gt-platform/tests/desempenho.rs` e 1 em `gt-core/tests/versao_projeto.rs`, total 420. Contagens mudam a cada mudança; conte no log final.
- `gt-platform` tem testes que leem Windows e hardware de verdade. Rode sempre no Windows; alguns números variam com a máquina.
- O teste `versao_e_appid_consistentes` lê `gt-app/Cargo.toml`, `Cargo.lock`, `installer/taskmanager-temps.iss`, `AGENTS.md`, `README.md`, `docs/instalacao-atualizacao.md`, `docs/sensores.md` e `docs/revisao-codigo.md`. Atualize todos no bump.

### Sondas de leitura real

No Windows, sem interface, use o `gt-probe`:

```
cargo run --release -p gt-probe -- tempos
cargo run --release -p gt-probe -- desempenho
cargo run --release -p gt-probe -- processos
cargo run --release -p gt-probe -- paginas
cargo run --release -p gt-probe -- historico
cargo run --release -p gt-probe -- sensores
cargo run --release -p gt-probe -- atualizacao
cargo run --release -p gt-probe -- bandeja
```

Sem argumento, roda a sonda de sensores. Elas não abrem janela e são a forma mais direta de confirmar o que o Windows está devolvendo. O helper tem atalhos `--desempenho`, `--processos` e `--sonda` (este último roda a sonda sem argumento depois da suíte).

### Medição de CPU e memória

- Ferramenta pronta no Windows: `powershell -File tools\medir-cpu.ps1` com o app aberto; mede por 10 s a CPU de um núcleo (100% = um núcleo inteiro), o percentual da máquina, threads, identificadores, memória de trabalho e resposta da janela. `tools/medir-abertura.ps1` mede tempo até a janela, CPU aos 2,5 s e as marcas internas quando `GT_DIAGNOSTICO_TEMPO` está definido.
- Protocolo usado em `docs/desempenho.md`: janela visível de 1100x700, página inicial escolhida, configuração isolada, atualização normal (1 s), 15 s de acomodação e três janelas de 10 s, valendo a mediana. Compare sempre o antes e o depois no mesmo protocolo e na mesma máquina; registre o protocolo, os números e o que não foi observado em `docs/desempenho.md`.
- Na 0.22.0, página Desempenho visível: mediana de 0,94% de um núcleo (0,94 / 0,94 / 0,62), 53,5 MB de trabalho e 27,3 MB privada; a 0.21.1 tinha 1,72%, 54,7 MB e 26,2 MB. A tentativa de medir a janela minimizada não encontrou a janela pelo SSH e não foi usada; a tentativa posterior com outro helper também não encontrou a janela. Não invente número de minimizada. A comparação lado a lado com o Gerenciador do Windows não foi observada em 0.22.0 (as tentativas de abrir/capturar o `taskmgr` falharam).
- A abertura e as leituras podem ser acompanhadas com `GT_DIAGNOSTICO_TEMPO=1` (marcas em stderr: `janela_criada`, `janela_mostrada`, `pedido_inicial`, `primeiro_conteudo`, `primeira_rapida_aplicada`, `complemento_aplicado`) e com `GT_CAPTURA`. Use a sonda `tempos` para custo por coletor antes de propor otimização.

### O que a suíte não prova

Teste unitário de uma função pura não prova que a tecla, o clique, o layout ou o fluxo ligado à janela funcionam. Exemplo da 0.22.0: a função de ciclo das setas foi testada, mas o atalho na janela não foi observado; a resposta final afirmou que funcionava e o mantenedor corrigiu. Diga isso como pendente até ver a tela mudar.

## 3. Capturas e automação de janela

- Variáveis de diagnóstico do app:
  - `GT_CAPTURA=<caminho.ppm>`: tira um retrato interno da janela e fecha o app depois do tempo de `GT_CAPTURA_MS` (padrão 1500 ms). É a forma segura com a área de trabalho bloqueada.
  - `GT_PAGINA_TESTE=<0..8>`: abre a página pelo índice; `1` é Desempenho.
  - `GT_BARRA_ABERTA=1`: mantém a barra lateral aberta em janela estreita.
  - `GT_DESEMPENHO_RECURSO=<indice>`: escolhe o recurso da página Desempenho pela ordem (CPU, memória, discos, redes, GPU); só tem efeito quando `GT_CAPTURA` está definido.
  - `GT_TROCAR_IDIOMA=<tag>`: troca o idioma depois de abrir, para conferir a troca em tempo real.
  - `GT_ABRIR_NOTAS=1`: abre a janela de notas de atualização; `GT_ATUALIZACAO_SIMULADA=<versão>` simula versão nova.
- Para cada captura, use um `LOCALAPPDATA` isolado com `GerenciadorTemperaturas\configuracoes.json` completo. Ajuste `Tema`, `Idioma`, `PaginaInicial`, `JanelaLargura`, `JanelaAltura` e o resto conforme `Configuracao`; assim a configuração real do mantenedor não é tocada. Inicie o executável, espere terminar (em geral use até 14 s), confira se o PPM existe e converta para PNG com Python/PIL antes de abrir com a ferramenta de imagem.
- Captura só pelo app não exercita clique nem rolagem. Para clique e roda do mouse, rode um script com `win-exec ... --tela`, ache a janela do processo com `EnumWindows`/`GetWindowThreadProcessId`/`IsWindowVisible`/`GetWindowTextW` (o título é localizado; em português é “Gerenciador de Tarefas com Temperaturas”), e envie `PostMessageW`: `WM_LBUTTONDOWN` e `WM_LBUTTONUP` em coordenadas de cliente para clique; para roda, `WM_MOUSEWHEEL` com coordenadas de tela obtidas por `ClientToScreen`. Espere alguns segundos antes de interagir e não use `SendKeys` nem `CopyFromScreen` em área de trabalho bloqueada.
- `win-ssh` não acha a janela nem minimiza de forma confiável. Use `win-exec --tela` para tudo que depende da janela. Encerre o app pelo PID exato; nunca use `pkill -f`.
- O título da janela é traduzido; para capturas em inglês, espanhol ou chinês, não procure o título em português. Ache o processo e a janela visível dele.
- Só descreva como observado o que você realmente olhou. Em 0.22.0 foram vistas capturas em português, inglês, espanhol e chinês (principalmente tema escuro), uma clara e algumas larguras, incluindo a estreita; não foram todas as combinações de idioma, tema e largura. A resposta final chegou a dizer que todas as combinações estavam sem corte, e o mantenedor corrigiu. Quando afirmar cobertura, liste as combinações efetivamente conferidas e deixe o resto como pendente.

## 4. Versão, build de release e instalador

### Checklist de bump de versão

1. Atualize `gt-app/Cargo.toml` e o bloco `gt-app` em `Cargo.lock`. As versões dos outros crates continuam 2.0.0.
2. Atualize `gt-core/tests/versao_projeto.rs`, `installer/taskmanager-temps.iss`, `AGENTS.md`, `README.md`, `docs/instalacao-atualizacao.md`, `docs/sensores.md` e `docs/revisao-codigo.md` nos pontos que o teste confere.
3. Atualize a documentação do comportamento novo: `README.md`, `docs/...` (inclua uma seção da versão em `docs/desempenho.md` se houve coleta ou interface medida) e os índices `AGENTS.md` das pastas de código alteradas.
4. Regere os índices, rode o teste de versão e a suíte completa no Windows.
5. Atualize esta skill: versão de referência, estado, decisões novas e histórico de sessão.

### Build de release no Windows

Pré-requisitos: Rust 1.85 ou mais novo, Windows SDK com `rc.exe` e Inno Setup (`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe`). O build normal do helper é de desenvolvimento; para a release de verdade rode com os três itens abaixo.

Arquivos oficiais e hashes (sha256):

- PawnIO 2.2.0: `1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032`. Em 0.22.0, o instalador usado estava em `tools/PawnIO_setup.exe` na cópia Linux (arquivo local ignorado) e em `%USERPROFILE%\DSH-arquivo\2026-12-30\gt-src-v120\tools\PawnIO_setup.exe` no Windows. Se faltar, baixe do release oficial 2.2.0 e confira o hash.
- HAWK 1.0.1: `52bbb0da719ca46d84d51b0c387b5fe71f3547f1c2482c408bd8f083142a77d0`. Em 0.22.0 foi usado `%USERPROFILE%\taskmanager-captura-desempenho\hawk-embutido\HAWK.sys`. É o `HAWK/HAWK.sys` do pacote oficial `BlackSharp.Driver-x64-microsoft.7z`. Não copie o driver para o repositório.
- Inno Setup 6: `ISCC.exe`; o `.iss` tem o AppId fixo e os quatro idiomas.

No Windows, na raiz da cópia de trabalho (com `installer/`, `licenses/` e `THIRD_PARTY_NOTICES.md` sincronizados à parte):

```powershell
$env:GT_PAWNIO_SETUP_EXE = 'C:\caminho\PawnIO_setup.exe'
$env:GT_HAWK_SYS_FILE = 'C:\caminho\HAWK.sys'
$env:GT_EMBUTIR_RECURSOS = '1'
cargo build --release -p gt-app
```

O `build.rs` confere os hashes e gera o `.rc` com ícone, versão e manifesto (`asInvoker` e `PerMonitorV2`). Sem as variáveis, a build sai sem esses recursos e sem versão no executável; não publique essa build. Depois:

```powershell
$versao = '0.23.0'  # troque pela versão do momento
New-Item -ItemType Directory -Force -Path 'installer\app' | Out-Null
Copy-Item 'target\release\gt-app.exe' 'installer\app\taskmanager-temps.exe' -Force
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" "/DMyAppVersion=$versao" 'installer\taskmanager-temps.iss'
```

A saída é `installer\dist\taskmanager-temps-setup.exe`. Confira:

- `(Get-Item ...\gt-app.exe).VersionInfo`: em 0.22.0 o exe de release tinha `FileVersion=0.22.0.0` e `ProductVersion=0.22.0.0`. A build de desenvolvimento mostra versão vazia; isso denuncia build sem recursos.
- `(Get-Item ...\taskmanager-temps-setup.exe).VersionInfo`: em 0.22.0 o instalador tinha `ProductVersion=0.22.0` e `FileVersion` vazio; não estranhe esse campo vazio.
- O `.iss` e o `.isl` chinês estão em UTF-8 com BOM. Se editar com ferramenta que remove BOM, restaure antes do `ISCC`.
- Cuidado com checagem antiga que procurava a string `requireAdministrator` no exe como prova de manifesto: o manifesto real do app é `asInvoker`; essa string pode aparecer nos bytes embutidos do PawnIO. Não use isso como prova. O que o build realmente garante está em `gt-app/build.rs`.
- Não publique artefato de build anterior a mudança de código. Se houver pasta de release antiga, confira o caminho real antes de removê-la e gere de novo.
- Em 0.22.0, a pasta de entrega dos dois executáveis e do zip de licenças era `%USERPROFILE%\DSH\release-0.22.0` no Windows, espelhada em `/root/Ambiente/entregas/release-0.22.0` no Linux. Use o mesmo padrão na próxima versão e confira os hashes dos dois lados.

### Zip de licenças

A release tem `taskmanager-temps-licencas.zip` com cinco arquivos, nesta ordem, a partir da raiz do repositório: `THIRD_PARTY_NOTICES.md`, `licenses/MPL-2.0.txt`, `licenses/GPL-2.0.txt`, `licenses/LGPL-2.1.txt` e `licenses/PawnIO-NOTICE.txt`. Em 0.22.0 o zip tinha 24.474 bytes e SHA-256 `4bc6085a4ae216f81100747b0ce5220d04ade04ed0121d1020c5995f7fd2346f`. Há um jeito reproduzível com Python:

```python
from pathlib import Path
import zipfile
repo = Path('/root/taskmanager-temps')
versao = '0.23.0'  # troque pela versão do momento
out = Path('/root/Ambiente/entregas') / f'release-{versao}' / 'taskmanager-temps-licencas.zip'
itens = [
    ('THIRD_PARTY_NOTICES.md', repo / 'THIRD_PARTY_NOTICES.md'),
    ('licenses/MPL-2.0.txt', repo / 'licenses/MPL-2.0.txt'),
    ('licenses/GPL-2.0.txt', repo / 'licenses/GPL-2.0.txt'),
    ('licenses/LGPL-2.1.txt', repo / 'licenses/LGPL-2.1.txt'),
    ('licenses/PawnIO-NOTICE.txt', repo / 'licenses/PawnIO-NOTICE.txt'),
]
with zipfile.ZipFile(out, 'w', compression=zipfile.ZIP_DEFLATED) as z:
    for nome, caminho in itens:
        z.write(caminho, nome)
```

Ajuste a pasta de destino para a versão atual. O zip não é versionado; só vai como asset da release.

## 5. Commit, tag e release no GitHub

- O repositório é público: `markus-aiassistant-gustassou/taskmanager-temps`, conta `markus-aiassistant-gustassou`. Leia a skill `github-markus` para credenciais, exports de ambiente e verificação de envio. Nunca copie token, chave ou configuração de acesso para a skill, para o repositório ou para as notas.
- Trabalhe em `main`. Há ramos antigos e não integrados (`feat/...`, `modulos-opt-out`); não os misture sem pedido. O fluxo das versões recentes é commit direto em `main`, tag anotada `vX.Y.Z` e release publicada. Não há GitHub Actions nem pipeline automático; a publicação é manual.
- Antes do commit: `git branch --show-current`, `git status --short`, `git diff --check`, BOM conferido, suíte final passando, índices em dia, skill e histórico atualizados, privacidade com 0 achados. Use `git add -A`; confira que nenhum arquivo gerado, zip, executável ou log entrou.
- Envie `main`, compare `git rev-parse HEAD` com `git ls-remote origin refs/heads/main`: os hashes precisam ser idênticos. Crie a tag anotada (`git tag -a vX.Y.Z -m "..."`), envie a tag (`git push origin vX.Y.Z`) e compare `git ls-remote origin 'refs/tags/vX.Y.Z*'`; a tag anotada aparece duas vezes (objeto da tag e `^{}` do commit).
- Release: use `gh release create vX.Y.Z --title "vX.Y.Z: resumo curto" --notes-file <arquivo> <setup> <exe> <licencas.zip>`. Rode o comando de dentro do repositório e passe caminhos absolutos dos assets; se você fizer `cd` para a pasta dos arquivos, o `gh` reclama que não há repositório Git.
- Título e notas em português do Brasil, sem travessão longo nem curto. As notas devem trazer primeiro o que o usuário percebe (recursos novos, correções, instalação/atualização) e depois, se quiser, uma seção técnica. O app corta as notas na primeira linha que for `SHA-256`, começar por `SHA-256:` ou `Verificação:`, ou terminar em `SHA-256:`; não coloque conteúdo importante para o usuário depois desses marcadores.
- Assets exatos: `taskmanager-temps-setup.exe`, `taskmanager-temps.exe` (o mesmo exe de release, renomeado) e `taskmanager-temps-licencas.zip`. O app só oferece atualização se a release publicada tiver o asset do instalador com `digest` SHA-256 válido; o nome do asset precisa ser exato. A release precisa ser publicada (não rascunho nem pré-release), com tag de versão.
- O nome da release usado em 0.22.0 foi `v0.22.0: página Desempenho no estilo do Gerenciador de Tarefas`. O arquivo de notas pode começar com um título curto, seguido de seções com listas; a 0.21.5 usou o título `v0.21.5`, e as duas notas foram escritas em português do Brasil.
- Depois de publicar: confira `gh release view vX.Y.Z --json ...` (assets, tamanho, digest, `isDraft`, `isPrerelease`, `publishedAt`), `gh api .../releases/latest` e `gh api .../commits/main`. Baixe os três assets pela URL pública sem parâmetros (`https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/vX.Y.Z/<nome>`) com retry, salve em pasta temporária e compare tamanho e SHA-256 com os locais. Só declare publicado depois de os três hashes baterem.
- Valores da 0.22.0, para referência de formato (não são os da próxima versão): commit `c5038164ec7d27cbbaf1dafac400135a5815f366`, tag anotada `v0.22.0`; setup 11.233.203 bytes, SHA-256 `abc30856936a6bdcd66070e211a78077a1f056740526f9f33c3bf89ff6ecfe39`; portátil 22.891.008 bytes, SHA-256 `7cfa51a5d3f771249c5e907ebe147bea0c5c298da0ea9683a26d5f25acdaeec7`; zip de licenças 24.474 bytes, SHA-256 `4bc6085a4ae216f81100747b0ce5220d04ade04ed0121d1020c5995f7fd2346f`.
- Os arquivos usados no commit/release da 0.22.0 foram conferidos por `git ls-remote` e por download público. Repita a conferência em vez de confiar nesses valores.

### Assinatura digital

Não há assinatura Authenticode. O exe, o instalador e o exe instalado apareceram como `NotSigned` em 01/01/2027; o SmartScreen pode pedir confirmação. O certificado e a senha ficam fora do repositório. Quando houver certificado de código, assine `installer\app\taskmanager-temps.exe` antes de gerar o instalador e `installer\dist\taskmanager-temps-setup.exe` depois, com carimbo de tempo, usando `signtool.exe` do Windows SDK. Não invente uma etapa de assinatura nem declare assinado sem conferir.

## 6. Armadilhas do ambiente

- Ferramentas de patch podem remover BOM; confira `.iss` e `.isl` com Python antes de compilar.
- O helper de testes não sincroniza documentação, instalador nem recursos da raiz; o build de release precisa deles no Windows.
- O helper de testes usa trava e roda em minutos. Não duplique execuções e não rode nada que altere a cópia Windows durante uma execução.
- Scripts Node com mais de uma linha, aspas ou acentos vão em arquivo `.mjs` ou heredoc; evite `node -e` com escape. Nunca use `pkill -f`; mate o PID exato. Não use `scp` para baixar do Windows: ele já truncou arquivo com código 0; use SSH com `type`/transferência verificada e compare tamanho e hash.
- A área de trabalho do Windows costuma estar bloqueada; capturas internas (`GT_CAPTURA`) e `PostMessage` funcionam, `SendKeys` e `CopyFromScreen` não. Use `win-exec --tela` para janela.
- Cuidado ao afirmar o que não foi observado. O mantenedor corrigiu a entrega da 0.22.0 porque o relatório final disse que as setas do teclado e todas as combinações de captura funcionavam, mas isso não tinha sido demonstrado. Registre o que foi visto e mantenha o resto como pendência.
- A pasta do Windows e os helpers contêm dados de acesso. Não copie configurações locais, credenciais, IPs ou nomes de usuário para arquivos do repositório ou da skill. Para o Windows, use `%USERPROFILE%` em caminhos documentados.
