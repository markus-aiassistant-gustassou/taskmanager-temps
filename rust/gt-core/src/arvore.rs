//! Hierarquia pai e filho montada a partir de uma amostra de processos.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::processo::ProcessoLeitura;

/// Uma linha visivel da arvore de processos.
#[derive(Debug, Clone, PartialEq)]
pub struct NoArvore {
    /// Processo da linha.
    pub processo: ProcessoLeitura,
    /// Nivel na arvore, zero para raizes.
    pub nivel: usize,
    /// Verdadeiro quando o processo tem filhos visiveis na amostra.
    pub tem_filhos: bool,
    /// Verdadeiro quando os filhos estao expandidos.
    pub expandido: bool,
}

/// Valor de ordenacao de uma coluna, em texto ou numero.
#[derive(Debug, Clone, PartialEq)]
pub enum ValorOrdenacao {
    /// Coluna de texto, comparada sem distincao de maiusculas.
    Texto(String),
    /// Coluna numerica.
    Numero(f64),
}

impl ValorOrdenacao {
    /// Compara dois valores da mesma coluna.
    fn comparar(&self, outra: &Self) -> Ordering {
        match (self, outra) {
            (ValorOrdenacao::Texto(a), ValorOrdenacao::Texto(b)) => {
                a.to_lowercase().cmp(&b.to_lowercase())
            }
            (ValorOrdenacao::Numero(a), ValorOrdenacao::Numero(b)) => a.total_cmp(b),
            (ValorOrdenacao::Texto(a), ValorOrdenacao::Numero(b)) => {
                a.to_lowercase().cmp(&b.to_string())
            }
            (ValorOrdenacao::Numero(a), ValorOrdenacao::Texto(b)) => {
                a.to_string().cmp(&b.to_lowercase())
            }
        }
    }
}

/// O pai so e aceito se existir na amostra e nao tiver comecado depois do
/// filho, o que evita ligar processos a um PID reutilizado.
pub fn pai_valido(filho: &ProcessoLeitura, pai: &ProcessoLeitura) -> bool {
    pai.pid == filho.parent_pid
        && pai.pid != filho.pid
        && (pai.inicio_ticks == 0 || filho.inicio_ticks == 0 || pai.inicio_ticks <= filho.inicio_ticks)
}

/// Achat os processos na ordem da arvore, aplicando o filtro quando houver.
pub fn achatar<K, F>(
    todos: &[ProcessoLeitura],
    expandidos: &HashSet<u32>,
    chave: K,
    decrescente: bool,
    filtro: Option<F>,
) -> Vec<NoArvore>
where
    K: Fn(&ProcessoLeitura) -> ValorOrdenacao,
    F: Fn(&ProcessoLeitura) -> bool,
{
    let mut por_pid: HashMap<u32, usize> = HashMap::new();
    let mut ordem: Vec<usize> = Vec::new();
    for (indice, item) in todos.iter().enumerate() {
        if !por_pid.contains_key(&item.pid) {
            por_pid.insert(item.pid, indice);
            ordem.push(indice);
        }
    }

    let pai_real = |item: &ProcessoLeitura| -> Option<usize> {
        let pai_pid = item.parent_pid;
        if pai_pid == 0 || pai_pid == item.pid {
            return None;
        }
        let indice = *por_pid.get(&pai_pid)?;
        if pai_valido(item, &todos[indice]) {
            Some(indice)
        } else {
            None
        }
    };

    let mut expandidos_efetivos: HashSet<u32> = expandidos.clone();
    let mut visiveis: HashSet<u32> = HashSet::new();
    match &filtro {
        None => {
            for indice in &ordem {
                visiveis.insert(todos[*indice].pid);
            }
        }
        Some(filtro) => {
            for indice in &ordem {
                let item = &todos[*indice];
                if !filtro(item) {
                    continue;
                }
                visiveis.insert(item.pid);
                let mut guarda: HashSet<u32> = HashSet::new();
                guarda.insert(item.pid);
                let mut ancestral = pai_real(item);
                while let Some(indice_ancestral) = ancestral {
                    let ancestral_item = &todos[indice_ancestral];
                    if !guarda.insert(ancestral_item.pid) {
                        break;
                    }
                    visiveis.insert(ancestral_item.pid);
                    expandidos_efetivos.insert(ancestral_item.pid);
                    ancestral = pai_real(ancestral_item);
                }
            }
        }
    }

    let mut filhos_por_pai: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut raizes: Vec<usize> = Vec::new();
    for indice in &ordem {
        let item = &todos[*indice];
        if !visiveis.contains(&item.pid) {
            continue;
        }
        match pai_real(item) {
            Some(indice_pai) if visiveis.contains(&todos[indice_pai].pid) => {
                filhos_por_pai.entry(todos[indice_pai].pid).or_default().push(*indice);
            }
            _ => raizes.push(*indice),
        }
    }

    let ordenar = |lista: &mut Vec<usize>| {
        lista.sort_by(|&a, &b| {
            let comparacao = chave(&todos[a]).comparar(&chave(&todos[b]));
            if decrescente {
                comparacao.reverse()
            } else {
                comparacao
            }
        });
    };
    ordenar(&mut raizes);
    for lista in filhos_por_pai.values_mut() {
        ordenar(lista);
    }

    let mut resultado: Vec<NoArvore> = Vec::new();
    let mut caminho: HashSet<u32> = HashSet::new();
    for raiz in &raizes {
        adicionar(
            *raiz,
            0,
            todos,
            &filhos_por_pai,
            &expandidos_efetivos,
            &chave,
            &mut resultado,
            &mut caminho,
        );
    }
    resultado
}

