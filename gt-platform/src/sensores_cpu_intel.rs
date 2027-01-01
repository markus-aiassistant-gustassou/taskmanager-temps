//! Temperaturas de processador Intel por registradores MSR.

use std::time::Instant;

use super::{LeituraCpu, SensorCpuValor};
use crate::pawnio::PawnIo;

pub(crate) const MODULO: &[u8] = include_bytes!("../assets/IntelMSR.bin");

const MSR_TEMPERATURE_TARGET: i64 = 0x1A2;
const MSR_THERM_STATUS: i64 = 0x19C;
const MSR_PACKAGE_THERM_STATUS: i64 = 0x1B1;
const MSR_PERF_STATUS: i64 = 0x198;
const MSR_RAPL_POWER_UNIT: i64 = 0x606;
const MSR_PKG_ENERGY_STATUS: i64 = 0x611;
const REL0GIO_BASE_MHZ: f64 = 100.0;
const RELACAO_PROCESSADOR_CORE: u32 = 0;
const TAMANHO_CABECALHO_RELACAO: usize = 8;
const DESLOC_GRUPOS: usize = 30;
const DESLOC_MASCARAS: usize = 32;

/// Afinidade de grupo no layout de `GROUP_AFFINITY` do Windows.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct GroupAffinity {
    mascara: usize,
    grupo: u16,
    reservado: [u16; 3],
}

/// Nucleo fisico com o grupo e a mascara de processadores logicos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NucleoFisico {
    grupo: u16,
    mascara: usize,
}

impl NucleoFisico {
    /// Primeiro processador logico do nucleo, ou None quando a mascara e zero.
    fn processador_logico(&self) -> Option<(u16, u16)> {
        if self.mascara == 0 {
            return None;
        }
        let bit = self.mascara.trailing_zeros();
        (bit < usize::BITS).then_some((self.grupo, bit as u16))
    }
}

unsafe extern "system" {
    fn GetCurrentThread() -> *mut std::ffi::c_void;
    fn GetLogicalProcessorInformationEx(
        relacao: u32,
        buffer: *mut u8,
        tamanho: *mut u32,
    ) -> i32;
    fn SetThreadGroupAffinity(
        thread: *mut std::ffi::c_void,
        afinidade: *const GroupAffinity,
        anterior: *mut GroupAffinity,
    ) -> i32;
}

/// Le um `usize` little-endian do buffer na posicao informada.
fn ler_usize(bytes: &[u8], deslocamento: usize) -> Option<usize> {
    let trecho = bytes.get(deslocamento..deslocamento + std::mem::size_of::<usize>())?;
    let mut valor = 0usize;
    for (i, byte) in trecho.iter().enumerate() {
        valor |= (*byte as usize) << (i * 8);
    }
    Some(valor)
}

/// Le um `u16` little-endian do buffer na posicao informada.
fn ler_u16(bytes: &[u8], deslocamento: usize) -> Option<u16> {
    let trecho = bytes.get(deslocamento..deslocamento + 2)?;
    Some(u16::from_le_bytes([trecho[0], trecho[1]]))
}

/// Le um `u32` little-endian do buffer na posicao informada.
fn ler_u32(bytes: &[u8], deslocamento: usize) -> Option<u32> {
    let trecho = bytes.get(deslocamento..deslocamento + 4)?;
    Some(u32::from_le_bytes([trecho[0], trecho[1], trecho[2], trecho[3]]))
}

/// Interpreta os registros de `RelationProcessorCore` e devolve um nucleo por registro.
fn interpretar_topolologia(bytes: &[u8]) -> Vec<NucleoFisico> {
    let mut nucleos = Vec::new();
    let mut posicao = 0usize;
    while posicao + TAMANHO_CABECALHO_RELACAO <= bytes.len() {
        let Some(relacao) = ler_u32(bytes, posicao) else { break };
        let Some(tamanho) = ler_u32(bytes, posicao + 4).map(|v| v as usize) else { break };
        if tamanho < TAMANHO_CABECALHO_RELACAO || posicao + tamanho > bytes.len() {
            break;
        }
        if relacao == RELACAO_PROCESSADOR_CORE && tamanho >= DESLOC_MASCARAS {
            let grupos = ler_u16(bytes, posicao + DESLOC_GRUPOS).unwrap_or(0) as usize;
            for indice in 0..grupos {
                let base = posicao + DESLOC_MASCARAS + indice * std::mem::size_of::<GroupAffinity>();
                if base + std::mem::size_of::<GroupAffinity>() > posicao + tamanho {
                    break;
                }
                let mascara = ler_usize(bytes, base).unwrap_or(0);
                if mascara != 0 {
                    let grupo = ler_u16(bytes, base + std::mem::size_of::<usize>()).unwrap_or(0);
                    nucleos.push(NucleoFisico { grupo, mascara });
                    break;
                }
            }
        }
        posicao += tamanho;
    }
    nucleos
}

