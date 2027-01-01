# Sensores confirmados nesta máquina

Medição feita pelo vigia em 27 de dezembro de 2026, com o LibreHardwareMonitor
0.9.6 em modo de sonda somente leitura. Esta máquina tem Windows 11 Pro
build 26300, Intel Core i5-10400F, Gigabyte H410M H e GeForce RTX 4070.
Registro exploratório anterior à implementação: os valores abaixo mostram o
que o hardware expõe, e a versão Rust lê esses sensores diretamente.

## Sem nenhum driver adicional

1. GPU NVIDIA: núcleo 39 °C, hotspot 46,4 °C, memória 46 °C, clocks, ventoinhas,
   potência, tensão e memória usada.
2. SSD Kingston SNV2S1000G: 36 °C. SSD WDC WDS500G2B0A-00SM50: 32 °C.
3. Processador: apenas carga por núcleo. Temperatura ausente, potências em
   zero.
4. Placa mãe: detectada sem sensor algum.
5. Os sensores ACPI genéricos do Windows devolveram 16,9 °C e 27,9 °C sem
   relação conhecida com o processador. Não serão usados.

## Com o driver PawnIO 2.2.0 instalado

Instalação feita pelo winget com o hash do instalador conferido. O serviço
pawnio ficou em execução como driver de kernel.

1. Processador: pacote 52 °C em repouso leve, núcleo máximo 52 °C, média dos
   núcleos 47,3 °C, cada núcleo entre 43 °C e 52 °C, distância até o limite
   térmico por núcleo, clocks de 4.005 MHz, potência do pacote 19,9 W,
   potência dos núcleos 13,5 W, tensões por núcleo e velocidade de barramento.
2. Placa mãe Gigabyte H410M H com o chip ITE IT8688E: cinco temperaturas sem
   nome próprio (40, 45, 47, 53 e 37 °C), duas ventoinhas (2.393 RPM e
   1.442 RPM) e as tensões principais.
3. GPU e discos iguais à leitura sem o driver.

## Prova de reação à carga

Carga curta nos seis núcleos por 20 segundos, com leitura a cada 5 segundos:

1. Antes: pacote 49 °C, ventoinha da placa em 2.250 RPM.
2. Com 5 segundos de carga: 62 °C e 3.054 RPM.
3. Com 10 segundos: 65 °C e 3.184 RPM.
4. Com 20 segundos: 68 °C e 3.426 RPM.
5. Três segundos depois de soltar a carga: 54 °C e 2.626 RPM, já caindo.

## Conclusão para o desenho

1. A página Temperaturas terá processador, núcleos, GPU com hotspot e memória,
   placa mãe com sensores genéricos nomeados pela leitura real, ventoinhas e
   os dois discos.
2. Sensor sem nome próprio no firmware será exibido como Temperatura 1,
   Temperatura 2 e assim por diante, com o chip informado. Nada será renomeado
   por palpite.
3. Se o PawnIO estiver ausente, a página mostra GPU e discos normalmente e
   explica que processador e placa mãe dependem do driver, com botão de ajuda.
4. A versão Rust (0.18.0) lê os sensores diretamente, sem biblioteca de
   terceiros: processador Intel por PawnIO/MSR, processador AMD Ryzen das
   famílias 17h, 19h e 1Ah por PawnIO/SMN com o módulo assinado
   `AMDFamily17.bin`, placa-mãe pelo chip ITE via HAWK, GPU por NVAPI (com
   nvidia-smi para clocks e potência) e discos por NVMe/SMART. O instalador
   oficial do PawnIO (GPLv2 com exceção de ligação via IOCTL), seus módulos
   oficiais assinados (LGPL-2.1 ou posterior) e o driver HAWK 1.0.1
   (MPL-2.0) vão embutidos no executável de release. Sem o PawnIO, segue o
   item 3. Se o HAWK faltar ou a placa não tiver o chip ITE suportado, a
   placa-mãe fica de fora sem aviso na página; o motivo vai para o
   `diagnostico.log`. Se o PawnIO estiver instalado mas o serviço estiver
   parado, o aplicativo tenta iniciá-lo; se o dispositivo continuar sem
   abrir, oferece reinstalar o PawnIO.
5. Em processador AMD anterior ao Ryzen (famílias 0Fh a 16h) ou outro não
   suportado, o grupo Processador não aparece e a página avisa que o modelo
   não é compatível, sem sugerir reinstalar o PawnIO; GPU, discos e, quando
   houver, placa-mãe continuam sendo lidos.
