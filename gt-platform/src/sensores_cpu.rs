//! Temperaturas de processador Intel por registradores MSR.

use std::time::Instant;

use crate::pawnio::{ErroSensor, PawnIo};

const MODULO_INTEL_MSR: &[u8] = include_bytes!("../assets/IntelMSR.bin");

const MSR_TEMPERATURE_TARGET: i64 = 0x1A2;
const MSR_THERM_STATUS: i64 = 0x19C;
const MSR_PACKAGE_THERM_STATUS: i64 = 0x1B1;
const MSR_PERF_STATUS: i64 = 0x198;
const MSR_RAPL_POWER_UNIT: i64 = 0x606;
const MSR_PKG_ENERGY_STATUS: i64 = 0x611;
const REL0GIO_BASE_MHZ: f64 = 100.0;

/// Leitura de um instante do processador.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeituraCpu {
    /// Limite termico usado no calculo, em graus Celsius.
    pub tj_max: f64,
    /// Temperatura do pacote, quando o sensor respondeu.
    pub pacote: Option<f64>,
    /// Temperaturas por nucleo fisico, quando respondem.
    pub nucleos: Vec<Option<f64>>,
    /// Frequencia atual aproximada em GHz.
    pub frequencia_ghz: Option<f64>,
    /// Potencia do pacote em watts.
    pub potencia_pacote_w: Option<f64>,
    /// Tensao do nucleo em volts.
    pub tensao_v: Option<f64>,
}

unsafe extern "system" {
    fn GetCurrentThread() -> *mut std::ffi::c_void;
    fn SetThreadAffinityMask(handle: *mut std::ffi::c_void, mascara: usize) -> usize;
}

struct AfinidadeAnterior {
    mascara: usize,
}

impl AfinidadeAnterior {
    /// Troca a afinidade para o processador logico e guarda a anterior.
    fn definir(processador_logico: u32) -> Self {
        let mascara = 1usize << processador_logico;
        // SAFETY: o handle pseudo GetCurrentThread e valido nesta thread e
        // a mascara aponta para um processador logico existente (0 ate 11).
        let anterior = unsafe { SetThreadAffinityMask(GetCurrentThread(), mascara) };
        Self { mascara: anterior }
    }
}

impl Drop for AfinidadeAnterior {
    /// Restaura a mascara de afinidade anterior.
    fn drop(&mut self) {
        if self.mascara != 0 {
            // SAFETY: restaura a mascara anterior devolvida pelo Windows.
            unsafe {
                SetThreadAffinityMask(GetCurrentThread(), self.mascara);
            }
        }
    }
}

/// Leitor persistente de MSR Intel usado por varios ciclos de leitura.
pub struct SensorCpu {
    pawn: PawnIo,
    nucleos_fisicos: u32,
    energia_anterior: Option<(Instant, u32)>,
    multiplicador_energia: f64,
}

impl SensorCpu {
    /// Abre o executor e carrega o modulo IntelMSR.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver esta ausente ou o modulo nao carrega.
    pub fn abrir() -> Result<Self, ErroSensor> {
        let pawn = PawnIo::abrir()?;
        pawn.carregar_modulo(MODULO_INTEL_MSR)?;
        let nucleos = std::thread::available_parallelism()
            .map(|n| (n.get() as u32).div_ceil(2))
            .unwrap_or(6)
            .max(1);
        Ok(Self {
            pawn,
            nucleos_fisicos: nucleos,
            energia_anterior: None,
            multiplicador_energia: 0.0,
        })
    }

    /// Le um MSR no processador logico com afinidade temporaria.
    fn ler_msr(&self, processador_logico: u32, indice: i64) -> Option<u64> {
        let _afinidade = AfinidadeAnterior::definir(processador_logico);
        let saida = self.pawn.executar("ioctl_read_msr", &[indice], 1).ok()?;
        saida.first().map(|v| *v as u64)
    }

    /// Le o instante atual do processador.
    pub fn ler(&mut self) -> LeituraCpu {
        let tj_max = self
            .ler_msr(0, MSR_TEMPERATURE_TARGET)
            .map(|eax| ((eax >> 16) & 0xFF) as f64)
            .filter(|v| *v > 0.0)
            .unwrap_or(100.0);

        let mut nucleos = Vec::with_capacity(self.nucleos_fisicos as usize);
        for nucleo in 0..self.nucleos_fisicos {
            let temp = self
                .ler_msr(nucleo, MSR_THERM_STATUS)
                .filter(|eax| eax & 0x8000_0000 != 0)
                .map(|eax| tj_max - ((eax & 0x007F_0000) >> 16) as f64);
            nucleos.push(temp);
        }

        let pacote = self
            .ler_msr(0, MSR_PACKAGE_THERM_STATUS)
            .filter(|eax| eax & 0x8000_0000 != 0)
            .map(|eax| tj_max - ((eax & 0x007F_0000) >> 16) as f64)
            .or_else(|| {
                nucleos
                    .iter()
                    .flatten()
                    .copied()
                    .fold(None::<f64>, |acc, v| Some(acc.map_or(v, |a: f64| a.max(v))))
            });

        let frequencia_ghz = self
            .ler_msr(0, MSR_PERF_STATUS)
            .map(|valor| {
                let eax = valor as u32;
                let multiplicador = ((eax >> 8) & 0xFF) as f64;
                multiplicador * REL0GIO_BASE_MHZ / 1000.0
            })
            .filter(|v| *v > 0.0);

        let tensao_v = self
            .ler_msr(0, MSR_PERF_STATUS)
            .map(|valor| {
                let eax = valor as u32;
                let vid = (eax & 0xFFFF) as f64;
                // VID ocupa os bits baixos; o valor util aparece quando a
                // leitura devolve tensao plausivel entre 0,3 e 2,0 volts.
                vid * 0.000_01 + ((eax >> 14) & 1) as f64 * 0.5
            })
            .filter(|v| (0.3..=2.0).contains(v));

        let potencia = self.ler_potencia_pacote();

        LeituraCpu {
            tj_max,
            pacote,
            nucleos,
            frequencia_ghz,
            potencia_pacote_w: potencia,
            tensao_v,
        }
    }

    /// Calcula a potencia do pacote pela energia acumulada do RAPL.
    fn ler_potencia_pacote(&mut self) -> Option<f64> {
        if self.multiplicador_energia == 0.0 {
            let eax = (self.ler_msr(0, MSR_RAPL_POWER_UNIT)? & 0xFFFF_FFFF) as u32;
            let expoente = (eax >> 8) & 0x1F;
            self.multiplicador_energia = 1.0 / (1u64 << expoente) as f64;
        }
        let energia = (self.ler_msr(0, MSR_PKG_ENERGY_STATUS)? & 0xFFFF_FFFF) as u32;
        let agora = Instant::now();
        let potencia = match self.energia_anterior {
            Some((antes, energia_antes)) => {
                let delta = energia.wrapping_sub(energia_antes) as f64;
                let segundos = agora.duration_since(antes).as_secs_f64();
                if segundos >= 0.01 {
                    Some(self.multiplicador_energia * delta / segundos)
                } else {
                    None
                }
            }
            None => None,
        };
        self.energia_anterior = Some((agora, energia));
        potencia
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Modulo IntelMSR embutido nao esta vazio.
    #[test]
    fn modulo_embutido_nao_esta_vazio() {
        assert!(MODULO_INTEL_MSR.len() > 1000);
    }
}
