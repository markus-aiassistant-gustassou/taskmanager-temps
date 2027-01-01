//! Larguras personalizadas das colunas das listas.

use std::cell::RefCell;
use std::rc::Rc;

use gt_core::configuracao::Configuracao;
use slint::SharedString;

use crate::callbacks_atualizacao::salvar_config;
use crate::estado::EstadoApp;
use crate::Dados;

/// Menor largura de coluna aceita na configuracao.
pub(crate) const LARGURA_COLUNA_MINIMA: i32 = 40;
/// Maior largura de coluna aceita na configuracao.
pub(crate) const LARGURA_COLUNA_MAXIMA: i32 = 2000;

/// Chave da largura de uma coluna no mapa de configuracao.
pub(crate) fn chave_coluna(pagina: &str, coluna: &str) -> String {
    format!("{pagina}.{coluna}")
}

/// Atualiza a largura personalizada de uma coluna e diz se a configuracao mudou.
pub(crate) fn registrar_largura(
    config: &mut Configuracao,
    pagina: &str,
    coluna: &str,
    largura: f32,
) -> bool {
    if !largura.is_finite() {
        return false;
    }
    let chave = chave_coluna(pagina, coluna);
    let valor = largura.round() as i32;
    if valor <= 0 {
        return config.larguras_colunas.remove(&chave).is_some();
    }
    let limitado = valor.clamp(LARGURA_COLUNA_MINIMA, LARGURA_COLUNA_MAXIMA);
    let anterior = config.larguras_colunas.insert(chave, limitado);
    anterior != Some(limitado)
}

/// Copia as larguras guardadas para o modelo da interface.
pub(crate) fn aplicar_larguras(dados: &Dados, config: &Configuracao) {
    for (chave, largura) in &config.larguras_colunas {
        if *largura <= 0 {
            continue;
        }
        let valor = (*largura).clamp(LARGURA_COLUNA_MINIMA, LARGURA_COLUNA_MAXIMA) as f32;
        match chave.as_str() {
            "processos.nome" => dados.set_largura_processos_nome(valor),
            "processos.status" => dados.set_largura_processos_status(valor),
            "processos.cpu" => dados.set_largura_processos_cpu(valor),
            "processos.memoria" => dados.set_largura_processos_memoria(valor),
            "processos.gpu_memoria" => dados.set_largura_processos_gpu_memoria(valor),
            "processos.gpu_motor" => dados.set_largura_processos_gpu_motor(valor),
            "processos.disco" => dados.set_largura_processos_disco(valor),
            "processos.rede" => dados.set_largura_processos_rede(valor),
            _ => {}
        }
    }
}

/// Liga o callback de redimensionamento das colunas.
pub(crate) fn registrar(dados: &Dados, estado: &Rc<RefCell<EstadoApp>>) {
    let estado_cb = Rc::clone(estado);
    dados.on_largura_coluna_mudou(
        move |pagina: SharedString, coluna: SharedString, largura: f32| {
            let mut est = estado_cb.borrow_mut();
            if registrar_largura(&mut est.config, pagina.as_str(), coluna.as_str(), largura) {
                salvar_config(&mut est);
            }
        },
    );
}

#[cfg(test)]
#[path = "colunas_testes.rs"]
mod testes;
