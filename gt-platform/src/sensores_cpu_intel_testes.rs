//! Testes do leitor de processador Intel.

use super::*;

// Monta um registro de relacao do Windows com um grupo e a mascara informada.
fn registro_relacao(relacao: u32, mascara: usize) -> Vec<u8> {
    let tamanho = DESLOC_MASCARAS + std::mem::size_of::<GroupAffinity>();
    let mut registro = vec![0u8; tamanho];
    registro[0..4].copy_from_slice(&relacao.to_le_bytes());
    registro[4..8].copy_from_slice(&(tamanho as u32).to_le_bytes());
    registro[DESLOC_GRUPOS..DESLOC_GRUPOS + 2].copy_from_slice(&1u16.to_le_bytes());
    let bytes = mascara.to_le_bytes();
    registro[DESLOC_MASCARAS..DESLOC_MASCARAS + bytes.len()].copy_from_slice(&bytes);
    registro
}

// Sem Hyper-Threading todos os nucleos aparecem; com HT nao ha duplicacao.
// Outras relacoes sao ignoradas, registro cortado encerra e mascara zero nao le.
#[test]
fn topologia_conta_nucleos_sem_duplicar_ht() {
    let mut sem_ht = Vec::new();
    for logico in 0..4usize {
        sem_ht.extend_from_slice(&registro_relacao(0, 1usize << logico));
    }
    let nucleos = interpretar_topolologia(&sem_ht);
    assert_eq!(nucleos.len(), 4);
    let bits: Vec<u16> = nucleos
        .iter()
        .filter_map(|n| n.processador_logico().map(|(_, bit)| bit))
        .collect();
    assert_eq!(bits, vec![0, 1, 2, 3]);

    let mut com_ht = Vec::new();
    com_ht.extend_from_slice(&registro_relacao(0, 0b0000_0011));
    com_ht.extend_from_slice(&registro_relacao(0, 0b0000_1100));
    let nucleos = interpretar_topolologia(&com_ht);
    assert_eq!(nucleos.len(), 2);
    let bits: Vec<u16> = nucleos
        .iter()
        .filter_map(|n| n.processador_logico().map(|(_, bit)| bit))
        .collect();
    assert_eq!(bits, vec![0, 2]);
    let mut buffer = registro_relacao(2, 0b1111);
    buffer.extend_from_slice(&registro_relacao(0, 0b1));
    buffer.extend_from_slice(&registro_relacao(0, 0b10)[..10]);
    let nucleos = interpretar_topolologia(&buffer);
    assert_eq!(nucleos.len(), 1);
    assert_eq!(nucleos[0].mascara, 1);
    let vazio = NucleoFisico { grupo: 0, mascara: 0 };
    assert_eq!(vazio.processador_logico(), None);
    assert_eq!(afinidade_do_nucleo(vazio), None);
    let afinidade = afinidade_do_nucleo(NucleoFisico { grupo: 1, mascara: 0b1100 }).unwrap();
    assert_eq!(afinidade.grupo, 1);
    assert_eq!(afinidade.mascara, 0b0100);
}

// Tensao do MSR_PERF_STATUS usa VID em EDX[15:0] em unidades de 1/8192 V.
#[test]
fn tensao_de_perf_status_usa_vid_em_edx() {
    // EDX = 0x2000 -> VID 8192 -> 1,0 V; EAX com bits altos nao interfere.
    assert_eq!(tensao_de_perf_status((0x2000u64 << 32) | 0x1234_5678), Some(1.0));
    // Bits acima de EDX[15:0] sao ignorados.
    assert_eq!(tensao_de_perf_status(0xFFFF_2000u64 << 32), Some(1.0));
    // EDX = 0x1800 -> 0,75 V.
    assert_eq!(tensao_de_perf_status(0x1800u64 << 32), Some(0.75));
    // VID zero ou tensao fora da faixa plausivel nao vira leitura.
    assert_eq!(tensao_de_perf_status(0x0000_0000_FFFF_FFFF), None);
    assert_eq!(tensao_de_perf_status(0x0000_FFFF_0000_0000), None);
    // Frequencia do MSR_PERF_STATUS usa o multiplicador em EAX[15:8].
    assert_eq!(frequencia_de_perf_status(0x1E00), Some(3.0));
    assert_eq!(frequencia_de_perf_status(0), None);
}

// A topologia real traz pelo menos um nucleo e nao mais nucleos que logicos.
#[test]
fn topologia_real_conta_nucleos() {
    let nucleos = nucleos_fisicos_sistema();
    assert!(!nucleos.is_empty(), "GetLogicalProcessorInformationEx sem nucleos");
    assert!(nucleos.iter().all(|n| n.mascara != 0));
    let logicos: u32 = nucleos.iter().map(|n| n.mascara.count_ones()).sum();
    assert!(logicos >= nucleos.len() as u32);
}

// Modulo IntelMSR embutido nao esta vazio.
#[test]
fn modulo_embutido_nao_esta_vazio() {
    assert!(MODULO.len() > 1000);
}

// A lista preserva ids, nomes, ordem e a temperatura principal do pacote.
#[test]
fn monta_sensores_com_pacote_e_distancias() {
    let (sensores, pacote) = montar_sensores(100.0, &[Some(50.0), Some(60.0), None], Some(55.0));
    let ids: Vec<&str> = sensores.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "cpu/core-max",
            "cpu/core-avg",
            "cpu/core-1",
            "cpu/core-2",
            "cpu/package",
            "cpu/core-1-dist",
            "cpu/core-2-dist"
        ]
    );
    assert_eq!(sensores[0].valor, 60.0);
    assert_eq!(sensores[1].valor, 55.0);
    assert_eq!(sensores[4].nome, "CPU Package");
    assert_eq!(sensores[4].valor, 55.0);
    assert_eq!(sensores[5].valor, 50.0);
    assert_eq!(sensores[6].valor, 40.0);
    assert_eq!(pacote, Some(55.0));
}

// Sem pacote, a temperatura principal vira o maior nucleo valido.
#[test]
fn monta_sensores_sem_pacote_usa_maior_nucleo() {
    let (sensores, pacote) = montar_sensores(100.0, &[Some(70.0), Some(60.0)], None);
    assert_eq!(pacote, Some(70.0));
    assert!(sensores.iter().all(|s| s.id != "cpu/package"));
    assert_eq!(sensores.len(), 6);
}

// Nucleo ausente ou acima de 125 nao gera sensor nem temperatura principal.
#[test]
fn monta_sensores_ignora_valores_invalidos() {
    let (sensores, pacote) = montar_sensores(100.0, &[None, Some(130.0)], None);
    assert!(sensores.is_empty());
    assert_eq!(pacote, None);
}
