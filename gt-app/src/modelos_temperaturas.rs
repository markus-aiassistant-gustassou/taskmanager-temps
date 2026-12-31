//! Monta as linhas da pagina Temperaturas a partir dos sensores unificados.

use gt_core::formatacao;
use gt_core::idioma::{self, base, telas};
use gt_core::sensores::{GrupoSensor, LeituraSensor, SensoresLeitura};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::{Dados, LinhaTemperatura, MainWindow};

/// Formata um numero sem casas decimais, arredondando para inteiro.
fn arredondar(valor: f64) -> String {
    format!("{}", valor.round() as i64)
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
    if sensor.unidade == "°C" {
        format!("{} °C", arredondar(sensor.valor))
    } else if sensor.unidade == "RPM" {
        format!("{} RPM", arredondar(sensor.valor))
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
    let fracao = if sensor.unidade == "°C" {
        (sensor.valor - 30.0) / 70.0
    } else if sensor.unidade == "RPM" {
        sensor.valor / 3000.0
    } else {
        0.0
    };
    fracao.clamp(0.0, 1.0) as f32
}

/// Monta o texto de minimo e maximo do sensor, quando medidos.
fn minmax_sensor(sensor: &LeituraSensor, idioma: gt_core::idioma::Idioma) -> String {
    match (sensor.minimo, sensor.maximo) {
        (Some(minimo), Some(maximo)) => {
            let minimo = formatacao::decimal(minimo, 1, idioma);
            let maximo = formatacao::decimal(maximo, 1, idioma);
            idioma::formatar(idioma, telas::TEMP_MINMAX, &[&minimo, &maximo])
        }
        _ => String::new(),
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
                .map(|valor| format!("{} RPM", arredondar(valor)))
                .unwrap_or_else(|| "—".to_string())
        } else {
            sensores
                .iter()
                .filter(|s| s.unidade == "°C" && s.valor > 0.0)
                .map(|s| s.valor)
                .fold(None, |atual: Option<f64>, valor| {
                    Some(atual.map_or(valor, |a| a.max(valor)))
                })
                .map(|valor| format!("{} °C", arredondar(valor)))
                .unwrap_or_else(|| "—".to_string())
        };
        linhas.push(LinhaTemperatura {
            cabecalho: true,
            titulo: texto(idioma::texto(idioma, grupo_chave(grupo))),
            detalhe: texto(hardwares.join(" · ")),
            valor: texto(resumo),
            minmax: texto(""),
            barra: 0.0,
        });
        altura += 44.0;
        for sensor in sensores {
            linhas.push(LinhaTemperatura {
                cabecalho: false,
                titulo: texto(sensor.nome.clone()),
                detalhe: texto(""),
                valor: texto(valor_sensor(sensor, idioma)),
                minmax: texto(minmax_sensor(sensor, idioma)),
                barra: fracao_barra(sensor),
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
    let precisa_atualizar =
        gt_platform::pawnio::precisa_instalar_pawnio(leitura.pawnio_instalado, &leitura.versao_pawnio);
    let precisa_reparar = gt_platform::pawnio::precisa_reparar_pawnio(
        leitura.pawnio_instalado,
        leitura.pawnio_precisa_reparo,
    );
    let precisa_pawnio = precisa_atualizar || precisa_reparar;
    dados.set_temperatura_mostrar_instalar(precisa_pawnio);
    let chave_botao = if precisa_reparar {
        base::ACAO_REINSTALAR_PAWNIO
    } else {
        base::ACAO_INSTALAR_PAWNIO
    };
    dados.set_temperatura_texto_instalar(texto(idioma::texto(idioma, chave_botao)));
    let aviso = if !leitura.pawnio_instalado {
        idioma::texto(idioma, telas::TEMP_AVISO_SEM_PAWNIO).to_string()
    } else if precisa_reparar {
        idioma::texto(idioma, telas::TEMP_AVISO_REPARAR).to_string()
    } else if precisa_atualizar {
        idioma::texto(idioma, telas::TEMP_AVISO_DESATUALIZADO).to_string()
    } else {
        crate::textos::mensagem_sensor(idioma, &leitura.mensagem)
    };
    dados.set_temperatura_aviso(texto(aviso));
    let detalhe = if leitura.mensagem.is_empty() {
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
}
