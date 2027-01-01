//! Cache e carregamento em segundo plano dos icones de processos.

use std::collections::{HashMap, HashSet};

use gt_platform::icones::{ImagemIcone, obter_icone};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

use crate::trabalhadores::Trabalhador;

/// Quantidade maxima de caminhos por pedido ao trabalhador.
const TAMANHO_LOTE: usize = 32;

/// Resultado do carregamento de um icone: chave normalizada e imagem ou ausencia.
type ResultadoIcone = (String, Option<ImagemIcone>);

/// Cache de icones de processos com carregamento fora da linha da interface.
pub struct IconesProcessos {
    cache: HashMap<String, Option<Image>>,
    pendentes: HashSet<String>,
    fila: Vec<String>,
    falhou: bool,
    trabalhador: Trabalhador<Vec<String>, Vec<ResultadoIcone>>,
}

impl IconesProcessos {
    /// Cria o cache e o trabalhador de icones, que so nasce no primeiro pedido.
    pub fn novo() -> Self {
        Self {
            cache: HashMap::new(),
            pendentes: HashSet::new(),
            fila: Vec::new(),
            falhou: false,
            trabalhador: Trabalhador::novo(|| (), |_, lote: Vec<String>| carregar_lote(&lote)),
        }
    }

    /// Devolve o icone do caminho ou uma imagem vazia, pedindo o carregamento uma vez.
    pub fn icone(&mut self, caminho: &str) -> Image {
        let caminho = caminho.trim();
        if caminho.is_empty() {
            return Image::default();
        }
        let chave = chave(caminho);
        if let Some(icone) = self.cache.get(&chave) {
            return icone.clone().unwrap_or_default();
        }
        if self.falhou {
            return Image::default();
        }
        if self.pendentes.insert(chave) {
            self.fila.push(caminho.to_string());
        }
        Image::default()
    }

    /// Envia em lotes os caminhos que ainda estao na fila.
    pub fn enviar_pedidos(&mut self) {
        if self.falhou || self.fila.is_empty() {
            return;
        }
        let mut fila = std::mem::take(&mut self.fila);
        while !fila.is_empty() {
            let tamanho = fila.len().min(TAMANHO_LOTE);
            let lote: Vec<String> = fila.drain(..tamanho).collect();
            if !self.trabalhador.pedir(lote) {
                self.falhou = true;
                self.pendentes.clear();
                gt_platform::diagnostico::registrar(
                    "Icones",
                    "O trabalhador de icones dos processos nao aceitou pedidos.",
                );
                return;
            }
        }
    }

    /// Recolhe resultados prontos; devolve verdadeiro quando algum icone apareceu.
    pub fn coletar(&mut self) -> bool {
        let mut mudou = false;
        while let Some(lote) = self.trabalhador.tentar_receber() {
            for (chave, icone) in lote {
                if self.registrar_resultado(chave, icone) {
                    mudou = true;
                }
            }
        }
        mudou
    }

    /// Guarda um resultado vindo do trabalhador e diz se a imagem apareceu.
    fn registrar_resultado(&mut self, chave_icone: String, icone: Option<ImagemIcone>) -> bool {
        self.pendentes.remove(&chave_icone);
        self.fila.retain(|caminho| chave(caminho) != chave_icone);
        let imagem = icone.and_then(imagem_do_icone);
        let mudou = imagem.is_some();
        self.cache.insert(chave_icone, imagem);
        mudou
    }
}

/// Carrega os icones de um lote na thread do trabalhador.
fn carregar_lote(lote: &[String]) -> Vec<ResultadoIcone> {
    lote.iter()
        .map(|caminho| (chave(caminho), obter_icone(caminho)))
        .collect()
}

/// Converte a imagem RGBA extraida pelo Windows para o formato do Slint.
fn imagem_do_icone(icone: ImagemIcone) -> Option<Image> {
    let total = (icone.largura as usize)
        .checked_mul(icone.altura as usize)?
        .checked_mul(4)?;
    if icone.largura == 0 || icone.altura == 0 || icone.rgba.len() != total {
        return None;
    }
    let buffer =
        SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&icone.rgba, icone.largura, icone.altura);
    Some(Image::from_rgba8(buffer))
}

/// Chave do cache: caminho em minusculas, porque o Windows nao diferencia maiusculas.
fn chave(caminho: &str) -> String {
    caminho.to_lowercase()
}

#[cfg(test)]
#[path = "icones_processos_testes.rs"]
mod test;
