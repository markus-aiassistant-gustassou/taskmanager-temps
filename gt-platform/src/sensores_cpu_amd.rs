//! Temperaturas e dados de processadores AMD Ryzen pelo modulo AMDFamily17.

use std::time::Instant;

use super::sensores_cpu_amd_calculos::{
    config_ccd, delta_potencia_w, fator_energia, frequencia_ghz, temperatura_ccd,
    temperatura_principal, tensao_v,
};
use super::{LeituraCpu, SensorCpuValor};
use crate::cpu_info::InfoCpu;
use crate::diagnostico;
use crate::hawk::winapi::{
    CloseHandle, CreateMutexW, Handle, ReleaseMutex, WaitForSingleObject, invalido, para_wide,
};
use crate::pawnio::PawnIo;

pub(crate) const MODULO: &[u8] = include_bytes!("../assets/AMDFamily17.bin");

const NOME_MUTEX_PCI: &str = r"Global\Access_PCI";
const ESPERA_MUTEX_MS: u32 = 10;
const ESPERA_OBJETO: u32 = 0;
const ESPERA_ABANDONADA: u32 = 0x80;
const REG_THM_TCON_CUR_TMP: u32 = 0x0005_9800;
const MSR_HARDWARE_PSTATE_STATUS: i64 = 0xC001_0293;
const MSR_PWR_UNIT: i64 = 0xC001_0299;
const MSR_PKG_ENERGY_STAT: i64 = 0xC001_029B;

/// Trava do mutex global do barramento PCI usado pelos drivers AMD.
struct TravaPci {
    handle: Handle,
}

/// Resultado de tentar usar o mutex global do barramento PCI.
enum EstadoTrava {
    /// Mutex criado e travado; soltar ao sair de escopo.
    Travada(TravaPci),
    /// Nao foi possivel criar o mutex; seguir sem trava, como o LibreHardwareMonitor.
    SemMutex,
    /// Outro processo esta com o mutex; pular a leitura deste ciclo.
    Ocupada,
}

impl TravaPci {
    /// Trava o mutex global por ate a espera informada em milissegundos.
    fn travar(espera_ms: u32) -> EstadoTrava {
        let nome = para_wide(NOME_MUTEX_PCI);
        // SAFETY: seguranca nula usa o padrao e o nome e terminado em zero.
        let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, nome.as_ptr()) };
        if invalido(handle) {
            return EstadoTrava::SemMutex;
        }
        // SAFETY: handle de mutex recem-criado e ainda nao fechado.
        let espera = unsafe { WaitForSingleObject(handle, espera_ms) };
        if espera != ESPERA_OBJETO && espera != ESPERA_ABANDONADA {
            // SAFETY: handle nao entregue ao chamador; fechar aqui.
            unsafe {
                CloseHandle(handle);
            }
            return EstadoTrava::Ocupada;
        }
        EstadoTrava::Travada(Self { handle })
    }
}

impl Drop for TravaPci {
    /// Solta a trava do mutex e fecha o handle uma unica vez.
    fn drop(&mut self) {
        if !invalido(self.handle) {
            // SAFETY: handle criado e travado por travar neste objeto.
            unsafe {
                ReleaseMutex(self.handle);
                CloseHandle(self.handle);
            }
        }
    }
}

/// Leitor persistente de AMD Ryzen por SMN e MSR.
pub(crate) struct CpuAmd {
    pawn: PawnIo,
    nome_processador: String,
    familia: u32,
    modelo: u32,
    fator_energia: Option<f64>,
    energia_anterior: Option<(Instant, u32)>,
    aviso_smn_logado: bool,
}

impl CpuAmd {
    /// Cria o leitor com o modulo AMDFamily17 ja carregado no PawnIO.
    pub(crate) fn novo(pawn: PawnIo, info: InfoCpu) -> Self {
        Self {
            pawn,
            nome_processador: info.nome,
            familia: info.familia,
            modelo: info.modelo,
            fator_energia: None,
            energia_anterior: None,
            aviso_smn_logado: false,
        }
    }

    /// Le um MSR e devolve os 32 bits baixos.
    fn ler_msr(&self, msr: i64) -> Option<u32> {
        let saida = self.pawn.executar("ioctl_read_msr", &[msr], 1).ok()?;
        let valor = *saida.first()? as u64;
        Some((valor & 0xFFFF_FFFF) as u32)
    }

    /// Le um registrador SMN e devolve os 32 bits baixos.
    fn ler_smn(&self, endereco: u32) -> Option<u32> {
        let saida = self
            .pawn
            .executar("ioctl_read_smn", &[endereco as i64], 1)
            .ok()?;
        let valor = *saida.first()? as u64;
        Some((valor & 0xFFFF_FFFF) as u32)
    }

