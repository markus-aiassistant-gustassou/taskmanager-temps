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

## Módulos PawnIO

- Componentes: módulos assinados carregados pelo driver PawnIO para ler o
  processador e chips da placa-mãe.
- Origem: https://github.com/namazso/PawnIO.Modules.
- `IntelMSR.bin`, 4.068 bytes, SHA-256
  `ed41a0d0de082f4668a9caccb9681ebbad97a8ed3452c41918dda1eb454b77a9`,
  release 0.2.3.
- `LpcIO.bin`, 17.172 bytes, SHA-256
  `3dcf8b2bc80ff642d97c4608511a818642b5bf315ff53df3df393d043e71d101`,
  release 0.2.3.
- `AMDFamily17.bin`, 10.652 bytes, SHA-256
  `dae74615761b78bdf064dfb3e136252ddcc6fc727d88f14738d0e5800d427a91`,
  release 0.2.12.
- Licença: LGPL-2.1 ou posterior. O texto está em
  `licenses/LGPL-2.1.txt`.
