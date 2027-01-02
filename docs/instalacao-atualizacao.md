# Instalação e atualização

## Para quem usa

- A forma normal de entrega é o instalador `taskmanager-temps-setup.exe` da release mais recente no GitHub.
- O assistente de instalação oferece inglês, português do Brasil, espanhol e chinês simplificado, já apontando para o idioma do Windows quando há correspondência. Os nomes dos atalhos e o nome em Aplicativos instalados seguem o idioma escolhido; a pasta padrão continua `C:\Program Files\Gerenciador de Temperaturas` em qualquer idioma. Atalhos criados anteriormente com o nome de outro idioma não são apagados automaticamente.
- Ele instala em `C:\Program Files\Gerenciador de Temperaturas`, cria atalhos na Área de Trabalho e no Menu Iniciar, registra o programa em Aplicativos instalados (Configurações do Windows) e pode ser desinstalado por lá.
- As configurações e o `diagnostico.log` ficam em `%LOCALAPPDATA%\GerenciadorTemperaturas` e não são apagados na desinstalação.
- Em 31/12/2026 o instalador foi exercitado nos quatro idiomas: pasta, versão e SHA iguais nos quatro, nome localizado em Aplicativos instalados (com o sufixo de versão no idioma), atalhos localizados no Menu Iniciar e na Área de Trabalho pública e textos do assistente no idioma escolhido. Atalho antigo criado na Área de Trabalho do usuário por instalação anterior pode permanecer por algum tempo após trocar o idioma de instalação, porque o instalador atual escreve na Área de Trabalho pública.
- O arquivo `taskmanager-temps.exe` portátil continua na release para quem prefere não instalar. A cópia portátil verifica versões, mas não instala a atualização sozinha.
- O ícone próprio do aplicativo é a mesma marca do canto superior esquerdo da janela (quadrado azul com pulso branco), embutido no executável e usado na janela, na barra de tarefas, na bandeja, nos atalhos e no instalador.
- Na página Configurações, o botão Notas de atualização fica ao lado de Verificar atualizações e abre o histórico de versões com as notas publicadas no GitHub, das mais novas para as mais antigas. As notas só são consultadas quando você abre esse botão.
- Ao abrir, o aplicativo consulta o GitHub uma vez, em segundo plano. Se houver versão nova instalável, aparece uma bolinha azul na engrenagem de Configurações e um banner azul no topo da página, com o botão Atualizar e um X para fechar. Fechar o banner guarda aquela versão como dispensada e esconde só o banner; a bolinha continua até a atualização. Quando sair uma versão mais nova, o banner volta a aparecer. A cópia portátil não mostra bolinha nem banner, porque não pode instalar pelo próprio programa; o cartão de Atualizações continua informando a versão disponível.
- O aplicativo tem interface em português do Brasil, inglês, espanhol e chinês simplificado. A seção Idioma, em Configurações, permite seguir o idioma de exibição do Windows (padrão) ou escolher um dos quatro; a troca vale na hora, sem reiniciar. O texto técnico das releases no GitHub e nomes, descrições e informações fornecidos pelo Windows continuam no idioma em que estão publicados.
- Na abertura, se o driver HAWK ainda não estiver em `C:\ProgramData\BlackSharp\HAWK\HAWK.sys`, o aplicativo grava ali a cópia assinada que traz embutida. O aviso de terceiros fica em `THIRD_PARTY_NOTICES.md` na pasta de instalação, e as licenças em `licenses\MPL-2.0.txt`, `licenses\GPL-2.0.txt`, `licenses\LGPL-2.1.txt` e `licenses\PawnIO-NOTICE.txt`. A cópia portátil recebe os mesmos textos no arquivo `taskmanager-temps-licencas.zip` da release.
- O aplicativo precisa de permissão de administrador para as funções que dependem dela (temperaturas, serviços, histórico e finalização de processos elevados). O executável não exige elevação no manifesto: aberto normalmente, ele usa uma tarefa agendada própria, criada uma vez na instalação ou na primeira abertura, para o Windows abrir a janela com essa permissão sem mostrar aviso. A tarefa `Gerenciador de Temperaturas - abertura sem pedido de administrador` fica no Agendador de Tarefas, só roda quando pedida pelo aplicativo e só é criada quando o executável está em Arquivos de Programas. Em Configurações, seção Configurações avançadas, o cartão "Abrir sem pedir permissão de administrador" mostra o estado, explica os passos e permite ativar ou desativar; desativado, o Windows volta a pedir permissão a cada abertura. Na cópia portátil fora de Arquivos de Programas a opção não fica disponível, por segurança. Se o serviço do PawnIO estiver parado, tenta iniciá-lo; se o driver instalado não abrir o dispositivo, a página Temperaturas oferece Reinstalar PawnIO. As chamadas internas ao `nvidia-smi`, ao `logman` e ao instalador do PawnIO não abrem janela de console.
- Em Configurações, seção Configurações avançadas, o cartão "Substituir o Gerenciador de Tarefas do Windows" grava, com permissão de administrador, o valor `Debugger` da chave `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe` apontando para o executável atual. Ativado, Ctrl+Shift+Esc, o menu Iniciar e o Gerenciador de Tarefas abrem o Gerenciador de Tarefas com Temperaturas para todos os usuários do computador. O cartão mostra o estado, dá os passos e permite ativar, desativar ou substituir uma configuração de outro programa, que nunca é sobrescrita sem confirmação. Não mova nem apague o aplicativo com a substituição ativa. A desinstalação remove a substituição e a tarefa agendada somente quando apontam para o executável instalado, por meio do modo oculto `--limpar-integracao`; configurações e diagnóstico continuam preservados.

