//! Testes de integracao da leitura de desempenho no Windows real.

use std::time::Duration;

use gt_core::desempenho::DiscoLeitura;
use gt_platform::desempenho_sampler::DesempenhoSampler;

/// Confere os discos lidos: modelo e atividade sempre; temperatura quando informada.
fn verificar_discos(discos: &[DiscoLeitura]) {
    for disco in discos {
        assert!(!disco.modelo.is_empty(), "disco sem modelo");
        assert!(
            disco.atividade_percentual >= 0.0 && disco.atividade_percentual <= 100.0,
            "atividade fora de 0..=100: {}",
            disco.atividade_percentual
        );
        if disco.tem_temperatura {
            assert!(
                disco.temperatura_c.is_finite()
                    && disco.temperatura_c > 0.0
                    && disco.temperatura_c <= 120.0,
                "temperatura fora da faixa plausivel no disco {}: {}",
                disco.modelo,
                disco.temperatura_c
            );
        }
    }
}

// Le duas amostras reais e confere coerencia dos campos principais.
#[test]
fn amostra_real_completa() {
    let mut sampler = DesempenhoSampler::new();
    let _primeira = sampler.amostrar();
    std::thread::sleep(Duration::from_millis(1100));
    let leitura = sampler.amostrar();
    assert!(leitura.memoria_total_bytes > 0, "sem memoria total");
    assert!(leitura.cpu_percentual >= 0.0 && leitura.cpu_percentual <= 100.0);
    assert!(!leitura.cpu_por_logico.is_empty(), "sem uso por processador logico");
    assert!(
        leitura
            .cpu_por_logico
            .iter()
            .all(|valor| valor.is_finite() && *valor >= 0.0 && *valor <= 100.0),
        "uso por processador logico fora de 0..=100: {:?}",
        leitura.cpu_por_logico
    );
    assert!(leitura.cpu_velocidade_ghz > 0.0, "sem velocidade da CPU");
    assert!(
        leitura
            .gpu_motores
            .iter()
            .all(|motor| motor.percentual >= 0.0 && motor.percentual <= 100.0),
        "motor de GPU fora de 0..=100"
    );
    assert!(
        gt_core::desempenho::composicao_memoria(
            leitura.memoria_total_bytes,
            leitura.memoria_disponivel_bytes,
            leitura.memoria_modificada_bytes.unwrap_or(0),
            leitura.memoria_livre_bytes.unwrap_or(0),
        )
        .is_some()
            || leitura.memoria_modificada_bytes.is_none()
            || leitura.memoria_livre_bytes.is_none(),
        "composicao da memoria devia fechar com o total"
    );
    assert!(!leitura.discos.is_empty(), "sem discos");
    verificar_discos(&leitura.discos);
    assert!(
        leitura
            .discos
            .iter()
            .all(|disco| disco.chave == format!("disco:{}", disco.indice)),
        "a chave do disco deve depender do indice, nao das letras de unidade"
    );
    assert!(!leitura.redes.is_empty(), "sem redes");
}

// Disco de teste com modelo, atividade e temperatura informados.
fn disco(tem_temperatura: bool, temperatura_c: f64) -> DiscoLeitura {
    let mut disco = DiscoLeitura::default();
    disco.modelo = "Disco Teste".to_string();
    disco.atividade_percentual = 10.0;
    disco.tem_temperatura = tem_temperatura;
    disco.temperatura_c = temperatura_c;
    disco
}

// Lista sem temperatura exposta nao falha.
#[test]
fn verificar_discos_aceita_lista_sem_temperatura() {
    verificar_discos(&[disco(false, 0.0)]);
}

// Temperatura plausivel informada continua sendo aceita.
#[test]
fn verificar_discos_aceita_temperatura_plausivel() {
    verificar_discos(&[disco(true, 42.0)]);
}

// Temperatura zero informada e recusada.
#[test]
#[should_panic(expected = "temperatura fora da faixa plausivel")]
fn verificar_discos_recusa_temperatura_zero() {
    verificar_discos(&[disco(true, 0.0)]);
}

// Temperatura nao finita e recusada.
#[test]
#[should_panic(expected = "temperatura fora da faixa plausivel")]
fn verificar_discos_recusa_temperatura_nao_finita() {
    verificar_discos(&[disco(true, f64::NAN)]);
}
