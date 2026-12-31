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
const RELACAO_PROCESSADOR_CORE: u32 = 0;
const TAMANHO_CABECALHO_RELACAO: usize = 8;
const DESLOC_GRUPOS: usize = 30;
const DESLOC_MASCARAS: usize = 32;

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
struct AfinidadeAnterior { anterior: GroupAffinity }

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

/// Leitor persistente de MSR Intel usado por varios ciclos de leitura.
pub struct SensorCpu {
    pawn: PawnIo,
    nucleos: Vec<NucleoFisico>,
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
        Ok(Self {
            pawn,
            nucleos: nucleos_fisicos_sistema(),
            energia_anterior: None,
            multiplicador_energia: 0.0,
        })
    }

    /// Le um MSR em um processador logico de um nucleo fisico.
    fn ler_msr(&self, nucleo: NucleoFisico, indice: i64) -> Option<u64> {
        let afinidade = afinidade_do_nucleo(nucleo)?;
        let _anterior = AfinidadeAnterior::definir(afinidade)?;
        let saida = self.pawn.executar("ioctl_read_msr", &[indice], 1).ok()?;
        saida.first().map(|v| *v as u64)
    }
    /// Le o instante atual do processador.
    pub fn ler(&mut self) -> LeituraCpu {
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
        let potencia = self.ler_potencia_pacote(primeiro);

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
mod test {
    use super::*;

    // Monta um registro de relacao do Windows com um grupo e a mascara informada.
    fn registro_relacao(relacao: u32, mascara: usize) -> Vec<u8> {
        let tamanho = DESLOC_MASCARAS + std::mem::size_of::<GroupAffinity>();
        let mut registro = vec![0u8; tamanho];
        registro[0..4].copy_from_slice(&relacao.to_le_bytes());
        registro[4..8].copy_from_slice(&(tamanho as u32).to_le_bytes());
        registro[DESLOC_GRUPOS..DESLOC_GRUPOS + 2].copy_from_slice(&1u16.to_le_bytes());
        let bytes = mascara.to_le_bytes();
        registro[DESLOC_MASCARAS..DESLOC_MASCARAS + bytes.len()].copy_from_slice(&bytes);
        registro
    }

    // Sem Hyper-Threading todos os nucleos aparecem; com HT nao ha duplicacao.
    // Outras relacoes sao ignoradas, registro cortado encerra e mascara zero nao le.
    #[test]
    fn topologia_conta_nucleos_sem_duplicar_ht() {
        let mut sem_ht = Vec::new();
        for logico in 0..4usize {
            sem_ht.extend_from_slice(&registro_relacao(0, 1usize << logico));
        }
        let nucleos = interpretar_topolologia(&sem_ht);
        assert_eq!(nucleos.len(), 4);
        let bits: Vec<u16> = nucleos
            .iter()
            .filter_map(|n| n.processador_logico().map(|(_, bit)| bit))
            .collect();
        assert_eq!(bits, vec![0, 1, 2, 3]);

        let mut com_ht = Vec::new();
        com_ht.extend_from_slice(&registro_relacao(0, 0b0000_0011));
        com_ht.extend_from_slice(&registro_relacao(0, 0b0000_1100));
        let nucleos = interpretar_topolologia(&com_ht);
        assert_eq!(nucleos.len(), 2);
        let bits: Vec<u16> = nucleos
            .iter()
            .filter_map(|n| n.processador_logico().map(|(_, bit)| bit))
            .collect();
        assert_eq!(bits, vec![0, 2]);
        let mut buffer = registro_relacao(2, 0b1111);
        buffer.extend_from_slice(&registro_relacao(0, 0b1));
        buffer.extend_from_slice(&registro_relacao(0, 0b10)[..10]);
        let nucleos = interpretar_topolologia(&buffer);
        assert_eq!(nucleos.len(), 1);
        assert_eq!(nucleos[0].mascara, 1);
        let vazio = NucleoFisico { grupo: 0, mascara: 0 };
        assert_eq!(vazio.processador_logico(), None);
        assert_eq!(afinidade_do_nucleo(vazio), None);
        let afinidade = afinidade_do_nucleo(NucleoFisico { grupo: 1, mascara: 0b1100 }).unwrap();
        assert_eq!(afinidade.grupo, 1);
        assert_eq!(afinidade.mascara, 0b0100);
    }
    // Tensao do MSR_PERF_STATUS usa VID em EDX[15:0] em unidades de 1/8192 V.
    #[test]
    fn tensao_de_perf_status_usa_vid_em_edx() {
        // EDX = 0x2000 -> VID 8192 -> 1,0 V; EAX com bits altos nao interfere.
        assert_eq!(tensao_de_perf_status((0x2000u64 << 32) | 0x1234_5678), Some(1.0));
        // Bits acima de EDX[15:0] sao ignorados.
        assert_eq!(tensao_de_perf_status(0xFFFF_2000u64 << 32), Some(1.0));
        // EDX = 0x1800 -> 0,75 V.
        assert_eq!(tensao_de_perf_status(0x1800u64 << 32), Some(0.75));
        // VID zero ou tensao fora da faixa plausivel nao vira leitura.
        assert_eq!(tensao_de_perf_status(0x0000_0000_FFFF_FFFF), None);
        assert_eq!(tensao_de_perf_status(0x0000_FFFF_0000_0000), None);
        // Frequencia do MSR_PERF_STATUS usa o multiplicador em EAX[15:8].
        assert_eq!(frequencia_de_perf_status(0x1E00), Some(3.0));
        assert_eq!(frequencia_de_perf_status(0), None);
    }
    // A topologia real traz pelo menos um nucleo e nao mais nucleos que logicos.
    #[test]
    fn topologia_real_conta_nucleos() {
        let nucleos = nucleos_fisicos_sistema();
        assert!(!nucleos.is_empty(), "GetLogicalProcessorInformationEx sem nucleos");
        assert!(nucleos.iter().all(|n| n.mascara != 0));
        let logicos: u32 = nucleos.iter().map(|n| n.mascara.count_ones()).sum();
        assert!(logicos >= nucleos.len() as u32);
    }
    // Modulo IntelMSR embutido nao esta vazio.
    #[test]
    fn modulo_embutido_nao_esta_vazio() {
        assert!(MODULO_INTEL_MSR.len() > 1000);
    }
}
