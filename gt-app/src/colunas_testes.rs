use super::*;
use gt_core::configuracao::Configuracao;

// Chave de coluna junta pagina e coluna com ponto.
#[test]
fn chave_usa_pagina_e_coluna() {
    assert_eq!(chave_coluna("processos", "nome"), "processos.nome");
    assert_eq!(chave_coluna("servicos", "tipo_inicio"), "servicos.tipo_inicio");
}

// Largura positiva e arredondada e guardada na chave da coluna.
#[test]
fn largura_positiva_arredonda_e_guarda() {
    let mut config = Configuracao::default();
    assert!(registrar_largura(&mut config, "processos", "nome", 120.6));
    assert_eq!(config.larguras_colunas.get("processos.nome"), Some(&121));
}

// Larguras fora da faixa sao limitadas ao minimo e ao maximo.
#[test]
fn largura_e_limitada_ao_minimo_e_ao_maximo() {
    let mut config = Configuracao::default();
    assert!(registrar_largura(&mut config, "processos", "cpu", 5.0));
    assert_eq!(
        config.larguras_colunas.get("processos.cpu"),
        Some(&LARGURA_COLUNA_MINIMA)
    );
    assert!(registrar_largura(&mut config, "processos", "cpu", 9999.0));
    assert_eq!(
        config.larguras_colunas.get("processos.cpu"),
        Some(&LARGURA_COLUNA_MAXIMA)
    );
}

// Zero ou valor negativo remove a personalizacao; remover de novo nao muda nada.
#[test]
fn zero_ou_negativo_remove_a_personalizacao() {
    let mut config = Configuracao::default();
    registrar_largura(&mut config, "processos", "disco", 150.0);
    assert!(registrar_largura(&mut config, "processos", "disco", 0.0));
    assert!(!config.larguras_colunas.contains_key("processos.disco"));
    assert!(!registrar_largura(&mut config, "processos", "disco", 0.0));
    registrar_largura(&mut config, "processos", "rede", 150.0);
    assert!(registrar_largura(&mut config, "processos", "rede", -3.0));
    assert!(!config.larguras_colunas.contains_key("processos.rede"));
}

// Repetir a mesma largura nao conta como mudanca.
#[test]
fn largura_igual_nao_muda() {
    let mut config = Configuracao::default();
    assert!(registrar_largura(&mut config, "processos", "memoria", 180.0));
    assert!(!registrar_largura(&mut config, "processos", "memoria", 180.0));
}

// Valores nao finitos sao ignorados sem tocar na configuracao.
#[test]
fn largura_invalida_e_ignorada() {
    let mut config = Configuracao::default();
    assert!(!registrar_largura(&mut config, "processos", "status", f32::NAN));
    assert!(!registrar_largura(
        &mut config,
        "processos",
        "status",
        f32::INFINITY
    ));
    assert!(config.larguras_colunas.is_empty());
}
