//! Testes dos filtros das listas de historico.

use crate::modelos_selecao::historico_visivel;
use gt_core::historico_aplicativos::{
    ErroHistorico, ItemHistoricoAplicativo, TipoAplicativoHistorico,
};
use gt_core::idioma::{self, erros, Idioma};

use super::texto_estado_historico;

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

// O indice exibido do historico acompanha a chave do aplicativo ao reordenar.
#[test]
fn indice_historico_acompanha_a_chave() {
    use gt_core::configuracao::Configuracao;
    use gt_core::historico_aplicativos::HistoricoAplicativosLeitura;
    use gt_core::idioma::Idioma;

    use crate::ordenacao::OrdenacaoPagina;

    let mut zeta = item("zeta", "Zeta", TipoAplicativoHistorico::Programa);
    zeta.cpu_segundos = 10.0;
    let mut beta = item("beta", "Beta", TipoAplicativoHistorico::Programa);
    beta.cpu_segundos = 1.0;
    let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
    let mut est = estado.borrow_mut();
    est.paginas.hist_ultima = Some(HistoricoAplicativosLeitura {
        desde_unix: 0,
        inclui_contas_sistema: false,
        itens: vec![zeta, beta],
    });
    assert_eq!(crate::modelos_selecao::indice_historico(&est, "beta"), 1);
    est.paginas.ordenacao_historico = OrdenacaoPagina::padrao("nome", false);
    assert_eq!(crate::modelos_selecao::indice_historico(&est, "beta"), 0);
}

// A busca considera o nome curto e o nome de exibicao.
#[test]
fn busca_olha_nome_e_exibicao() {
    let pacote = item("whatsapp", "WhatsApp", TipoAplicativoHistorico::Pacote);
    assert!(historico_visivel(&pacote, false, "whats"));
    assert!(historico_visivel(&pacote, false, "WHATSAPP"));
    assert!(!historico_visivel(&pacote, false, "firefox"));
}

// Recurso ausente no Windows mostra a mensagem de indisponivel, nao a de falha.
#[test]
fn historico_indisponivel_mostra_recurso_ausente() {
    let estado =
        crate::estado::novo(gt_core::configuracao::Configuracao::default(), None, Idioma::Portugues);
    let mut est = estado.borrow_mut();
    est.paginas.hist_erro = Some(ErroHistorico::Indisponivel("srumapi.dll ausente".to_string()));
    let texto = texto_estado_historico(
        est.paginas.hist_ultima.as_ref(),
        est.paginas.hist_erro.as_ref(),
        0,
        est.idioma,
    );
    assert_eq!(
        texto,
        idioma::texto(Idioma::Portugues, erros::ERRO_HISTORICO_INDISPONIVEL)
    );
    assert_ne!(texto, idioma::texto(Idioma::Portugues, erros::ERRO_HISTORICO_FALHA));
}

// Falha ao consultar o SRUM mostra a mensagem de falha, nao a de recurso ausente.
#[test]
fn historico_falha_ao_consultar_mostra_falha() {
    let estado =
        crate::estado::novo(gt_core::configuracao::Configuracao::default(), None, Idioma::Ingles);
    let mut est = estado.borrow_mut();
    est.paginas.hist_erro = Some(ErroHistorico::Falha("Acesso negado".to_string()));
    let texto = texto_estado_historico(
        est.paginas.hist_ultima.as_ref(),
        est.paginas.hist_erro.as_ref(),
        0,
        est.idioma,
    );
    assert_eq!(texto, idioma::texto(Idioma::Ingles, erros::ERRO_HISTORICO_FALHA));
    assert_ne!(
        texto,
        idioma::texto(Idioma::Ingles, erros::ERRO_HISTORICO_INDISPONIVEL)
    );
}
