//! Montagem dos graficos de desempenho com series, escalas e areas.

use gt_core::grafico::{
    caminho_area_serie, caminho_serie, maior_valor, media_janela, serie_tem_linha,
    AmostraFrequencia, JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::idioma::{self, telas, Idioma};
use slint::{ModelRc, VecModel};

use crate::modelos_comum::texto;
use crate::estado::EstadoApp;
use crate::{GraficoDesempenho, SerieGrafico};

/// Uma serie que entra no grafico, com o identificador de cor do tema.
pub(crate) struct SerieParaGrafico<'a> {
    pub serie: &'a [AmostraFrequencia],
    pub cor: i32,
    pub nome: String,
}

/// Tudo o que define um grafico antes de calcular os caminhos das series.
pub(crate) struct GraficoParaMontar<'a> {
    pub titulo: String,
    pub valor: String,
    pub escala: f64,
    pub maximo: String,
    pub medio_escala: String,
    pub minimo: String,
    pub resumo: String,
    pub series: Vec<SerieParaGrafico<'a>>,
    pub acessivel: String,
}

/// Grafico pronto mais a informacao de haver pelo menos uma linha desenhavel.
pub(crate) struct GraficoMontado {
    pub grafico: GraficoDesempenho,
    pub tem_linha: bool,
}

/// Monta o grafico a partir das series reais, sem ligar lacunas.
pub(crate) fn montar(est: &EstadoApp, definicao: GraficoParaMontar<'_>) -> GraficoMontado {
    let agora = est.paginas.historico.agora();
    let intervalo = est.config.intervalo_ms() as f64 / 1000.0;
    let escala = if definicao.escala.is_finite() && definicao.escala > 0.0 {
        definicao.escala
    } else {
        1.0
    };
    let mut series = Vec::new();
    for serie in &definicao.series {
        if !serie_tem_linha(serie.serie, agora, JANELA_GRAFICO_SEGUNDOS, intervalo) {
            continue;
        }
        series.push(SerieGrafico {
            nome: texto(serie.nome.clone()),
            caminho: texto(caminho_serie(
                serie.serie,
                agora,
                JANELA_GRAFICO_SEGUNDOS,
                intervalo,
                escala,
            )),
            area: texto(caminho_area_serie(
                serie.serie,
                agora,
                JANELA_GRAFICO_SEGUNDOS,
                intervalo,
                escala,
            )),
            cor: serie.cor,
        });
    }
    let tem_linha = !series.is_empty();
    let acessivel = if definicao.acessivel.is_empty() {
        if definicao.resumo.is_empty() {
            format!("{}: {}", definicao.titulo, definicao.valor)
        } else {
            format!(
                "{}: {}. {}",
                definicao.titulo, definicao.valor, definicao.resumo
            )
        }
    } else {
        definicao.acessivel
    };
    GraficoMontado {
        grafico: GraficoDesempenho {
            titulo: texto(definicao.titulo),
            valor: texto(definicao.valor),
            maximo: texto(definicao.maximo),
            minimo: texto(definicao.minimo),
            resumo: texto(definicao.resumo),
            medio_escala: texto(definicao.medio_escala),
            series: ModelRc::new(VecModel::from(series)),
            acessivel: texto(acessivel),
        },
        tem_linha,
    }
}

/// Media e pico de uma serie formatados como no rodape do grafico.
pub(crate) fn resumo_serie(
    est: &EstadoApp,
    serie: &[AmostraFrequencia],
    formatar: &dyn Fn(f64) -> String,
) -> String {
    let agora = est.paginas.historico.agora();
    let Some(media) = media_janela(serie, agora, JANELA_GRAFICO_SEGUNDOS) else {
        return String::new();
    };
    let pico = maior_valor(serie, agora, JANELA_GRAFICO_SEGUNDOS);
    idioma::formatar(
        est.idioma,
        telas::DESEMPENHO_MEDIO_PICO,
        &[&formatar(media), &formatar(pico)],
    )
}

/// Rotulos de uma escala percentual fixa de 0 a 100.
pub(crate) fn rotulos_percentuais() -> (String, String, String) {
    (
        "100%".to_string(),
        "50%".to_string(),
        "0%".to_string(),
    )
}

/// Escala de percentual usada em CPU, GPU, motores e tempo ativo.
pub(crate) fn escala_percentual() -> f64 {
    100.0
}

/// Traduz o identificador de um motor da GPU para o nome exibido.
pub(crate) fn rotulo_motor(idioma: Idioma, chave: &str, nome: &str) -> String {
    match chave {
        "3d" => idioma::texto(idioma, telas::DESEMPENHO_GPU_MOTOR_3D).to_string(),
        "copy" => idioma::texto(idioma, telas::DESEMPENHO_GPU_COPIA).to_string(),
        "encode" => idioma::texto(idioma, telas::DESEMPENHO_GPU_CODIFICACAO).to_string(),
        "decode" => idioma::texto(idioma, telas::DESEMPENHO_GPU_DECODIFICACAO).to_string(),
        _ => nome.to_string(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Os motores conhecidos sao traduzidos e os demais mantem o nome do Windows.
    #[test]
    fn rotulos_dos_motores_conhecidos_e_desconhecidos() {
        assert_eq!(
            rotulo_motor(Idioma::Portugues, "3d", "3D"),
            idioma::texto(Idioma::Portugues, telas::DESEMPENHO_GPU_MOTOR_3D)
        );
        assert_eq!(
            rotulo_motor(Idioma::Ingles, "decode", "VideoDecode"),
            idioma::texto(Idioma::Ingles, telas::DESEMPENHO_GPU_DECODIFICACAO)
        );
        assert_eq!(rotulo_motor(Idioma::Portugues, "cuda", "Cuda"), "Cuda");
    }
}
