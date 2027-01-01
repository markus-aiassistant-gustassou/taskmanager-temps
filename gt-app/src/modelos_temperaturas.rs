//! Monta as linhas da pagina Temperaturas a partir dos sensores unificados.

use gt_core::desempenho::nivel_temperatura;
use gt_core::formatacao;
use gt_core::idioma::{self, base, telas, Idioma};
use gt_core::sensores::{GrupoSensor, LeituraSensor, SensoresLeitura};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::{Dados, LinhaTemperatura, MainWindow};

/// Menor temperatura da escala da barra, em °C.
const TEMP_BARRA_MINIMA: f64 = 30.0;
/// Maior temperatura da escala da barra, em °C.
const TEMP_BARRA_MAXIMA: f64 = 100.0;
/// Maior rotacao da escala da barra, em RPM.
const RPM_BARRA_MAXIMA: f64 = 3000.0;

/// Diz se o sensor tem leitura que pode ser exibida.
fn sensor_legivel(sensor: &LeituraSensor) -> bool {
    sensor.disponivel && sensor.valor.is_finite()
}

/// Faixa de cor de um sensor: 0 baixa, 1 media, 2 alta, 3 neutro, -1 sem leitura.
/// As alturas de linha e as marcas de 70 e 85 °C da barra ficam em pagina_temperaturas.slint.
fn nivel_sensor(sensor: &LeituraSensor) -> i32 {
    if !sensor_legivel(sensor) {
        return -1;
    }
    if sensor.unidade == "°C" {
        nivel_temperatura(sensor.valor)
    } else {
        3
    }
}

/// Faixa do cabecalho do grupo, pela maior temperatura legivel do grupo.
fn nivel_grupo(sensores: &[&LeituraSensor]) -> i32 {
    let maior = sensores
        .iter()
        .filter(|sensor| sensor_legivel(sensor) && sensor.unidade == "°C")
        .map(|sensor| sensor.valor)
        .fold(None, |atual: Option<f64>, valor| {
            Some(atual.map_or(valor, |a| a.max(valor)))
        });
    match maior {
        Some(valor) => nivel_temperatura(valor),
        None if sensores.iter().any(|sensor| sensor_legivel(sensor)) => 3,
        None => -1,
    }
}

/// Rotulo textual da faixa, vazio quando normal, neutro ou sem leitura.
fn status_nivel(idioma: idioma::Idioma, nivel: i32) -> String {
    match nivel {
        2 => idioma::texto(idioma, telas::TEMP_STATUS_ALTA).to_string(),
        1 => idioma::texto(idioma, telas::TEMP_STATUS_MEDIA).to_string(),
        _ => String::new(),
    }
}

/// Sensor em °C mais quente da leitura, com grupo, nome e valor.
pub(crate) fn mais_quente(leitura: &SensoresLeitura) -> Option<(GrupoSensor, String, f64)> {
    let grupos = [
        GrupoSensor::Processador,
        GrupoSensor::PlacaMae,
        GrupoSensor::PlacaDeVideo,
        GrupoSensor::Armazenamento,
        GrupoSensor::Ventoinha,
        GrupoSensor::Outro,
    ];
    let mut melhor: Option<(GrupoSensor, String, f64)> = None;
    for grupo in grupos {
        for sensor in sensores_do_grupo(leitura, grupo) {
            if sensor.unidade == "°C" && sensor_legivel(sensor) {
                let vence = melhor.as_ref().is_none_or(|(_, _, valor)| sensor.valor > *valor);
                if vence {
                    melhor = Some((grupo, sensor.nome.clone(), sensor.valor));
                }
            }
        }
    }
    melhor
}

/// Chave do nome exibido do grupo de sensores.
fn grupo_chave(grupo: GrupoSensor) -> &'static str {
    match grupo {
        GrupoSensor::Processador => telas::TEMP_GRUPO_CPU,
        GrupoSensor::PlacaMae => telas::TEMP_GRUPO_PLACA_MAE,
        GrupoSensor::PlacaDeVideo => telas::TEMP_GRUPO_GPU,
        GrupoSensor::Armazenamento => telas::TEMP_GRUPO_ARMAZENAMENTO,
        GrupoSensor::Ventoinha => telas::TEMP_GRUPO_VENTOINHAS,
        GrupoSensor::Outro => telas::TEMP_GRUPO_OUTROS,
    }
}

/// Sensores da leitura que pertencem ao grupo pedido.
fn sensores_do_grupo<'a>(
    leitura: &'a SensoresLeitura,
    grupo: GrupoSensor,
) -> Vec<&'a LeituraSensor> {
    let fonte: &Vec<LeituraSensor> = match grupo {
        GrupoSensor::Processador => &leitura.processador,
        GrupoSensor::PlacaMae => &leitura.placa_mae,
        GrupoSensor::PlacaDeVideo => &leitura.placa_de_video,
        GrupoSensor::Armazenamento => &leitura.armazenamento,
        GrupoSensor::Ventoinha => &leitura.ventoinhas,
        GrupoSensor::Outro => &leitura.outros,
    };
    fonte.iter().filter(|sensor| sensor.grupo == grupo).collect()
}

