//! Amostrador da pagina Desempenho: CPU, memoria, discos, rede e GPU.

use gt_core::desempenho::{AdaptadorRedeLeitura, DesempenhoLeitura};
use gt_core::sensores::reserva_paginavel_bytes;

use crate::contadores_pdh::ContadoresPdh;
use crate::desempenho_discos::CacheDiscos;
use crate::desempenho_motores::{agrupar_motores, uso_total};
use crate::energia_cpu;
use crate::nvidia_smi;
use crate::processo_recursos;

/// Amostrador da pagina Desempenho.
pub struct DesempenhoSampler {
    pub(crate) pdh: ContadoresPdh,
    pub(crate) cache_discos: Option<CacheDiscos>,
    pub(crate) gpu_nome: String,
    pub(crate) vel_max_ghz: Option<f64>,
}

impl DesempenhoSampler {
    /// Amostrador novo, sem contadores registrados.
    pub fn new() -> Self {
        Self {
            pdh: ContadoresPdh::new(),
            cache_discos: None,
            gpu_nome: String::new(),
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
            self.pdh.registrar_sem_instancia("Memory", "Modified Page List Bytes");
            self.pdh.registrar_sem_instancia("Memory", "Free & Zero Page List Bytes");
            self.pdh.coletar();
        }

        leitura.cpu_percentual = self.ler_cpu_total();
        leitura.cpu_por_logico = self.ler_cpu_por_logico();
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
        leitura.memoria_modificada_bytes = self
            .pdh
            .ler_sem_instancia("Memory", "Modified Page List Bytes")
            .filter(|valor| valor.is_finite() && *valor >= 0.0)
            .map(|valor| valor.min(i64::MAX as f64) as i64);
        leitura.memoria_livre_bytes = self
            .pdh
            .ler_sem_instancia("Memory", "Free & Zero Page List Bytes")
            .filter(|valor| valor.is_finite() && *valor >= 0.0)
            .map(|valor| valor.min(i64::MAX as f64) as i64);
        aplicar_performance_sistema(leitura, processo_recursos::performance_sistema());
    }

    /// Uso de cada processador logico, na ordem numerica das instancias.
    fn ler_cpu_por_logico(&self) -> Vec<f64> {
        let instancias = self.pdh.instancias("Processor");
        let nomes = processadores_logicos_ordenados(&instancias);
        nomes
            .into_iter()
            .map(|nome| {
                self.pdh
                    .ler("Processor", "% Processor Time", &nome)
                    .clamp(0.0, 100.0)
            })
            .collect()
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
        let motores = if self.pdh.disponivel {
            agrupar_motores(
                self.pdh
                    .instancias("GPU Engine")
                    .into_iter()
                    .map(|instancia| {
                        let valor =
                            self.pdh
                                .ler("GPU Engine", "Utilization Percentage", &instancia);
                        (instancia, valor)
                    }),
            )
        } else {
            Vec::new()
        };
        let tem_motores = !motores.is_empty();
        leitura.gpu_percentual = uso_total(&motores);
        leitura.gpu_motores = motores;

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

        if let Some(nvidia) = nvidia_smi::ler() {
            if let Some(nome) = nvidia.nome.clone() {
                self.gpu_nome = nome;
            }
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
                if !tem_motores || leitura.gpu_percentual <= 0.0 {
                    leitura.gpu_percentual = utilizacao.clamp(0.0, 100.0);
                }
            }
            leitura.gpu_potencia_w = nvidia.potencia_w.filter(|v| *v >= 0.0);
        }
        if !self.gpu_nome.is_empty() {
            leitura.gpu_nome = self.gpu_nome.clone();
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

/// Nomes das instancias numericas de `Processor`, em ordem de numero.
fn processadores_logicos_ordenados(instancias: &[String]) -> Vec<String> {
    let mut indices: Vec<(u32, String)> = instancias
        .iter()
        .filter_map(|nome| {
            let texto = nome.trim();
            texto
                .parse::<u32>()
                .ok()
                .map(|indice| (indice, texto.to_string()))
        })
        .collect();
    indices.sort_by_key(|(indice, _)| *indice);
    indices.dedup_by_key(|(indice, _)| *indice);
    indices.into_iter().map(|(_, nome)| nome).collect()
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

    // Os processadores logicos ficam em ordem numerica, sem _Total nem repetidos.
    #[test]
    fn processadores_logicos_ficam_em_ordem_numerica() {
        let nomes = vec![
            "10".to_string(),
            "_Total".to_string(),
            "2".to_string(),
            "0".to_string(),
            "2".to_string(),
            "texto".to_string(),
        ];
        assert_eq!(
            processadores_logicos_ordenados(&nomes),
            vec!["0".to_string(), "2".to_string(), "10".to_string()]
        );
    }
}
