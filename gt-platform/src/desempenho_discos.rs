//! Discos fisicos e temperaturas em cache para a pagina Desempenho.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gt_core::desempenho::{tipo_disco_de, DiscoLeitura};

use crate::desempenho_sampler::DesempenhoSampler;
use crate::discos::{self, InfoDisco};
use crate::temperatura_disco;

/// Informacoes de disco em cache enquanto a lista de instancias nao muda.
pub(crate) struct CacheDiscos {
    pub(crate) assinatura: String,
    pub(crate) quando: Instant,
    pub(crate) infos: HashMap<u32, InfoDisco>,
    pub(crate) letras: HashMap<u32, String>,
    pub(crate) temperaturas: HashMap<u32, f64>,
}

impl DesempenhoSampler {
    /// Discos fisicos com taxas, atividade, letras, tipo e temperatura.
    pub(crate) fn ler_discos(&mut self) -> Vec<DiscoLeitura> {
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
            let mut temperaturas: HashMap<u32, f64> = HashMap::new();
            for instancia in &instancias {
                if instancia.eq_ignore_ascii_case("_Total") {
                    continue;
                }
                let Some(indice) = indice_da_instancia(instancia) else {
                    continue;
                };
                if !infos.contains_key(&indice) {
                    if let Some(info) = discos::ler_info_disco(indice) {
                        if let Some(temperatura) =
                            temperatura_disco::ler_temperatura(indice, &info.interface)
                        {
                            temperaturas.insert(indice, temperatura);
                        }
                        infos.insert(indice, info);
                    }
                }
            }
            self.cache_discos = Some(CacheDiscos {
                assinatura: assinatura.clone(),
                quando: Instant::now(),
                infos,
                letras,
                temperaturas,
            });
        }

        for instancia in &instancias {
            if instancia.to_lowercase().starts_with("_total") {
                continue;
            }
            let partes: Vec<&str> = instancia.split_whitespace().collect();
            let indice = indice_da_instancia(instancia).unwrap_or(0);
            let (info, letras, temperatura) = match &self.cache_discos {
                Some(cache) => (
                    cache.infos.get(&indice).cloned().unwrap_or_default(),
                    cache.letras.get(&indice).cloned().unwrap_or_default(),
                    cache.temperaturas.get(&indice).copied(),
                ),
                None => (InfoDisco::default(), String::new(), None),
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
                chave: format!("disco:{indice}"),
                indice,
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
                temperatura_c: temperatura.unwrap_or(0.0),
                tem_temperatura: temperatura.is_some(),
            });
        }
        resultado.sort_by_key(|disco| disco.indice);
        resultado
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
