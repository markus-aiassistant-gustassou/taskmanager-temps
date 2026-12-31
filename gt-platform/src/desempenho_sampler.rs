//! Amostrador da pagina Desempenho: CPU, memoria, discos, rede e GPU.

use std::time::{Duration, Instant};

use gt_core::desempenho::{AdaptadorRedeLeitura, DesempenhoLeitura};
use gt_core::sensores::reserva_paginavel_bytes;

use crate::contadores_pdh::ContadoresPdh;
use crate::desempenho_discos::CacheDiscos;
use crate::energia_cpu;
use crate::nvidia_smi::{executar_gpu, CacheGpu};
use crate::processo_recursos;

/// Amostrador da pagina Desempenho.
pub struct DesempenhoSampler {
    pub(crate) pdh: ContadoresPdh,
    pub(crate) cache_discos: Option<CacheDiscos>,
    pub(crate) ultima_nvidia: Option<Instant>,
    pub(crate) gpu_nome: String,
    pub(crate) gpu_nvidia: CacheGpu,
    pub(crate) vel_max_ghz: Option<f64>,
}

impl DesempenhoSampler {
    /// Amostrador novo, sem contadores registrados.
    pub fn new() -> Self {
        Self {
            pdh: ContadoresPdh::new(),
            cache_discos: None,
            ultima_nvidia: None,
            gpu_nome: String::new(),
            gpu_nvidia: CacheGpu::default(),
            vel_max_ghz: None,
        }
    }

    /// Leitura completa da pagina Desempenho em um instante.
    pub fn amostrar(&mut self) -> DesempenhoLeitura {
        let mut leitura = DesempenhoLeitura::default();
        if self.pdh.disponivel {
            self.pdh.registrar("Processor", "% Processor Time");
            self.pdh.registrar("PhysicalDisk", "Disk Read Bytes/sec");
            self.pdh.registrar("PhysicalDisk", "Disk Write Bytes/sec");
            self.pdh.registrar("PhysicalDisk", "% Disk Time");
            self.pdh.registrar("PhysicalDisk", "Avg. Disk sec/Transfer");
            self.pdh.registrar("Network Interface", "Bytes Sent/sec");
            self.pdh.registrar("Network Interface", "Bytes Received/sec");
            self.pdh.registrar("GPU Engine", "Utilization Percentage");
            self.pdh.registrar("GPU Process Memory", "Dedicated Usage");
            self.pdh.registrar("GPU Process Memory", "Shared Usage");
            self.pdh.coletar();
        }

        leitura.cpu_percentual = self.ler_cpu_total();
        self.ler_memoria(&mut leitura);
        leitura.cpu_velocidade_ghz = self.ler_velocidade_cpu();
        leitura.discos = self.ler_discos();
        leitura.disco_total_percentual = leitura
            .discos
            .iter()
            .map(|d| d.atividade_percentual)
            .sum::<f64>()
            .min(100.0);
        leitura.redes = self.ler_redes();
        leitura.rede_total_bytes_por_segundo = leitura
            .redes
            .iter()
            .map(|r| r.envio_bytes_por_segundo + r.recebimento_bytes_por_segundo)
            .sum();
        self.ler_gpu(&mut leitura);
        leitura
    }

    /// Uso total de CPU em percentual, limitado entre 0 e 100.
    fn ler_cpu_total(&self) -> f64 {
        if self.pdh.disponivel {
            return self
                .pdh
                .ler("Processor", "% Processor Time", "_Total")
                .clamp(0.0, 100.0);
        }
        0.0
    }

    /// Preenche os campos de memoria a partir das APIs do Windows.
    fn ler_memoria(&self, leitura: &mut DesempenhoLeitura) {
        let (total, em_uso) = processo_recursos::totais_memoria_fisica();
        leitura.memoria_total_bytes = total;
        leitura.memoria_disponivel_bytes = (total - em_uso).max(0);
        leitura.memoria_em_uso_bytes = em_uso;
        leitura.memoria_percentual = if total > 0 {
            em_uso as f64 * 100.0 / total as f64
        } else {
            0.0
        };
        aplicar_performance_sistema(leitura, processo_recursos::performance_sistema());
    }

