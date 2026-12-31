//! Monta cartoes, graficos e painel da pagina Desempenho e a pagina Temperaturas.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use gt_core::formatacao;
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::estado::EstadoApp;
use crate::{
    CartaoDesempenho, Dados, LinhaInfo, MainWindow,
};

/// Converte um texto comum em texto compartilhado da interface.
fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Formata um número com casas decimais e vírgula em pt-BR.
fn decimal(valor: f64, casas: usize) -> String {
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
fn arredondar(valor: f64) -> String {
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
}

/// Monta comandos de um grafico de linha de 60 pontos.
fn caminho_grafico(serie: &VecDeque<f64>, maximo: f64) -> String {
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
fn informacoes_cartao(est: &EstadoApp, id: usize) -> Vec<LinhaInfo> {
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
            let temperatura = sensores
                .filter(|s| s.cpu_tem_temperatura)
                .map(|s| s.temperatura_cpu)
                .or(if d.cpu_tem_temperatura { Some(d.cpu_temperatura) } else { None });
            match temperatura {
                Some(valor) => linhas.push(linha("Temperatura", format!("{} °C", arredondar(valor)))),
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
                    linhas.push(linha("Temperatura", format!("{} °C", arredondar(disco.temperatura_c))));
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
            let temperatura = sensores
                .filter(|s| s.gpu_tem_temperatura)
                .map(|s| s.temperatura_gpu)
                .or(if d.gpu_tem_temperatura { Some(d.gpu_temperatura) } else { None });
            match temperatura {
                Some(valor) => linhas.push(linha("Temperatura", format!("{} °C", arredondar(valor)))),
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

/// Atualiza os cartoes, os graficos e o painel lateral do cartao escolhido.
pub fn definir_desempenho(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let Some(d) = est.paginas.des_ultima.clone() else {
        dados.set_cartoes(ModelRc::new(VecModel::from(Vec::<CartaoDesempenho>::new())));
        dados.set_desempenho_info(ModelRc::new(VecModel::from(Vec::<LinhaInfo>::new())));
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
            grafico: texto(caminho_grafico(&est.paginas.hist_disco, 100.0)),
            selecionado: escolhido == 2,
        },
        CartaoDesempenho {
            id: 3,
            titulo: texto("Rede"),
            valor: texto(formatacao::velocidade_mbps(d.rede_total_bytes_por_segundo)),
            detalhe: texto(format!("{} adaptador(es)", d.redes.len())),
            grafico: texto(caminho_grafico(&est.paginas.hist_rede, rede_maxima)),
            selecionado: escolhido == 3,
        },
        CartaoDesempenho {
            id: 4,
            titulo: texto("GPU"),
            valor: texto(formatacao::percentual_total(d.gpu_percentual)),
            detalhe: texto(if d.gpu_nome.is_empty() { "—".to_string() } else { d.gpu_nome.clone() }),
            grafico: texto(caminho_grafico(&est.paginas.hist_gpu, 100.0)),
            selecionado: escolhido == 4,
        },
    ];
    let titulos = ["CPU", "Memória", "Disco", "Rede", "GPU"];
    dados.set_cartoes(ModelRc::new(VecModel::from(cartoes)));
    dados.set_desempenho_titulo(texto(titulos[escolhido]));
    dados.set_desempenho_info(ModelRc::new(VecModel::from(informacoes_cartao(est, escolhido))));
    dados.set_desempenho_estado(texto(""));
}

