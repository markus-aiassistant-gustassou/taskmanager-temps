use super::*;

/// Leitura sintetica com memoria total, disponivel e composicao.
fn leitura_memoria() -> DesempenhoLeitura {
    DesempenhoLeitura {
        memoria_total_bytes: 10_000,
        memoria_disponivel_bytes: 4_000,
        memoria_em_uso_bytes: 6_000,
        memoria_modificada_bytes: Some(1_000),
        memoria_livre_bytes: Some(1_500),
        ..Default::default()
    }
}

// A composicao tem as quatro partes e cada fracao comeca onde a anterior terminou.
#[test]
fn composicao_da_memoria_tem_quatro_segmentos() {
    let dados = informacoes_memoria(Idioma::Portugues, &leitura_memoria(), None);
    assert_eq!(dados.composicao.len(), 4);
    assert_eq!(dados.composicao[0].rotulo, "Em uso");
    assert_eq!(dados.composicao[0].inicio, 0.0);
    assert!((dados.composicao[0].fracao - 0.5).abs() < 0.0001);
    let soma: f32 = dados.composicao.iter().map(|segmento| segmento.fracao).sum();
    assert!((soma - 1.0).abs() < 0.001, "soma={soma}");
    assert!((dados.composicao[3].inicio + dados.composicao[3].fracao - 1.0).abs() < 0.001);
}

// Sem os contadores auxiliares a barra nao e inventada.
#[test]
fn composicao_ausente_nao_vira_barra() {
    let mut leitura = leitura_memoria();
    leitura.memoria_livre_bytes = None;
    let dados = informacoes_memoria(Idioma::Portugues, &leitura, None);
    assert!(dados.composicao.is_empty());
}

// Nome de rede curto vira titulo e o maior fica no subtitulo, sem repetir igual.
#[test]
fn textos_de_rede_nao_repetem_o_mesmo_nome() {
    let rede = AdaptadorRedeLeitura {
        nome: "Rede A".to_string(),
        descricao: "Rede A".to_string(),
        ..Default::default()
    };
    assert_eq!(
        textos_rede(&rede, Idioma::Portugues),
        ("Rede A".to_string(), String::new())
    );
    let rede = AdaptadorRedeLeitura {
        nome: "Wi-Fi".to_string(),
        descricao: "Intel Wi-Fi 6 AX201".to_string(),
        ..Default::default()
    };
    assert_eq!(
        textos_rede(&rede, Idioma::Portugues),
        ("Wi-Fi".to_string(), "Intel Wi-Fi 6 AX201".to_string())
    );
}

// Cache sem leitura vira traco, em vez de zero KB.
#[test]
fn cache_zero_aparece_como_traco() {
    let info = InfoSistema {
        cache_l1_kb: 0.0,
        cache_l2_kb: 1536.0,
        cache_l3_kb: 0.0,
        ..Default::default()
    };
    let leitura = DesempenhoLeitura::default();
    let dados = informacoes_cpu(Idioma::Portugues, &leitura, Some(&info), None);
    let valor = |rotulo: &str| {
        dados
            .detalhes
            .iter()
            .find(|linha| linha.rotulo.to_string() == rotulo)
            .map(|linha| linha.valor.to_string())
            .unwrap_or_default()
    };
    assert_eq!(valor("Cache L1"), "—");
    assert_eq!(valor("Cache L2"), "1,5 MB");
    assert_eq!(valor("Cache L3"), "—");
}
