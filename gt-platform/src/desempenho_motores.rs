//! Agrupamento das instancias de GPU Engine por tipo de motor.

use std::collections::HashMap;

use gt_core::desempenho::MotorGpuLeitura;

/// Extrai o tipo de motor de uma instancia como `pid_1_luid_..._engtype_3D`.
pub(crate) fn tipo_do_motor(instancia: &str) -> Option<&str> {
    let (_, tipo) = instancia.rsplit_once("engtype_")?;
    let tipo = tipo.trim();
    (!tipo.is_empty()).then_some(tipo)
}

/// Chave estavel e nome de exibicao de um tipo de motor.
fn chave_e_nome(tipo: &str) -> (String, String) {
    let minusculo = tipo.trim().to_lowercase();
    match minusculo.as_str() {
        "3d" => ("3d".to_string(), "3D".to_string()),
        "copy" => ("copy".to_string(), "Copy".to_string()),
        "videoencode" | "encode" => ("encode".to_string(), "VideoEncode".to_string()),
        "videodecode" | "decode" => ("decode".to_string(), "VideoDecode".to_string()),
        _ => (minusculo, tipo.trim().to_string()),
    }
}

/// Ordem dos motores: os quatro conhecidos primeiro, depois os demais por nome.
fn ordem(chave: &str) -> (u8, &str) {
    match chave {
        "3d" => (0, chave),
        "copy" => (1, chave),
        "encode" => (2, chave),
        "decode" => (3, chave),
        _ => (4, chave),
    }
}

/// Soma o uso de cada tipo de motor e devolve a lista ordenada.
pub(crate) fn agrupar_motores<I>(itens: I) -> Vec<MotorGpuLeitura>
where
    I: IntoIterator<Item = (String, f64)>,
{
    let mut somas: HashMap<String, (String, f64)> = HashMap::new();
    for (instancia, valor) in itens {
        if !valor.is_finite() || valor < 0.0 {
            continue;
        }
        let Some(tipo) = tipo_do_motor(&instancia) else {
            continue;
        };
        let (chave, nome) = chave_e_nome(tipo);
        let entrada = somas.entry(chave).or_insert_with(|| (nome, 0.0));
        entrada.1 += valor;
    }
    let mut motores: Vec<MotorGpuLeitura> = somas
        .into_iter()
        .map(|(chave, (nome, soma))| MotorGpuLeitura {
            chave,
            nome,
            percentual: soma.clamp(0.0, 100.0),
        })
        .collect();
    motores.sort_by(|a, b| ordem(&a.chave).cmp(&ordem(&b.chave)));
    motores
}

/// Uso total da GPU como o motor mais ocupado, sem somar motores diferentes.
pub(crate) fn uso_total(motores: &[MotorGpuLeitura]) -> f64 {
    motores
        .iter()
        .map(|motor| motor.percentual)
        .filter(|valor| valor.is_finite())
        .fold(0.0, f64::max)
        .clamp(0.0, 100.0)
}

#[cfg(test)]
mod test {
    use super::*;

    /// Instancia sintetica de GPU Engine com o tipo informado.
    fn instancia(pedaco: &str, tipo: &str) -> String {
        format!("pid_{pedaco}_luid_0x00000000_0x00000001_phys_0_eng_0_engtype_{tipo}")
    }

    // O tipo e o trecho depois de engtype_, e instancia sem tipo e ignorada.
    #[test]
    fn extrai_tipo_do_motor() {
        assert_eq!(tipo_do_motor(&instancia("1", "3D")), Some("3D"));
        assert_eq!(tipo_do_motor("pid_1_sem_tipo"), None);
        assert_eq!(tipo_do_motor("pid_1_engtype_"), None);
    }

    // Processos diferentes no mesmo motor somam; motores diferentes nao se somam.
    #[test]
    fn agrupa_e_soma_processos_do_mesmo_motor() {
        let motores = agrupar_motores(vec![
            (instancia("1", "3D"), 20.0),
            (instancia("2", "3D"), 15.0),
            (instancia("3", "Copy"), 5.0),
        ]);
        assert_eq!(motores.len(), 2);
        assert_eq!(motores[0].chave, "3d");
        assert_eq!(motores[0].percentual, 35.0);
        assert_eq!(motores[1].chave, "copy");
        assert_eq!(motores[1].percentual, 5.0);
        assert_eq!(uso_total(&motores), 35.0);
    }

    // O total segue o motor mais ocupado, como no Gerenciador de Tarefas.
    #[test]
    fn total_usa_o_motor_mais_ocupado() {
        let motores = agrupar_motores(vec![
            (instancia("1", "3D"), 40.0),
            (instancia("2", "VideoEncode"), 80.0),
        ]);
        assert_eq!(uso_total(&motores), 80.0);
    }

    // Dois processos podem passar de 100% juntos, mas o motor para em 100%.
    #[test]
    fn motor_e_limitado_a_cem() {
        let motores = agrupar_motores(vec![
            (instancia("1", "3D"), 70.0),
            (instancia("2", "3D"), 60.0),
        ]);
        assert_eq!(motores[0].percentual, 100.0);
    }

    // Aliases conhecidos se juntam e os desconhecidos aparecem com o nome bruto.
    #[test]
    fn junta_aliases_e_ordena_os_desconhecidos() {
        let motores = agrupar_motores(vec![
            (instancia("1", "VideoEncode"), 10.0),
            (instancia("2", "encode"), 5.0),
            (instancia("3", "Cuda"), 7.0),
            (instancia("4", "3D"), 1.0),
        ]);
        let chaves: Vec<&str> = motores.iter().map(|motor| motor.chave.as_str()).collect();
        assert_eq!(chaves, vec!["3d", "encode", "cuda"]);
        let encode = motores.iter().find(|m| m.chave == "encode").unwrap();
        assert_eq!(encode.percentual, 15.0);
        let cuda = motores.iter().find(|m| m.chave == "cuda").unwrap();
        assert_eq!(cuda.nome, "Cuda");
    }

    // Instancia sem tipo e valor invalido nao criam motor.
    #[test]
    fn ignora_instancias_sem_tipo_e_valores_invalidos() {
        let motores = agrupar_motores(vec![
            ("pid_1_sem_tipo".to_string(), 10.0),
            (instancia("2", "3D"), f64::NAN),
            (instancia("3", "Copy"), -5.0),
        ]);
        assert!(motores.is_empty());
        assert_eq!(uso_total(&[]), 0.0);
    }
}