    /// Registra uma falha de SMN apenas na primeira vez.
    fn logar_falha_smn(&mut self, motivo: &str) {
        if !self.aviso_smn_logado {
            self.aviso_smn_logado = true;
            diagnostico::registrar("CPU", &format!("Leitura SMN indisponivel: {motivo}."));
        }
    }

    /// Preenche os sensores de temperatura do processador e dos CCDs.
    fn ler_temperaturas(&mut self, leitura: &mut LeituraCpu) {
        let _trava = match TravaPci::travar(ESPERA_MUTEX_MS) {
            EstadoTrava::Travada(trava) => Some(trava),
            EstadoTrava::SemMutex => None,
            EstadoTrava::Ocupada => {
                self.logar_falha_smn("mutex Access_PCI ocupado");
                return;
            }
        };
        let Some(raw) = self.ler_smn(REG_THM_TCON_CUR_TMP) else {
            self.logar_falha_smn("leitura da temperatura falhou");
            return;
        };
        let (sensores, principal) = temperatura_principal(raw, &self.nome_processador);
        leitura.sensores.extend(sensores);
        if leitura.temperatura_pacote.is_none() {
            leitura.temperatura_pacote = principal;
        }
        let Some(config) = config_ccd(self.familia, self.modelo) else {
            return;
        };
        for indice in 0..config.quantidade {
            let endereco = config.base + (indice as u32) * 4;
            let Some(raw) = self.ler_smn(endereco) else {
                continue;
            };
            let Some(valor) = temperatura_ccd(raw, config.bit_validade) else {
                continue;
            };
            leitura.sensores.push(SensorCpuValor {
                id: format!("cpu/ccd-{}", indice + 1),
                nome: format!("CCD{} (Tdie)", indice + 1),
                valor,
                unidade: "°C",
            });
        }
    }

    /// Le a frequencia atual em GHz pelo status do P-state.
    fn ler_frequencia(&self) -> Option<f64> {
        let msr = self.ler_msr(MSR_HARDWARE_PSTATE_STATUS)?;
        frequencia_ghz(self.familia, msr)
    }

    /// Le a tensao do nucleo em volts pelo status do P-state.
    fn ler_tensao(&self) -> Option<f64> {
        let msr = self.ler_msr(MSR_HARDWARE_PSTATE_STATUS)?;
        tensao_v(msr)
    }

    /// Calcula a potencia do pacote pela energia acumulada entre amostras.
    fn ler_potencia(&mut self) -> Option<f64> {
        let fator = match self.fator_energia {
            Some(fator) => fator,
            None => {
                let unidade = self.ler_msr(MSR_PWR_UNIT)?;
                let fator = fator_energia(unidade);
                if !(fator > 0.0) {
                    return None;
                }
                self.fator_energia = Some(fator);
                fator
            }
        };
        let energia = self.ler_msr(MSR_PKG_ENERGY_STAT)?;
        let agora = Instant::now();
        let potencia = match self.energia_anterior {
            Some((antes, energia_antes)) => {
                let segundos = agora.duration_since(antes).as_secs_f64();
                delta_potencia_w(energia_antes, energia, segundos, fator)
            }
            None => None,
        };
        self.energia_anterior = Some((agora, energia));
        potencia
    }

    /// Le o instante atual do processador.
    pub(crate) fn ler(&mut self) -> LeituraCpu {
        let mut leitura = LeituraCpu::default();
        self.ler_temperaturas(&mut leitura);
        leitura.frequencia_ghz = self.ler_frequencia();
        leitura.tensao_v = self.ler_tensao();
        leitura.potencia_pacote_w = self.ler_potencia();
        leitura
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::cpu_info::{FabricanteCpu, detectar};
    use crate::pawnio::ErroSensor;

    // Modulo AMDFamily17 embutido nao esta vazio.
    #[test]
    fn modulo_embutido_nao_esta_vazio() {
        assert!(MODULO.len() > 1000);
    }

    // O modulo AMD recusa processador Intel com erro 50, causa do erro relatado.
    #[test]
    fn modulo_amd_recusa_intel_com_erro_50() {
        let info = detectar();
        if info.fabricante != FabricanteCpu::Intel {
            return;
        }
        let pawn = PawnIo::abrir().expect("PawnIO indisponivel");
        let erro = pawn.carregar_modulo(MODULO).expect_err("AMD deveria recusar Intel");
        assert!(matches!(erro, ErroSensor::CarregamentoFalhou(50)), "{erro}");
    }
}
