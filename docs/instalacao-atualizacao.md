# Instalação e atualização

## Para quem usa

- A forma normal de entrega é o instalador `taskmanager-temps-setup.exe` da release mais recente no GitHub.
- Ele instala em `C:\Program Files\Gerenciador de Temperaturas`, cria atalhos na Área de Trabalho e no Menu Iniciar, registra o programa em Aplicativos instalados (Configurações do Windows) e pode ser desinstalado por lá.
- As configurações e o `diagnostico.log` ficam em `%LOCALAPPDATA%\GerenciadorTemperaturas` e não são apagados na desinstalação.
- O arquivo `taskmanager-temps.exe` portátil continua na release para quem prefere não instalar. A cópia portátil verifica versões, mas não instala a atualização sozinha.

## Como atualizar pelo próprio programa

1. Abra o programa instalado e, na página Configurações, no cartão Atualizações, clique em Verificar atualizações.
2. Se houver versão nova, o status mostra a versão disponível e o botão Baixar e instalar aparece.
3. Ao clicar, o programa pergunta antes, baixa o instalador mostrando a porcentagem, confere tamanho e SHA-256 publicados no GitHub e, se conferir, fecha, instala em silêncio e reabre já atualizado. Se o arquivo não conferir, ele é apagado e nada é instalado.
4. Nenhuma verificação acontece sozinha: só há consulta ao GitHub quando você clica em Verificar atualizações.

Argumentos usados na atualização silenciosa:

```
/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS /LOG="%TEMP%\taskmanager-temps-update.log"
```

Se a atualização falhar sem abrir o instalador, o detalhe técnico fica em `%LOCALAPPDATA%\GerenciadorTemperaturas\diagnostico.log` e o log do instalador em `%TEMP%\taskmanager-temps-update.log`.

## Para quem compila releases

Pré-requisitos no Windows: SDK do .NET 10 e Inno Setup (`winget install --id JRSoftware.InnoSetup --exact`).

```
dotnet publish src\GerenciadorTemperaturas\GerenciadorTemperaturas.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -p:PawnIoSetupPath=C:\caminho\PawnIO_setup.exe -o publicacao
copy publicacao\taskmanager-temps.exe installer\app\
iscc.exe /DMyAppVersion=0.7.0 installer\taskmanager-temps.iss
```

A saída é `dist\taskmanager-temps-setup.exe`. A versão passada ao Inno Setup precisa ser a mesma do `<Version>` no csproj e da tag da release. O AppId fixo no `.iss` e em `Atualizador.AppIdInstalador` garante que a atualização substitua a instalação anterior.

Ensaio de atualização sem publicar release: publique uma cópia do app com `-p:Version=0.6.0` em outra pasta, gere um instalador dela com `/DMyAppVersion=0.6.0 /DMyOutputBaseFilename=taskmanager-temps-setup-0.6.0-ensaio` a partir da pasta correspondente (`installer\app-ensaio`), instale essa cópia e atualize pelo app até a versão publicada no GitHub.