## Assinatura dos arquivos

Em 01/01/2027, `Get-AuthenticodeSignature` informou `NotSigned` para o executável de release, o de depuração, o executável de `installer\app`, o instalador `taskmanager-temps-setup.exe` e o `taskmanager-temps.exe` instalado. Enquanto não há assinatura Authenticode, o SmartScreen pode pedir confirmação ao abrir esses arquivos. Para conferir o instalador baixado, use o SHA-256 publicado no asset da release: no PowerShell, `Get-FileHash .\taskmanager-temps-setup.exe -Algorithm SHA256`, e compare com o campo `sha256:` do asset. O próprio atualizador também compara tamanho e SHA-256 antes de instalar. A pendência é o certificado de assinatura de código: não havia nenhum certificado com esse uso nas lojas `CurrentUser\My` e `LocalMachine\My`, e o roteiro de build ainda não tem etapa de assinatura.

## Como atualizar pelo próprio programa

1. Abra o programa instalado e, na página Configurações, no cartão Atualizações, clique em Verificar atualizações.
2. Ao abrir o programa, a consulta automática já pode encontrar a versão nova e mostrar a bolinha e o banner. Também é possível clicar em Verificar atualizações; o status mostra a versão disponível e o botão Baixar e instalar aparece.
3. Ao clicar em Atualizar no banner ou em Baixar e instalar no cartão, o programa pergunta antes, baixa o instalador com nome aleatório na pasta temporária mostrando a porcentagem e mantém o arquivo aberto e travado durante a conferência. Ele compara tamanho e SHA-256 com o digest publicado no asset da release no GitHub e, se conferir, fecha, instala em silêncio e reabre já atualizado. Se o arquivo não conferir, ele é apagado e nada é instalado. Release sem digest SHA-256 válido no asset do instalador faz o app informar que a release ainda não tem instalador, em vez de baixar sem conferência.
4. A consulta automática acontece uma vez por abertura e não fica repetindo enquanto o app está aberto. Se ela falhar, nada aparece na tela e o detalhe fica no diagnóstico; o botão Verificar atualizações continua mostrando o erro quando você pede a verificação manualmente.

Este fluxo foi exercitado de ponta a ponta em 31/12/2026 a partir da versão 0.13.0 instalada, nas instalações HKLM e por usuário (HKCU): a verificação anunciou a versão 0.14.0, o diálogo confirmou, o download conferiu o SHA-256, o programa fechou, o instalador substituiu o executável pela versão publicada e reabriu o programa já atualizado, com o log do instalador registrando sucesso nos dois modos.

Argumentos usados na atualização silenciosa:

