//! Ligacao do idioma ativo com a interface e os textos fixos do app.

use gt_core::idioma::{self, Idioma, base, config, erros, telas};
use slint::{ComponentHandle, SharedString};

use crate::estado::EstadoApp;
use crate::estado_paginas::StatusAtualizacao;
use crate::{Dados, MainWindow};

/// Converte um texto comum em texto compartilhado da interface.
fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Registra o callback puro que traduz textos fixos do Slint.
pub fn registrar(ui: &MainWindow) {
    let dados = ui.global::<Dados>();
    dados.on_traduzir(|codigo, chave| {
        let idioma = idioma::idioma_por_tag(codigo.as_str()).unwrap_or(Idioma::Portugues);
        SharedString::from(idioma::texto(idioma, chave.as_str()))
    });
}

/// Texto do estado atual da atualizacao no idioma pedido.
pub fn status_texto(idioma: Idioma, status: &StatusAtualizacao) -> String {
    match status {
        StatusAtualizacao::Inicial => {
            idioma::texto(idioma, config::CONFIG_STATUS_INICIAL).to_string()
        }
        StatusAtualizacao::Verificando => {
            idioma::texto(idioma, config::CONFIG_STATUS_VERIFICANDO).to_string()
        }
        StatusAtualizacao::Disponivel { versao, instalado } => {
            let chave = if *instalado {
                erros::ATUALIZACAO_DISPONIVEL
            } else {
                erros::ATUALIZACAO_DISPONIVEL_PORTATIL
            };
            idioma::formatar(idioma, chave, &[versao])
        }
        StatusAtualizacao::MaisRecente { versao, instalado } => {
            let chave = if *instalado {
                erros::ATUALIZACAO_MAIS_RECENTE
            } else {
                erros::ATUALIZACAO_MAIS_RECENTE_PORTATIL
            };
            idioma::formatar(idioma, chave, &[versao])
        }
        StatusAtualizacao::Baixando {
            versao,
            porcentagem,
        } => idioma::formatar(
            idioma,
            erros::ATUALIZACAO_BAIXANDO,
            &[versao, &porcentagem.to_string()],
        ),
        StatusAtualizacao::Instalando => {
            idioma::texto(idioma, erros::ATUALIZACAO_INSTALANDO).to_string()
        }
        StatusAtualizacao::FalhaInstalar => {
            idioma::texto(idioma, erros::ATUALIZACAO_FALHA_INSTALAR).to_string()
        }
        StatusAtualizacao::FalhaGenerica => {
            idioma::texto(idioma, erros::ATUALIZACAO_FALHA_GENERICA).to_string()
        }
        StatusAtualizacao::Erro(erro) => erro.mensagem(idioma),
    }
}

/// Atualiza a linha de status de atualizacao na tela.
pub fn aplicar_status(dados: &Dados, idioma: Idioma, status: &StatusAtualizacao) {
    dados.set_atualizacao_status(texto(status_texto(idioma, status)));
}

/// Atualiza os textos do menu e da dica da bandeja.
pub fn textos_bandeja(est: &EstadoApp) {
    if let Some(bandeja) = est.bandeja.as_ref() {
        bandeja.definir_textos(
            idioma::texto(est.idioma, base::BANDEJA_ABRIR),
            idioma::texto(est.idioma, base::BANDEJA_SAIR),
            idioma::texto(est.idioma, base::BASE_APP_NOME),
        );
    }
}

/// Atualiza a dica da bandeja quando o texto com CPU e sensor muda.
pub fn atualizar_dica_bandeja(est: &mut EstadoApp) {
    let texto = crate::dica_bandeja::texto_do_estado(est);
    if texto == est.paginas.dica_bandeja_atual {
        return;
    }
    est.paginas.dica_bandeja_atual = texto.clone();
    if let Some(bandeja) = est.bandeja.as_ref() {
        bandeja.definir_dica(&texto);
    }
}

/// Avalia o sensor mais quente e avisa uma vez por cruzamento do limite.
pub fn verificar_alerta_bandeja(est: &mut EstadoApp) {
    let limite = est.config.limite_alerta_efetivo();
    let achado = est
        .paginas
        .sen_ultima
        .as_ref()
        .and_then(|leitura| crate::modelos_temperaturas::mais_quente(leitura));
    let valor = achado.as_ref().map(|(_, _, valor)| *valor);
    if !est.paginas.alerta.avaliar(limite, valor) {
        return;
    }
    if let (Some(limite), Some((_, nome, valor))) = (limite, achado) {
        if let Some(bandeja) = est.bandeja.as_ref() {
            let titulo =
                idioma::texto(est.idioma, gt_core::idioma::telas::ALERTA_TEMP_TITULO);
            let corpo =
                crate::alerta_temperatura::mensagem(est.idioma, &nome, valor, limite);
            bandeja.avisar(&titulo, &corpo);
        }
    }
}

