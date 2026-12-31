//! Testes dos filtros das listas de historico.

use super::historico_visivel;
use gt_core::historico_aplicativos::{
    ItemHistoricoAplicativo, TipoAplicativoHistorico,
};

/// Item sintetico com nome curto e nome de exibicao.
fn item(nome: &str, exibicao: &str, tipo: TipoAplicativoHistorico) -> ItemHistoricoAplicativo {
    ItemHistoricoAplicativo {
        chave: nome.to_string(),
        nome: nome.to_string(),
        nome_exibicao: exibicao.to_string(),
        tipo,
        caminho_imagem: String::new(),
        cpu_segundos: 0.0,
        bytes_enviados: 0,
        bytes_recebidos: 0,
        bytes_notificacoes: 0,
    }
}

// Opcao desligada deixa so pacotes; ligada inclui programas e servicos.
#[test]
fn filtro_por_tipo_respeita_a_opcao() {
    let pacote = item("whatsapp", "WhatsApp", TipoAplicativoHistorico::Pacote);
    let programa = item("firefox", "Firefox", TipoAplicativoHistorico::Programa);
    let servico = item("wuauserv", "Windows Update", TipoAplicativoHistorico::Servico);
    assert!(historico_visivel(&pacote, false, ""));
    assert!(!historico_visivel(&programa, false, ""));
    assert!(!historico_visivel(&servico, false, ""));
    assert!(historico_visivel(&programa, true, ""));
    assert!(historico_visivel(&servico, true, ""));
}

// A busca considera o nome curto e o nome de exibicao.
#[test]
fn busca_olha_nome_e_exibicao() {
    let pacote = item("whatsapp", "WhatsApp", TipoAplicativoHistorico::Pacote);
    assert!(historico_visivel(&pacote, false, "whats"));
    assert!(historico_visivel(&pacote, false, "WHATSAPP"));
    assert!(!historico_visivel(&pacote, false, "firefox"));
}