    /// Velocidade atual da CPU em GHz, com reserva no registro.
    fn ler_velocidade_cpu(&mut self) -> f64 {
        if let Some(ghz) = energia_cpu::velocidade_cpu_ghz() {
            return ghz;
        }
        if self.vel_max_ghz.is_none() {
            self.vel_max_ghz = energia_cpu::frequencia_registro_ghz();
        }
        self.vel_max_ghz.unwrap_or(0.0)
    }

    /// Le GPU pelos contadores PDH e completa pelo nvidia-smi a cada 5 s.
    fn ler_gpu(&mut self, leitura: &mut DesempenhoLeitura) {
        let mut total = 0.0;
        let mut motor_3d = 0.0;
        let mut motor_copy = 0.0;
        let mut motor_encode = 0.0;
        let mut motor_decode = 0.0;
        if self.pdh.disponivel {
            for instancia in self.pdh.instancias("GPU Engine") {
                let valor = self.pdh.ler("GPU Engine", "Utilization Percentage", &instancia);
                if valor <= 0.0 {
                    continue;
                }
                total += valor;
                let minusculo = instancia.to_lowercase();
                if minusculo.contains("3d") {
                    motor_3d += valor;
                } else if minusculo.contains("copy") {
                    motor_copy += valor;
                } else if minusculo.contains("encode") {
                    motor_encode += valor;
                } else if minusculo.contains("decode") {
                    motor_decode += valor;
                }
            }
        }
        leitura.gpu_percentual = total.clamp(0.0, 100.0);
        leitura.gpu_motor_3d = motor_3d.clamp(0.0, 100.0);
        leitura.gpu_motor_copy = motor_copy.clamp(0.0, 100.0);
        leitura.gpu_motor_encode = motor_encode.clamp(0.0, 100.0);
        leitura.gpu_motor_decode = motor_decode.clamp(0.0, 100.0);

        let mut dedicada: i64 = 0;
        let mut compartilhada: i64 = 0;
        if self.pdh.disponivel {
            for instancia in self.pdh.instancias("GPU Process Memory") {
                if !instancia.to_lowercase().starts_with("pid_") {
                    continue;
                }
                let ded = self.pdh.ler("GPU Process Memory", "Dedicated Usage", &instancia) as i64;
                let comp = self.pdh.ler("GPU Process Memory", "Shared Usage", &instancia) as i64;
                dedicada += ded.max(0);
                compartilhada += comp.max(0);
            }
        }
        leitura.gpu_dedicada_bytes = dedicada;
        leitura.gpu_compartilhada_bytes = compartilhada;

        let agora = Instant::now();
        let precisa = self
            .ultima_nvidia
            .is_none_or(|quando| agora.saturating_duration_since(quando) >= Duration::from_secs(5));
        if precisa {
            self.ultima_nvidia = Some(agora);
            match executar_gpu() {
                Some(lida) => {
                    if let Some(nome) = lida.nome.clone() {
                        self.gpu_nome = nome;
                    }
                    self.gpu_nvidia.registrar(lida, agora);
                }
                None => self.gpu_nvidia.falhar(),
            }
        }
        if !self.gpu_nome.is_empty() {
            leitura.gpu_nome = self.gpu_nome.clone();
        }
        if let Some(nvidia) = self.gpu_nvidia.vigente(agora) {
            if let Some(usado) = nvidia.memoria_usada_mb.filter(|v| *v >= 0.0) {
                leitura.gpu_dedicada_bytes = (usado * 1024.0 * 1024.0) as i64;
            }
            if let Some(total_mb) = nvidia.memoria_total_mb.filter(|v| *v > 0.0) {
                leitura.gpu_dedicada_total_bytes = (total_mb * 1024.0 * 1024.0) as i64;
            }
            if let Some(temperatura) = nvidia.temperatura_c.filter(|v| *v > 0.0) {
                leitura.gpu_temperatura = temperatura;
                leitura.gpu_tem_temperatura = true;
            }
            if let Some(utilizacao) = nvidia.utilizacao_percentual.filter(|v| *v >= 0.0) {
                if leitura.gpu_percentual <= 0.0 {
                    leitura.gpu_percentual = utilizacao.clamp(0.0, 100.0);
                }
            }
            leitura.gpu_potencia_w = nvidia.potencia_w.filter(|v| *v >= 0.0);
        }
    }

