//! Painel lateral de informacoes da pagina Desempenho.
use std::time::{SystemTime, UNIX_EPOCH};
use gt_core::desempenho::{temperatura_cpu_exibida, temperatura_gpu_exibida};
use gt_core::formatacao;
use gt_core::idioma::{self, base, telas, Idioma};
use gt_core::sensores::{InfoSistema, SensoresLeitura};
use crate::estado::EstadoApp;
use crate::modelos_comum::linha;
use crate::modelos_desempenho::arredondar;
use crate::textos;
use crate::LinhaInfo;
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
/// Cache em KB no formato do idioma; zero vira travessao.
fn cache(kb: f64, idioma: Idioma) -> String {
    if kb <= 0.0 {
        "—".to_string()
    } else {
        formatacao::cache_kb(kb, idioma)
    }
}

/// Memoria opcional formatada, ou indicador de leitura indisponivel.
fn memoria_opcional(valor: Option<i64>, idioma: Idioma) -> String {
    match valor {
        Some(bytes) => formatacao::memoria_mb(bytes, idioma),
        None => "—".to_string(),
    }
}

/// Cria uma linha com rotulo traduzido e valor formatado.
fn linha_info(idioma: Idioma, chave: &str, valor: impl Into<String>) -> LinhaInfo {
    linha(idioma::texto(idioma, chave), valor)
}
/// Monta as linhas do painel lateral do cartao escolhido.
pub fn informacoes_cartao(est: &EstadoApp, id: usize) -> Vec<LinhaInfo> {
    let Some(d) = est.paginas.des_ultima.as_ref() else {
        return Vec::new();
    };
    let idioma = est.idioma;
    let info_sistema: Option<&InfoSistema> = est.paginas.des_info.as_ref();
    let sensores: Option<&SensoresLeitura> = est.paginas.sen_ultima.as_ref();
    let mut linhas: Vec<LinhaInfo> = Vec::new();
    match id {
        0 => {
            linhas.push(linha_info(idioma, telas::DESEMPENHO_UTILIZACAO, formatacao::percentual_total(d.cpu_percentual)));
            let velocidade = formatacao::decimal(d.cpu_velocidade_ghz, 2, idioma);
            linhas.push(linha_info(idioma, telas::DESEMPENHO_VELOCIDADE, format!("{velocidade} GHz")));
            linhas.push(linha_info(idioma, base::PAGINA_PROCESSOS, formatacao::inteiro(d.processos as i64, idioma)));
            linhas.push(linha_info(idioma, telas::INFO_THREADS, formatacao::inteiro(d.threads as i64, idioma)));
            linhas.push(linha_info(idioma, telas::INFO_IDENTIFICADORES, formatacao::inteiro(d.identificadores as i64, idioma)));
            if let Some(info) = info_sistema {
                linhas.push(linha_info(idioma, telas::DESEMPENHO_TEMPO_ATIVIDADE, tempo_atividade(info.inicio_sistema_unix)));
            }
            match temperatura_cpu_exibida(sensores, Some(d)) {
                Some(valor) => linhas.push(linha_info(
                    idioma,
                    telas::DESEMPENHO_TEMPERATURA,
                    formatacao::temperatura_c(valor),
                )),
                None => linhas.push(linha_info(idioma, telas::DESEMPENHO_TEMPERATURA, "—")),
            }
            if let Some(s) = sensores {
                if let Some(frequencia) = s.frequencia_cpu_ghz {
                    let valor = formatacao::decimal(frequencia, 2, idioma);
                    linhas.push(linha_info(idioma, telas::DESEMPENHO_FREQ_ATUAL, format!("{valor} GHz")));
                }
                if let Some(potencia) = s.potencia_cpu_w {
                    let valor = formatacao::decimal(potencia, 1, idioma);
                    linhas.push(linha_info(idioma, telas::DESEMPENHO_POTENCIA, format!("{valor} W")));
                }
            }
            if let Some(info) = info_sistema {
                linhas.push(linha_info(idioma, base::COLUNA_NOME, info.nome_cpu.clone()));
                let base = formatacao::decimal(info.velocidade_base_ghz, 2, idioma);
                linhas.push(linha_info(idioma, telas::DESEMPENHO_VELOCIDADE_BASE, format!("{base} GHz")));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_NUCLEOS, info.nucleos_fisicos.to_string()));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_PROC_LOGICOS, info.processadores_logicos.to_string()));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_VIRTUALIZACAO, textos::habilitado(idioma, &info.virtualizacao)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_CACHE_L1, cache(info.cache_l1_kb, idioma)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_CACHE_L2, cache(info.cache_l2_kb, idioma)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_CACHE_L3, cache(info.cache_l3_kb, idioma)));
            }
        }
        1 => {
            let em_uso = formatacao::memoria_mb(d.memoria_em_uso_bytes, idioma);
            let compactada = memoria_opcional(d.memoria_compactada_bytes, idioma);
            linhas.push(linha_info(idioma, telas::DESEMPENHO_EM_USO_COMPACTADA, format!("{em_uso} ({compactada})")));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_DISPONIVEL, formatacao::memoria_mb(d.memoria_disponivel_bytes, idioma)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_CONFIRMADO, memoria_opcional(d.memoria_confirmada_bytes, idioma)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_EM_CACHE, formatacao::memoria_mb(d.memoria_em_cache_bytes, idioma)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_RESERVA_PAGINAVEL, formatacao::memoria_mb(d.memoria_reservada_paginavel, idioma)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_RESERVA_NAO_PAGINAVEL, formatacao::memoria_mb(d.memoria_reservada_nao_paginavel, idioma)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_COMPACTADA, memoria_opcional(d.memoria_compactada_bytes, idioma)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_TOTAL, formatacao::memoria_mb(d.memoria_total_bytes, idioma)));
            if let Some(info_sistema) = info_sistema {
                let vel = arredondar(info_sistema.memoria_velocidade_mts);
                linhas.push(linha_info(idioma, telas::DESEMPENHO_VELOCIDADE, format!("{vel} MT/s")));
                let usados = info_sistema.memoria_slots_usados.to_string();
                let totais = info_sistema.memoria_slots_totais.to_string();
                let slots = if info_sistema.memoria_slots_totais > 0 {
                    idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&usados, &totais])
                } else {
                    "—".to_string()
                };
                linhas.push(linha_info(idioma, telas::DESEMPENHO_SLOTS_USADOS, slots));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_FORMATO, info_sistema.memoria_formato.clone()));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_RESERVADA_HARDWARE, memoria_opcional(info_sistema.memoria_reservada_hardware, idioma)));
                linhas.push(linha_info(idioma, telas::TEMP_GRUPO_PLACA_MAE, info_sistema.placa_mae.clone()));
            }
        }
        2 => {
            if d.discos.is_empty() {
                linhas.push(linha_info(idioma, telas::DESEMPENHO_DISCOS, "—"));
            }
            for disco in &d.discos {
                let capacidade = formatacao::decimal(
                    disco.capacidade_bytes as f64 / 1_073_741_824.0,
                    1,
                    idioma,
                );
                let tipo = textos::tipo_disco(idioma, &disco.tipo);
                linhas.push(linha_info(idioma, base::COLUNA_DISCO, format!("{} ({}) · {} · {capacidade} GB", disco.modelo, disco.letra, tipo)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_ATIVIDADE, formatacao::percentual_total(disco.atividade_percentual)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_LEITURA, formatacao::velocidade_mb_s(disco.leitura_bytes_por_segundo, idioma)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_ESCRITA, formatacao::velocidade_mb_s(disco.escrita_bytes_por_segundo, idioma)));
                let resposta = formatacao::decimal(disco.tempo_resposta_ms, 2, idioma);
                linhas.push(linha_info(idioma, telas::DESEMPENHO_TEMPO_RESPOSTA, format!("{resposta} ms")));
                if disco.tem_temperatura {
                    linhas.push(linha_info(idioma, telas::DESEMPENHO_TEMPERATURA, formatacao::temperatura_c(disco.temperatura_c)));
                }
            }
        }
        3 => {
            linhas.push(linha_info(idioma, telas::DESEMPENHO_TOTAL, formatacao::velocidade_mbps(d.rede_total_bytes_por_segundo, idioma)));
            if d.redes.is_empty() {
                linhas.push(linha_info(idioma, telas::DESEMPENHO_ADAPTADORES, "—"));
            }
            for rede in &d.redes {
                let nome = if rede.descricao.is_empty() {
                    rede.nome.as_str()
                } else {
                    rede.descricao.as_str()
                };
                let envio = formatacao::velocidade_mbps(rede.envio_bytes_por_segundo, idioma);
                let recebimento =
                    formatacao::velocidade_mbps(rede.recebimento_bytes_por_segundo, idioma);
                let detalhe = idioma::formatar(
                    idioma,
                    telas::DESEMPENHO_ADAPTADOR_DETALHE,
                    &[nome, &envio, &recebimento],
                );
                linhas.push(linha_info(idioma, telas::DESEMPENHO_ADAPTADOR, detalhe));
            }
        }
        _ => {
            linhas.push(linha_info(idioma, telas::DESEMPENHO_UTILIZACAO, formatacao::percentual_total(d.gpu_percentual)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_GPU_MOTOR_3D, formatacao::percentual_total(d.gpu_motor_3d)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_GPU_COPIA, formatacao::percentual_total(d.gpu_motor_copy)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_GPU_CODIFICACAO, formatacao::percentual_total(d.gpu_motor_encode)));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_GPU_DECODIFICACAO, formatacao::percentual_total(d.gpu_motor_decode)));
            let dedicada = formatacao::memoria_mb(d.gpu_dedicada_bytes, idioma);
            let total = formatacao::memoria_mb(d.gpu_dedicada_total_bytes, idioma);
            let detalhe = if d.gpu_dedicada_total_bytes > 0 {
                idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&dedicada, &total])
            } else {
                dedicada
            };
            linhas.push(linha_info(idioma, telas::DESEMPENHO_MEMORIA_DEDICADA, detalhe));
            linhas.push(linha_info(idioma, telas::DESEMPENHO_MEMORIA_COMPARTILHADA, formatacao::memoria_mb(d.gpu_compartilhada_bytes, idioma)));
            match temperatura_gpu_exibida(sensores, Some(d)) {
                Some(valor) => linhas.push(linha_info(
                    idioma,
                    telas::DESEMPENHO_TEMPERATURA,
                    formatacao::temperatura_c(valor),
                )),
                None => linhas.push(linha_info(idioma, telas::DESEMPENHO_TEMPERATURA, "—")),
            }
            if let Some(potencia) = sensores
                .and_then(|s| s.potencia_gpu_w)
                .or(d.gpu_potencia_w)
            {
                let valor = formatacao::decimal(potencia, 1, idioma);
                linhas.push(linha_info(idioma, telas::DESEMPENHO_POTENCIA, format!("{valor} W")));
            }
            if let Some(s) = sensores {
                if let Some(clock) = s.clock_gpu_mhz {
                    let valor = arredondar(clock);
                    linhas.push(linha_info(idioma, telas::DESEMPENHO_CLOCK, format!("{valor} MHz")));
                }
            }
            let nome = if d.gpu_nome.is_empty() {
                "—".to_string()
            } else {
                d.gpu_nome.clone()
            };
            linhas.push(linha_info(idioma, base::COLUNA_NOME, nome));
            if let Some(info_sistema) = info_sistema {
                let valor = |texto: &str| {
                    if texto.is_empty() {
                        "—".to_string()
                    } else {
                        texto.to_string()
                    }
                };
                linhas.push(linha_info(idioma, telas::DESEMPENHO_DRIVER, valor(&info_sistema.gpu_driver_versao)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_DATA_DRIVER, valor(&info_sistema.gpu_driver_data)));
                linhas.push(linha_info(idioma, "DirectX", valor(&info_sistema.gpu_directx)));
                linhas.push(linha_info(idioma, telas::DESEMPENHO_LOCAL_FISICO, valor(&info_sistema.gpu_local_fisico)));
            }
        }
    }
    linhas
}
