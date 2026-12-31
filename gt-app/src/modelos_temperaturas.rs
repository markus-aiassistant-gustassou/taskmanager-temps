//! Monta as linhas da pagina Temperaturas a partir dos sensores unificados.

use gt_core::sensores::{GrupoSensor, LeituraSensor, SensoresLeitura};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::estado::EstadoApp;
use crate::{Dados, LinhaTemperatura, MainWindow};

/// Converte um texto comum em texto compartilhado da interface.
fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Formata um número com casas decimais e vírgula em pt-BR.
fn decimal(valor: f64, casas: usize) -> String {
    format!("{:.*}", casas, valor).replace('.', ",")
}

/// Formata um número sem casas decimais, arredondando para inteiro.
fn arredondar(valor: f64) -> String {
    format!("{}", valor.round() as i64)
}
/// Nome exibido do grupo de sensores.
fn grupo_rotulo(grupo: GrupoSensor) -> &'static str {
    match grupo {
        GrupoSensor::Processador => "Processador",
        GrupoSensor::PlacaMae => "Placa-mãe",
        GrupoSensor::PlacaDeVideo => "Placa de vídeo",
        GrupoSensor::Armazenamento => "Armazenamento",
        GrupoSensor::Ventoinha => "Ventoinhas",
        GrupoSensor::Outro => "Outros",
    }
}

/// Sensores da leitura que pertencem ao grupo pedido.
fn sensores_do_grupo<'a>(leitura: &'a SensoresLeitura, grupo: GrupoSensor) -> Vec<&'a LeituraSensor> {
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
fn valor_sensor(sensor: &LeituraSensor) -> String {
    if sensor.unidade == "°C" {
        format!("{} °C", arredondar(sensor.valor))
    } else if sensor.unidade == "RPM" {
        format!("{} RPM", arredondar(sensor.valor))
    } else if sensor.unidade == "V" {
        format!("{} V", decimal(sensor.valor, 2))
    } else {
        format!("{} {}", decimal(sensor.valor, 1), sensor.unidade)
    }
}

/// Fração de preenchimento da barra de um sensor.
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

/// Monta o texto de mínimo e máximo do sensor, quando medidos.
fn minmax_sensor(sensor: &LeituraSensor) -> String {
    match (sensor.minimo, sensor.maximo) {
        (Some(minimo), Some(maximo)) => format!(
            "mín. {} · máx. {}",
            decimal(minimo, 1),
            decimal(maximo, 1)
        ),
        _ => String::new(),
    }
}

/// Atualiza a pagina Temperaturas com as leituras unificadas.
pub fn definir_temperaturas(ui: &MainWindow, est: &mut EstadoApp) {
    let dados = ui.global::<Dados>();
    let mut linhas: Vec<LinhaTemperatura> = Vec::new();
    let Some(leitura) = est.paginas.sen_ultima.as_ref() else {
        dados.set_temperaturas(ModelRc::new(VecModel::from(Vec::<LinhaTemperatura>::new())));
        dados.set_temperaturas_altura(0.0);
        dados.set_temperatura_detalhe(texto("Lendo sensores..."));
        dados.set_temperatura_mostrar_instalar(false);
        dados.set_temperatura_texto_instalar(texto("Instalar PawnIO"));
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
                .fold(None, |atual: Option<f64>, valor| Some(atual.map_or(valor, |a| a.max(valor))))
                .map(|valor| format!("{} RPM", arredondar(valor)))
                .unwrap_or_else(|| "—".to_string())
        } else {
            sensores
                .iter()
                .filter(|s| s.unidade == "°C" && s.valor > 0.0)
                .map(|s| s.valor)
                .fold(None, |atual: Option<f64>, valor| Some(atual.map_or(valor, |a| a.max(valor))))
                .map(|valor| format!("{} °C", arredondar(valor)))
                .unwrap_or_else(|| "—".to_string())
        };
        linhas.push(LinhaTemperatura {
            cabecalho: true,
            titulo: texto(grupo_rotulo(grupo)),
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
                valor: texto(valor_sensor(sensor)),
                minmax: texto(minmax_sensor(sensor)),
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
    dados.set_temperatura_resumo(texto("Temperaturas do hardware"));
    let precisa_atualizar =
        gt_platform::pawnio::precisa_instalar_pawnio(leitura.pawnio_instalado, &leitura.versao_pawnio);
    let precisa_reparar = gt_platform::pawnio::precisa_reparar_pawnio(
        leitura.pawnio_instalado,
        leitura.pawnio_precisa_reparo,
    );
    let precisa_pawnio = precisa_atualizar || precisa_reparar;
    dados.set_temperatura_mostrar_instalar(precisa_pawnio);
    dados.set_temperatura_texto_instalar(texto(if precisa_reparar {
        "Reinstalar PawnIO"
    } else {
        "Instalar PawnIO"
    }));
    let aviso = if !leitura.pawnio_instalado {
        "Para ver processador e placa mãe, instale o driver PawnIO ou use o botão Instalar PawnIO.".to_string()
    } else if precisa_reparar {
        "O driver PawnIO está instalado, mas o Windows não permitiu abrir o dispositivo. Use o botão Reinstalar PawnIO.".to_string()
    } else if precisa_atualizar {
        "O driver PawnIO está desatualizado. Atualize para ler processador e placa mãe.".to_string()
    } else {
        leitura.mensagem.clone()
    };
    dados.set_temperatura_aviso(texto(aviso));
    let detalhe = if leitura.mensagem.is_empty() {
        format!("Leitura ao vivo · {total_sensores} sensores")
    } else {
        "Leitura parcial ou indisponível".to_string()
    };
    dados.set_temperatura_detalhe(texto(detalhe));
}
