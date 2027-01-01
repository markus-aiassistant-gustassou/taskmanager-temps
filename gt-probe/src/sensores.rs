//! Sonda de sensores de CPU, placa mae e Hawk.

use std::path::Path;

use gt_platform::hawk::Hawk;
use gt_platform::placa_hawk::SensorPlacaHawk;
use gt_platform::sensores_cpu::SensorCpu;
use gt_platform::sensores_placa::SensorPlaca;

/// Roda a sonda de sensores e imprime as leituras.
pub fn sondar() {
    println!("===== CPU =====");
    match SensorCpu::abrir() {
        Ok(mut sensor) => {
            println!("fonte={}", sensor.fonte());
            for vez in 0..2 {
                let leitura = sensor.ler();
                let sensores: Vec<String> = leitura
                    .sensores
                    .iter()
                    .map(|s| format!("{}={:.1}{}", s.nome, s.valor, s.unidade))
                    .collect();
                println!(
                    "vez={vez} pacote={:?} sensores={sensores:?} freq={:?} potencia={:?} tensao={:?}",
                    leitura.temperatura_pacote,
                    leitura.frequencia_ghz,
                    leitura.potencia_pacote_w,
                    leitura.tensao_v
                );
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
        Err(erro) => println!("erro cpu: {erro}"),
    }

    println!("===== PLACA MAE IT87 =====");
    match SensorPlaca::abrir() {
        Ok(sensor) => {
            let leitura = sensor.ler();
            println!(
                "chip={} endereco=0x{:03X} temperaturas={:?} ventoinhas={:?}",
                leitura.chip, leitura.endereco, leitura.temperaturas, leitura.ventoinhas_rpm
            );
            let crus: Vec<String> = (0x00..=0x2Eu8)
                .map(|r| {
                    format!(
                        "{:02X}={:02X}",
                        r,
                        sensor.ler_registrador_cru(r).unwrap_or(0xEE)
                    )
                })
                .collect();
            println!("registradores base: {}", crus.join(" "));
            let indice: Vec<String> = (0x00..=0x2Eu8)
                .map(|r| {
                    format!(
                        "{:02X}={:02X}",
                        r,
                        sensor.ler_registrador_indice(r).unwrap_or(0xEE)
                    )
                })
                .collect();
            println!("registradores indice: {}", indice.join(" "));
            println!(
                "portas 2E={:?} 2F={:?} A40={:?} A45={:?} A46={:?}",
                sensor.ler_porta_cru(0x2E),
                sensor.ler_porta_cru(0x2F),
                sensor.ler_porta_cru(0xA40),
                sensor.ler_porta_cru(0xA45),
                sensor.ler_porta_cru(0xA46)
            );
            for porta in [0x2Eu16, 0xA40, 0xA45, 0xA46] {
                println!(
                    "pio_inb {:03X} = {:?}",
                    porta,
                    sensor.chamar_cru("ioctl_pio_inb", &[porta as i64], 1)
                );
            }
            println!(
                "find_bars = {:?}",
                sensor.chamar_cru("ioctl_find_bars", &[], 4)
            );
            println!("modo_config temps+fan = {:?}", sensor.ler_modo_config());
        }
        Err(erro) => println!("erro placa: {erro}"),
    }

    println!("===== PLACA MAE IT87 VIA HAWK =====");
    let caminho_sys = std::env::var("GT_HAWK_SYS")
        .unwrap_or_else(|_| r"C:\ProgramData\BlackSharp\HAWK\HAWK.sys".to_string());
    println!("sys={caminho_sys}");
    match SensorPlacaHawk::abrir(Path::new(&caminho_sys)) {
        Ok(sensor) => {
            println!("inicializacao={:?}", sensor.inicializacao());
            println!("versao={:?}", sensor.hawk().versao());
            let _guarda = Hawk::travar_isa_bus();
            println!("mutex_isa={}", _guarda.is_ok());
            let nosso = sensor.handle_chip();
            println!(
                "handle nosso={} reg29={:?} reg0C={:?}",
                nosso,
                sensor.hawk().ler_registrador_chip(nosso, 0x29),
                sensor.hawk().ler_registrador_chip(nosso, 0x0C)
            );
            for vez in 0..2 {
                let leitura = sensor.ler();
                println!(
                    "vez={vez} chip={} endereco=0x{:03X} temperaturas={:?} ventoinhas={:?}",
                    leitura.chip, leitura.endereco, leitura.temperaturas, leitura.ventoinhas_rpm
                );
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
            let crus: Vec<String> = (0x00..=0x2Eu8)
                .map(|r| {
                    format!(
                        "{:02X}={:02X}",
                        r,
                        sensor.ler_registrador_cru(r).unwrap_or(0xEE)
                    )
                })
                .collect();
            println!("registradores hawk: {}", crus.join(" "));
            for porta in [0x2Eu16, 0x2F, 0xA40, 0xA45, 0xA46] {
                println!("porta {:03X} = {:?}", porta, sensor.hawk().ler_porta(porta));
            }
            // Diagnostico por ultimo: detectar invalida o handle registrado acima.
            println!("detectar={:?}", sensor.hawk().detectar_chips());
            let ident = sensor.hawk().identificar_chips();
            println!("identificar={ident:?}");
            if let Ok(chips) = &ident {
                if let Some(c) = chips.first() {
                    println!(
                        "handle ident={} reg29={:?} reg2A={:?} reg0C={:?}",
                        c.handle,
                        sensor.hawk().ler_registrador_chip(c.handle, 0x29),
                        sensor.hawk().ler_registrador_chip(c.handle, 0x2A),
                        sensor.hawk().ler_registrador_chip(c.handle, 0x0C)
                    );
                }
            }
        }
        Err(erro) => println!("erro hawk placa: {erro}"),
    }
}