```
/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS
```

O app acrescenta `/LOG="%TEMP%\taskmanager-temps-update-<código aleatório>.log"` e, quando a instalação registrada está em HKCU (por usuário), acrescenta também `/CURRENTUSER`. O instalador baixado fica em `%TEMP%\taskmanager-temps-setup-<código aleatório>.exe`. Se a atualização falhar sem abrir o instalador, o detalhe técnico fica em `%LOCALAPPDATA%\GerenciadorTemperaturas\diagnostico.log`; quando o instalador chega a criar o log, ele é o arquivo aleatório em `%TEMP%`.

## Para quem compila releases

Pré-requisitos no Windows: Rust 1.85 ou mais novo e Inno Setup (`winget install --id JRSoftware.InnoSetup --exact`).

```
$env:GT_PAWNIO_SETUP_EXE = 'C:\caminho\PawnIO_setup.exe'
$env:GT_HAWK_SYS_FILE = 'C:\caminho\HAWK.sys'
$env:GT_EMBUTIR_RECURSOS = '1'
cargo build --release -p gt-app
copy target\release\gt-app.exe installer\app\taskmanager-temps.exe
iscc.exe /DMyAppVersion=0.21.4 installer\taskmanager-temps.iss
```

Assinatura digital (pendente): o roteiro acima não assina o executável nem o instalador. Quando houver um certificado de assinatura de código válido, assine `installer\app\taskmanager-temps.exe` antes de gerar o instalador e assine `installer\dist\taskmanager-temps-setup.exe` depois de gerado, com carimbo de tempo. O `signtool.exe` faz parte do Windows SDK. O certificado e a senha ficam fora do repositório. Um certificado autoassinado só é aceito nas máquinas em que tiver sido instalado como confiável, então não serve para distribuição pública.

O instalador declara os quatro idiomas em `[Languages]` no próprio `.iss` e as mensagens próprias em `[CustomMessages]`. Inglês usa `Default.isl` do Inno Setup, português do Brasil e espanhol vêm de `Languages\BrazilianPortuguese.isl` e `Languages\Spanish.isl`, e o chinês simplificado usa `installer/idiomas/ChineseSimplified.isl`, cópia do arquivo oficial do repositório `jrsoftware/issrc` (commit `6ef32198ef1f7b7b375cd4b6b90896c2a58eb4c2`) salva em UTF-8 com BOM, apenas sem os e-mails de contato que constavam nos comentários e na nota do tradutor. O arquivo `.iss` também precisa ficar em UTF-8 com BOM para o chinês ser lido corretamente. O AppId e a pasta padrão não mudam entre idiomas.

A saída é `installer\dist\taskmanager-temps-setup.exe`, e o portátil é o mesmo executável da build, como `taskmanager-temps.exe`. O `HAWK.sys` deve ser o arquivo oficial 1.0.1 do BlackSharp.Driver, com SHA-256 `52bbb0da719ca46d84d51b0c387b5fe71f3547f1c2482c408bd8f083142a77d0` e assinatura Microsoft válida. A versão passada ao Inno Setup precisa ser a mesma do campo `version` em `gt-app/Cargo.toml` e da tag da release. O AppId fixo no `.iss` e a constante `APP_ID_INSTALADOR` do atualizador Rust (`gt-core/src/atualizacao.rs`, usada pela detecção de instalação em `gt-platform/src/atualizador.rs`) garantem que a atualização substitua a instalação anterior, inclusive a versão C# 0.8.1. A detecção lê as chaves HKLM, WOW6432Node e HKCU e escolhe a pasta correspondente ao executável em uso; para uma instalação por usuário, a atualização acrescenta `/CURRENTUSER`.

Ensaio de atualização sem publicar release: compile uma cópia do app com a versão rebaixada para 0.6.0 no `gt-app/Cargo.toml`, gere um instalador dela com `/DMyAppVersion=0.6.0 /DMyOutputBaseFilename=taskmanager-temps-setup-0.6.0-ensaio /DMyAppExeSource=app-ensaio\taskmanager-temps.exe`, instale essa cópia e atualize pelo app até a versão publicada no GitHub.
