//! Monta as linhas da pagina Temperaturas a partir dos sensores unificados.

use gt_core::desempenho::nivel_temperatura;
use gt_core::formatacao;
use gt_core::idioma::{self, base, telas};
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
    if !sensor_legivel(sensor) {
        return "—".to_string();
    }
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
mod test {
    use super::*;
    use gt_core::idioma::Idioma;

    // Monta um sensor com os campos que cada teste varia.
    fn sensor(nome: &str, valor: f64, unidade: &str) -> LeituraSensor {
        let mut leitura = LeituraSensor::default();
        leitura.nome = nome.to_string();
        leitura.valor = valor;
        leitura.unidade = unidade.to_string();
        leitura
    }

    // Nivel segue a faixa de temperatura; RPM e neutro; sem leitura e -1.
    #[test]
    fn nivel_sensor_por_faixa_unidade_e_leitura() {
        assert_eq!(nivel_sensor(&sensor("Núcleo", 65.0, "°C")), 0);
        assert_eq!(nivel_sensor(&sensor("Núcleo", 75.0, "°C")), 1);
        assert_eq!(nivel_sensor(&sensor("Núcleo", 90.0, "°C")), 2);
        assert_eq!(nivel_sensor(&sensor("Ventoinha", 1200.0, "RPM")), 3);
        let mut sem_leitura = sensor("Núcleo", 56.0, "°C");
        sem_leitura.disponivel = false;
        assert_eq!(nivel_sensor(&sem_leitura), -1);
        assert_eq!(nivel_sensor(&sensor("Núcleo", f64::NAN, "°C")), -1);
    }

    // Sensor sem leitura vira travessao, nunca um zero falso.
    #[test]
    fn valor_sensor_sem_leitura_vira_travessao() {
        let mut sem_leitura = sensor("Núcleo", 56.0, "°C");
        sem_leitura.disponivel = false;
        assert_eq!(valor_sensor(&sem_leitura, Idioma::Portugues), "—");
        assert_eq!(
            valor_sensor(&sensor("Núcleo", f64::NAN, "°C"), Idioma::Portugues),
            "—"
        );
        assert_eq!(
            valor_sensor(&sensor("Núcleo", 56.0, "°C"), Idioma::Portugues),
            "56 °C"
        );
    }

    // Minimo ou maximo sozinho aparece; os dois juntos seguem o texto atual.
    #[test]
    fn minmax_sensor_parcial_mostra_so_o_lado_que_existe() {
        let mut so_minimo = sensor("Núcleo", 56.0, "°C");
        so_minimo.minimo = Some(40.0);
        assert_eq!(minmax_sensor(&so_minimo, Idioma::Portugues), "mín. 40,0");
        let mut so_maximo = sensor("Núcleo", 56.0, "°C");
        so_maximo.maximo = Some(88.0);
        assert_eq!(minmax_sensor(&so_maximo, Idioma::Portugues), "máx. 88,0");
        let mut os_dois = sensor("Núcleo", 56.0, "°C");
        os_dois.minimo = Some(40.0);
        os_dois.maximo = Some(88.0);
        assert_eq!(minmax_sensor(&os_dois, Idioma::Portugues), "mín. 40,0 · máx. 88,0");
        assert_eq!(
            minmax_sensor(&sensor("Núcleo", 56.0, "°C"), Idioma::Portugues),
            ""
        );
    }

    // Mais quente e o maior em °C com leitura, ignorando sensor sem leitura.
    #[test]
    fn mais_quente_escolhe_o_maior_e_ignora_sem_leitura() {
        let mut leitura = SensoresLeitura::default();
        let mut gpu = sensor("GPU", 99.0, "°C");
        gpu.grupo = GrupoSensor::PlacaDeVideo;
        gpu.disponivel = false;
        let mut pacote = sensor("Pacote", 82.0, "°C");
        pacote.grupo = GrupoSensor::Processador;
        let mut ssd = sensor("SSD", 45.0, "°C");
        ssd.grupo = GrupoSensor::Armazenamento;
        leitura.processador.push(pacote);
        leitura.placa_de_video.push(gpu);
        leitura.armazenamento.push(ssd);
        assert_eq!(
            mais_quente(&leitura),
            Some((GrupoSensor::Processador, "Pacote".to_string(), 82.0))
        );
        assert_eq!(mais_quente(&SensoresLeitura::default()), None);
    }
}
