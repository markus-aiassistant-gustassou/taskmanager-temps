//! Temperaturas da GPU pela biblioteca NVAPI do driver NVIDIA.
//!
//! Usa a leitura publica de sensores (`NvAPI_GPU_GetThermalSettings`) e a
//! leitura de canais termicos (`NvAPI_GPU_GetThermalSensors`, id 0x65FE3AAD)
//! pela mesma via do LibreHardwareMonitor para hotspot e memoria.

use std::sync::OnceLock;

use nvapi::{PhysicalGpu, ThermalController, ThermalTarget};

const ID_GET_THERMAL_SENSORS: u32 = 0x65FE_3AAD;
const VERSAO_TERMICA: u32 = 2;

/// Sensor de temperatura da GPU com nome amigavel.
#[derive(Debug, Clone, PartialEq)]
pub struct TemperaturaGpu {
    /// Nome exibido, como GPU Core, GPU Hot Spot ou GPU Memory Junction.
    pub nome: String,
    /// Temperatura atual em graus Celsius.
    pub celsius: f64,
}

/// Estrutura NV_GPU_THERMAL_SENSORS (versao 2), identica a do LHM.
#[repr(C)]
struct ThermalSensors {
    version: u32,
    mask: u32,
    reserved: [i32; 8],
    temperatures: [i32; 32],
}

impl Default for ThermalSensors {
    /// Estrutura zerada com a versao de tamanho esperada pelo NVAPI.
    fn default() -> Self {
        Self {
            version: (std::mem::size_of::<Self>() as u32) | (VERSAO_TERMICA << 16),
            mask: 0,
            reserved: [0; 8],
            temperatures: [0; 32],
        }
    }
}

type FnThermalSensors =
    unsafe extern "C" fn(usize, *mut ThermalSensors) -> i32;

/// Resolve o ponteiro da funcao privada de sensores termicos uma unica vez.
fn fn_sensores_termicos() -> Option<FnThermalSensors> {
    static PONTEIRO: OnceLock<Option<usize>> = OnceLock::new();
    let endereco = *PONTEIRO.get_or_init(|| {
        nvapi::sys::nvapi::nvapi_QueryInterface(ID_GET_THERMAL_SENSORS).ok()
    });
    endereco.map(|valor| unsafe {
        std::mem::transmute::<usize, FnThermalSensors>(valor)
    })
}

/// Acesso ao primeiro GPU fisico NVIDIA pelo NVAPI.
pub struct GpuNvapi {
    gpu: PhysicalGpu,
    nome: String,
    mascara_termica: u32,
}

impl GpuNvapi {
    /// Inicializa o NVAPI, abre o primeiro GPU fisico e descobre a mascara termica.
    pub fn abrir() -> Option<Self> {
        let _ = nvapi::initialize();
        let mut gpus = PhysicalGpu::enumerate().ok()?;
        if gpus.is_empty() {
            return None;
        }
        let gpu = gpus.remove(0);
        let nome = gpu.full_name().unwrap_or_default();
        let mut mascara = 0u32;
        for bit in 0..32u32 {
            let tentativa = 1u32 << bit;
            let mut dados = ThermalSensors::default();
            if chamar_sensores_termicos(&gpu, tentativa, &mut dados) {
                mascara = tentativa;
            } else {
                mascara = tentativa - 1;
                break;
            }
        }
        Some(Self {
            gpu,
            nome,
            mascara_termica: mascara,
        })
    }

    /// Nome completo do GPU informado pelo driver.
    pub fn nome(&self) -> &str {
        &self.nome
    }

