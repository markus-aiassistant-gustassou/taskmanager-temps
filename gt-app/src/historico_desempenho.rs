//! Series de 60 segundos da pagina Desempenho, por recurso e por item.

use std::collections::HashMap;
use std::time::Instant;

use gt_core::desempenho::{memoria_usada_bytes, percentual_memoria, DesempenhoLeitura};
use gt_core::grafico::{
    clock_gpu_para_grafico, frequencia_cpu_para_grafico, AmostraFrequencia,
    JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::sensores::SensoresLeitura;

/// Series de um disco: atividade, leitura e escrita.
#[derive(Debug, Clone, Default)]
pub struct DiscoHistorico {
    pub atividade: Vec<AmostraFrequencia>,
    pub leitura: Vec<AmostraFrequencia>,
    pub escrita: Vec<AmostraFrequencia>,
}

/// Series de um adaptador de rede: envio, recepcao e total.
#[derive(Debug, Clone, Default)]
pub struct RedeHistorico {
    pub envio: Vec<AmostraFrequencia>,
    pub recepcao: Vec<AmostraFrequencia>,
    pub total: Vec<AmostraFrequencia>,
}

/// Serie de um motor da GPU, com o nome de exibicao vindo da leitura atual.
#[derive(Debug, Clone)]
pub struct MotorHistorico {
    pub chave: String,
    pub nome: String,
    pub serie: Vec<AmostraFrequencia>,
}

/// Historico completo da pagina Desempenho.
pub struct HistoricoDesempenho {
    inicio: Instant,
    pub cpu: Vec<AmostraFrequencia>,
    pub memoria_percentual: Vec<AmostraFrequencia>,
    pub memoria_bytes: Vec<AmostraFrequencia>,
    pub gpu: Vec<AmostraFrequencia>,
    pub gpu_dedicada: Vec<AmostraFrequencia>,
    pub gpu_compartilhada: Vec<AmostraFrequencia>,
    pub frequencia_cpu: Vec<AmostraFrequencia>,
    pub clock_gpu: Vec<AmostraFrequencia>,
    pub por_logico: Vec<Vec<AmostraFrequencia>>,
    pub motores: Vec<MotorHistorico>,
    pub discos: HashMap<String, DiscoHistorico>,
    pub redes: HashMap<String, RedeHistorico>,
}

impl Default for HistoricoDesempenho {
    /// Comeca vazio, como `novo`.
    fn default() -> Self {
        Self::novo()
    }
}

impl HistoricoDesempenho {
    /// Historico vazio, com a origem do tempo comecando agora.
    pub fn novo() -> Self {
        Self {
            inicio: Instant::now(),
            cpu: Vec::new(),
            memoria_percentual: Vec::new(),
            memoria_bytes: Vec::new(),
            gpu: Vec::new(),
            gpu_dedicada: Vec::new(),
            gpu_compartilhada: Vec::new(),
            frequencia_cpu: Vec::new(),
            clock_gpu: Vec::new(),
            por_logico: Vec::new(),
            motores: Vec::new(),
            discos: HashMap::new(),
            redes: HashMap::new(),
        }
    }

    /// Segundos desde a origem do historico, usados nos graficos.
    pub fn agora(&self) -> f64 {
        self.inicio.elapsed().as_secs_f64()
    }

    /// Registra uma amostra em todas as series da pagina.
    pub fn registrar(
        &mut self,
        leitura: &DesempenhoLeitura,
        sensores: Option<&SensoresLeitura>,
        agora: f64,
    ) {
        empurrar(&mut self.cpu, agora, valor_ou_none(leitura.cpu_percentual));
        let memoria_percentual = (leitura.memoria_total_bytes > 0)
            .then(|| percentual_memoria(leitura));
        empurrar(&mut self.memoria_percentual, agora, memoria_percentual);
        empurrar(
            &mut self.memoria_bytes,
            agora,
            Some(memoria_usada_bytes(leitura).max(0) as f64),
        );
        empurrar(&mut self.gpu, agora, valor_ou_none(leitura.gpu_percentual));
        empurrar(
            &mut self.gpu_dedicada,
            agora,
            Some(leitura.gpu_dedicada_bytes.max(0) as f64),
        );
        empurrar(
            &mut self.gpu_compartilhada,
            agora,
            Some(leitura.gpu_compartilhada_bytes.max(0) as f64),
        );
        empurrar(
            &mut self.frequencia_cpu,
            agora,
            frequencia_cpu_para_grafico(sensores, Some(leitura)),
        );
        empurrar(&mut self.clock_gpu, agora, clock_gpu_para_grafico(sensores));

        self.por_logico
            .resize_with(leitura.cpu_por_logico.len(), Vec::new);
        self.por_logico.truncate(leitura.cpu_por_logico.len());
        for (serie, valor) in self.por_logico.iter_mut().zip(&leitura.cpu_por_logico) {
            empurrar(serie, agora, valor_ou_none(*valor));
        }

        let mut antigos: HashMap<String, MotorHistorico> = self
            .motores
            .drain(..)
            .map(|motor| (motor.chave.clone(), motor))
            .collect();
        let mut motores = Vec::with_capacity(leitura.gpu_motores.len());
        for motor in &leitura.gpu_motores {
            let mut historico = antigos.remove(&motor.chave).unwrap_or_else(|| MotorHistorico {
                chave: motor.chave.clone(),
                nome: motor.nome.clone(),
                serie: Vec::new(),
            });
            historico.nome = motor.nome.clone();
            empurrar(&mut historico.serie, agora, valor_ou_none(motor.percentual));
            motores.push(historico);
        }
        self.motores = motores;

        let mut discos = HashMap::new();
        for disco in &leitura.discos {
            let mut historico = self.discos.remove(&disco.chave).unwrap_or_default();
            empurrar(
                &mut historico.atividade,
                agora,
                valor_ou_none(disco.atividade_percentual),
            );
            empurrar(
                &mut historico.leitura,
                agora,
                valor_ou_none(disco.leitura_bytes_por_segundo),
            );
            empurrar(
                &mut historico.escrita,
                agora,
                valor_ou_none(disco.escrita_bytes_por_segundo),
            );
            discos.insert(disco.chave.clone(), historico);
        }
        self.discos = discos;

        let mut redes = HashMap::new();
        for rede in &leitura.redes {
            let mut historico = self.redes.remove(&rede.nome).unwrap_or_default();
            let envio = valor_ou_none(rede.envio_bytes_por_segundo);
            let recepcao = valor_ou_none(rede.recebimento_bytes_por_segundo);
            empurrar(&mut historico.envio, agora, envio);
            empurrar(&mut historico.recepcao, agora, recepcao);
            empurrar(
                &mut historico.total,
                agora,
                envio.zip(recepcao).map(|(a, b)| a + b),
            );
            redes.insert(rede.nome.clone(), historico);
        }
        self.redes = redes;
    }
}

/// Valor finito e nao negativo vira amostra; o resto fica como lacuna.
fn valor_ou_none(valor: f64) -> Option<f64> {
    valor.is_finite().then(|| valor.max(0.0))
}

/// Empurra uma amostra e descarta o que passou da janela de 60 segundos.
fn empurrar(serie: &mut Vec<AmostraFrequencia>, agora: f64, valor: Option<f64>) {
    serie.push(AmostraFrequencia {
        instante: agora,
        valor,
    });
    let inicio = agora - JANELA_GRAFICO_SEGUNDOS;
    let vencidas = serie
        .iter()
        .take_while(|amostra| amostra.instante < inicio)
        .count();
    if vencidas > 0 {
        serie.drain(..vencidas);
    }
}

#[cfg(test)]
#[path = "historico_desempenho_testes.rs"]
mod test;
