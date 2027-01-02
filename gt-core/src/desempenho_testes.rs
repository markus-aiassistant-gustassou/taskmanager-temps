use super::*;
use crate::sensores::SensoresLeitura;

// Classificacao de disco segue as regras do C#.
#[test]
fn tipo_disco() {
    assert_eq!(tipo_disco_de("SSD", "NVMe", "qualquer"), "SSD (NVMe)");
    assert_eq!(tipo_disco_de("HDD", "SATA", "x"), "HDD");
    assert_eq!(tipo_disco_de("SSD", "SATA", "x"), "SSD");
    assert_eq!(tipo_disco_de("", "", "x"), "Desconhecido");
    assert_eq!(tipo_disco_de("", "SCSI", "Samsung 980 NVMe"), "SSD (NVMe)");
}

// Leitura padrao comeca zerada e sem listas.
#[test]
fn leitura_padrao() {
    let leitura = super::DesempenhoLeitura::default();
    assert!(leitura.discos.is_empty());
    assert!(leitura.redes.is_empty());
    assert!(!leitura.gpu_tem_temperatura);
    assert_eq!(leitura.memoria_confirmada_bytes, None);
    assert_eq!(leitura.memoria_compactada_bytes, None);
    assert_eq!(leitura.gpu_potencia_w, None);
    assert!(leitura.cpu_por_logico.is_empty());
    assert!(leitura.gpu_motores.is_empty());
    assert_eq!(leitura.memoria_modificada_bytes, None);
    assert_eq!(leitura.memoria_livre_bytes, None);
}

// A composicao fecha com a memoria total e separa o que esta disponivel.
#[test]
fn composicao_da_memoria_fecha_com_o_total() {
    let composicao = composicao_memoria(10_000, 4_000, 1_000, 1_500).unwrap();
    assert_eq!(composicao.em_uso_bytes, 5_000);
    assert_eq!(composicao.modificada_bytes, 1_000);
    assert_eq!(composicao.em_espera_bytes, 2_500);
    assert_eq!(composicao.livre_bytes, 1_500);
    assert_eq!(
        composicao.em_uso_bytes
            + composicao.modificada_bytes
            + composicao.em_espera_bytes
            + composicao.livre_bytes,
        10_000
    );
}

// Leitura impossivel nao vira barra de composicao com valores inventados.
#[test]
    fn composicao_da_memoria_recusa_valores_incoerentes() {
        assert_eq!(composicao_memoria(0, 0, 0, 0), None);
        assert_eq!(composicao_memoria(1_000, 1_100, 0, 0), None);
        assert_eq!(composicao_memoria(1_000, 500, 0, 600), None);
        assert_eq!(composicao_memoria(1_000, 500, 600, 0), None);
        assert_eq!(composicao_memoria(1_000, 500, -1, 0), None);
    }

    // A leitura com composicao usa a parte ativa no uso e no cache.
    #[test]
    fn leitura_usa_composicao_quando_disponivel() {
        let mut leitura = DesempenhoLeitura {
            memoria_total_bytes: 10_000,
            memoria_disponivel_bytes: 4_000,
            memoria_em_uso_bytes: 6_000,
            memoria_em_cache_bytes: 1_234,
            memoria_modificada_bytes: Some(1_000),
            memoria_livre_bytes: Some(1_500),
            ..Default::default()
        };
        assert_eq!(memoria_usada_bytes(&leitura), 5_000);
        assert_eq!(percentual_memoria(&leitura), 50.0);
        assert_eq!(memoria_em_cache_efetiva(&leitura), 3_500);
        leitura.memoria_livre_bytes = None;
        assert_eq!(memoria_usada_bytes(&leitura), 6_000);
        assert_eq!(percentual_memoria(&leitura), 60.0);
        assert_eq!(memoria_em_cache_efetiva(&leitura), 1_234);
    }

// Temperatura da CPU usa o sensor e cai na leitura de desempenho.
#[test]
fn temperatura_cpu_usa_sensor_e_depois_reserva() {
    let mut sensores = SensoresLeitura::default();
    let mut desempenho = DesempenhoLeitura::default();
    assert_eq!(temperatura_cpu_exibida(None, None), None);
    assert_eq!(temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)), None);
    sensores.cpu_tem_temperatura = true;
    sensores.temperatura_cpu = 56.0;
    desempenho.cpu_tem_temperatura = true;
    desempenho.cpu_temperatura = 50.0;
    assert_eq!(
        temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
        Some(56.0)
    );
    sensores.cpu_tem_temperatura = false;
    assert_eq!(
        temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
        Some(50.0)
    );
    desempenho.cpu_tem_temperatura = false;
    assert_eq!(temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)), None);
}

// Temperatura da GPU usa o sensor e cai na leitura de desempenho.
#[test]
fn temperatura_gpu_usa_sensor_e_depois_reserva() {
    let mut sensores = SensoresLeitura::default();
    let mut desempenho = DesempenhoLeitura::default();
    sensores.gpu_tem_temperatura = true;
    sensores.temperatura_gpu = 42.0;
    desempenho.gpu_tem_temperatura = true;
    desempenho.gpu_temperatura = 45.0;
    assert_eq!(
        temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)),
        Some(42.0)
    );
    sensores.gpu_tem_temperatura = false;
    assert_eq!(
        temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)),
        Some(45.0)
    );
    desempenho.gpu_tem_temperatura = false;
    assert_eq!(temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)), None);
}

// Valor zero, negativo ou nao finito e tratado como leitura ausente.
#[test]
fn temperatura_ignora_valor_invalido() {
    let mut sensores = SensoresLeitura::default();
    let mut desempenho = DesempenhoLeitura::default();
    sensores.cpu_tem_temperatura = true;
    sensores.temperatura_cpu = f64::NAN;
    desempenho.cpu_tem_temperatura = true;
    desempenho.cpu_temperatura = 0.0;
    assert_eq!(
        temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
        None
    );
    desempenho.cpu_temperatura = -5.0;
    assert_eq!(
        temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
        None
    );
    sensores.gpu_tem_temperatura = true;
    sensores.temperatura_gpu = 42.0;
    assert_eq!(
        temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)),
        Some(42.0)
    );
}

// Niveis de cor seguem os limiares da versao C#.
#[test]
fn nivel_temperatura_por_faixa() {
    assert_eq!(nivel_temperatura(69.9), 0);
    assert_eq!(nivel_temperatura(70.0), 1);
    assert_eq!(nivel_temperatura(84.9), 1);
    assert_eq!(nivel_temperatura(85.0), 2);
}

// Maior temperatura de disco ignora discos sem leitura valida.
#[test]
fn maior_temperatura_dos_discos_considera_so_validos() {
    let discos = vec![
        DiscoLeitura {
            temperatura_c: 36.0,
            tem_temperatura: true,
            ..Default::default()
        },
        DiscoLeitura {
            temperatura_c: 99.0,
            tem_temperatura: false,
            ..Default::default()
        },
        DiscoLeitura {
            temperatura_c: 41.0,
            tem_temperatura: true,
            ..Default::default()
        },
    ];
    assert_eq!(maior_temperatura_dos_discos(&discos), Some(41.0));
    assert_eq!(maior_temperatura_dos_discos(&[]), None);
    let invalido = vec![DiscoLeitura {
        temperatura_c: f64::NAN,
        tem_temperatura: true,
        ..Default::default()
    }];
    assert_eq!(maior_temperatura_dos_discos(&invalido), None);
}
