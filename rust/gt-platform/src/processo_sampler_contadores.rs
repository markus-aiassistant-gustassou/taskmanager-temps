//! Parte do amostrador de processos que le GPU e totais pelo PDH.

use std::collections::HashMap;

use gt_core::processo::ProcessoLeitura;

use crate::contadores_pdh::ContadoresPdh;
use crate::processo_sampler::ProcessoSampler;

impl ProcessoSampler {
    /// Memoria dedicada e motor de GPU somados por PID.
    pub(crate) fn ler_gpu_por_pid(&mut self) -> HashMap<u32, (i64, f64)> {
        let mut resultado: HashMap<u32, (i64, f64)> = HashMap::new();
        if !self.pdh.disponivel {
            return resultado;
        }
        self.pdh.registrar("GPU Process Memory", "Local Usage");
        self.pdh.registrar("GPU Engine", "Utilization Percentage");
        self.pdh.coletar();

        for nome in self.pdh.instancias("GPU Process Memory") {
            let Some(pid) = ContadoresPdh::tentar_pid(&nome) else {
                continue;
            };
            let valor = self.pdh.ler("GPU Process Memory", "Local Usage", &nome) as i64;
            if valor > 0 {
                let atual = resultado.get(&pid).copied().unwrap_or((0, 0.0));
                resultado.insert(pid, (atual.0 + valor, atual.1));
            }
        }
        for nome in self.pdh.instancias("GPU Engine") {
            let Some(pid) = ContadoresPdh::tentar_pid(&nome) else {
                continue;
            };
            let valor = self.pdh.ler("GPU Engine", "Utilization Percentage", &nome);
            if valor > 0.01 {
                let atual = resultado.get(&pid).copied().unwrap_or((0, 0.0));
                resultado.insert(pid, (atual.0, atual.1 + valor));
            }
        }
        resultado
    }

    /// Taxa total de rede pelo PDH, ou a soma das linhas quando ele nao responde.
    pub(crate) fn ler_rede_total(&self, itens: &[ProcessoLeitura]) -> f64 {
        if self.pdh.disponivel {
            let mut soma: f64 = 0.0;
            for nome in self.pdh.instancias("Network Interface") {
                soma += self.pdh.ler("Network Interface", "Bytes Total/sec", &nome);
            }
            if soma > 0.0 {
                return soma;
            }
        }
        itens.iter().map(|i| i.rede_bytes_por_segundo).sum()
    }

    /// Totais de CPU e disco ja coletados nesta amostra.
    pub(crate) fn ler_totais_pdh(&self) -> (f64, f64) {
        if !self.pdh.disponivel {
            return (0.0, 0.0);
        }
        (
            self.pdh.ler("Processor", "% Processor Time", "_Total"),
            self.pdh.ler("PhysicalDisk", "% Disk Time", "_Total"),
        )
    }
}
