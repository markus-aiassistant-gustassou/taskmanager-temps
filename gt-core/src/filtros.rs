//! Filtros rapidos sobre a amostra ja lida, sem custo novo de coleta.

use crate::processo::ProcessoLeitura;

/// Filtro de processos sem resposta.
pub const SEM_RESPOSTA: &str = "semresposta";
/// Filtro de processos usando rede.
pub const REDE: &str = "rede";
/// Filtro de processos usando GPU.
pub const GPU: &str = "gpu";
/// Filtro de processos usando disco.
pub const DISCO: &str = "disco";
/// Filtro de processos sem editor identificado.
pub const SEM_EDITOR: &str = "semeditor";

/// Verdadeiro quando o processo passa em todos os filtros ativos.
pub fn passa(item: &ProcessoLeitura, filtros: &[&str]) -> bool {
    if filtros.is_empty() {
        return true;
    }
    for filtro in filtros {
        let ok = match *filtro {
            SEM_RESPOSTA => item.status == "Não respondendo",
            REDE => item.rede_bytes_por_segundo > 0.0,
            GPU => item.gpu_memoria_bytes > 0 || item.gpu_motor_percentual > 0.0,
            DISCO => item.disco_bytes_por_segundo > 0.0,
            SEM_EDITOR => item.editor.trim().is_empty(),
            _ => true,
        };
        if !ok {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::processo::ProcessoLeitura;

    // Monta um processo de teste com os campos usados pelos filtros.
    fn item_teste() -> ProcessoLeitura {
        ProcessoLeitura {
            status: "Não respondendo".to_string(),
            rede_bytes_por_segundo: 100.0,
            gpu_memoria_bytes: 10,
            disco_bytes_por_segundo: 5.0,
            editor: String::new(),
            ..Default::default()
        }
    }

    // Cada filtro rapido aceita o item que tem a caracteristica correspondente.
    #[test]
    fn filtros_rapidos_aceitam() {
        let item = item_teste();
        assert!(passa(&item, &[SEM_RESPOSTA]));
        assert!(passa(&item, &[REDE]));
        assert!(passa(&item, &[GPU]));
        assert!(passa(&item, &[DISCO]));
        assert!(passa(&item, &[SEM_EDITOR]));
    }

    // Filtros combinados rejeitam um item comum, e lista vazia aceita tudo.
    #[test]
    fn filtros_combinados_rejeitam() {
        let item = ProcessoLeitura {
            status: "Em execução".to_string(),
            editor: "Microsoft".to_string(),
            ..Default::default()
        };
        assert!(!passa(&item, &[SEM_RESPOSTA, SEM_EDITOR, REDE]));
        assert!(passa(&item, &[]));
    }
}
