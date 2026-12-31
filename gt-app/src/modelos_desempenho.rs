//! Amostras e caminhos dos graficos da pagina Desempenho.

use std::collections::VecDeque;

use gt_core::grafico::{
    AmostraFrequencia, clock_gpu_para_grafico, frequencia_cpu_para_grafico,
    JANELA_GRAFICO_SEGUNDOS,
};

use crate::estado::EstadoApp;

/// Formata um numero sem casas decimais, arredondando para inteiro.
pub(crate) fn arredondar(valor: f64) -> String {
    format!("{}", valor.round() as i64)
}

/// Registra uma amostra nas series de 60 segundos dos graficos.
pub fn registrar_amostra(est: &mut EstadoApp) {
    let (cpu, memoria, disco, rede, gpu) = match est.paginas.des_ultima.as_ref() {
        Some(d) => (
            d.cpu_percentual,
            d.memoria_percentual,
            d.disco_total_percentual,
            d.rede_total_bytes_por_segundo,
            d.gpu_percentual,
        ),
        None => return,
    };
    let frequencia_cpu = frequencia_cpu_para_grafico(
        est.paginas.sen_ultima.as_ref(),
        est.paginas.des_ultima.as_ref(),
    );
    let clock_gpu = clock_gpu_para_grafico(est.paginas.sen_ultima.as_ref());
    let agora = est.paginas.origem_graficos.elapsed().as_secs_f64();
    for (serie, valor) in [
        (&mut est.paginas.hist_cpu, cpu),
        (&mut est.paginas.hist_memoria, memoria),
        (&mut est.paginas.hist_disco, disco),
        (&mut est.paginas.hist_rede, rede),
        (&mut est.paginas.hist_gpu, gpu),
    ] {
        serie.push_back(valor);
        while serie.len() > 60 {
            serie.pop_front();
        }
    }
    for (serie, valor) in [
        (&mut est.paginas.hist_frequencia_cpu, frequencia_cpu),
        (&mut est.paginas.hist_clock_gpu, clock_gpu),
    ] {
        serie.push_back(AmostraFrequencia {
            instante: agora,
            valor,
        });
        let inicio = agora - JANELA_GRAFICO_SEGUNDOS;
        while serie
            .front()
            .is_some_and(|amostra| amostra.instante < inicio)
        {
            serie.pop_front();
        }
    }
}

/// Monta comandos de um grafico de linha de 60 pontos.
pub(crate) fn caminho_grafico(serie: &VecDeque<f64>, maximo: f64) -> String {
    if serie.is_empty() {
        return String::new();
    }
    let maximo = if maximo > 0.0 { maximo } else { 1.0 };
    let total = serie.len();
    let mut comandos = String::new();
    for (indice, valor) in serie.iter().enumerate() {
        let x = if total > 1 {
            indice as f64 * 60.0 / (total - 1) as f64
        } else {
            0.0
        };
        let fracao = (valor / maximo).clamp(0.0, 1.0);
        let y = 100.0 - fracao * 96.0;
        if indice == 0 {
            comandos.push_str(&format!("M {x:.2} {y:.2}"));
        } else {
            comandos.push_str(&format!(" L {x:.2} {y:.2}"));
        }
    }
    comandos
}
