//! Ajuste minimo de lista: remove, insere e move apenas o necessario.

/// Ajusta `destino` ao conteudo de `alvo` e devolve `true` quando algo mudou.
pub fn aplicar<T>(destino: &mut Vec<T>, alvo: &[T]) -> bool
where
    T: Clone + PartialEq,
{
    if destino.len() == alvo.len() && destino.iter().zip(alvo.iter()).all(|(a, b)| a == b) {
        return false;
    }

    let mut i = destino.len();
    while i > 0 {
        i -= 1;
        if !alvo.contains(&destino[i]) {
            destino.remove(i);
        }
    }

    for (indice, esperado) in alvo.iter().enumerate() {
        if indice < destino.len() && &destino[indice] == esperado {
            continue;
        }
        let existente = (indice + 1..destino.len()).find(|&j| &destino[j] == esperado);
        match existente {
            Some(j) => {
                let item = destino.remove(j);
                destino.insert(indice, item);
            }
            None => destino.insert(indice, esperado.clone()),
        }
    }

    while destino.len() > alvo.len() {
        destino.pop();
    }
    true
}

#[cfg(test)]
mod test {
    use super::aplicar;

    // O ajuste move, insere e remove mantendo os itens ja presentes.
    #[test]
    fn move_insere_e_remove() {
        let mut destino = vec![1, 2, 3];
        assert!(aplicar(&mut destino, &[3, 1, 4]));
        assert_eq!(destino, vec![3, 1, 4]);
    }

    // Lista igual nao muda, e alvo vazio esvazia o destino.
    #[test]
    fn igual_nao_muda_e_vazio_esvazia() {
        let mut destino = vec![3, 1, 4];
        assert!(!aplicar(&mut destino, &[3, 1, 4]));
        assert!(aplicar(&mut destino, &[]));
        assert!(destino.is_empty());
    }
}
