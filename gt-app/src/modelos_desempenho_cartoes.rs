//! Monta cartoes e graficos de frequencia da pagina Desempenho.

use gt_core::desempenho::{
    maior_temperatura_dos_discos, nivel_temperatura, temperatura_cpu_exibida,
    temperatura_gpu_exibida,
};
use gt_core::formatacao;
use gt_core::grafico::{
    caminho_serie, limite_escala_frequencia, maior_valor, serie_tem_linha, valor_atual,
    AmostraFrequencia, JANELA_GRAFICO_SEGUNDOS,
};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_desempenho::{arredondar, caminho_grafico, decimal, informacoes_cartao, texto};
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

/// Grafico de frequencia da CPU em GHz.
fn grafico_cpu(est: &EstadoApp) -> Option<GraficoDesempenho> {
    let serie = &est.paginas.hist_frequencia_cpu;
    let dados: Vec<AmostraFrequencia> = serie.iter().copied().collect();
    let agora = est.paginas.origem_graficos.elapsed().as_secs_f64();
    let intervalo = est.config.intervalo_ms() as f64 / 1000.0;
    if !serie_tem_linha(&dados, agora, JANELA_GRAFICO_SEGUNDOS, intervalo) {
        return None;
    }
    let atual = valor_atual(&dados, agora, JANELA_GRAFICO_SEGUNDOS)?;
    let maximo = limite_escala_frequencia(
        maior_valor(&dados, agora, JANELA_GRAFICO_SEGUNDOS),
        0.5,
        1.0,
    );
    Some(GraficoDesempenho {
        titulo: texto("Frequência da CPU"),
        valor: texto(format!("{} GHz", decimal(atual, 2))),
        maximo: texto(format!("{} GHz", decimal(maximo, 1))),
        minimo: texto("0"),
        caminho: texto(caminho_serie(
            &dados,
            agora,
            JANELA_GRAFICO_SEGUNDOS,
            intervalo,
            maximo,
        )),
    })
}

/// Grafico de clock da GPU em MHz.
fn grafico_gpu(est: &EstadoApp) -> Option<GraficoDesempenho> {
    let serie = &est.paginas.hist_clock_gpu;
    let dados: Vec<AmostraFrequencia> = serie.iter().copied().collect();
    let agora = est.paginas.origem_graficos.elapsed().as_secs_f64();
    let intervalo = est.config.intervalo_ms() as f64 / 1000.0;
    if !serie_tem_linha(&dados, agora, JANELA_GRAFICO_SEGUNDOS, intervalo) {
        return None;
    }
    let atual = valor_atual(&dados, agora, JANELA_GRAFICO_SEGUNDOS)?;
    let maximo = limite_escala_frequencia(
        maior_valor(&dados, agora, JANELA_GRAFICO_SEGUNDOS),
        100.0,
        500.0,
    );
    Some(GraficoDesempenho {
        titulo: texto("Clock da GPU"),
        valor: texto(format!("{} MHz", arredondar(atual))),
        maximo: texto(format!("{} MHz", arredondar(maximo))),
        minimo: texto("0"),
        caminho: texto(caminho_serie(
            &dados,
            agora,
            JANELA_GRAFICO_SEGUNDOS,
            intervalo,
            maximo,
        )),
    })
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
    let Some(d) = est.paginas.des_ultima.clone() else {
        dados.set_cartoes(ModelRc::new(VecModel::from(Vec::<CartaoDesempenho>::new())));
        dados.set_desempenho_info(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
        dados.set_desempenho_frequencias(ModelRc::new(VecModel::from(
            Vec::<GraficoDesempenho>::new(),
        )));
        dados.set_desempenho_estado(texto("Lendo o desempenho do computador..."));
        return;
    };
    let rede_maxima = est
        .paginas
        .hist_rede
        .iter()
        .cloned()
        .fold(0.0f64, f64::max)
        .max(1.0)
        * 1.1;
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
    let cartoes = vec![
        CartaoDesempenho {
            id: 0,
            titulo: texto("CPU"),
            valor: texto(formatacao::percentual_total(d.cpu_percentual)),
            detalhe: texto(format!("{} GHz · {} processos", decimal(d.cpu_velocidade_ghz, 2), d.processos)),
            temperatura: texto(temp_cpu),
            temperatura_nivel: nivel_cpu,
            grafico: texto(caminho_grafico(&est.paginas.hist_cpu, 100.0)),
            selecionado: escolhido == 0,
        },
        CartaoDesempenho {
            id: 1,
            titulo: texto("Memória"),
            valor: texto(formatacao::percentual_total(d.memoria_percentual)),
            detalhe: texto(format!(
                "{} de {}",
                formatacao::memoria_mb(d.memoria_em_uso_bytes),
                formatacao::memoria_mb(d.memoria_total_bytes)
            )),
            temperatura: texto(""),
            temperatura_nivel: 0,
            grafico: texto(caminho_grafico(&est.paginas.hist_memoria, 100.0)),
            selecionado: escolhido == 1,
        },
        CartaoDesempenho {
            id: 2,
            titulo: texto("Disco"),
            valor: texto(formatacao::percentual_total(d.disco_total_percentual)),
            detalhe: texto(format!(
                "{} MB/s · {} disco(s)",
                decimal((discos_leitura + discos_escrita) / 1_048_576.0, 1),
                d.discos.len()
            )),
            temperatura: texto(temp_disco),
            temperatura_nivel: nivel_disco,
            grafico: texto(caminho_grafico(&est.paginas.hist_disco, 100.0)),
            selecionado: escolhido == 2,
        },
        CartaoDesempenho {
            id: 3,
            titulo: texto("Rede"),
            valor: texto(formatacao::velocidade_mbps(d.rede_total_bytes_por_segundo)),
            detalhe: texto(format!("{} adaptador(es)", d.redes.len())),
            temperatura: texto(""),
            temperatura_nivel: 0,
            grafico: texto(caminho_grafico(&est.paginas.hist_rede, rede_maxima)),
            selecionado: escolhido == 3,
        },
        CartaoDesempenho {
            id: 4,
            titulo: texto("GPU"),
            valor: texto(formatacao::percentual_total(d.gpu_percentual)),
            detalhe: texto(if d.gpu_nome.is_empty() { "—".to_string() } else { d.gpu_nome.clone() }),
            temperatura: texto(temp_gpu),
            temperatura_nivel: nivel_gpu,
            grafico: texto(caminho_grafico(&est.paginas.hist_gpu, 100.0)),
            selecionado: escolhido == 4,
        },
    ];
    let titulos = ["CPU", "Memória", "Disco", "Rede", "GPU"];
    dados.set_cartoes(ModelRc::new(VecModel::from(cartoes)));
    dados.set_desempenho_titulo(texto(titulos[escolhido]));
    dados.set_desempenho_info(ModelRc::new(VecModel::from(informacoes_cartao(est, escolhido))));
    dados.set_desempenho_frequencias(ModelRc::new(VecModel::from(montar_graficos(est, escolhido))));
    dados.set_desempenho_estado(texto(""));
}