/// Nucleos fisicos do sistema com grupo e mascara de cada um.
fn nucleos_fisicos_sistema() -> Vec<NucleoFisico> {
    let mut tamanho: u32 = 0;
    // SAFETY: buffer nulo mede o tamanho necessario em `tamanho`.
    unsafe {
        GetLogicalProcessorInformationEx(RELACAO_PROCESSADOR_CORE, std::ptr::null_mut(), &mut tamanho);
    }
    if tamanho == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0usize; (tamanho as usize).div_ceil(std::mem::size_of::<usize>())];
    let mut tamanho_lido = tamanho;
    // SAFETY: o buffer tem o tamanho medido e alinhamento de usize.
    let ok = unsafe {
        GetLogicalProcessorInformationEx(
            RELACAO_PROCESSADOR_CORE,
            buffer.as_mut_ptr() as *mut u8,
            &mut tamanho_lido,
        )
    };
    if ok == 0 {
        return Vec::new();
    }
    let limite = (tamanho_lido as usize).min(buffer.len() * std::mem::size_of::<usize>());
    // SAFETY: a chamada escreveu ate `limite` bytes no buffer alinhado.
    let bytes = unsafe { std::slice::from_raw_parts(buffer.as_ptr() as *const u8, limite) };
    interpretar_topolologia(bytes)
}

/// Afinidade anterior da thread, restaurada ao sair.
struct AfinidadeAnterior {
    anterior: GroupAffinity,
}

impl AfinidadeAnterior {
    /// Fixa a thread em um processador logico; None quando o Windows recusa.
    fn definir(afinidade: GroupAffinity) -> Option<Self> {
        let mut anterior = GroupAffinity::default();
        // SAFETY: o pseudo handle da thread atual e valido e as estruturas
        // de afinidade vivem durante a chamada.
        let ok = unsafe { SetThreadGroupAffinity(GetCurrentThread(), &afinidade, &mut anterior) };
        (ok != 0).then_some(Self { anterior })
    }
}

impl Drop for AfinidadeAnterior {
    /// Restaura a afinidade anterior da thread.
    fn drop(&mut self) {
        // SAFETY: `anterior` foi devolvida pelo Windows em `definir`.
        unsafe {
            SetThreadGroupAffinity(GetCurrentThread(), &self.anterior, std::ptr::null_mut());
        }
    }
}

/// Afinidade de um unico processador logico do nucleo, se a mascara existir.
fn afinidade_do_nucleo(nucleo: NucleoFisico) -> Option<GroupAffinity> {
    let (grupo, logico) = nucleo.processador_logico()?;
    let mascara = 1usize.checked_shl(logico as u32)?;
    Some(GroupAffinity {
        mascara,
        grupo,
        reservado: [0; 3],
    })
}

/// Frequencia aproximada em GHz a partir do MSR_PERF_STATUS.
fn frequencia_de_perf_status(valor: u64) -> Option<f64> {
    let eax = valor as u32;
    let multiplicador = ((eax >> 8) & 0xFF) as f64;
    let ghz = multiplicador * REL0GIO_BASE_MHZ / 1000.0;
    (ghz > 0.0).then_some(ghz)
}

/// Tensao em volts a partir do MSR_PERF_STATUS: VID em EDX[15:0] (bits 47:32),
/// em unidades de 1/8192 V, com filtro de plausibilidade.
fn tensao_de_perf_status(valor: u64) -> Option<f64> {
    let vid = ((valor >> 32) & 0xFFFF) as f64;
    let volts = vid / 8192.0;
    (0.3..=2.0).contains(&volts).then_some(volts)
}

/// Monta os sensores de temperatura do Intel na ordem exibida.
fn montar_sensores(
    tj_max: f64,
    nucleos: &[Option<f64>],
    pacote: Option<f64>,
) -> (Vec<SensorCpuValor>, Option<f64>) {
    let mut temperaturas_nucleos: Vec<(usize, f64)> = Vec::new();
    for (i, valor) in nucleos.iter().enumerate() {
        if let Some(v) = valor {
            if (0.0..=125.0).contains(v) {
                temperaturas_nucleos.push((i, *v));
            }
        }
    }
    let valores: Vec<f64> = temperaturas_nucleos.iter().map(|(_, v)| *v).collect();
    let mut sensores = Vec::new();
    if !valores.is_empty() {
        let maximo = valores.iter().copied().fold(f64::MIN, f64::max);
        let media = valores.iter().sum::<f64>() / valores.len() as f64;
        sensores.push(SensorCpuValor {
            id: "cpu/core-max".to_string(),
            nome: "Core Max".to_string(),
            valor: maximo,
            unidade: "°C",
        });
        sensores.push(SensorCpuValor {
            id: "cpu/core-avg".to_string(),
            nome: "Core Average".to_string(),
            valor: media,
            unidade: "°C",
        });
    }
    for (i, valor) in &temperaturas_nucleos {
        sensores.push(SensorCpuValor {
            id: format!("cpu/core-{}", i + 1),
            nome: format!("CPU Core #{}", i + 1),
            valor: *valor,
            unidade: "°C",
        });
    }
    if let Some(pacote) = pacote {
        sensores.push(SensorCpuValor {
            id: "cpu/package".to_string(),
            nome: "CPU Package".to_string(),
            valor: pacote,
            unidade: "°C",
        });
    }
    for (i, valor) in &temperaturas_nucleos {
        sensores.push(SensorCpuValor {
            id: format!("cpu/core-{}-dist", i + 1),
            nome: format!("CPU Core #{} Distance to TjMax", i + 1),
            valor: tj_max - valor,
            unidade: "°C",
        });
    }
    let temperatura_pacote = pacote.or_else(|| valores.iter().copied().reduce(f64::max));
    (sensores, temperatura_pacote)
}