    /// Adaptadores de rede com taxas de envio e recebimento do PDH.
    fn ler_redes(&self) -> Vec<AdaptadorRedeLeitura> {
        let mut resultado: Vec<AdaptadorRedeLeitura> = Vec::new();
        for instancia in self.pdh.instancias("Network Interface") {
            let envio = self
                .pdh
                .ler("Network Interface", "Bytes Sent/sec", &instancia)
                .max(0.0);
            let recebimento = self
                .pdh
                .ler("Network Interface", "Bytes Received/sec", &instancia)
                .max(0.0);
            resultado.push(AdaptadorRedeLeitura {
                nome: instancia.clone(),
                descricao: instancia,
                envio_bytes_por_segundo: envio,
                recebimento_bytes_por_segundo: recebimento,
            });
        }
        resultado
    }
}

impl Default for DesempenhoSampler {
    /// Amostrador novo, como `new`.
    fn default() -> Self {
        Self::new()
    }
}

/// Aplica os contadores de `GetPerformanceInfo` sem inventar ausentes.
fn aplicar_performance_sistema(
    leitura: &mut DesempenhoLeitura,
    performance: Option<processo_recursos::PerformanceSistema>,
) {
    let Some(pi) = performance else {
        return;
    };
    leitura.memoria_confirmada_bytes = Some(pi.commit_total_bytes);
    leitura.memoria_em_cache_bytes = pi.cache_sistema_bytes;
    leitura.memoria_reservada_paginavel = reserva_paginavel_bytes(pi.kernel_paginavel_bytes);
    leitura.memoria_reservada_nao_paginavel = pi.kernel_nao_paginavel_bytes.max(0);
    leitura.memoria_compactada_bytes = None;
    leitura.processos = pi.processos as i64;
    leitura.threads = pi.threads as i64;
    leitura.identificadores = pi.handles as i64;
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::processo_recursos;
    use gt_core::desempenho::DesempenhoLeitura;

    // Contadores de performance sinteticos com paginavel maior que o nao paginavel.
    fn performance() -> processo_recursos::PerformanceSistema {
        processo_recursos::PerformanceSistema {
            commit_total_bytes: 8_000,
            cache_sistema_bytes: 1_000,
            kernel_paginavel_bytes: 500,
            kernel_nao_paginavel_bytes: 300,
            handles: 10,
            processos: 20,
            threads: 30,
        }
    }

    // Sem GetPerformanceInfo a leitura fica indisponivel, sem inventar 75% da RAM.
    #[test]
    fn performance_ausente_nao_inventa_memoria() {
        let mut leitura = DesempenhoLeitura::default();
        aplicar_performance_sistema(&mut leitura, None);
        assert_eq!(leitura.memoria_confirmada_bytes, None);
        assert_eq!(leitura.memoria_compactada_bytes, None);
        assert_eq!(leitura.memoria_reservada_paginavel, 0);
        assert_eq!(leitura.memoria_reservada_nao_paginavel, 0);
        assert_eq!(leitura.processos, 0);
    }

    // KernelPaged ja e a reserva paginavel, sem subtrair KernelNonpaged.
    #[test]
    fn performance_paginavel_nao_subtrai_nao_paginavel() {
        let mut leitura = DesempenhoLeitura::default();
        aplicar_performance_sistema(&mut leitura, Some(performance()));
        assert_eq!(leitura.memoria_confirmada_bytes, Some(8_000));
        assert_eq!(leitura.memoria_compactada_bytes, None);
        assert_eq!(leitura.memoria_reservada_paginavel, 500);
        assert_eq!(leitura.memoria_reservada_nao_paginavel, 300);
        assert_eq!(leitura.memoria_em_cache_bytes, 1_000);
        assert_eq!(leitura.processos, 20);
        assert_eq!(leitura.threads, 30);
        assert_eq!(leitura.identificadores, 10);
    }
}
