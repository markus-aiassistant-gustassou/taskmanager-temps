//! Testes dos filtros das listas de historico.

use crate::modelos_selecao::historico_visivel;
use gt_core::historico_aplicativos::{
    ErroHistorico, HistoricoAplicativosLeitura, ItemHistoricoAplicativo,
    TipoAplicativoHistorico,
};
use gt_core::idioma::{self, erros, telas, Idioma};

use super::{texto_estado_historico, texto_estado_inicializacao};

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

// Inicializacao distingue carregando, base vazia, busca sem resultado e lista com itens.
#[test]
fn inicializacao_estados_nos_quatro_idiomas() {
    for idioma in Idioma::TODOS {
        assert_eq!(
            texto_estado_inicializacao(false, true, 0, idioma),
            idioma::texto(idioma, telas::ESTADO_INI_CARREGANDO)
        );
        assert_eq!(
            texto_estado_inicializacao(true, true, 0, idioma),
            idioma::texto(idioma, telas::ESTADO_INI_VAZIO)
        );
        assert_eq!(
            texto_estado_inicializacao(true, false, 0, idioma),
            idioma::texto(idioma, telas::ESTADO_INI_SEM_BUSCA)
        );
        assert_eq!(texto_estado_inicializacao(true, false, 2, idioma), "");
    }
}

// Base carregada vazia e base filtrada do zero produzem mensagens diferentes.
#[test]
fn inicializacao_distingue_base_vazia_de_busca_sem_resultado() {
    use crate::modelos_selecao::inicializacoes_exibidas;
    use gt_core::configuracao::Configuracao;
    use gt_core::paginas::ItemInicializacao;

    let estado = crate::estado::novo(Configuracao::default(), None, Idioma::Portugues);
    let mut est = estado.borrow_mut();
    est.paginas.ini_carregada = true;
    est.busca = "nao_existe".to_string();
    let exibidos = inicializacoes_exibidas(&est).len();
    assert_eq!(exibidos, 0);
    let estado_vazio = texto_estado_inicializacao(
        est.paginas.ini_carregada,
        est.paginas.ini_ultima.is_empty(),
        exibidos,
        est.idioma,
    );
    assert_eq!(
        estado_vazio,
        idioma::texto(Idioma::Portugues, telas::ESTADO_INI_VAZIO)
    );

    let mut aplicativo = ItemInicializacao::default();
    aplicativo.nome = "Aplicativo".to_string();
    est.paginas.ini_ultima.push(aplicativo);
    let exibidos = inicializacoes_exibidas(&est).len();
    assert_eq!(exibidos, 0);
    let estado_busca = texto_estado_inicializacao(
        est.paginas.ini_carregada,
        est.paginas.ini_ultima.is_empty(),
        exibidos,
        est.idioma,
    );
    assert_eq!(
        estado_busca,
        idioma::texto(Idioma::Portugues, telas::ESTADO_INI_SEM_BUSCA)
    );
    assert_ne!(estado_vazio, estado_busca);
}

// Historico cobre carregando, base vazia, busca sem resultado e erro.
#[test]
fn historico_estados_de_lista() {
    let vazia = HistoricoAplicativosLeitura::default();
    let com_item = HistoricoAplicativosLeitura {
        itens: vec![item("whatsapp", "WhatsApp", TipoAplicativoHistorico::Pacote)],
        ..Default::default()
    };
    let erro = ErroHistorico::Falha("Acesso negado".to_string());
    for idioma in Idioma::TODOS {
        assert_eq!(
            texto_estado_historico(None, None, 0, idioma),
            idioma::texto(idioma, telas::ESTADO_HISTORICO_LENDO)
        );
        assert_eq!(
            texto_estado_historico(Some(&vazia), None, 0, idioma),
            idioma::texto(idioma, telas::ESTADO_HISTORICO_VAZIO)
        );
        assert_eq!(
            texto_estado_historico(Some(&com_item), None, 0, idioma),
            idioma::texto(idioma, telas::ESTADO_HISTORICO_SEM_BUSCA)
        );
        assert_eq!(texto_estado_historico(Some(&com_item), None, 1, idioma), "");
        assert_eq!(
            texto_estado_historico(None, Some(&erro), 0, idioma),
            idioma::texto(idioma, erros::ERRO_HISTORICO_FALHA)
        );
    }
}
