//! Testes puros do retrato de módulos e da tolerância do campo Modulos.

use super::*;
use crate::configuracao::Configuracao;
use std::collections::BTreeMap;

/// Monta um mapa cru com os pares informados.
fn mapa(pares: &[(&str, bool)]) -> BTreeMap<String, bool> {
    pares.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

/// Mapa vazio liga tudo no padrão de fábrica.
#[test]
fn padrao_vazio_usa_padrao_de_cada_modulo() {
    let retrato = ModulosEfetivos::montar(&BTreeMap::new());
    for id in ModuloId::TODOS {
        assert_eq!(retrato.ligado(*id), id.padrao(), "chave {}", id.chave());
    }
    assert!(retrato.ligado(ModuloId::PaginaProcessos));
    assert!(!retrato.ligado(ModuloId::ColunaGpuMemoria));
    assert!(!retrato.ligado(ModuloId::ColunaGpuMotor));
}

/// Pai desligado desliga o filho efetivo sem apagar o valor cru guardado.
#[test]
fn pai_desligado_preserva_valor_cru_do_filho() {
    let cru_desligado = mapa(&[
        (ModuloId::Bandeja.chave(), false),
        (ModuloId::BandejaDica.chave(), false),
    ]);
    let retrato = ModulosEfetivos::montar(&cru_desligado);
    assert!(!retrato.ligado(ModuloId::BandejaDica));
    assert!(!valor_cru(&cru_desligado, ModuloId::BandejaDica));
    // Filho sem chave propria: cru segue o padrao ligado, efetivo desliga pelo pai.
    let so_pai = mapa(&[(ModuloId::Bandeja.chave(), false)]);
    assert!(valor_cru(&so_pai, ModuloId::BandejaDica));
    assert!(!ModulosEfetivos::montar(&so_pai).ligado(ModuloId::BandejaDica));
    // Religar o pai devolve a escolha anterior do filho.
    let religado = mapa(&[(ModuloId::BandejaDica.chave(), false)]);
    assert!(!ModulosEfetivos::montar(&religado).ligado(ModuloId::BandejaDica));
    assert!(ModulosEfetivos::montar(&BTreeMap::new()).ligado(ModuloId::BandejaDica));
}

/// Pelo menos uma das duas listas de processos fica efetiva.
#[test]
fn nucleo_exige_uma_lista_de_processos() {
    assert!(nucleo_ok(&BTreeMap::new()));
    assert!(!nucleo_ok(&mapa(&[
        (ModuloId::PaginaProcessos.chave(), false),
        (ModuloId::PaginaDetalhes.chave(), false),
    ])));
    assert!(nucleo_ok(&mapa(&[(
        ModuloId::PaginaProcessos.chave(),
        false
    )])));
    assert!(nucleo_ok(&mapa(&[(
        ModuloId::PaginaDetalhes.chave(),
        false
    )])));
}

/// Chave desconhecida e valor nao booleano no JSON nao derrubam a leitura.
#[test]
fn json_com_chave_desconhecida_e_valor_invalido_carrega() {
    let texto = r#"{"Tema":"Claro","Modulos":{"ChaveInventada":true,"PaginaProcessos":"sim","Bandeja":false,"ColunaGpuMotor":null}}"#;
    let config: Configuracao = serde_json::from_str(texto).expect("json tolerante");
    assert_eq!(config.tema, "Claro");
    assert_eq!(config.modulos.get("ChaveInventada"), Some(&true));
    assert!(!config.modulos.contains_key("PaginaProcessos"));
    assert!(!config.modulos.contains_key("ColunaGpuMotor"));
    let retrato = config.modulos_efetivos();
    assert!(retrato.ligado(ModuloId::PaginaProcessos));
    assert!(!retrato.ligado(ModuloId::Bandeja));
    assert!(!retrato.ligado(ModuloId::ColunaGpuMotor));
}

/// O campo Modulos volta na gravacao com a chave crua de cada modulo.
#[test]
fn modulos_ida_e_volta_no_json() {
    let mut config = Configuracao::default();
    config.definir_modulo(ModuloId::PaginaServicos, false);
    config.definir_modulo(ModuloId::IconesProcessos, false);
    let texto = serde_json::to_string(&config).expect("serializa");
    let outra: Configuracao = serde_json::from_str(&texto).expect("relê");
    assert_eq!(outra.modulos, config.modulos);
    assert!(!outra.modulos_efetivos().ligado(ModuloId::PaginaServicos));
    assert!(!outra.modulos_efetivos().ligado(ModuloId::ServicoIniciar));
    assert!(outra.modulos_efetivos().ligado(ModuloId::ServicoParar) == false);
}

/// Pagina salva desligada cai para a primeira efetiva na ordem de reserva.
#[test]
fn pagina_reserva_segue_a_ordem_de_fallback() {
    let vazio = ModulosEfetivos::montar(&BTreeMap::new());
    assert_eq!(pagina_reserva(&vazio, "Servicos"), "Servicos");
    assert_eq!(pagina_reserva(&vazio, "NomeInventado"), "Processos");
    let sem_processos = ModulosEfetivos::montar(&mapa(&[(
        ModuloId::PaginaProcessos.chave(),
        false,
    )]));
    assert_eq!(pagina_reserva(&sem_processos, "Processos"), "Detalhes");
    assert_eq!(pagina_reserva(&sem_processos, "Desempenho"), "Desempenho");
    let sem_listas = ModulosEfetivos::montar(&mapa(&[
        (ModuloId::PaginaProcessos.chave(), false),
        (ModuloId::PaginaDetalhes.chave(), false),
    ]));
    assert_eq!(pagina_reserva(&sem_listas, "Processos"), "Desempenho");
    let quase_tudo = ModulosEfetivos::montar(&mapa(&[
        (ModuloId::PaginaProcessos.chave(), false),
        (ModuloId::PaginaDetalhes.chave(), false),
        (ModuloId::PaginaDesempenho.chave(), false),
    ]));
    assert_eq!(pagina_reserva(&quase_tudo, "Processos"), "Configuracoes");
    assert_eq!(pagina_reserva(&quase_tudo, "Configuracoes"), "Configuracoes");
}

/// Cada modulo tem chave estavel unica e indice proprio no retrato.
#[test]
fn chaves_sao_unicas_e_roundtrip() {
    assert_eq!(ModuloId::TODOS.len(), 44);
    let mut vistas = std::collections::BTreeSet::new();
    for (indice, id) in ModuloId::TODOS.iter().enumerate() {
        assert!(vistas.insert(id.chave()), "chave repetida {}", id.chave());
        assert_eq!(ModuloId::de_chave(id.chave()), Some(*id));
        assert_eq!(id.indice(), indice);
        assert!(id.chave().is_ascii());
        assert!(!id.chave().contains(' '));
    }
    assert_eq!(ModuloId::de_chave("NaoExiste"), None);
}
