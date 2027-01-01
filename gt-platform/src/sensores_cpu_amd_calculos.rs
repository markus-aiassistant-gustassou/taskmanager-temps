//! Contas puras da leitura de processadores AMD Ryzen.

use super::SensorCpuValor;

/// Configuracao dos sensores de CCD para um modelo de processador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConfigCcd {
    /// Primeiro registrador SMN de temperatura dos CCDs.
    pub base: u32,
    /// Quantidade de CCDs consultada.
    pub quantidade: usize,
    /// Verdadeiro quando a presenca vem do bit 11 do registrador.
    pub bit_validade: bool,
}

/// Le a temperatura Tctl do SMN, ja sem o deslocamento de 49 graus quando presente.
pub(crate) fn temperatura_tctl(raw: u32) -> f64 {
    let mut temperatura = ((raw >> 21) & 0x7FF) as f64 * 0.125;
    let deslocamento = (raw & 0x0008_0000) != 0 || (raw & 0x0003_0000) == 0x0003_0000;
    if deslocamento {
        temperatura -= 49.0;
    }
    temperatura
}

/// Deslocamento de Tdie em relacao a Tctl pelos nomes de modelo conhecidos.
pub(crate) fn offset_por_nome(nome: &str) -> Option<f64> {
    let minusculo = nome.to_ascii_lowercase();
    if minusculo.contains("1600x")
        || minusculo.contains("1700x")
        || minusculo.contains("1800x")
    {
        Some(-20.0)
    } else if minusculo.contains("threadripper 19") || minusculo.contains("threadripper 29") {
        Some(-27.0)
    } else if minusculo.contains("2700x") {
        Some(-10.0)
    } else {
        None
    }
}

/// Monta os sensores de temperatura do processador e a temperatura principal.
pub(crate) fn temperatura_principal(
    raw: u32,
    nome_processador: &str,
) -> (Vec<SensorCpuValor>, Option<f64>) {
    let tctl = temperatura_tctl(raw);
    let plausivel = |valor: f64| valor.is_finite() && valor > 0.0 && valor <= 125.0;
    let mut sensores = Vec::new();
    let Some(deslocamento) = offset_por_nome(nome_processador) else {
        if plausivel(tctl) {
            sensores.push(sensor("cpu/tctl-tdie", "CPU (Tctl/Tdie)", tctl));
            return (sensores, Some(tctl));
        }
        return (Vec::new(), None);
    };
    let tdie = tctl + deslocamento;
    if plausivel(tctl) {
        sensores.push(sensor("cpu/tctl", "CPU (Tctl)", tctl));
    }
    let mut principal = None;
    if plausivel(tdie) {
        sensores.push(sensor("cpu/tdie", "CPU (Tdie)", tdie));
        principal = Some(tdie);
    }
    if principal.is_none() && plausivel(tctl) {
        principal = Some(tctl);
    }
    (sensores, principal)
}

/// Configuração de CCDs suportados conforme familia e modelo.
pub(crate) fn config_ccd(familia: u32, modelo: u32) -> Option<ConfigCcd> {
    let turin = familia == 0x1A && modelo <= 0x2F;
    if !turin && !matches!(modelo, 0x31 | 0x71 | 0x21 | 0x61 | 0x44) {
        return None;
    }
    if turin {
        Some(ConfigCcd {
            base: 0x0005_99F0,
            quantidade: 16,
            bit_validade: true,
        })
    } else if matches!(modelo, 0x61 | 0x44) {
        Some(ConfigCcd {
            base: 0x0005_9B08,
            quantidade: 8,
            bit_validade: false,
        })
    } else {
        Some(ConfigCcd {
            base: 0x0005_9954,
            quantidade: 8,
            bit_validade: false,
        })
    }
}

/// Converte um registrador de CCD em temperatura; None quando ausente ou fora da faixa.
pub(crate) fn temperatura_ccd(raw: u32, bit_validade: bool) -> Option<f64> {
    let presente = if bit_validade {
        (raw & 0x800) != 0
    } else {
        (raw & 0xFFF) > 0
    };
    if !presente {
        return None;
    }
    let temperatura = (raw & 0xFFF) as f64 * 0.125 - 305.0;
    (temperatura > 0.0 && temperatura < 125.0).then_some(temperatura)
}

