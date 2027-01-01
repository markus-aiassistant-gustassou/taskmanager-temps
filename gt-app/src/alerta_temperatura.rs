//! Maquina de estado do alerta de temperatura da bandeja.

use gt_core::formatacao;
use gt_core::idioma::{self, telas, Idioma};

/// Estado do aviso: verdadeiro quando a ultima leitura ja passou do limite.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AlertaTemperatura {
    avisado: bool,
    limite_anterior: Option<i32>,
}

impl AlertaTemperatura {
    /// Avalia a leitura e diz se deve avisar agora. Rearma 5 °C abaixo do limite.
    pub fn avaliar(&mut self, limite: Option<i32>, valor: Option<f64>) -> bool {
        if self.limite_anterior != limite {
            self.limite_anterior = limite;
            self.avisado = false;
        }
        let Some(limite) = limite else {
            self.avisado = false;
            return false;
        };
        let Some(valor) = valor else {
            return false;
        };
        if !self.avisado && valor >= limite as f64 {
            self.avisado = true;
            return true;
        }
        if valor < limite as f64 - 5.0 {
            self.avisado = false;
        }
        false
    }

    /// Permite um novo aviso no próximo cruzamento do limite.
    pub fn rearmar(&mut self) {
        self.avisado = false;
    }
}

/// Corpo do aviso da bandeja com sensor, valor e limite.
pub fn mensagem(idioma: Idioma, sensor: &str, valor: f64, limite: i32) -> String {
    let temperatura = formatacao::temperatura_c(valor);
    let numero = temperatura.trim_end_matches(" °C");
    idioma::formatar(
        idioma,
        telas::ALERTA_TEMP_CORPO,
        &[sensor, numero, &limite.to_string()],
    )
}

#[cfg(test)]
mod test {
    use super::{AlertaTemperatura, mensagem};
    use gt_core::idioma::Idioma;

    // Cruzar o limite avisa uma vez e seguir quente nao repete.
    #[test]
    fn cruza_o_limite_e_avisa_uma_vez() {
        let mut alerta = AlertaTemperatura::default();
        assert!(!alerta.avaliar(Some(85), Some(84.0)));
        assert!(alerta.avaliar(Some(85), Some(85.0)));
        assert!(!alerta.avaliar(Some(85), Some(92.0)));
        assert!(!alerta.avaliar(Some(85), Some(86.0)));
    }

    // Rearma somente quando esfria 5 graus abaixo do limite.
    #[test]
    fn rearma_so_abaixo_da_histerese() {
        let mut alerta = AlertaTemperatura::default();
        assert!(alerta.avaliar(Some(85), Some(90.0)));
        assert!(!alerta.avaliar(Some(85), Some(80.0)));
        assert!(!alerta.avaliar(Some(85), Some(79.9)));
        assert!(alerta.avaliar(Some(85), Some(85.0)));
    }

    // Desligado ou sem leitura nunca avisa.
    #[test]
    fn desligado_e_sem_leitura_nao_avisa() {
        let mut alerta = AlertaTemperatura::default();
        assert!(!alerta.avaliar(None, Some(99.0)));
        assert!(!alerta.avaliar(Some(85), None));
        assert!(alerta.avaliar(Some(85), Some(90.0)));
        assert!(!alerta.avaliar(Some(85), None));
        assert!(!alerta.avaliar(Some(85), Some(90.0)));
        assert!(!alerta.avaliar(None, Some(90.0)));
        assert!(alerta.avaliar(Some(85), Some(90.0)));
    }

    // Mudar o limite rearma o alerta para o novo valor.
    #[test]
    fn rearma_ao_mudar_limite() {
        let mut alerta = AlertaTemperatura::default();
        assert!(alerta.avaliar(Some(85), Some(90.0)));
        assert!(!alerta.avaliar(Some(95), Some(90.0)));
        assert!(alerta.avaliar(Some(95), Some(96.0)));
        assert!(alerta.avaliar(Some(85), Some(86.0)));
        assert!(!alerta.avaliar(Some(85), Some(86.0)));
    }

    // Rearmar manualmente permite avisar de novo sem esperar esfriar.
    #[test]
    fn rearmar_manual_permite_novo_aviso() {
        let mut alerta = AlertaTemperatura::default();
        assert!(alerta.avaliar(Some(85), Some(90.0)));
        assert!(!alerta.avaliar(Some(85), Some(90.0)));
        alerta.rearmar();
        assert!(alerta.avaliar(Some(85), Some(90.0)));
    }

    // Mensagem traz sensor, valor arredondado e limite.
    #[test]
    fn mensagem_traz_sensor_valor_e_limite() {
        assert_eq!(
            mensagem(Idioma::Portugues, "Pacote CPU", 90.2, 85),
            "Pacote CPU está em 90 °C, acima do limite de 85 °C."
        );
    }
}
