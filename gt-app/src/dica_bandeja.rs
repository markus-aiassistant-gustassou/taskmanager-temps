//! Texto da dica da bandeja, montado das ultimas leituras.

use gt_core::formatacao;
use gt_core::idioma::{self, base};

use crate::estado::EstadoApp;
use crate::modelos_temperaturas;

/// Texto da dica: nome do programa e, quando ha leitura, CPU e sensor mais quente.
pub fn texto(nome_app: &str, cpu_percentual: Option<f64>, sensor: Option<(&str, f64)>) -> String {
    let mut partes: Vec<String> = Vec::new();
    if let Some(cpu) = cpu_percentual {
        partes.push(format!("CPU {}", formatacao::percentual_total(cpu)));
    }
    if let Some((nome, valor)) = sensor {
        partes.push(format!("{} {}", nome, formatacao::temperatura_c(valor)));
    }
    if partes.is_empty() {
        nome_app.to_string()
    } else {
        format!("{}\n{}", nome_app, partes.join(" · "))
    }
}

/// Texto da dica a partir das ultimas leituras guardadas no estado.
pub fn texto_do_estado(est: &EstadoApp) -> String {
    let nome_app = idioma::texto(est.idioma, base::BASE_APP_NOME);
    let cpu = est
        .paginas
        .sen_ultima
        .as_ref()
        .and_then(|leitura| leitura.cpu_percentual_sistema)
        .or_else(|| {
            est.paginas
                .des_ultima
                .as_ref()
                .map(|leitura| leitura.cpu_percentual)
        });
    let sensor = est
        .paginas
        .sen_ultima
        .as_ref()
        .and_then(|leitura| modelos_temperaturas::mais_quente(leitura));
    let sensor_ref = sensor.as_ref().map(|(_, nome, valor)| (nome.as_str(), *valor));
    texto(&nome_app, cpu, sensor_ref)
}

#[cfg(test)]
mod test {
    use super::{texto, texto_do_estado};
    use gt_core::configuracao::Configuracao;
    use gt_core::desempenho::DesempenhoLeitura;
    use gt_core::idioma::Idioma;
    use gt_core::sensores::SensoresLeitura;

    // Estado base sem bandeja e sem leituras.
    fn estado_vazio() -> crate::estado::Estado {
        crate::estado::novo(Configuracao::default(), None, Idioma::Portugues)
    }

    // Dica completa traz nome, CPU e sensor mais quente.
    #[test]
    fn dica_traz_nome_cpu_e_sensor_mais_quente() {
        let texto = texto(
            "Gerenciador de Temperaturas",
            Some(12.4),
            Some(("Pacote CPU", 77.6)),
        );
        assert_eq!(
            texto,
            "Gerenciador de Temperaturas\nCPU 12% · Pacote CPU 78 °C"
        );
    }

    // Sem leitura a dica fica so com o nome do programa.
    #[test]
    fn dica_sem_leitura_mostra_so_o_nome() {
        assert_eq!(texto("Gerenciador de Temperaturas", None, None), "Gerenciador de Temperaturas");
        assert_eq!(
            texto("Gerenciador de Temperaturas", Some(3.0), None),
            "Gerenciador de Temperaturas\nCPU 3%"
        );
        assert_eq!(
            texto("Gerenciador de Temperaturas", None, Some(("GPU", 55.0))),
            "Gerenciador de Temperaturas\nGPU 55 °C"
        );
    }

    // A dica prefere o CPU medido pelos sensores ao CPU da pagina Desempenho.
    #[test]
    fn dica_prefere_cpu_do_sistema_dos_sensores() {
        let estado = estado_vazio();
        let mut est = estado.borrow_mut();
        est.paginas.sen_ultima = Some(SensoresLeitura {
            cpu_percentual_sistema: Some(7.0),
            ..Default::default()
        });
        est.paginas.des_ultima = Some(DesempenhoLeitura {
            cpu_percentual: 25.0,
            ..Default::default()
        });
        let dica = texto_do_estado(&est);
        assert!(dica.contains("CPU 7%"), "dica: {dica}");
        assert!(!dica.contains("CPU 25%"), "dica: {dica}");
    }

    // Sem a leitura do sistema, a dica cai no CPU da pagina Desempenho.
    #[test]
    fn dica_usa_cpu_do_desempenho_como_reserva() {
        let estado = estado_vazio();
        let mut est = estado.borrow_mut();
        est.paginas.des_ultima = Some(DesempenhoLeitura {
            cpu_percentual: 25.0,
            ..Default::default()
        });
        let dica = texto_do_estado(&est);
        assert!(dica.contains("CPU 25%"), "dica: {dica}");
    }

    // A dica arredonda a temperatura do mesmo jeito que a pagina Temperaturas.
    #[test]
    fn dica_arredonda_temperatura_como_temperaturas() {
        assert_eq!(
            texto("Gerenciador de Temperaturas", None, Some(("Pacote CPU", 60.5))),
            "Gerenciador de Temperaturas\nPacote CPU 60 °C"
        );
        assert_eq!(
            texto("Gerenciador de Temperaturas", None, Some(("Pacote CPU", 61.5))),
            "Gerenciador de Temperaturas\nPacote CPU 62 °C"
        );
    }
}
