//! Sonda do amostrador unificado de sensores.

use gt_core::sensores::{LeituraSensor, SensoresLeitura};
use gt_platform::sampler_sensores::SensorSampler;

/// Imprime um grupo de sensores.
fn imprimir_grupo(titulo: &str, sensores: &[LeituraSensor]) {
    if sensores.is_empty() {
        return;
    }
    println!("  [{titulo}]");
    for sensor in sensores {
        println!(
            "    {} | {} | {:.1}{} | min={:.1} max={:.1} | {}",
            sensor.nome,
            sensor.hardware,
            sensor.valor,
            sensor.unidade,
            sensor.minimo.unwrap_or(0.0),
            sensor.maximo.unwrap_or(0.0),
            sensor.fonte
        );
    }
}

/// Roda a sonda de sensores unificados e imprime as leituras.
pub fn sondar() {
    println!("===== SENSORES UNIFICADOS =====");
    let mut sampler = SensorSampler::new();
    let leitura: SensoresLeitura = sampler.ler(gt_core::politica::ModoSensores::Completo(
        gt_core::politica::GruposSensores {
            placa: true,
            video: true,
            discos: true,
            ventoinhas: true,
        },
    ));
    println!(
        "Driver={} PawnIO={} versao={} CPU={:.0} ({}) GPU={:.0} ({}) Freq={:?} PotCPU={:?} PotGPU={:?} ClockGPU={:?} Msg={:?}",
        leitura.driver_disponivel,
        leitura.pawnio_instalado,
        leitura.versao_pawnio,
        leitura.temperatura_cpu,
        leitura.cpu_tem_temperatura,
        leitura.temperatura_gpu,
        leitura.gpu_tem_temperatura,
        leitura.frequencia_cpu_ghz,
        leitura.potencia_cpu_w,
        leitura.potencia_gpu_w,
        leitura.clock_gpu_mhz,
        leitura.mensagem
    );
    imprimir_grupo("PROCESSADOR", &leitura.processador);
    imprimir_grupo("PLACA MAE", &leitura.placa_mae);
    imprimir_grupo("GPU", &leitura.placa_de_video);
    imprimir_grupo("ARMAZENAMENTO", &leitura.armazenamento);
    imprimir_grupo("VENTOINHAS", &leitura.ventoinhas);
    let restrita = sampler.ler(gt_core::politica::ModoSensores::Restrito);
    println!(
        "restrito placa={} disco={} vent={} cpu={} gpu={}",
        restrita.placa_mae.len(),
        restrita.armazenamento.len(),
        restrita.ventoinhas.len(),
        restrita.cpu_tem_temperatura,
        restrita.gpu_tem_temperatura
    );
    println!("sensores ok");
}
