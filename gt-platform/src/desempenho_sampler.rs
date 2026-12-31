//! Amostrador da pagina Desempenho: CPU, memoria, discos, rede e GPU.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use gt_core::desempenho::{
    AdaptadorRedeLeitura, DesempenhoLeitura, DiscoLeitura,
};
use gt_core::desempenho::tipo_disco_de;

use crate::contadores_pdh::ContadoresPdh;
use crate::discos::{self, InfoDisco};
use crate::energia_cpu;
use crate::processo_externo;
use crate::processo_recursos;

/// Informacoes de disco em cache enquanto a lista de instancias nao muda.
pub(crate) struct CacheDiscos {
    pub(crate) assinatura: String,
    pub(crate) quando: Instant,
    pub(crate) infos: HashMap<u32, InfoDisco>,
    pub(crate) letras: HashMap<u32, String>,
}

/// Amostrador da pagina Desempenho.
pub struct DesempenhoSampler {
    pub(crate) pdh: ContadoresPdh,
    pub(crate) cache_discos: Option<CacheDiscos>,
    pub(crate) ultima_nvidia: Option<Instant>,
    pub(crate) gpu_nome: String,
    pub(crate) gpu_usado_mb: f64,
    pub(crate) gpu_total_mb: f64,
    pub(crate) gpu_temp: f64,
    pub(crate) gpu_temp_ok: bool,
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
            gpu_usado_mb: 0.0,
            gpu_total_mb: 0.0,
            gpu_temp: 0.0,
            gpu_temp_ok: false,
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
        if let Some(pi) = processo_recursos::performance_sistema() {
            leitura.memoria_confirmada_bytes = pi.commit_total_bytes;
            leitura.memoria_em_cache_bytes = pi.cache_sistema_bytes;
            leitura.memoria_reservada_nao_paginavel = pi.kernel_nao_paginavel_bytes;
            leitura.memoria_reservada_paginavel =
                (pi.kernel_paginavel_bytes - pi.kernel_nao_paginavel_bytes).max(0);
            leitura.processos = pi.processos as i64;
            leitura.threads = pi.threads as i64;
            leitura.identificadores = pi.handles as i64;
        } else {
            leitura.memoria_confirmada_bytes = (total as f64 * 0.75) as i64;
        }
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
            .is_none_or(|quando| agora.duration_since(quando) >= Duration::from_secs(5));
        if precisa {
            self.ultima_nvidia = Some(agora);
            if let Some(saida) = executar_nvidia_smi(
                "--query-gpu=name,temperature.gpu,memory.used,memory.total,utilization.gpu,power.draw --format=csv,noheader,nounits",
            ) {
                let partes: Vec<&str> = saida.split(',').map(|p| p.trim()).collect();
                if partes.len() >= 6 {
                    self.gpu_nome = partes[0].to_string();
                    if let Ok(temperatura) = partes[1].parse::<f64>() {
                        self.gpu_temp = temperatura;
                        self.gpu_temp_ok = temperatura > 0.0;
                    }
                    if let Ok(usado) = partes[3].parse::<f64>() {
                        self.gpu_usado_mb = usado;
                    }
                    if let Ok(total_mb) = partes[4].parse::<f64>() {
                        self.gpu_total_mb = total_mb;
                    }
                }
            }
        }
        if !self.gpu_nome.is_empty() {
            leitura.gpu_nome = self.gpu_nome.clone();
        }
        if self.gpu_usado_mb > 0.0 {
            leitura.gpu_dedicada_bytes = (self.gpu_usado_mb * 1024.0 * 1024.0) as i64;
        }
        if self.gpu_total_mb > 0.0 {
            leitura.gpu_dedicada_total_bytes = (self.gpu_total_mb * 1024.0 * 1024.0) as i64;
        }
        if self.gpu_temp_ok {
            leitura.gpu_temperatura = self.gpu_temp;
            leitura.gpu_tem_temperatura = true;
        }
    }

    /// Discos fisicos com taxas, atividade, letras e tipo real.
    fn ler_discos(&mut self) -> Vec<DiscoLeitura> {
        let mut resultado: Vec<DiscoLeitura> = Vec::new();
        let instancias = self.pdh.instancias("PhysicalDisk");
        let assinatura = instancias.join("\n");
        let reconstruir = match &self.cache_discos {
            None => true,
            Some(cache) => {
                cache.assinatura != assinatura
                    || cache.quando.elapsed() >= Duration::from_secs(60)
            }
        };
        if reconstruir {
            let letras = discos::letras_por_disco();
            let mut infos: HashMap<u32, InfoDisco> = HashMap::new();
            for instancia in &instancias {
                if instancia.eq_ignore_ascii_case("_Total") {
                    continue;
                }
                let Some(indice) = indice_da_instancia(instancia) else {
                    continue;
                };
                if !infos.contains_key(&indice) {
                    if let Some(info) = discos::ler_info_disco(indice) {
                        infos.insert(indice, info);
                    }
                }
            }
            self.cache_discos = Some(CacheDiscos {
                assinatura: assinatura.clone(),
                quando: Instant::now(),
                infos,
                letras,
            });
        }

        for instancia in &instancias {
            if instancia.to_lowercase().starts_with("_total") {
                continue;
            }
            let partes: Vec<&str> = instancia.split_whitespace().collect();
            let indice = indice_da_instancia(instancia).unwrap_or(0);
            let (info, letras) = match &self.cache_discos {
                Some(cache) => (
                    cache.infos.get(&indice).cloned().unwrap_or_default(),
                    cache.letras.get(&indice).cloned().unwrap_or_default(),
                ),
                None => (InfoDisco::default(), String::new()),
            };
            let modelo = if info.modelo.is_empty() {
                format!("Disco {indice}")
            } else {
                info.modelo.clone()
            };
            let leitura_bps = self
                .pdh
                .ler("PhysicalDisk", "Disk Read Bytes/sec", instancia)
                .max(0.0);
            let escrita_bps = self
                .pdh
                .ler("PhysicalDisk", "Disk Write Bytes/sec", instancia)
                .max(0.0);
            let atividade = self.pdh.ler("PhysicalDisk", "% Disk Time", instancia);
            let resposta = self
                .pdh
                .ler("PhysicalDisk", "Avg. Disk sec/Transfer", instancia)
                * 1000.0;
            let mut letra = if partes.len() > 1 && partes[1].ends_with(':') {
                partes[1].to_string()
            } else {
                String::new()
            };
            if letra.is_empty() && !letras.is_empty() {
                letra = letras;
            }
            let sistema = letra.to_lowercase().starts_with("c:") || (letra.is_empty() && indice == 0);
            let tipo = tipo_disco_de(&info.media, &info.interface, &modelo);
            resultado.push(DiscoLeitura {
                chave: format!("disco:{instancia}"),
                modelo,
                letra,
                tipo,
                interface: info.interface,
                capacidade_bytes: info.capacidade_bytes,
                disco_do_sistema: sistema,
                arquivo_de_pagina: sistema,
                atividade_percentual: atividade.clamp(0.0, 100.0),
                leitura_bytes_por_segundo: leitura_bps,
                escrita_bytes_por_segundo: escrita_bps,
                tempo_resposta_ms: resposta.max(0.0),
                temperatura_c: 0.0,
                tem_temperatura: false,
            });
        }
        resultado.sort_by(|a, b| a.chave.cmp(&b.chave));
        resultado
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

/// Numero do disco fisico na primeira parte numerica do nome da instancia.
fn indice_da_instancia(instancia: &str) -> Option<u32> {
    for parte in instancia.split_whitespace() {
        if let Ok(numero) = parte.parse::<u32>() {
            return Some(numero);
        }
    }
    None
}

/// Caminho do `nvidia-smi.exe` no sistema, quando instalado.
fn caminho_nvidia_smi() -> Option<PathBuf> {
    let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let sistema = PathBuf::from(&raiz).join("System32").join("nvidia-smi.exe");
    if sistema.exists() {
        return Some(sistema);
    }
    let programas = std::env::var_os("ProgramFiles").unwrap_or_else(|| "C:\\Program Files".into());
    let nvsmi = PathBuf::from(programas)
        .join("NVIDIA Corporation")
        .join("NVSMI")
        .join("nvidia-smi.exe");
    if nvsmi.exists() {
        Some(nvsmi)
    } else {
        None
    }
}

/// Executa o `nvidia-smi` com os argumentos pedidos e devolve a saida.
fn executar_nvidia_smi(argumentos: &str) -> Option<String> {
    let caminho = caminho_nvidia_smi()?;
    processo_externo::executar(&caminho.to_string_lossy(), argumentos, 1500)
}
