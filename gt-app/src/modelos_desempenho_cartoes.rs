//! Monta cartoes e graficos de frequencia da pagina Desempenho.

use gt_core::desempenho::{
    maior_temperatura_dos_discos, nivel_temperatura, temperatura_cpu_exibida,
    temperatura_gpu_exibida,
};
use gt_core::formatacao;
use std::collections::VecDeque;

use gt_core::grafico::{
    caminho_serie, limite_escala_frequencia, maior_valor, media_janela, serie_tem_linha,
    ultimo_ponto, valor_atual, AmostraFrequencia, JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::idioma::{self, base, telas};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::modelos_desempenho::{arredondar, caminho_grafico};
use crate::modelos_desempenho_info::informacoes_cartao;
use crate::{CartaoDesempenho, Dados, GraficoDesempenho, LinhaInfo, MainWindow};

/// Texto e nivel de cor da temperatura de um cartao.
fn temperatura_do_cartao(valor: Option<f64>) -> (String, i32) {
    match valor {
        Some(valor) => (
            formatacao::temperatura_c(valor),
            nivel_temperatura(valor),
        ),
        None => (String::new(), 0),
    }
}

/// Monta um grafico de frequencia a partir de uma serie, com escala, media, pico e ultimo ponto.
fn grafico_de_serie(
    est: &EstadoApp,
    chave_titulo: &str,
    serie: &VecDeque<AmostraFrequencia>,
    passo: f64,
    minimo: f64,
    formatar_valor: &dyn Fn(f64) -> String,
    formatar_escala: &dyn Fn(f64) -> String,
) -> Option<GraficoDesempenho> {
    let idioma = est.idioma;
    let dados: Vec<AmostraFrequencia> = serie.iter().copied().collect();
    let agora = est.paginas.origem_graficos.elapsed().as_secs_f64();
    let intervalo = est.config.intervalo_ms() as f64 / 1000.0;
    if !serie_tem_linha(&dados, agora, JANELA_GRAFICO_SEGUNDOS, intervalo) {
        return None;
    }
    let atual = valor_atual(&dados, agora, JANELA_GRAFICO_SEGUNDOS)?;
    let pico = maior_valor(&dados, agora, JANELA_GRAFICO_SEGUNDOS);
    let escala = limite_escala_frequencia(pico, passo, minimo);
    let medio = media_janela(&dados, agora, JANELA_GRAFICO_SEGUNDOS).unwrap_or(atual);
    let ponto = ultimo_ponto(&dados, agora, JANELA_GRAFICO_SEGUNDOS, escala)
        .unwrap_or((59.0, 100.0));
    Some(GraficoDesempenho {
        titulo: texto(idioma::texto(idioma, chave_titulo)),
        valor: texto(formatar_valor(atual)),
        maximo: texto(formatar_escala(escala)),
        minimo: texto("0"),
        caminho: texto(caminho_serie(
            &dados,
            agora,
            JANELA_GRAFICO_SEGUNDOS,
            intervalo,
            escala,
        )),
        resumo: texto(idioma::formatar(
            idioma,
            telas::DESEMPENHO_MEDIO_PICO,
            &[&formatar_valor(medio), &formatar_valor(pico)],
        )),
        medio_escala: texto(formatar_escala(escala / 2.0)),
        ultimo_x: ponto.0 as f32,
        ultimo_y: ponto.1 as f32,
    })
}

/// Grafico de frequencia da CPU em GHz.
fn grafico_cpu(est: &EstadoApp) -> Option<GraficoDesempenho> {
    let idioma = est.idioma;
    grafico_de_serie(
        est,
        telas::DESEMPENHO_FREQ_CPU,
        &est.paginas.hist_frequencia_cpu,
        0.5,
        1.0,
        &|valor| format!("{} GHz", formatacao::decimal(valor, 2, idioma)),
        &|valor| format!("{} GHz", formatacao::decimal(valor, 1, idioma)),
    )
}

/// Grafico de clock da GPU em MHz.
fn grafico_gpu(est: &EstadoApp) -> Option<GraficoDesempenho> {
    grafico_de_serie(
        est,
        telas::DESEMPENHO_CLOCK_GPU,
        &est.paginas.hist_clock_gpu,
        100.0,
        500.0,
        &|valor| format!("{} MHz", arredondar(valor)),
        &|valor| format!("{} MHz", arredondar(valor)),
    )
}

/// Graficos de frequencia do cartao escolhido.
fn montar_graficos(est: &EstadoApp, id: usize) -> Vec<GraficoDesempenho> {
    match id {
        0 => grafico_cpu(est).into_iter().collect(),
        4 => grafico_gpu(est).into_iter().collect(),
        _ => Vec::new(),
    }
}

/// Atualiza os cartoes, os graficos e o painel lateral do cartao escolhido.
pub fn definir_desempenho(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let Some(d) = est.paginas.des_ultima.clone() else {
        dados.set_cartoes(ModelRc::new(VecModel::from(Vec::<CartaoDesempenho>::new())));
        dados.set_desempenho_info(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
        dados.set_desempenho_frequencias(ModelRc::new(VecModel::from(
            Vec::<GraficoDesempenho>::new(),
        )));
        dados.set_desempenho_estado(texto(idioma::texto(
            idioma,
            telas::ESTADO_DESEMPENHO_LENDO,
        )));
        return;
    };
    let rede_maxima = est
        .paginas
        .hist_rede
        .iter()
        .filter_map(|amostra| amostra.valor)
        .fold(0.0f64, f64::max)
        .max(1.0)
        * 1.1;
    let agora = est.paginas.origem_graficos.elapsed().as_secs_f64();
    let intervalo = est.config.intervalo_ms() as f64 / 1000.0;
    let escolhido = if est.paginas.cartao > 4 { 0 } else { est.paginas.cartao };
    let sensores = est.paginas.sen_ultima.as_ref();
    let (temp_cpu, nivel_cpu) =
        temperatura_do_cartao(temperatura_cpu_exibida(sensores, Some(&d)));
    let (temp_gpu, nivel_gpu) =
        temperatura_do_cartao(temperatura_gpu_exibida(sensores, Some(&d)));
    let (temp_disco, nivel_disco) =
        temperatura_do_cartao(maior_temperatura_dos_discos(&d.discos));
    let mut discos_leitura = 0.0;
    let mut discos_escrita = 0.0;
    for disco in &d.discos {
        discos_leitura += disco.leitura_bytes_por_segundo;
        discos_escrita += disco.escrita_bytes_por_segundo;
    }
    let cpu_vel = formatacao::decimal(d.cpu_velocidade_ghz, 2, idioma);
    let cpu_qtd = d.processos.to_string();
    let cpu_chave = if d.processos == 1 {
        telas::DESEMPENHO_CARTAO_CPU_UM
    } else {
        telas::DESEMPENHO_CARTAO_CPU_VARIOS
    };
    let cpu_detalhe = idioma::formatar(idioma, cpu_chave, &[&cpu_vel, &cpu_qtd]);
    let memoria_em_uso = formatacao::memoria_mb(d.memoria_em_uso_bytes, idioma);
    let memoria_total = formatacao::memoria_mb(d.memoria_total_bytes, idioma);
    let memoria_detalhe =
        idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&memoria_em_uso, &memoria_total]);
    let disco_taxa = formatacao::decimal(
        (discos_leitura + discos_escrita) / 1_048_576.0,
        1,
        idioma,
    );
    let disco_qtd = d.discos.len().to_string();
    let disco_chave = if d.discos.len() == 1 {
        telas::DESEMPENHO_CARTAO_DISCO_UM
    } else {
        telas::DESEMPENHO_CARTAO_DISCO_VARIOS
    };
    let disco_detalhe = idioma::formatar(idioma, disco_chave, &[&disco_taxa, &disco_qtd]);
    let rede_qtd = d.redes.len().to_string();
    let rede_chave = if d.redes.len() == 1 {
        telas::DESEMPENHO_CARTAO_REDE_UM
    } else {
        telas::DESEMPENHO_CARTAO_REDE_VARIOS
    };
    let rede_detalhe = idioma::formatar(idioma, rede_chave, &[&rede_qtd]);
    let cartoes = vec![
        CartaoDesempenho {
            id: 0,
            titulo: texto("CPU"),
            valor: texto(formatacao::percentual_total(d.cpu_percentual)),
            detalhe: texto(cpu_detalhe),
            temperatura: texto(temp_cpu),
            temperatura_nivel: nivel_cpu,
            grafico: texto(caminho_grafico(
                &est.paginas.hist_cpu,
                agora,
                intervalo,
                100.0,
            )),
            selecionado: escolhido == 0,
        },
        CartaoDesempenho {
            id: 1,
            titulo: texto(idioma::texto(idioma, base::COLUNA_MEMORIA)),
            valor: texto(formatacao::percentual_total(d.memoria_percentual)),
            detalhe: texto(memoria_detalhe),
            temperatura: texto(""),
            temperatura_nivel: 0,
            grafico: texto(caminho_grafico(
                &est.paginas.hist_memoria,
                agora,
                intervalo,
                100.0,
            )),
            selecionado: escolhido == 1,
        },
        CartaoDesempenho {
            id: 2,
            titulo: texto(idioma::texto(idioma, base::COLUNA_DISCO)),
            valor: texto(formatacao::percentual_total(d.disco_total_percentual)),
            detalhe: texto(disco_detalhe),
            temperatura: texto(temp_disco),
            temperatura_nivel: nivel_disco,
            grafico: texto(caminho_grafico(
                &est.paginas.hist_disco,
                agora,
                intervalo,
                100.0,
            )),
            selecionado: escolhido == 2,
        },
        CartaoDesempenho {
            id: 3,
            titulo: texto(idioma::texto(idioma, base::COLUNA_REDE)),
            valor: texto(formatacao::velocidade_mbps(
                d.rede_total_bytes_por_segundo,
                idioma,
            )),
            detalhe: texto(rede_detalhe),
            temperatura: texto(""),
            temperatura_nivel: 0,
            grafico: texto(caminho_grafico(
                &est.paginas.hist_rede,
                agora,
                intervalo,
                rede_maxima,
            )),
            selecionado: escolhido == 3,
        },
        CartaoDesempenho {
            id: 4,
            titulo: texto("GPU"),
            valor: texto(formatacao::percentual_total(d.gpu_percentual)),
            detalhe: texto(if d.gpu_nome.is_empty() {
                "—".to_string()
            } else {
                d.gpu_nome.clone()
            }),
            temperatura: texto(temp_gpu),
            temperatura_nivel: nivel_gpu,
            grafico: texto(caminho_grafico(
                &est.paginas.hist_gpu,
                agora,
                intervalo,
                100.0,
            )),
            selecionado: escolhido == 4,
        },
    ];
    let titulo = match escolhido {
        0 => "CPU".to_string(),
        1 => idioma::texto(idioma, base::COLUNA_MEMORIA).to_string(),
        2 => idioma::texto(idioma, base::COLUNA_DISCO).to_string(),
        3 => idioma::texto(idioma, base::COLUNA_REDE).to_string(),
        _ => "GPU".to_string(),
    };
    dados.set_cartoes(ModelRc::new(VecModel::from(cartoes)));
    dados.set_desempenho_titulo(texto(titulo));
    dados.set_desempenho_info(ModelRc::new(VecModel::from(informacoes_cartao(est, escolhido))));
    dados.set_desempenho_frequencias(ModelRc::new(VecModel::from(montar_graficos(est, escolhido))));
    dados.set_desempenho_estado(texto(""));
}
