use gt_core::desempenho::{DesempenhoLeitura, MotorGpuLeitura};

use super::*;

/// Leitura sintetica com composicao de memoria disponivel.
fn leitura_com_memoria() -> DesempenhoLeitura {
    DesempenhoLeitura {
        memoria_total_bytes: 10_000,
        memoria_disponivel_bytes: 4_000,
        memoria_em_uso_bytes: 6_000,
        memoria_modificada_bytes: Some(1_000),
        memoria_livre_bytes: Some(1_500),
        memoria_percentual: 60.0,
        ..Default::default()
    }
}

/// Motor sintetico para as series por motor.
fn motor(chave: &str, percentual: f64) -> MotorGpuLeitura {
    MotorGpuLeitura {
        chave: chave.to_string(),
        nome: chave.to_string(),
        percentual,
    }
}

// A amostra antiga sai da janela de 60 segundos e a memoria usa a composicao.
#[test]
fn registra_series_e_corta_a_janela() {
    let mut historico = HistoricoDesempenho::novo();
    let leitura = leitura_com_memoria();
    historico.registrar(&leitura, None, 0.0);
    assert_eq!(historico.memoria_bytes.last().unwrap().valor, Some(5_000.0));
    assert_eq!(
        historico.memoria_percentual.last().unwrap().valor,
        Some(50.0)
    );
    historico.registrar(&leitura, None, 61.0);
    assert_eq!(historico.cpu.len(), 1);
    assert_eq!(historico.cpu.first().unwrap().instante, 61.0);
    historico.registrar(&leitura, None, 62.0);
    assert_eq!(historico.cpu.len(), 2);
}

// Discos e adaptadores que somem deixam de ter serie e os novos comecam vazios.
#[test]
fn acompanha_discos_e_redes_atuais() {
    let mut historico = HistoricoDesempenho::novo();
    let mut primeira = DesempenhoLeitura::default();
    primeira.discos.push(gt_core::desempenho::DiscoLeitura {
        chave: "disco:0".to_string(),
        indice: 0,
        atividade_percentual: 5.0,
        ..Default::default()
    });
    primeira.redes.push(gt_core::desempenho::AdaptadorRedeLeitura {
        nome: "Rede A".to_string(),
        envio_bytes_por_segundo: 10.0,
        recebimento_bytes_por_segundo: 5.0,
        ..Default::default()
    });
    historico.registrar(&primeira, None, 1.0);
    assert_eq!(
        historico.redes.get("Rede A").unwrap().total.last().unwrap().valor,
        Some(15.0)
    );

    let mut segunda = DesempenhoLeitura::default();
    segunda.discos.push(gt_core::desempenho::DiscoLeitura {
        chave: "disco:1".to_string(),
        indice: 1,
        atividade_percentual: 7.0,
        ..Default::default()
    });
    segunda.redes.push(gt_core::desempenho::AdaptadorRedeLeitura {
        nome: "Rede B".to_string(),
        envio_bytes_por_segundo: 20.0,
        recebimento_bytes_por_segundo: 1.0,
        ..Default::default()
    });
    historico.registrar(&segunda, None, 2.0);
    assert!(!historico.discos.contains_key("disco:0"));
    assert_eq!(historico.discos["disco:1"].atividade.len(), 1);
    assert!(!historico.redes.contains_key("Rede A"));
    assert_eq!(historico.redes["Rede B"].total.last().unwrap().valor, Some(21.0));
}

// A ordem dos motores segue a leitura atual e processadores logicos crescem juntos.
#[test]
fn acompanha_motores_e_processadores_logicos() {
    let mut historico = HistoricoDesempenho::novo();
    let primeira = DesempenhoLeitura {
        cpu_por_logico: vec![10.0, 20.0],
        gpu_motores: vec![motor("3d", 30.0), motor("copy", 10.0)],
        ..Default::default()
    };
    historico.registrar(&primeira, None, 1.0);
    let segunda = DesempenhoLeitura {
        cpu_por_logico: vec![11.0, 21.0, 31.0],
        gpu_motores: vec![motor("copy", 12.0), motor("encode", 40.0)],
        ..Default::default()
    };
    historico.registrar(&segunda, None, 2.0);
    assert_eq!(historico.por_logico.len(), 3);
    assert_eq!(historico.por_logico[1].last().unwrap().valor, Some(21.0));
    assert_eq!(historico.por_logico[2].len(), 1);
    let chaves: Vec<&str> = historico
        .motores
        .iter()
        .map(|motor| motor.chave.as_str())
        .collect();
    assert_eq!(chaves, vec!["copy", "encode"]);
    assert_eq!(historico.motores[0].serie.len(), 2);
    assert_eq!(historico.motores[1].serie.len(), 1);
}

// Sem sensor, frequencia e clock ficam como lacuna em vez de zero.
#[test]
fn sensor_ausente_vira_lacuna() {
    let mut historico = HistoricoDesempenho::novo();
    let leitura = DesempenhoLeitura {
        cpu_velocidade_ghz: 2.9,
        ..Default::default()
    };
    historico.registrar(&leitura, None, 1.0);
    assert_eq!(historico.frequencia_cpu.last().unwrap().valor, Some(2.9));
    assert_eq!(historico.clock_gpu.last().unwrap().valor, None);
}
