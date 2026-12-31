//! Amostras e caminhos dos graficos da pagina Desempenho.

use std::collections::VecDeque;

use gt_core::grafico::{
    AmostraFrequencia, caminho_serie, clock_gpu_para_grafico, frequencia_cpu_para_grafico,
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
    let percentuais = [
        (&mut est.paginas.hist_cpu, Some(cpu.max(0.0))),
        (&mut est.paginas.hist_memoria, Some(memoria.max(0.0))),
        (&mut est.paginas.hist_disco, Some(disco.max(0.0))),
        (&mut est.paginas.hist_rede, Some(rede.max(0.0))),
        (&mut est.paginas.hist_gpu, Some(gpu.max(0.0))),
        (&mut est.paginas.hist_frequencia_cpu, frequencia_cpu),
        (&mut est.paginas.hist_clock_gpu, clock_gpu),
    ];
    for (serie, valor) in percentuais {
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

/// Monta o traco de um cartao usando o instante real de cada amostra.
pub(crate) fn caminho_grafico(
    serie: &VecDeque<AmostraFrequencia>,
    agora: f64,
    intervalo: f64,
    maximo: f64,
) -> String {
    let dados: Vec<AmostraFrequencia> = serie
        .iter()
        .map(|amostra| AmostraFrequencia {
            instante: amostra.instante,
            valor: amostra.valor.map(|valor| valor.max(0.0)),
        })
        .collect();
    let maximo = if maximo > 0.0 { maximo } else { 1.0 };
    caminho_serie(&dados, agora, JANELA_GRAFICO_SEGUNDOS, intervalo, maximo)
}

#[cfg(test)]
mod test {
    use super::caminho_grafico;
    use gt_core::grafico::AmostraFrequencia;
    use std::collections::VecDeque;

    // Amostras separadas por mais de um intervalo nao viram linha continua.
    #[test]
    fn caminho_respeita_instantes_das_amostras() {
        let mut serie = VecDeque::new();
        serie.push_back(AmostraFrequencia { instante: 8.0, valor: Some(50.0) });
        serie.push_back(AmostraFrequencia { instante: 9.0, valor: Some(50.0) });
        let perto = caminho_grafico(&serie, 10.0, 1.0, 100.0);
        assert!(perto.contains(" L "), "{perto}");
        let mut longe = VecDeque::new();
        longe.push_back(AmostraFrequencia { instante: 8.0, valor: Some(50.0) });
        longe.push_back(AmostraFrequencia { instante: 10.0, valor: Some(50.0) });
        let separado = caminho_grafico(&longe, 11.0, 0.5, 100.0);
        assert!(!separado.contains(" L "), "{separado}");
    }
}
