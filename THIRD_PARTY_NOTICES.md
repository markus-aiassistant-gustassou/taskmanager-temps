# Avisos de terceiros

Os textos completos ficam em `licenses/` no repositório, na pasta de instalação
e no arquivo `taskmanager-temps-licencas.zip` publicado na release para quem
usa a cópia portátil.

## HAWK

- Componente: driver de kernel HAWK (`HAWK.sys`), versão 1.0.1.0.
- Origem: projeto BlackSharp.Driver, de Blacktempel (Florian K.),
  https://github.com/Blacktempel/BlackSharp.Driver, release 1.0.1.
- Código-fonte: https://github.com/Blacktempel/BlackSharp.Driver/tree/1.0.1.
- Licença: Mozilla Public License 2.0, em `licenses/MPL-2.0.txt`.
- Uso: o binário não modificado, com 178.376 bytes e SHA-256
  `52bbb0da719ca46d84d51b0c387b5fe71f3547f1c2482c408bd8f083142a77d0`,
  vai embutido no executável de release e é gravado em
  `C:\ProgramData\BlackSharp\HAWK\HAWK.sys` quando ainda não existe.
- Assinatura: Microsoft Windows Hardware Compatibility Publisher,
  verificada válida em 31 de dezembro de 2026.

## PawnIO

- Componente: instalador oficial do PawnIO 2.2.0, usado para carregar os
  módulos de leitura do processador.
- Origem: https://github.com/namazso/PawnIO e
  https://github.com/namazso/PawnIO.Setup.
- Versão do instalador embutido: 2.2.0, com 3.410.960 bytes e SHA-256
  `1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032`.
- Licença: GPLv2 ou posterior com exceção de ligação via IOCTL. O texto da
  GPLv2 está em `licenses/GPL-2.0.txt` e o aviso com a exceção em
  `licenses/PawnIO-NOTICE.txt`.
