//! Perfis nomeados do conjunto cru de módulos, no espírito do Android.
//!
//! Salvar grava o mapa cru atual sob um nome. Aplicar grava só as chaves
//! presentes no retrato do perfil; chave ausente não apaga o estado atual.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Máximo de perfis de módulos salvos pelo usuário.
pub const MAXIMO_PERFIS: usize = 20;

/// Um perfil salvo: nome de exibição mais o mapa cru de módulos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerfilModulos {
    /// Nome do perfil, de 1 a 30 caracteres.
    #[serde(rename = "Nome")]
    pub nome: String,
    /// Mapa cru retratado no salvamento.
    #[serde(rename = "Modulos")]
    pub modulos: BTreeMap<String, bool>,
}

/// Motivo de o salvamento de um perfil ser recusado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPerfilModulos {
    /// Nome vazio ou com mais de 30 caracteres.
    NomeInvalido,
    /// Já existe perfil com esse nome.
    NomeRepetido,
    /// Limite de perfis atingido.
    LimiteExcedido,
    /// Conjunto idêntico a um perfil já salvo.
    ConjuntoIdentico,
}

/// Valida e acrescenta um perfil com o retrato atual.
pub fn salvar_perfil(
    lista: &[PerfilModulos],
    nome: &str,
    atual: &BTreeMap<String, bool>,
) -> Result<Vec<PerfilModulos>, ErroPerfilModulos> {
    let nome = nome.trim();
    let total = nome.chars().count();
    if total == 0 || total > 30 {
        return Err(ErroPerfilModulos::NomeInvalido);
    }
    if lista.len() >= MAXIMO_PERFIS {
        return Err(ErroPerfilModulos::LimiteExcedido);
    }
    let minusculo = nome.to_lowercase();
    if lista.iter().any(|p| p.nome.trim().to_lowercase() == minusculo) {
        return Err(ErroPerfilModulos::NomeRepetido);
    }
    if lista.iter().any(|p| p.modulos == *atual) {
        return Err(ErroPerfilModulos::ConjuntoIdentico);
    }
    let mut nova = lista.to_vec();
    nova.push(PerfilModulos {
        nome: nome.to_string(),
        modulos: atual.clone(),
    });
    Ok(nova)
}

/// Grava no mapa atual só as chaves presentes no perfil.
pub fn aplicar_perfil(atual: &mut BTreeMap<String, bool>, perfil: &PerfilModulos) {
    for (chave, valor) in &perfil.modulos {
        atual.insert(chave.clone(), *valor);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::configuracao::Configuracao;
    use crate::modulos::ModuloId;

    /// Mapa cru rápido para os casos.
    fn mapa(pares: &[(&str, bool)]) -> BTreeMap<String, bool> {
        pares.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    // Salvar e aplicar devolvem o conjunto, sem apagar chaves ausentes.
    #[test]
    fn salvar_e_aplicar_so_o_presente() {
        let atual = mapa(&[(ModuloId::Bandeja.chave(), false)]);
        let lista = salvar_perfil(&[], "Perfil A", &atual).expect("salva");
        assert_eq!(lista.len(), 1);
        let mut destino = mapa(&[
            (ModuloId::Bandeja.chave(), true),
            (ModuloId::IconesProcessos.chave(), false),
        ]);
        aplicar_perfil(&mut destino, &lista[0]);
        assert_eq!(destino.get(ModuloId::Bandeja.chave()), Some(&false));
        assert_eq!(destino.get(ModuloId::IconesProcessos.chave()), Some(&false));
    }

    // Nome inválido, repetido, limite e conjunto idêntico são recusados.
    #[test]
    fn recusas_de_salvamento() {
        let atual = mapa(&[(ModuloId::Bandeja.chave(), false)]);
        assert_eq!(
            salvar_perfil(&[], "  ", &atual),
            Err(ErroPerfilModulos::NomeInvalido)
        );
        assert_eq!(
            salvar_perfil(&[], &"x".repeat(31), &atual),
            Err(ErroPerfilModulos::NomeInvalido)
        );
        let lista = salvar_perfil(&[], "Perfil A", &atual).expect("salva");
        assert_eq!(
            salvar_perfil(&lista, "perfil a", &mapa(&[])),
            Err(ErroPerfilModulos::NomeRepetido)
        );
        assert_eq!(
            salvar_perfil(&lista, "Outro", &atual),
            Err(ErroPerfilModulos::ConjuntoIdentico)
        );
        let cheia: Vec<PerfilModulos> = (0..MAXIMO_PERFIS)
            .map(|i| PerfilModulos {
                nome: format!("P{i}"),
                modulos: mapa(&[]),
            })
            .collect();
        assert_eq!(
            salvar_perfil(&cheia, "Novo", &mapa(&[("IconesProcessos", true)])),
            Err(ErroPerfilModulos::LimiteExcedido)
        );
    }

    // Restaurar padrões limpa só o mapa de módulos.
    #[test]
    fn restaurar_limpa_so_modulos() {
        let mut config = Configuracao::default();
        config.tema = "Escuro".to_string();
        config.definir_modulo(ModuloId::Bandeja, false);
        config.restaurar_modulos_padrao();
        assert!(config.modulos.is_empty());
        assert_eq!(config.tema, "Escuro");
        assert!(config.modulos_efetivos().ligado(ModuloId::Bandeja));
    }

    // O campo de perfis volta na gravacao com nome e mapa.
    #[test]
    fn perfis_ida_e_volta_no_json() {
        let mut config = Configuracao::default();
        config.definir_modulo(ModuloId::BuscaGlobal, false);
        config.salvar_perfil_modulos("Sem busca").expect("salva perfil");
        let texto = serde_json::to_string(&config).expect("serializa");
        let outra: Configuracao = serde_json::from_str(&texto).expect("relê");
        assert_eq!(outra.perfis_modulos.len(), 1);
        assert_eq!(outra.perfis_modulos[0].nome, "Sem busca");
        assert_eq!(
            outra.perfis_modulos[0].modulos.get(ModuloId::BuscaGlobal.chave()),
            Some(&false)
        );
    }
}