/// Frequencia aproximada em GHz pelo MSR de status do P-state.
pub(crate) fn frequencia_ghz(familia: u32, msr: u32) -> Option<f64> {
    let mhz = if familia == 0x1A {
        (msr & 0xFFF) as f64 * 5.0
    } else {
        let fid = (msr & 0xFF) as f64;
        let dfs = ((msr >> 8) & 0x3F) as f64;
        if dfs == 0.0 {
            0.0
        } else {
            fid / dfs * 200.0
        }
    };
    (mhz > 0.0 && mhz.is_finite()).then_some(mhz / 1000.0)
}

/// Tensao do nucleo em volts pelo CurCpuVid do MSR de status do P-state.
pub(crate) fn tensao_v(msr: u32) -> Option<f64> {
    let vid = ((msr >> 14) & 0xFF) as f64;
    let volts = 1.550 - 0.00625 * vid;
    (0.3..=2.0).contains(&volts).then_some(volts)
}

/// Fator em joules por incremento a partir do MSR de unidades de energia.
pub(crate) fn fator_energia(msr_pwr_unit: u32) -> f64 {
    let esu = ((msr_pwr_unit >> 8) & 0x1F) as i32;
    0.5_f64.powi(esu)
}

/// Potencia em watts pela diferenca de energia entre duas amostras.
pub(crate) fn delta_potencia_w(
    energia_anterior: u32,
    energia_atual: u32,
    segundos: f64,
    fator_joules: f64,
) -> Option<f64> {
    if !(segundos > 0.0) || segundos > 60.0 || !(fator_joules > 0.0) {
        return None;
    }
    let delta = energia_atual.wrapping_sub(energia_anterior);
    let watts = delta as f64 * fator_joules / segundos;
    (watts.is_finite() && watts > 0.0).then_some(watts)
}