/// Formata o valor atual do sensor com a unidade.
fn valor_sensor(sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma) -> String {
    if !sensor_legivel(sensor) {
        return "—".to_string();
    }
    if sensor.unidade == "°C" {
        formatacao::temperatura_c(sensor.valor)
    } else if sensor.unidade == "RPM" {
        formatacao::rpm(sensor.valor)
    } else if sensor.unidade == "V" {
        format!("{} V", formatacao::decimal(sensor.valor, 2, idioma))
    } else {
        format!(
            "{} {}",
            formatacao::decimal(sensor.valor, 1, idioma),
            sensor.unidade
        )
    }
}

/// Fracao de preenchimento da barra de um sensor.
fn fracao_barra(sensor: &LeituraSensor) -> f32 {
    if !sensor_legivel(sensor) {
        return 0.0;
    }
    let fracao = if sensor.unidade == "°C" {
        (sensor.valor - TEMP_BARRA_MINIMA) / (TEMP_BARRA_MAXIMA - TEMP_BARRA_MINIMA)
    } else if sensor.unidade == "RPM" {
        sensor.valor / RPM_BARRA_MAXIMA
    } else {
        0.0
    };
    fracao.clamp(0.0, 1.0) as f32
}

/// Monta o texto de minimo e/ou maximo do sensor, quando medidos.
fn minmax_sensor(sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma) -> String {
    match (sensor.minimo, sensor.maximo) {
        (Some(minimo), Some(maximo)) => {
            let minimo = formatacao::decimal(minimo, 1, idioma);
            let maximo = formatacao::decimal(maximo, 1, idioma);
            idioma::formatar(idioma, telas::TEMP_MINMAX, &[&minimo, &maximo])
        }
        (Some(minimo), None) => {
            let minimo = formatacao::decimal(minimo, 1, idioma);
            idioma::formatar(idioma, telas::TEMP_MINIMO, &[&minimo])
        }
        (None, Some(maximo)) => {
            let maximo = formatacao::decimal(maximo, 1, idioma);
            idioma::formatar(idioma, telas::TEMP_MAXIMO, &[&maximo])
        }
        (None, None) => String::new(),
    }
}

/// Aviso da pagina e estado dos botoes de PawnIO.
#[derive(Debug, PartialEq, Eq)]
struct AvisoTemperatura {
    aviso: String,
    mostrar_instalar: bool,
    reinstalar: bool,
}

/// Decide o aviso e os botoes de PawnIO conforme a leitura atual.
fn aviso_temperatura(idioma: Idioma, leitura: &SensoresLeitura) -> AvisoTemperatura {
    let precisa_atualizar = gt_platform::pawnio::precisa_instalar_pawnio(
        leitura.pawnio_instalado,
        &leitura.versao_pawnio,
    );
    let precisa_reparar = gt_platform::pawnio::precisa_reparar_pawnio(
        leitura.pawnio_instalado,
        leitura.pawnio_precisa_reparo,
    );
    let mostrar_instalar =
        !leitura.cpu_nao_suportada && (precisa_atualizar || precisa_reparar);
    let aviso = if leitura.cpu_nao_suportada {
        idioma::texto(idioma, telas::TEMP_AVISO_CPU_NAO_SUPORTADA).to_string()
    } else if !leitura.pawnio_instalado {
        idioma::texto(idioma, telas::TEMP_AVISO_SEM_PAWNIO).to_string()
    } else if precisa_reparar {
        idioma::texto(idioma, telas::TEMP_AVISO_REPARAR).to_string()
    } else if precisa_atualizar {
        idioma::texto(idioma, telas::TEMP_AVISO_DESATUALIZADO).to_string()
    } else {
        crate::textos::mensagem_sensor(idioma, &leitura.mensagem)
    };
    AvisoTemperatura {
        aviso,
        mostrar_instalar,
        reinstalar: precisa_reparar,
    }
}