/// Acrescenta um no e, quando expandido, os seus filhos em profundidade.
fn adicionar<K>(
    indice: usize,
    nivel: usize,
    todos: &[ProcessoLeitura],
    filhos_por_pai: &HashMap<u32, Vec<usize>>,
    expandidos: &HashSet<u32>,
    chave: &K,
    resultado: &mut Vec<NoArvore>,
    caminho: &mut HashSet<u32>,
) where
    K: Fn(&ProcessoLeitura) -> ValorOrdenacao,
{
    let item = &todos[indice];
    let filhos = filhos_por_pai.get(&item.pid);
    let tem_filhos = filhos.is_some_and(|lista| !lista.is_empty());
    resultado.push(NoArvore {
        processo: item.clone(),
        nivel,
        tem_filhos,
        expandido: expandidos.contains(&item.pid),
    });
    let _ = chave;
    if !tem_filhos || !expandidos.contains(&item.pid) {
        return;
    }
    caminho.insert(item.pid);
    if let Some(lista) = filhos {
        for filho in lista {
            if !caminho.contains(&todos[*filho].pid) {
                adicionar(
                    *filho,
                    nivel + 1,
                    todos,
                    filhos_por_pai,
                    expandidos,
                    chave,
                    resultado,
                    caminho,
                );
            }
        }
    }
    caminho.remove(&item.pid);
}

#[cfg(test)]
mod test {
    use super::*;

    // Monta um processo de teste com pai e instante de inicio conhecidos.
    fn fazer(pid: u32, pai: u32, inicio: i64, nome: &str) -> ProcessoLeitura {
        ProcessoLeitura {
            pid,
            parent_pid: pai,
            inicio_ticks: inicio,
            nome_amigavel: nome.to_string(),
            nome_executavel: format!("{nome}.exe"),
            caminho: format!(r"C:\Apps\{nome}.exe"),
            usuario: "Pessoa Teste".to_string(),
            grupo: format!("Grupo {nome}"),
            ..Default::default()
        }
    }

    // Amostra dos casos de teste da arvore C#: ciclo, orfao e pai tardio.
    fn amostra() -> Vec<ProcessoLeitura> {
        vec![
            fazer(1, 0, 100, "Alpha"),
            fazer(2, 1, 110, "Beta"),
            fazer(3, 1, 120, "Gama"),
            fazer(4, 2, 130, "Delta"),
            fazer(5, 999, 140, "Orfao"),
            fazer(6, 7, 150, "Seis"),
            fazer(7, 6, 160, "Sete"),
            fazer(8, 1, 50, "CedoDemais"),
        ]
    }

    // Chave numerica por PID para as comparacoes da arvore.
    fn por_pid(item: &ProcessoLeitura) -> ValorOrdenacao {
        ValorOrdenacao::Numero(item.pid as f64)
    }

    // A arvore achata na ordem esperada, com niveis e filhos marcados.
    #[test]
    fn achata_ordem_niveis_e_filhos() {
        let todos = amostra();
        let expandidos: HashSet<u32> = [1, 2, 6].into_iter().collect();
        let achatada = achatar(&todos, &expandidos, por_pid, false, None::<fn(&ProcessoLeitura) -> bool>);
        let ordem: Vec<u32> = achatada.iter().map(|no| no.processo.pid).collect();
        assert_eq!(ordem, vec![1, 2, 4, 3, 5, 6, 7, 8]);
        let niveis: Vec<usize> = achatada.iter().map(|no| no.nivel).collect();
        assert_eq!(niveis, vec![0, 1, 2, 1, 0, 0, 1, 0]);
        let no1 = achatada.iter().find(|no| no.processo.pid == 1).unwrap();
        let no2 = achatada.iter().find(|no| no.processo.pid == 2).unwrap();
        let no4 = achatada.iter().find(|no| no.processo.pid == 4).unwrap();
        assert!(no1.tem_filhos && no2.tem_filhos && !no4.tem_filhos);
    }

    // Arvore recolhida mostra somente as raizes.
    #[test]
    fn recolhida_mostra_so_raizes() {
        let todos = amostra();
        let achatada = achatar(
            &todos,
            &HashSet::new(),
            por_pid,
            false,
            None::<fn(&ProcessoLeitura) -> bool>,
        );
        let ordem: Vec<u32> = achatada.iter().map(|no| no.processo.pid).collect();
        assert_eq!(ordem, vec![1, 5, 6, 8]);
    }

    // Filtro mantem os ancestrais do processo encontrado.
    #[test]
    fn filtro_mantem_ancestrais() {
        let todos = amostra();
        let achatada = achatar(
            &todos,
            &HashSet::new(),
            por_pid,
            false,
            Some(|item: &ProcessoLeitura| item.pid == 4),
        );
        let ordem: Vec<u32> = achatada.iter().map(|no| no.processo.pid).collect();
        assert_eq!(ordem, vec![1, 2, 4]);
    }
}