/// Cria um sensor de temperatura com o identificador e o nome informados.
fn sensor(id: &str, nome: &str, valor: f64) -> SensorCpuValor {
    SensorCpuValor {
        id: id.to_string(),
        nome: nome.to_string(),
        valor,
        unidade: "°C",
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Monta o campo de temperatura do SMN com os bits baixos informados.
    fn raw_temperatura(graus_brutos: u32, extras: u32) -> u32 {
        (graus_brutos << 21) | extras
    }

    // Temperatura Tctl usa bits 31:21 e desconta 49 graus com as flags ligadas.
    #[test]
    fn temperatura_tctl_com_flags() {
        assert_eq!(temperatura_tctl(raw_temperatura(480, 0)), 60.0);
        assert_eq!(temperatura_tctl(raw_temperatura(872, 0x80000)), 60.0);
        assert_eq!(temperatura_tctl(raw_temperatura(872, 0x30000)), 60.0);
        assert_eq!(temperatura_tctl(raw_temperatura(480, 0x10000)), 60.0);
    }

    // Nomes conhecidos aplicam os deslocamentos de Tdie; Ryzen comum nao tem.
    #[test]
    fn offset_por_nome_conhecido() {
        assert_eq!(
            offset_por_nome("AMD Ryzen 7 1800X Eight-Core Processor"),
            Some(-20.0)
        );
        assert_eq!(
            offset_por_nome("AMD Ryzen Threadripper 2970WX 24-Core Processor"),
            Some(-27.0)
        );
        assert_eq!(
            offset_por_nome("AMD Ryzen 7 2700X Eight-Core Processor"),
            Some(-10.0)
        );
        assert_eq!(offset_por_nome("AMD Ryzen 5 5600G"), None);
    }

    // Sem offset sai um unico sensor Tctl/Tdie; com offset saem Tctl e Tdie.
    #[test]
    fn temperatura_principal_com_e_sem_offset() {
        let (sensores, principal) =
            temperatura_principal(raw_temperatura(480, 0), "AMD Ryzen 5 5600G");
        assert_eq!(sensores.len(), 1);
        assert_eq!(sensores[0].id, "cpu/tctl-tdie");
        assert_eq!(sensores[0].valor, 60.0);
        assert_eq!(principal, Some(60.0));

        let (sensores, principal) =
            temperatura_principal(raw_temperatura(960, 0), "AMD Ryzen 7 1800X");
        assert_eq!(sensores.len(), 2);
        assert_eq!(sensores[0].id, "cpu/tctl");
        assert_eq!(sensores[0].valor, 120.0);
        assert_eq!(sensores[1].id, "cpu/tdie");
        assert_eq!(sensores[1].valor, 100.0);
        assert_eq!(principal, Some(100.0));
    }

    // Valor invalido nao vira sensor nem temperatura principal.
    #[test]
    fn temperatura_principal_ignora_fora_da_faixa() {
        let (sensores, principal) = temperatura_principal(0, "AMD Ryzen 5 5600G");
        assert!(sensores.is_empty());
        assert_eq!(principal, None);
    }

    // Modelos conhecidos escolhem base, quantidade e regra de presenca dos CCDs.
    #[test]
    fn configuracao_de_ccd_por_modelo() {
        let zen3 = config_ccd(0x19, 0x21).unwrap();
        assert_eq!(zen3.base, 0x0005_9954);
        assert_eq!(zen3.quantidade, 8);
        assert!(!zen3.bit_validade);
        let zen4 = config_ccd(0x19, 0x61).unwrap();
        assert_eq!(zen4.base, 0x0005_9B08);
        let zen5 = config_ccd(0x1A, 0x44).unwrap();
        assert_eq!(zen5.base, 0x0005_9B08);
        let turin = config_ccd(0x1A, 0x08).unwrap();
        assert_eq!(turin.base, 0x0005_99F0);
        assert_eq!(turin.quantidade, 16);
        assert!(turin.bit_validade);
        assert_eq!(config_ccd(0x19, 0x50), None);
        assert_eq!(config_ccd(0x17, 0x01), None);
    }

    // CCD presente precisa de temperatura plausivel; ausente ou fora da faixa vira None.
    #[test]
    fn temperatura_ccd_por_registrador() {
        assert_eq!(temperatura_ccd(2840, false), Some(50.0));
        assert_eq!(temperatura_ccd(2840, true), Some(50.0));
        assert_eq!(temperatura_ccd(0, false), None);
        assert_eq!(temperatura_ccd(0, true), None);
        assert_eq!(temperatura_ccd(0x7FF, true), None);
        assert_eq!(temperatura_ccd(2440, false), None);
    }

    // Frequencia usa fid/dfs nas familias 17h e 19h e fid direto na 1Ah.
    #[test]
    fn frequencia_por_familia() {
        let zen3 = (2u32 << 8) | 44;
        assert!((frequencia_ghz(0x19, zen3).unwrap() - 4.4).abs() < 1e-9);
        assert_eq!(frequencia_ghz(0x17, 44), None);
        assert!((frequencia_ghz(0x1A, 880).unwrap() - 4.4).abs() < 1e-9);
        assert_eq!(frequencia_ghz(0x1A, 0), None);
    }

    // Tensao usa VID de bits 21:14 e descarta valores fora de 0,3 a 2,0 V.
    #[test]
    fn tensao_pelo_vid() {
        assert!((tensao_v(100 << 14).unwrap() - 0.925).abs() < 1e-9);
        assert_eq!(tensao_v(0), Some(1.55));
        assert_eq!(tensao_v(0xFF << 14), None);
    }

    // Fator de energia segue 2^-ESU e a potencia usa delta com estouro de 32 bits.
    #[test]
    fn energia_e_potencia() {
        assert_eq!(fator_energia(16 << 8), 1.0 / 65536.0);
        assert_eq!(fator_energia(0), 1.0);
        let fator = 1.0 / 65536.0;
        let watts = delta_potencia_w(0, 1_000_000, 1.0, fator).unwrap();
        assert!((watts - 15.258_789).abs() < 0.001);
        let estouro = delta_potencia_w(u32::MAX - 999_999, 0, 1.0, fator).unwrap();
        assert!((estouro - 15.258_789).abs() < 0.001);
        assert_eq!(delta_potencia_w(0, 1000, 0.0, fator), None);
        assert_eq!(delta_potencia_w(0, 1000, 61.0, fator), None);
        assert_eq!(delta_potencia_w(0, 0, 1.0, fator), None);
    }
}