/// Aplica o idioma efetivo e os textos fixos que o app controla.
pub fn aplicar_textos_gerais(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    dados.set_idioma(texto(est.idioma.codigo()));
    let preferencia = idioma::normalizar_preferencia(&est.config.idioma);
    dados.set_config_idioma(texto(preferencia));
    dados.set_fonte_interface(texto(est.idioma.fonte()));
    if est.paginas.selecionado.is_none() {
        dados.set_detalhe_titulo(texto(idioma::texto(
            est.idioma,
            telas::DETALHE_TITULO_INICIAL,
        )));
    }
    let versao = idioma::formatar(
        est.idioma,
        config::CONFIG_VERSAO_INSTALADA,
        &[env!("CARGO_PKG_VERSION")],
    );
    dados.set_versao_instalada(texto(versao));
    aplicar_status(&dados, est.idioma, &est.paginas.atualizacao_status);
    textos_bandeja(est);
}

/// Refaz os textos da pagina visivel depois de trocar o idioma.
fn reaplicar_pagina(ui: &MainWindow, est: &mut EstadoApp) {
    match est.pagina {
        0 => crate::modelos_listas::definir_processos(ui, est),
        1 => crate::modelos_desempenho_cartoes::definir_desempenho(ui, est),
        2 => crate::modelos_temperaturas::definir_temperaturas(ui, est),
        3 => crate::modelos_listas::definir_historico(ui, est),
        4 => crate::modelos_listas::definir_inicializacao(ui, est),
        5 => crate::modelos_listas::definir_usuarios(ui, est),
        6 => crate::modelos_listas::definir_detalhes(ui, est),
        7 => crate::modelos_listas::definir_servicos(ui, est),
        _ => {}
    }
}

/// Salva a preferencia e aplica o novo idioma sem reiniciar.
pub fn definir_idioma(ui: &MainWindow, est: &mut EstadoApp, preferencia: &str) {
    if !ui.global::<Dados>().get_dialogo_tipo().is_empty() {
        crate::dialogos::fechar_dialogo(ui, est);
    }
    if ui.global::<Dados>().get_menu_visivel() {
        crate::dialogos::fechar_menu(ui, est);
    }
    est.config.idioma = idioma::normalizar_preferencia(preferencia);
    crate::callbacks_atualizacao::salvar_config(est);
    let tag_sistema = gt_platform::idioma_sistema::tag_do_idioma_do_windows();
    let novo = idioma::resolver(&est.config.idioma, &tag_sistema);
    let mudou = novo != est.idioma;
    est.idioma = novo;
    aplicar_textos_gerais(ui, est);
    if mudou {
        reaplicar_pagina(ui, est);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use gt_platform::atualizador::ErroAtualizacao;

    // Status usa texto traduzido e valores formatados.
    #[test]
    fn status_em_cada_idioma() {
        assert_eq!(
            status_texto(Idioma::Portugues, &StatusAtualizacao::Inicial),
            "Toque em Verificar atualizações para procurar uma versão nova no GitHub."
        );
        assert_eq!(
            status_texto(Idioma::Ingles, &StatusAtualizacao::Verificando),
            "Checking for updates on GitHub..."
        );
        assert_eq!(
            status_texto(
                Idioma::Ingles,
                &StatusAtualizacao::Baixando {
                    versao: "1.2.3".to_string(),
                    porcentagem: 40,
                }
            ),
            "Downloading version 1.2.3... 40%"
        );
        assert_eq!(
            status_texto(
                Idioma::Espanhol,
                &StatusAtualizacao::Erro(ErroAtualizacao::VerificarHttp(503))
            ),
            "No se pudieron buscar actualizaciones ahora (HTTP 503). Vuelva a intentarlo en unos instantes."
        );
    }

    // Toda chave usada nos arquivos .slint precisa existir no catalogo.
    #[test]
    fn chaves_da_interface_existem() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
        let mut total = 0usize;
        for entrada in std::fs::read_dir(&dir).expect("pasta ui") {
            let caminho = entrada.expect("entrada").path();
            if caminho.extension().and_then(|ext| ext.to_str()) != Some("slint") {
                continue;
            }
            let conteudo = std::fs::read_to_string(&caminho).expect("ler slint");
            let marcador = "Dados.traduzir(Dados.idioma, \"";
            let mut restante = conteudo.as_str();
            while let Some(inicio) = restante.find(marcador) {
                let depois = &restante[inicio + marcador.len()..];
                let fim = depois.find('"').expect("fim da chave");
                let chave = &depois[..fim];
                assert!(
                    gt_core::idioma::chave_existe(chave),
                    "chave ausente no catalogo: {chave} em {}",
                    caminho.display()
                );
                total += 1;
                restante = &depois[fim..];
            }
        }
        assert!(total > 50, "poucas chaves encontradas: {total}");
    }
}
