//! Texto CSV do historico de aplicativos.

use gt_core::formatacao;
use gt_core::historico_aplicativos::ItemHistoricoAplicativo;
use gt_core::idioma::{base, Idioma};

/// Um campo do CSV. Inicios que o Excel interpreta como formula (`=`, `+`,
/// `-`, `@`, tab e CR) recebem um apostrofo na frente para virar texto; depois
/// o campo e envolvido em aspas quando tem virgula, aspa ou quebra.
fn campo(valor: &str) -> String {
    let inicio_perigoso = valor
        .chars()
        .next()
        .is_some_and(|primeiro| matches!(primeiro, '=' | '+' | '-' | '@' | '\t' | '\r'));
    let texto = if inicio_perigoso {
        format!("'{valor}")
    } else {
        valor.to_string()
    };
    if texto.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", texto.replace('"', "\"\""))
    } else {
        texto
    }
}

/// CSV completo do historico exibido, com BOM para abrir bem no Excel.
pub fn csv_historico(itens: &[ItemHistoricoAplicativo], idioma: Idioma) -> String {
    let mut linhas = vec![vec![
        campo(gt_core::idioma::texto(idioma, base::COLUNA_NOME)),
        campo(gt_core::idioma::texto(idioma, base::COLUNA_TEMPO_CPU)),
        campo(gt_core::idioma::texto(idioma, base::COLUNA_REDE)),
        campo(gt_core::idioma::texto(idioma, base::COLUNA_NOTIFICACOES)),
    ]
    .join(",")];
    for item in itens {
        let nome = if item.nome_exibicao.is_empty() {
            item.nome.clone()
        } else {
            item.nome_exibicao.clone()
        };
        linhas.push(
            vec![
                campo(&nome),
                campo(&formatacao::tempo_cpu(item.cpu_segundos)),
                campo(&formatacao::uso_mb(item.bytes_rede(), idioma)),
                campo(&formatacao::uso_mb(item.bytes_notificacoes, idioma)),
            ]
            .join(","),
        );
    }
    format!("\u{feff}{}\r\n", linhas.join("\r\n"))
}

/// Exporta o historico exibido para o arquivo escolhido no seletor do Windows.
pub fn executar(ui: &crate::MainWindow, est: &mut crate::estado::EstadoApp) {
    use slint::ComponentHandle;

    let itens: Vec<ItemHistoricoAplicativo> =
        crate::modelos_selecao::historico_exibidos(est).into_iter().cloned().collect();
    if itens.is_empty() {
        return;
    }
    let titulo = gt_core::idioma::texto(est.idioma, base::ACAO_EXPORTAR_CSV);
    let filtro = "CSV (*.csv)\u{0}*.csv\u{0}";
    let Some(caminho) =
        gt_platform::salvar_arquivo::salvar_arquivo(&titulo, filtro, "historico.csv")
    else {
        return;
    };
    let ok = std::fs::write(&caminho, csv_historico(&itens, est.idioma)).is_ok();
    let chave = if ok {
        gt_core::idioma::telas::ESTADO_EXPORTADO
    } else {
        gt_core::idioma::telas::ESTADO_EXPORTAR_FALHOU
    };
    if !ok {
        gt_platform::diagnostico::registrar("ExportarCSV", "Falha ao gravar o arquivo CSV.");
    }
    ui.global::<crate::Dados>()
        .set_historico_estado(slint::SharedString::from(gt_core::idioma::texto(
            est.idioma, chave,
        )));
}

#[cfg(test)]
mod test {
    use super::csv_historico;
    use gt_core::historico_aplicativos::{ItemHistoricoAplicativo, TipoAplicativoHistorico};
    use gt_core::idioma::Idioma;

    // Item sintetico do historico para os testes de CSV.
    fn item(nome: &str) -> ItemHistoricoAplicativo {
        ItemHistoricoAplicativo {
            chave: nome.to_string(),
            nome: nome.to_string(),
            nome_exibicao: String::new(),
            tipo: TipoAplicativoHistorico::Programa,
            caminho_imagem: String::new(),
            cpu_segundos: 3661.0,
            bytes_enviados: 1_048_576,
            bytes_recebidos: 0,
            bytes_notificacoes: 0,
        }
    }

    // CSV vazio comeca com BOM e o cabecalho traduzido.
    #[test]
    fn comeca_com_bom_e_cabecalho() {
        assert_eq!(
            csv_historico(&[], Idioma::Portugues),
            "\u{feff}Nome,Tempo de CPU,Rede,Notificações\r\n"
        );
    }

    // Nome com aspas e virgula vai entre aspas, dobrando as aspas.
    #[test]
    fn linha_com_aspas_quando_precisa() {
        let texto = csv_historico(&[item("App \"X\", Y")], Idioma::Portugues);
        assert!(texto.contains("\"App \"\"X\"\", Y\""), "{texto}");
        assert!(texto.lines().count() == 2, "{texto}");
    }

    // Primeiro campo da primeira linha de dados, sem as aspas externas.
    fn primeiro_campo_csv(texto: &str) -> String {
        let dados = texto.split("\r\n").nth(1).expect("linha de dados");
        let mut caracteres = dados.chars().peekable();
        if caracteres.peek() != Some(&'"') {
            return dados.split(',').next().unwrap_or("").to_string();
        }
        caracteres.next();
        let mut campo = String::new();
        while let Some(caractere) = caracteres.next() {
            if caractere == '"' {
                if caracteres.peek() == Some(&'"') {
                    caracteres.next();
                    campo.push('"');
                } else {
                    break;
                }
            } else {
                campo.push(caractere);
            }
        }
        campo
    }

    // Cada inicio de formula recebe apostrofo e deixa de ser formula no CSV.
    #[test]
    fn neutraliza_cada_inicio_de_formula() {
        for perigoso in ['=', '+', '-', '@', '\t', '\r'] {
            let nome = format!("{perigoso}formula");
            let texto = csv_historico(&[item(&nome)], Idioma::Portugues);
            let campo = primeiro_campo_csv(&texto);
            assert!(campo.starts_with('\''), "perigoso={perigoso:?} campo={campo:?}");
            assert!(
                !matches!(
                    campo.chars().next(),
                    Some('=' | '+' | '-' | '@' | '\t' | '\r')
                ),
                "perigoso={perigoso:?} campo={campo:?}"
            );
            assert!(
                campo.ends_with("formula"),
                "perigoso={perigoso:?} campo={campo:?}"
            );
        }
    }

    // Campos comuns e com virgula mantem o formato anterior.
    #[test]
    fn campo_comum_mantem_o_formato() {
        let texto = csv_historico(&[item("Notepad")], Idioma::Portugues);
        let linha = texto.split("\r\n").nth(1).expect("linha");
        assert!(linha.starts_with("Notepad,"), "{linha}");
        let texto = csv_historico(&[item("A,B")], Idioma::Portugues);
        let linha = texto.split("\r\n").nth(1).expect("linha");
        assert!(linha.starts_with("\"A,B\","), "{linha}");
    }
}