/// Leitor persistente de MSR Intel usado por varios ciclos de leitura.
pub(crate) struct CpuIntel {
    pawn: PawnIo,
    nucleos: Vec<NucleoFisico>,
    energia_anterior: Option<(Instant, u32)>,
    multiplicador_energia: f64,
}

impl CpuIntel {
    /// Cria o leitor com o modulo IntelMSR ja carregado no PawnIO.
    pub(crate) fn novo(pawn: PawnIo) -> Self {
        Self {
            pawn,
            nucleos: nucleos_fisicos_sistema(),
            energia_anterior: None,
            multiplicador_energia: 0.0,
        }
    }

    /// Le um MSR em um processador logico de um nucleo fisico.
    fn ler_msr(&self, nucleo: NucleoFisico, indice: i64) -> Option<u64> {
        let afinidade = afinidade_do_nucleo(nucleo)?;
        let _anterior = AfinidadeAnterior::definir(afinidade)?;
        let saida = self.pawn.executar("ioctl_read_msr", &[indice], 1).ok()?;
        saida.first().map(|v| *v as u64)
    }

    /// Le o instante atual do processador.
    pub(crate) fn ler(&mut self) -> LeituraCpu {
        let primeiro = self.nucleos.first().copied();
        let tj_max = primeiro
            .and_then(|nucleo| self.ler_msr(nucleo, MSR_TEMPERATURE_TARGET))
            .map(|eax| ((eax >> 16) & 0xFF) as f64)
            .filter(|v| *v > 0.0)
            .unwrap_or(100.0);

        let mut nucleos = Vec::with_capacity(self.nucleos.len());
        for nucleo in self.nucleos.iter().copied() {
            let temp = self
                .ler_msr(nucleo, MSR_THERM_STATUS)
                .filter(|eax| eax & 0x8000_0000 != 0)
                .map(|eax| tj_max - ((eax & 0x007F_0000) >> 16) as f64);
            nucleos.push(temp);
        }

        let pacote = primeiro
            .and_then(|nucleo| self.ler_msr(nucleo, MSR_PACKAGE_THERM_STATUS))
            .filter(|eax| eax & 0x8000_0000 != 0)
            .map(|eax| tj_max - ((eax & 0x007F_0000) >> 16) as f64)
            .or_else(|| {
                nucleos
                    .iter()
                    .flatten()
                    .copied()
                    .fold(None::<f64>, |acc, v| Some(acc.map_or(v, |a: f64| a.max(v))))
            });

        let perf = primeiro.and_then(|nucleo| self.ler_msr(nucleo, MSR_PERF_STATUS));
        let frequencia_ghz = perf.and_then(frequencia_de_perf_status);
        let tensao_v = perf.and_then(tensao_de_perf_status);
        let potencia_pacote_w = self.ler_potencia_pacote(primeiro);
        let (sensores, temperatura_pacote) = montar_sensores(tj_max, &nucleos, pacote);

        LeituraCpu {
            sensores,
            temperatura_pacote,
            frequencia_ghz,
            potencia_pacote_w,
            tensao_v,
        }
    }

    /// Calcula a potencia do pacote pela energia acumulada do RAPL.
    fn ler_potencia_pacote(&mut self, primeiro: Option<NucleoFisico>) -> Option<f64> {
        let nucleo = primeiro?;
        if self.multiplicador_energia == 0.0 {
            let eax = (self.ler_msr(nucleo, MSR_RAPL_POWER_UNIT)? & 0xFFFF_FFFF) as u32;
            let expoente = (eax >> 8) & 0x1F;
            self.multiplicador_energia = 1.0 / (1u64 << expoente) as f64;
        }
        let energia = (self.ler_msr(nucleo, MSR_PKG_ENERGY_STATUS)? & 0xFFFF_FFFF) as u32;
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
#[path = "sensores_cpu_intel_testes.rs"]
mod test;
