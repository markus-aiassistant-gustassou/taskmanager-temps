//! Monta o painel do recurso escolhido na pagina Desempenho.

use gt_core::desempenho::{percentual_memoria, DesempenhoLeitura};
use gt_core::formatacao;
use gt_core::grafico::{
    clock_gpu_para_grafico, frequencia_cpu_para_grafico, limite_escala_frequencia, maior_valor,
    AmostraFrequencia, JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::idioma::{self, telas};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::modelos_desempenho_cartoes::{
    chave_rede, RECURSO_CPU, RECURSO_GPU, RECURSO_MEMORIA,
};
use crate::modelos_desempenho_graficos::{
    escala_percentual, montar, resumo_serie, rotulo_motor, rotulos_percentuais,
    GraficoParaMontar, SerieParaGrafico,
};
use crate::modelos_desempenho_detalhe_outros::{detalhe_disco, detalhe_rede};
use crate::modelos_desempenho_info::{
    informacoes_cpu, informacoes_memoria, InformacoesRecurso,
};
use crate::modelos_desempenho_info_outros::informacoes_gpu;
use crate::{Dados, GraficoDesempenho, MainWindow};

pub(crate) struct DetalheMontado {
    pub(crate) informacoes: InformacoesRecurso,
    pub(crate) principal: GraficoDesempenho,
    pub(crate) secundarios: Vec<GraficoDesempenho>,
    pub(crate) mini_titulo: String,
    pub(crate) mini: Vec<GraficoDesempenho>,
}

/// Media e pico percentuais de uma serie.
pub(crate) fn resumo_percentual(est: &EstadoApp, serie: &[AmostraFrequencia]) -> String {
    resumo_serie(est, serie, &|valor| formatacao::percentual_total(valor))
}

/// Monta um grafico de percentual de 0 a 100 com uma serie.
pub(crate) fn grafico_percentual(
    est: &EstadoApp,
    titulo: String,
    valor: String,
    serie: &[AmostraFrequencia],
    cor: i32,
    resumo: String,
) -> GraficoDesempenho {
    let (maximo, medio, minimo) = rotulos_percentuais();
    montar(
        est,
        GraficoParaMontar {
            titulo,
            valor,
            escala: escala_percentual(),
            maximo,
            medio_escala: medio,
            minimo,
            resumo,
            series: vec![SerieParaGrafico {
                serie,
                cor,
                nome: String::new(),
            }],
            acessivel: String::new(),
        },
    )
    .grafico
}

/// Texto traduzido da chave informada.
pub(crate) fn texto_em(idioma: idioma::Idioma, chave: &str) -> String {
    idioma::texto(idioma, chave).to_string()
}

/// Monta o painel da CPU, com processadores logicos e frequencia.
fn detalhe_cpu(est: &EstadoApp, d: &DesempenhoLeitura) -> DetalheMontado {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let sensores = est.paginas.sen_ultima.as_ref();
    let informacoes = informacoes_cpu(idioma, d, est.paginas.des_info.as_ref(), sensores);
    let principal = grafico_percentual(
        est,
        texto_em(idioma, telas::DESEMPENHO_GRAFICO_CPU),
        formatacao::percentual_total(d.cpu_percentual),
        &historico.cpu,
        0,
        resumo_percentual(est, &historico.cpu),
    );
    let mut secundarios = Vec::new();
    if let Some(grafico) = grafico_frequencia_cpu(est, d) {
        secundarios.push(grafico);
    }
    let mut mini = Vec::new();
    for (indice, serie) in historico.por_logico.iter().enumerate() {
        let valor = d
            .cpu_por_logico
            .get(indice)
            .map(|valor| formatacao::percentual_total(*valor))
            .unwrap_or_else(|| "—".to_string());
        mini.push(grafico_percentual(
            est,
            format!("CPU {indice}"),
            valor,
            serie,
            0,
            String::new(),
        ));
    }
    DetalheMontado {
        informacoes,
        principal,
        secundarios,
        mini_titulo: texto_em(idioma, telas::DESEMPENHO_PROC_LOGICOS),
        mini,
    }
}

/// Grafico secundario da frequencia atual da CPU em GHz.
fn grafico_frequencia_cpu(est: &EstadoApp, d: &DesempenhoLeitura) -> Option<GraficoDesempenho> {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let agora = historico.agora();
    let pico = maior_valor(&historico.frequencia_cpu, agora, JANELA_GRAFICO_SEGUNDOS);
    let escala = limite_escala_frequencia(pico, 0.5, 1.0);
    let atual = frequencia_cpu_para_grafico(est.paginas.sen_ultima.as_ref(), Some(d));
    let valor = atual
        .map(|valor| format!("{} GHz", formatacao::decimal(valor, 2, idioma)))
        .unwrap_or_else(|| "—".to_string());
    let maximo = format!("{} GHz", formatacao::decimal(escala, 1, idioma));
    let medio = format!(
        "{} GHz",
        formatacao::decimal(escala / 2.0, 1, idioma)
    );
    let resumo = resumo_serie(est, &historico.frequencia_cpu, &|valor| {
        format!("{} GHz", formatacao::decimal(valor, 2, idioma))
    });
    let montado = montar(
        est,
        GraficoParaMontar {
            titulo: texto_em(idioma, telas::DESEMPENHO_FREQ_CPU),
            valor,
            escala,
            maximo,
            medio_escala: medio,
            minimo: "0".to_string(),
            resumo,
            series: vec![SerieParaGrafico {
                serie: historico.frequencia_cpu.as_slice(),
                cor: 0,
                nome: String::new(),
            }],
            acessivel: String::new(),
        },
    );
    montado.tem_linha.then_some(montado.grafico)
}

/// Monta o painel da memoria, com uso e composicao.
fn detalhe_memoria(est: &EstadoApp, d: &DesempenhoLeitura) -> DetalheMontado {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let informacoes = informacoes_memoria(idioma, d, est.paginas.des_info.as_ref());
    let total = if d.memoria_total_bytes > 0 {
        d.memoria_total_bytes
    } else {
        1
    };
    let resumo = resumo_serie(est, &historico.memoria_bytes, &|valor| {
        formatacao::tamanho_bytes(valor as i64, idioma)
    });
    let principal = montar(
        est,
        GraficoParaMontar {
            titulo: texto_em(idioma, telas::DESEMPENHO_GRAFICO_MEMORIA),
            valor: formatacao::percentual_total(percentual_memoria(d)),
            escala: total as f64,
            maximo: formatacao::tamanho_bytes(total, idioma),
            medio_escala: formatacao::tamanho_bytes(total / 2, idioma),
            minimo: formatacao::tamanho_bytes(0, idioma),
            resumo,
            series: vec![SerieParaGrafico {
                serie: historico.memoria_bytes.as_slice(),
                cor: 1,
                nome: String::new(),
            }],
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

/// Monta o painel da GPU, com motores, memoria e clock.
fn detalhe_gpu(est: &EstadoApp, d: &DesempenhoLeitura) -> DetalheMontado {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let sensores = est.paginas.sen_ultima.as_ref();
    let informacoes = informacoes_gpu(idioma, d, est.paginas.des_info.as_ref(), sensores);
    let principal = grafico_percentual(
        est,
        texto_em(idioma, telas::DESEMPENHO_GRAFICO_GPU),
        formatacao::percentual_total(d.gpu_percentual),
        &historico.gpu,
        5,
        resumo_percentual(est, &historico.gpu),
    );
    let mut secundarios = Vec::new();
    if let Some(grafico) = grafico_memoria_gpu(est, d) {
        secundarios.push(grafico);
    }
    if let Some(grafico) = grafico_clock_gpu(est) {
        secundarios.push(grafico);
    }
    let mut mini = Vec::new();
    for motor in &historico.motores {
        let valor = d
            .gpu_motores
            .iter()
            .find(|atual| atual.chave == motor.chave)
            .map(|atual| formatacao::percentual_total(atual.percentual))
            .unwrap_or_else(|| "—".to_string());
        mini.push(grafico_percentual(
            est,
            rotulo_motor(idioma, &motor.chave, &motor.nome),
            valor,
            &motor.serie,
            5,
            String::new(),
        ));
    }
    DetalheMontado {
        informacoes,
        principal,
        secundarios,
        mini_titulo: texto_em(idioma, telas::DESEMPENHO_MOTORES_GPU),
        mini,
    }
}

/// Grafico secundario da memoria dedicada e compartilhada da GPU.
fn grafico_memoria_gpu(est: &EstadoApp, d: &DesempenhoLeitura) -> Option<GraficoDesempenho> {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let agora = historico.agora();
    let pico = maior_valor(&historico.gpu_dedicada, agora, JANELA_GRAFICO_SEGUNDOS)
        .max(maior_valor(
            &historico.gpu_compartilhada,
            agora,
            JANELA_GRAFICO_SEGUNDOS,
        ));
    let escala = if d.gpu_dedicada_total_bytes > 0 {
        (d.gpu_dedicada_total_bytes as f64).max(pico)
    } else {
        limite_escala_frequencia(pico, 134_217_728.0, 536_870_912.0)
    };
    let rotulo = |valor: f64| formatacao::tamanho_bytes(valor.round() as i64, idioma);
    let usada = formatacao::tamanho_bytes(d.gpu_dedicada_bytes, idioma);
    let total = formatacao::tamanho_bytes(d.gpu_dedicada_total_bytes, idioma);
    let valor = if d.gpu_dedicada_total_bytes > 0 {
        idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&usada, &total])
    } else {
        usada
    };
    let montado = montar(
        est,
        GraficoParaMontar {
            titulo: texto_em(idioma, telas::DESEMPENHO_GRAFICO_MEMORIA_GPU),
            valor,
            escala,
            maximo: rotulo(escala),
            medio_escala: rotulo(escala / 2.0),
            minimo: formatacao::tamanho_bytes(0, idioma),
            resumo: String::new(),
            series: vec![
                SerieParaGrafico {
                    serie: historico.gpu_dedicada.as_slice(),
                    cor: 5,
                    nome: texto_em(idioma, telas::DESEMPENHO_GPU_DEDICADA),
                },
                SerieParaGrafico {
                    serie: historico.gpu_compartilhada.as_slice(),
                    cor: 6,
                    nome: texto_em(idioma, telas::DESEMPENHO_GPU_COMPARTILHADA),
                },
            ],
            acessivel: String::new(),
        },
    );
    montado.tem_linha.then_some(montado.grafico)
}

/// Grafico secundario do clock da GPU em MHz.
fn grafico_clock_gpu(est: &EstadoApp) -> Option<GraficoDesempenho> {
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let agora = historico.agora();
    let pico = maior_valor(&historico.clock_gpu, agora, JANELA_GRAFICO_SEGUNDOS);
    let escala = limite_escala_frequencia(pico, 100.0, 500.0);
    let atual = clock_gpu_para_grafico(est.paginas.sen_ultima.as_ref());
    let valor = atual
        .map(|valor| format!("{} MHz", formatacao::decimal(valor, 0, idioma)))
        .unwrap_or_else(|| "—".to_string());
    let resumo = resumo_serie(est, &historico.clock_gpu, &|valor| {
        format!("{} MHz", formatacao::decimal(valor, 0, idioma))
    });
    let montado = montar(
        est,
        GraficoParaMontar {
            titulo: texto_em(idioma, telas::DESEMPENHO_CLOCK_GPU),
            valor,
            escala,
            maximo: format!("{} MHz", formatacao::decimal(escala, 0, idioma)),
            medio_escala: format!(
                "{} MHz",
                formatacao::decimal(escala / 2.0, 0, idioma)
            ),
            minimo: "0".to_string(),
            resumo,
            series: vec![SerieParaGrafico {
                serie: historico.clock_gpu.as_slice(),
                cor: 5,
                nome: String::new(),
            }],
            acessivel: String::new(),
        },
    );
    montado.tem_linha.then_some(montado.grafico)
}

/// Escolhe o painel do recurso selecionado, com CPU como reserva.
fn montar_detalhe(est: &EstadoApp, d: &DesempenhoLeitura, selecionado: &str) -> DetalheMontado {
    if selecionado == RECURSO_MEMORIA {
        return detalhe_memoria(est, d);
    }
    if selecionado == RECURSO_GPU {
        return detalhe_gpu(est, d);
    }
    if selecionado != RECURSO_CPU {
        if let Some(disco) = d.discos.iter().find(|disco| disco.chave == selecionado) {
            return detalhe_disco(est, disco);
        }
        if let Some(rede) = d
            .redes
            .iter()
            .find(|rede| chave_rede(&rede.nome) == selecionado)
        {
            return detalhe_rede(est, d, rede);
        }
    }
    detalhe_cpu(est, d)
}

/// Atualiza o painel do recurso escolhido na interface.
pub(crate) fn definir_detalhe(ui: &MainWindow, est: &EstadoApp, selecionado: &str) {
    let Some(d) = est.paginas.des_ultima.as_ref() else {
        return;
    };
    let montado = montar_detalhe(est, d, selecionado);
    let dados = ui.global::<Dados>();
    dados.set_desempenho_titulo(texto(montado.informacoes.titulo));
    dados.set_desempenho_subtitulo(texto(montado.informacoes.subtitulo));
    dados.set_desempenho_cor(montado.informacoes.cor);
    dados.set_desempenho_principal(montado.principal);
    dados.set_desempenho_graficos(ModelRc::new(VecModel::from(montado.secundarios)));
    dados.set_desempenho_mini_titulo(texto(montado.mini_titulo));
    dados.set_desempenho_mini(ModelRc::new(VecModel::from(montado.mini)));
    dados.set_desempenho_estatisticas(ModelRc::new(VecModel::from(
        montado.informacoes.estatisticas,
    )));
    dados.set_desempenho_info(ModelRc::new(VecModel::from(
        montado.informacoes.detalhes,
    )));
    dados.set_desempenho_composicao(ModelRc::new(VecModel::from(
        montado.informacoes.composicao,
    )));
}
