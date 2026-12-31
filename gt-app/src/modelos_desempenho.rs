//! Monta cartoes, graficos e painel da pagina Desempenho e a pagina Temperaturas.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use gt_core::desempenho::{temperatura_cpu_exibida, temperatura_gpu_exibida};
use gt_core::formatacao;
use gt_core::grafico::{
    AmostraFrequencia, clock_gpu_para_grafico, frequencia_cpu_para_grafico,
    JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use slint::SharedString;

use crate::estado::EstadoApp;
use crate::LinhaInfo;

/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Formata um número com casas decimais e vírgula em pt-BR.
pub(crate) fn decimal(valor: f64, casas: usize) -> String {
    format!("{:.*}", casas, valor).replace('.', ",")
}

/// Cria uma linha de rótulo e valor do painel de informações.
fn linha(rotulo: &str, valor: impl Into<String>) -> LinhaInfo {
    LinhaInfo {
        rotulo: texto(rotulo.to_string()),
        valor: texto(valor.into()),
    }
}

/// Formata um número sem casas decimais, arredondando para inteiro.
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

/// Formata o tempo desde o inicio do sistema, como a pagina Desempenho do C#.
fn tempo_atividade(inicio_unix: i64) -> String {
    if inicio_unix <= 0 {
        return "—".to_string();
    }
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let segundos = (agora - inicio_unix).max(0);
    let dias = segundos / 86_400;
    let horas = (segundos % 86_400) / 3_600;
    let minutos = (segundos % 3_600) / 60;
    let resto = segundos % 60;
    if dias > 0 {
        format!("{dias}:{horas:02}:{minutos:02}:{resto:02}")
    } else {
        format!("{horas}:{minutos:02}:{resto:02}")
    }
}

/// Monta as linhas do painel lateral do cartão escolhido.
pub(crate) fn informacoes_cartao(est: &EstadoApp, id: usize) -> Vec<LinhaInfo> {
    let Some(d) = est.paginas.des_ultima.as_ref() else {
        return Vec::new();
    };
    let info: Option<&InfoSistema> = est.paginas.des_info.as_ref();
    let sensores: Option<&SensoresLeitura> = est.paginas.sen_ultima.as_ref();
    let mut linhas: Vec<LinhaInfo> = Vec::new();
    match id {
        0 => {
            linhas.push(linha("Utilização", formatacao::percentual_total(d.cpu_percentual)));
            linhas.push(linha("Velocidade", format!("{} GHz", decimal(d.cpu_velocidade_ghz, 2))));
            linhas.push(linha("Processos", formatacao::inteiro(d.processos)));
            linhas.push(linha("Threads", formatacao::inteiro(d.threads)));
            linhas.push(linha("Identificadores", formatacao::inteiro(d.identificadores)));
            if let Some(info) = info {
                linhas.push(linha("Tempo de atividade", tempo_atividade(info.inicio_sistema_unix)));
            }
            match temperatura_cpu_exibida(sensores, Some(d)) {
                Some(valor) => linhas.push(linha("Temperatura", formatacao::temperatura_c(valor))),
                None => linhas.push(linha("Temperatura", "—")),
            }
            if let Some(s) = sensores {
                if let Some(frequencia) = s.frequencia_cpu_ghz {
                    linhas.push(linha("Frequência atual", format!("{} GHz", decimal(frequencia, 2))));
                }
                if let Some(potencia) = s.potencia_cpu_w {
                    linhas.push(linha("Potência", format!("{} W", decimal(potencia, 1))));
                }
            }
            if let Some(info) = info {
                linhas.push(linha("Nome", info.nome_cpu.clone()));
                linhas.push(linha("Velocidade base", format!("{} GHz", decimal(info.velocidade_base_ghz, 2))));
                linhas.push(linha("Núcleos", info.nucleos_fisicos.to_string()));
                linhas.push(linha("Processadores lógicos", info.processadores_logicos.to_string()));
                linhas.push(linha("Virtualização", info.virtualizacao.clone()));
                linhas.push(linha("Cache L1", info.cache_l1.clone()));
                linhas.push(linha("Cache L2", info.cache_l2.clone()));
                linhas.push(linha("Cache L3", info.cache_l3.clone()));
            }
        }
        1 => {
            linhas.push(linha(
                "Em uso (Compactada)",
                format!(
                    "{} ({})",
                    formatacao::memoria_mb(d.memoria_em_uso_bytes),
                    formatacao::memoria_mb(d.memoria_compactada_bytes)
                ),
            ));
            linhas.push(linha("Disponível", formatacao::memoria_mb(d.memoria_disponivel_bytes)));
            linhas.push(linha("Confirmado", formatacao::memoria_mb(d.memoria_confirmada_bytes)));
            linhas.push(linha("Em cache", formatacao::memoria_mb(d.memoria_em_cache_bytes)));
            linhas.push(linha("Reserva paginável", formatacao::memoria_mb(d.memoria_reservada_paginavel)));
            linhas.push(linha("Reserva não paginável", formatacao::memoria_mb(d.memoria_reservada_nao_paginavel)));
            linhas.push(linha("Compactada", formatacao::memoria_mb(d.memoria_compactada_bytes)));
            linhas.push(linha("Total", formatacao::memoria_mb(d.memoria_total_bytes)));
            if let Some(info) = info {
                linhas.push(linha("Velocidade", format!("{} MT/s", arredondar(info.memoria_velocidade_mts))));
                linhas.push(linha(
                    "Slots usados",
                    if info.memoria_slots_totais > 0 {
                        format!("{} de {}", info.memoria_slots_usados, info.memoria_slots_totais)
                    } else {
                        "—".to_string()
                    },
                ));
                linhas.push(linha("Formato", info.memoria_formato.clone()));
                linhas.push(linha("Reservada para hardware", formatacao::memoria_mb(info.memoria_reservada_hardware)));
                linhas.push(linha("Placa-mãe", info.placa_mae.clone()));
            }
        }
        2 => {
            if d.discos.is_empty() {
                linhas.push(linha("Discos", "—"));
            }
            for disco in &d.discos {
                let capacidade = format!("{} GB", decimal(disco.capacidade_bytes as f64 / 1_073_741_824.0, 1));
                linhas.push(linha(
                    "Disco",
                    format!("{} ({}) · {} · {}", disco.modelo, disco.letra, disco.tipo, capacidade),
                ));
                linhas.push(linha("Atividade", formatacao::percentual_total(disco.atividade_percentual)));
                linhas.push(linha("Leitura", formatacao::velocidade_mb_s(disco.leitura_bytes_por_segundo)));
                linhas.push(linha("Escrita", formatacao::velocidade_mb_s(disco.escrita_bytes_por_segundo)));
                linhas.push(linha("Tempo de resposta", format!("{} ms", decimal(disco.tempo_resposta_ms, 2))));
                if disco.tem_temperatura {
                    linhas.push(linha("Temperatura", formatacao::temperatura_c(disco.temperatura_c)));
                }
            }
        }
        3 => {
            linhas.push(linha("Total", formatacao::velocidade_mbps(d.rede_total_bytes_por_segundo)));
            if d.redes.is_empty() {
                linhas.push(linha("Adaptadores", "—"));
            }
            for rede in &d.redes {
                let nome = if rede.descricao.is_empty() { &rede.nome } else { &rede.descricao };
                linhas.push(linha(
                    "Adaptador",
                    format!(
                        "{nome} · envio {} · recebimento {}",
                        formatacao::velocidade_mbps(rede.envio_bytes_por_segundo),
                        formatacao::velocidade_mbps(rede.recebimento_bytes_por_segundo)
                    ),
                ));
            }
        }
        _ => {
            linhas.push(linha("Utilização", formatacao::percentual_total(d.gpu_percentual)));
            linhas.push(linha("Motor 3D", formatacao::percentual_total(d.gpu_motor_3d)));
            linhas.push(linha("Cópia", formatacao::percentual_total(d.gpu_motor_copy)));
            linhas.push(linha("Codificação", formatacao::percentual_total(d.gpu_motor_encode)));
            linhas.push(linha("Decodificação", formatacao::percentual_total(d.gpu_motor_decode)));
            let dedicada = formatacao::memoria_mb(d.gpu_dedicada_bytes);
            if d.gpu_dedicada_total_bytes > 0 {
                linhas.push(linha(
                    "Memória dedicada",
                    format!("{dedicada} de {}", formatacao::memoria_mb(d.gpu_dedicada_total_bytes)),
                ));
            } else {
                linhas.push(linha("Memória dedicada", dedicada));
            }
            linhas.push(linha("Memória compartilhada", formatacao::memoria_mb(d.gpu_compartilhada_bytes)));
            match temperatura_gpu_exibida(sensores, Some(d)) {
                Some(valor) => linhas.push(linha("Temperatura", formatacao::temperatura_c(valor))),
                None => linhas.push(linha("Temperatura", "—")),
            }
            if let Some(s) = sensores {
                if let Some(potencia) = s.potencia_gpu_w {
                    linhas.push(linha("Potência", format!("{} W", decimal(potencia, 1))));
                }
                if let Some(clock) = s.clock_gpu_mhz {
                    linhas.push(linha("Clock", format!("{} MHz", arredondar(clock))));
                }
            }
            linhas.push(linha("Nome", if d.gpu_nome.is_empty() { "—".to_string() } else { d.gpu_nome.clone() }));
            if let Some(info) = info {
                linhas.push(linha("Driver", if info.gpu_driver_versao.is_empty() { "—".to_string() } else { info.gpu_driver_versao.clone() }));
                linhas.push(linha("Data do driver", if info.gpu_driver_data.is_empty() { "—".to_string() } else { info.gpu_driver_data.clone() }));
                linhas.push(linha("DirectX", if info.gpu_directx.is_empty() { "—".to_string() } else { info.gpu_directx.clone() }));
                linhas.push(linha("Local físico", if info.gpu_local_fisico.is_empty() { "—".to_string() } else { info.gpu_local_fisico.clone() }));
            }
        }
    }
    linhas
}