/// Atualiza a pagina Temperaturas com as leituras unificadas.
pub fn definir_temperaturas(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let idioma = est.idioma;
    let mut linhas: Vec<LinhaTemperatura> = Vec::new();
    let Some(leitura) = est.paginas.sen_ultima.as_ref() else {
        dados.set_temperaturas(ModelRc::new(VecModel::from(Vec::<LinhaTemperatura>::new())));
        dados.set_temperaturas_altura(0.0);
        dados.set_temperatura_resumo(texto(idioma::texto(idioma, telas::TEMP_RESUMO)));
        dados.set_temperatura_detalhe(texto(idioma::texto(idioma, telas::TEMP_LENDO)));
        dados.set_temperatura_mostrar_instalar(false);
        dados.set_temperatura_texto_instalar(texto(idioma::texto(idioma, base::ACAO_INSTALAR_PAWNIO)));
        dados.set_temperatura_quente(texto(""));
        return;
    };
    let grupos = [
        GrupoSensor::Processador,
        GrupoSensor::PlacaMae,
        GrupoSensor::PlacaDeVideo,
        GrupoSensor::Armazenamento,
        GrupoSensor::Ventoinha,
        GrupoSensor::Outro,
    ];
    let mut total_sensores = 0usize;
    let mut altura = 0.0f32;
    for grupo in grupos {
        let sensores = sensores_do_grupo(leitura, grupo);
        if sensores.is_empty() {
            continue;
        }
        total_sensores += sensores.len();
        let mut hardwares: Vec<String> = Vec::new();
        for sensor in &sensores {
            if !sensor.hardware.is_empty() && !hardwares.contains(&sensor.hardware) {
                hardwares.push(sensor.hardware.clone());
            }
        }
        let resumo = if grupo == GrupoSensor::Ventoinha {
            sensores
                .iter()
                .map(|s| s.valor)
                .fold(None, |atual: Option<f64>, valor| {
                    Some(atual.map_or(valor, |a| a.max(valor)))
                })
                .map(formatacao::rpm)
                .unwrap_or_else(|| "—".to_string())
        } else {
            sensores
                .iter()
                .filter(|s| s.unidade == "°C" && s.valor > 0.0)
                .map(|s| s.valor)
                .fold(None, |atual: Option<f64>, valor| {
                    Some(atual.map_or(valor, |a| a.max(valor)))
                })
                .map(formatacao::temperatura_c)
                .unwrap_or_else(|| "—".to_string())
        };
        let nivel_cabecalho = nivel_grupo(&sensores);
        linhas.push(LinhaTemperatura {
            cabecalho: true,
            titulo: texto(idioma::texto(idioma, grupo_chave(grupo))),
            detalhe: texto(hardwares.join(" · ")),
            valor: texto(resumo),
            minmax: texto(""),
            barra: 0.0,
            nivel: nivel_cabecalho,
            status: texto(status_nivel(idioma, nivel_cabecalho)),
        });
        altura += 44.0;
        for sensor in sensores {
            let nivel = nivel_sensor(sensor);
            linhas.push(LinhaTemperatura {
                cabecalho: false,
                titulo: texto(sensor.nome.clone()),
                detalhe: texto(""),
                valor: texto(valor_sensor(sensor, idioma)),
                minmax: texto(minmax_sensor(sensor, idioma)),
                barra: fracao_barra(sensor),
                nivel,
                status: texto(status_nivel(idioma, nivel)),
            });
            altura += 40.0;
        }
    }
    if linhas.len() > 1 {
        altura += 2.0 * (linhas.len() as f32 - 1.0);
    }
    dados.set_temperaturas(ModelRc::new(VecModel::from(linhas)));
    dados.set_temperaturas_altura(altura);
    dados.set_temperatura_resumo(texto(idioma::texto(idioma, telas::TEMP_RESUMO)));
    let aviso = aviso_temperatura(idioma, leitura);
    dados.set_temperatura_mostrar_instalar(aviso.mostrar_instalar);
    let chave_botao = if aviso.reinstalar {
        base::ACAO_REINSTALAR_PAWNIO
    } else {
        base::ACAO_INSTALAR_PAWNIO
    };
    dados.set_temperatura_texto_instalar(texto(idioma::texto(idioma, chave_botao)));
    dados.set_temperatura_aviso(texto(aviso.aviso));
    let detalhe = if leitura.mensagem.is_empty() && !leitura.cpu_nao_suportada {
        let contagem = total_sensores.to_string();
        let chave = if total_sensores == 1 {
            telas::TEMP_LEITURA_AO_VIVO_UM
        } else {
            telas::TEMP_LEITURA_AO_VIVO_VARIOS
        };
        idioma::formatar(idioma, chave, &[contagem.as_str()])
    } else {
        idioma::texto(idioma, telas::TEMP_LEITURA_PARCIAL).to_string()
    };
    dados.set_temperatura_detalhe(texto(detalhe));
    let quente = mais_quente(leitura).map_or_else(String::new, |(grupo, nome, valor)| {
        idioma::formatar(
            idioma,
            telas::TEMP_MAIS_QUENTE,
            &[
                idioma::texto(idioma, grupo_chave(grupo)),
                &nome,
                &formatacao::temperatura_c(valor),
            ],
        )
    });
    dados.set_temperatura_quente(texto(quente));
}

#[cfg(test)]
#[path = "modelos_temperaturas_testes.rs"]
mod test;
