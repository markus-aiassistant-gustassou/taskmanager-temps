//! Histórico circular de valores para os gráficos de 60 segundos.

use std::collections::VecDeque;

/// Guarda os últimos N valores e descarta os mais antigos.
#[derive(Debug, Clone)]
pub struct HistoricoSimples {
    capacidade: usize,
    valores: VecDeque<f64>,
}

impl HistoricoSimples {
    /// Cria um histórico com a capacidade informada.
    pub fn new(capacidade: usize) -> Self {
        Self {
            capacidade: capacidade.max(1),
            valores: VecDeque::with_capacity(capacidade.max(1)),
        }
    }

    /// Capacidade máxima do histórico.
    pub fn capacidade(&self) -> usize {
        self.capacidade
    }

    /// Quantidade atual de valores guardados.
    pub fn quantidade(&self) -> usize {
        self.valores.len()
    }

    /// Verdadeiro quando não há valores guardados.
    pub fn is_empty(&self) -> bool {
        self.valores.is_empty()
    }

    /// Último valor guardado, ou zero quando está vazio.
    pub fn ultimo(&self) -> f64 {
        self.valores.back().copied().unwrap_or(0.0)
    }

    /// Acréscimo de um novo valor, descartando o mais antigo se estiver cheio.
    pub fn adicionar(&mut self, valor: f64) {
        if self.valores.len() == self.capacidade {
            self.valores.pop_front();
        }
        self.valores.push_back(valor);
    }

    /// Apaga todos os valores guardados.
    pub fn limpar(&mut self) {
        self.valores.clear();
    }

    /// Valores em ordem cronológica, do mais antigo ao mais recente.
    pub fn para_vetor(&self) -> Vec<f64> {
        self.valores.iter().copied().collect()
    }

    /// Média dos valores guardados.
    pub fn media(&self) -> f64 {
        if self.valores.is_empty() {
            0.0
        } else {
            self.valores.iter().sum::<f64>() / self.valores.len() as f64
        }
    }

    /// Maior valor guardado, ou zero quando está vazio.
    pub fn maximo(&self) -> f64 {
        self.valores.iter().copied().fold(0.0, f64::max)
    }
}

impl Default for HistoricoSimples {
    /// Capacidade padrao de 60 amostras.
    fn default() -> Self {
        Self::new(60)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Historico circular descarta o valor mais antigo ao encher.
    #[test]
    fn circular_descarta_mais_antigo() {
        let mut historico = HistoricoSimples::new(4);
        for valor in [1.0, 2.0, 3.0, 4.0, 5.0] {
            historico.adicionar(valor);
        }
        assert_eq!(historico.ultimo(), 5.0);
        assert_eq!(historico.quantidade(), 4);
        assert_eq!(historico.para_vetor(), vec![2.0, 3.0, 4.0, 5.0]);
    }

    // Historico vazio devolve zero em ultimo, media e maximo.
    #[test]
    fn vazio_retorna_zero() {
        let historico = HistoricoSimples::new(60);
        assert_eq!(historico.ultimo(), 0.0);
        assert_eq!(historico.media(), 0.0);
        assert_eq!(historico.maximo(), 0.0);
    }
}
