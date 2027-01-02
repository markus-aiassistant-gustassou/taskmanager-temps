//! Detalhes de disco e rede da pagina Desempenho.

use gt_core::desempenho::{AdaptadorRedeLeitura, DesempenhoLeitura, DiscoLeitura};
use gt_core::formatacao;
use gt_core::grafico::{
    limite_escala_frequencia, maior_valor, AmostraFrequencia, JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::idioma::{self, telas};

use crate::estado::EstadoApp;
use crate::modelos_desempenho_detalhe::{
    grafico_percentual, resumo_percentual, texto_em, DetalheMontado,
};
use crate::modelos_desempenho_graficos::{
    montar, resumo_serie, GraficoParaMontar, SerieParaGrafico,
};
use crate::modelos_desempenho_info_outros::{informacoes_disco, informacoes_rede};

/// Monta o painel de um disco fisico, com atividade e transferencia.
pub(crate) fn detalhe_disco(est: &EstadoApp, disco: &DiscoLeitura) -> DetalheMontado {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let informacoes = informacoes_disco(idioma, disco);
    let vazio: Vec<AmostraFrequencia> = Vec::new();
    let disco_hist = historico
        .discos
        .get(&disco.chave)
        .map(|hist| hist.atividade.as_slice())
        .unwrap_or(&vazio);
    let principal = grafico_percentual(
        est,
        texto_em(idioma, telas::DESEMPENHO_ATIVIDADE),
        formatacao::percentual_total(disco.atividade_percentual),
        disco_hist,
        2,
        resumo_percentual(est, disco_hist),
    );
    let mut secundarios = Vec::new();
    if let Some(hist) = historico.discos.get(&disco.chave) {
        let agora = historico.agora();
        let pico = maior_valor(&hist.leitura, agora, JANELA_GRAFICO_SEGUNDOS)
            .max(maior_valor(&hist.escrita, agora, JANELA_GRAFICO_SEGUNDOS));
        let escala = limite_escala_frequencia(pico, 1_048_576.0, 1_048_576.0);
        let leitura = formatacao::velocidade_mb_s(disco.leitura_bytes_por_segundo, idioma);
        let escrita = formatacao::velocidade_mb_s(disco.escrita_bytes_por_segundo, idioma);
        let valor = idioma::formatar(
            idioma,
            telas::DESEMPENHO_TRANSFERENCIA_DISCO,
            &[&leitura, &escrita],
        );
        let montado = montar(
            est,
            GraficoParaMontar {
                titulo: texto_em(idioma, telas::DESEMPENHO_GRAFICO_TRANSFERENCIA),
                valor,
                escala,
                maximo: formatacao::velocidade_mb_s(escala, idioma),
                medio_escala: formatacao::velocidade_mb_s(escala / 2.0, idioma),
                minimo: formatacao::velocidade_mb_s(0.0, idioma),
                resumo: String::new(),
                series: vec![
                    SerieParaGrafico {
                        serie: hist.leitura.as_slice(),
                        cor: 2,
                        nome: texto_em(idioma, telas::DESEMPENHO_LEITURA),
                    },
                    SerieParaGrafico {
                        serie: hist.escrita.as_slice(),
                        cor: 4,
                        nome: texto_em(idioma, telas::DESEMPENHO_ESCRITA),
                    },
                ],
                acessivel: String::new(),
            },
        );
        if montado.tem_linha {
            secundarios.push(montado.grafico);
        }
    }
    DetalheMontado {
        informacoes,
        principal,
        secundarios,
        mini_titulo: String::new(),
        mini: Vec::new(),
    }
}

/// Monta o painel de um adaptador de rede, com envio e recepcao.
pub(crate) fn detalhe_rede(
    est: &EstadoApp,
    _d: &DesempenhoLeitura,
    rede: &AdaptadorRedeLeitura,
) -> DetalheMontado {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let informacoes = informacoes_rede(idioma, rede);
    let vazio: Vec<AmostraFrequencia> = Vec::new();
    let hist = historico.redes.get(&rede.nome);
    let total = hist.map(|h| h.total.as_slice()).unwrap_or(&vazio);
    let envio = formatacao::velocidade_mbps(rede.envio_bytes_por_segundo, idioma);
    let recepcao = formatacao::velocidade_mbps(rede.recebimento_bytes_por_segundo, idioma);
    let valor = idioma::formatar(
        idioma,
        telas::DESEMPENHO_CARTAO_REDE_DETALHE,
        &[&envio, &recepcao],
    );
    let agora = historico.agora();
    let pico = maior_valor(total, agora, JANELA_GRAFICO_SEGUNDOS);
    let escala = limite_escala_frequencia(pico, 125_000.0, 125_000.0);
    let resumo = resumo_serie(est, total, &|valor| {
        formatacao::velocidade_mbps(valor, idioma)
    });
    let series = match hist {
        Some(hist) => vec![
            SerieParaGrafico {
                serie: hist.envio.as_slice(),
                cor: 3,
                nome: texto_em(idioma, telas::DESEMPENHO_ENVIO),
            },
            SerieParaGrafico {
                serie: hist.recepcao.as_slice(),
                cor: 4,
                nome: texto_em(idioma, telas::DESEMPENHO_RECEPCAO),
            },
        ],
        None => Vec::new(),
    };
    let principal = montar(
        est,
        GraficoParaMontar {
            titulo: texto_em(idioma, telas::DESEMPENHO_GRAFICO_REDE),
            valor,
            escala,
            maximo: formatacao::velocidade_mbps(escala, idioma),
            medio_escala: formatacao::velocidade_mbps(escala / 2.0, idioma),
            minimo: formatacao::velocidade_mbps(0.0, idioma),
            resumo,
            series,
            acessivel: String::new(),
        },
    )
    .grafico;
    DetalheMontado {
        informacoes,
        principal,
        secundarios: Vec::new(),
        mini_titulo: String::new(),
        mini: Vec::new(),
    }
}
