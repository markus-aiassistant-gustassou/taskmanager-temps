//! Testes de integracao da leitura de desempenho no Windows real.

use std::time::Duration;

use gt_platform::desempenho_sampler::DesempenhoSampler;

// Le duas amostras reais e confere coerencia dos campos principais.
#[test]
fn amostra_real_completa() {
    let mut sampler = DesempenhoSampler::new();
    let _primeira = sampler.amostrar();
    std::thread::sleep(Duration::from_millis(1100));
    let leitura = sampler.amostrar();
    assert!(leitura.memoria_total_bytes > 0, "sem memoria total");
    assert!(leitura.cpu_percentual >= 0.0 && leitura.cpu_percentual <= 100.0);
    assert!(leitura.cpu_velocidade_ghz > 0.0, "sem velocidade da CPU");
    assert!(!leitura.discos.is_empty(), "sem discos");
    assert!(!leitura.redes.is_empty(), "sem redes");
    for disco in &leitura.discos {
        assert!(!disco.modelo.is_empty(), "disco sem modelo");
        assert!(disco.atividade_percentual >= 0.0 && disco.atividade_percentual <= 100.0);
    }
    assert!(
        leitura
            .discos
            .iter()
            .any(|disco| disco.tem_temperatura && disco.temperatura_c > 0.0),
        "sem temperatura em nenhum disco"
    );
}