    /// Lista as temperaturas da GPU com nomes amigaveis.
    pub fn temperaturas(&self) -> Vec<TemperaturaGpu> {
        let mut resultado: Vec<TemperaturaGpu> = Vec::new();
        if let Ok(sensores) = self.gpu.thermal_settings(None) {
            for sensor in sensores {
                if sensor.current_temperature.0 <= 0 {
                    continue;
                }
                let nome = match sensor.target {
                    ThermalTarget::Gpu => "GPU Core",
                    ThermalTarget::Memory => "GPU Memory",
                    ThermalTarget::PowerSupply => "GPU Power Supply",
                    ThermalTarget::Board => "GPU Board",
                    ThermalTarget::VcdBoard => "GPU Visual Computing Board",
                    ThermalTarget::VcdInlet => "GPU Visual Computing Inlet",
                    ThermalTarget::VcdOutlet => "GPU Visual Computing Outlet",
                    _ => continue,
                };
                let _ = sensor.controller == ThermalController::GpuInternal;
                resultado.push(TemperaturaGpu {
                    nome: nome.to_string(),
                    celsius: sensor.current_temperature.0 as f64,
                });
            }
        }
        if self.mascara_termica > 0 {
            let mut dados = ThermalSensors::default();
            if chamar_sensores_termicos(&self.gpu, self.mascara_termica, &mut dados) {
                let tempera = |i: usize| dados.temperatures[i] as f64 / 256.0;
                let eh_blackwell = self.nome.contains("RTX 50") || self.nome.contains("Blackwell");
                if eh_blackwell {
                    if dados.temperatures[1] > 0 && !resultado.iter().any(|t| t.nome == "GPU Core") {
                        resultado.push(TemperaturaGpu {
                            nome: "GPU Core".to_string(),
                            celsius: tempera(1),
                        });
                    }
                    if dados.temperatures[2] > 0 {
                        resultado.push(TemperaturaGpu {
                            nome: "GPU Memory Junction".to_string(),
                            celsius: tempera(2),
                        });
                    }
                } else {
                    if dados.temperatures[1] > 0 {
                        resultado.push(TemperaturaGpu {
                            nome: "GPU Hot Spot".to_string(),
                            celsius: tempera(1),
                        });
                    }
                    let indice_memoria = if self.nome.contains("RTX 40") { 7 } else { 9 };
                    if dados.temperatures[indice_memoria] > 0 {
                        resultado.push(TemperaturaGpu {
                            nome: "GPU Memory Junction".to_string(),
                            celsius: tempera(indice_memoria),
                        });
                    }
                }
            }
        }
        resultado
    }
}

/// Chama a funcao de sensores termicos com a mascara informada.
fn chamar_sensores_termicos(gpu: &PhysicalGpu, mascara: u32, dados: &mut ThermalSensors) -> bool {
    let Some(funcao) = fn_sensores_termicos() else {
        return false;
    };
    dados.version = (std::mem::size_of::<ThermalSensors>() as u32) | (VERSAO_TERMICA << 16);
    dados.mask = mascara;
    // SAFETY: o handle do NVAPI tem o tamanho de um ponteiro no x64; a
    // conversao preserva o valor e a estrutura tem o layout esperado.
    let handle: usize = unsafe { std::mem::transmute_copy(gpu.handle()) };
    let status = unsafe { funcao(handle, dados as *mut ThermalSensors) };
    status == 0
}

#[cfg(test)]
mod test {
    use super::*;

    // Na maquina de referencia o NVAPI lista as temperaturas da GPU.
    #[test]
    fn lista_temperaturas_reais() {
        let Some(gpu) = GpuNvapi::abrir() else {
            eprintln!("NVAPI indisponivel");
            return;
        };
        let temperaturas = gpu.temperaturas();
        eprintln!("NVAPI nome={} temperaturas={temperaturas:?}", gpu.nome());
        assert!(!temperaturas.is_empty(), "sem temperaturas pelo NVAPI");
        for t in &temperaturas {
            assert!(t.celsius > 0.0 && t.celsius < 120.0, "{t:?}");
        }
    }

    // A funcao privada de sensores termicos existe no driver.
    #[test]
    fn funcao_termica_existe() {
        let _ = nvapi::initialize();
        assert!(fn_sensores_termicos().is_some(), "sem funcao termica");
    }
}
