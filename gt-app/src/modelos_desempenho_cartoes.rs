//! Cartoes laterais e selecao de recursos da pagina Desempenho.

use gt_core::desempenho::{memoria_usada_bytes, percentual_memoria, DesempenhoLeitura};
use gt_core::formatacao;
use gt_core::grafico::{
    caminho_area_serie, caminho_serie, limite_escala_frequencia, maior_valor, serie_tem_linha,
    AmostraFrequencia, JANELA_GRAFICO_SEGUNDOS,
};
use gt_core::idioma::{self, base, telas};

use crate::estado::EstadoApp;
use crate::modelos_comum::texto;
use crate::modelos_desempenho_info::textos_rede;
use crate::textos;
use crate::CartaoDesempenho;

/// Chave do cartao de CPU.
pub(crate) const RECURSO_CPU: &str = "cpu";
/// Chave do cartao de memoria.
pub(crate) const RECURSO_MEMORIA: &str = "memoria";
/// Chave do cartao de GPU.
pub(crate) const RECURSO_GPU: &str = "gpu";

/// Chave de uma rede na selecao da pagina.
pub(crate) fn chave_rede(nome: &str) -> String {
    format!("rede:{nome}")
}

/// Chaves dos recursos na ordem dos cartoes laterais.
pub(crate) fn chaves_dos_recursos(d: &DesempenhoLeitura) -> Vec<String> {
    let mut chaves = vec![RECURSO_CPU.to_string(), RECURSO_MEMORIA.to_string()];
    chaves.extend(d.discos.iter().map(|disco| disco.chave.clone()));
    chaves.extend(d.redes.iter().map(|rede| chave_rede(&rede.nome)));
    chaves.push(RECURSO_GPU.to_string());
    chaves
}

/// Mantem uma selecao valida; se o recurso sumiu, volta para CPU.
pub(crate) fn ajustar_selecao(est: &mut EstadoApp) -> String {
    let atual = est.paginas.recurso_selecionado.clone();
    let chaves = match est.paginas.des_ultima.as_ref() {
        Some(d) => chaves_dos_recursos(d),
        None => {
            est.paginas.recurso_selecionado = RECURSO_CPU.to_string();
            return RECURSO_CPU.to_string();
        }
    };

    // Captura diagnostica: escolhe o recurso pela posicao na lista.
    if std::env::var_os("GT_CAPTURA").is_some() {
        if let Some(chave) = std::env::var("GT_DESEMPENHO_RECURSO")
            .ok()
            .and_then(|valor| valor.trim().parse::<usize>().ok())
            .and_then(|indice| chaves.get(indice).cloned())
        {
            est.paginas.recurso_selecionado = chave.clone();
            return chave;
        }
    }

    let escolhido = escolher_valida(&chaves, &atual);
    est.paginas.recurso_selecionado = escolhido.clone();
    escolhido
}

/// Escolhe o recurso pedido quando ele existe; senao volta para CPU.
pub(crate) fn escolher_valida(chaves: &[String], atual: &str) -> String {
    if chaves.iter().any(|chave| chave == atual) {
        atual.to_string()
    } else {
        RECURSO_CPU.to_string()
    }
}

/// Proximo ou anterior recurso da lista, dando a volta nas pontas.
pub(crate) fn proximo_recurso(chaves: &[String], atual: &str, descer: bool) -> Option<String> {
    if chaves.is_empty() {
        return None;
    }
    let indice = chaves.iter().position(|chave| chave == atual).unwrap_or(0);
    let proximo = if descer {
        (indice + 1) % chaves.len()
    } else {
        (indice + chaves.len() - 1) % chaves.len()
    };
    Some(chaves[proximo].clone())
}

/// Monta um cartao lateral a partir da serie e do valor atual.
fn montar_cartao(
    est: &EstadoApp,
    id: &str,
    titulo: String,
    valor: String,
    detalhe: String,
    cor: i32,
    serie: Option<&[AmostraFrequencia]>,
    maximo: f64,
    selecionado: bool,
) -> CartaoDesempenho {
    let agora = est.paginas.historico.agora();
    let intervalo = est.config.intervalo_ms() as f64 / 1000.0;
    let maximo = if maximo.is_finite() && maximo > 0.0 {
        maximo
    } else {
        1.0
    };
    let (grafico, area) = match serie {
        Some(serie)
            if serie_tem_linha(serie, agora, JANELA_GRAFICO_SEGUNDOS, intervalo) =>
        {
            (
                caminho_serie(serie, agora, JANELA_GRAFICO_SEGUNDOS, intervalo, maximo),
                caminho_area_serie(
                    serie,
                    agora,
                    JANELA_GRAFICO_SEGUNDOS,
                    intervalo,
                    maximo,
                ),
            )
        }
        _ => (String::new(), String::new()),
    };
    CartaoDesempenho {
        id: texto(id),
        titulo: texto(titulo),
        valor: texto(valor),
        detalhe: texto(detalhe),
        cor,
        grafico: texto(grafico),
        area: texto(area),
        selecionado,
    }
}

/// Monta a lista lateral na ordem CPU, memoria, discos, redes e GPU.
pub(crate) fn montar_cartoes(est: &EstadoApp, selecionado: &str) -> Vec<CartaoDesempenho> {
    let Some(d) = est.paginas.des_ultima.as_ref() else {
        return Vec::new();
    };
    let idioma = est.idioma;
    let historico = &est.paginas.historico;
    let agora = historico.agora();
    let mut cartoes = Vec::new();

    let cpu_chave = if d.processos == 1 {
        telas::DESEMPENHO_CARTAO_CPU_UM
    } else {
        telas::DESEMPENHO_CARTAO_CPU_VARIOS
    };
    let velocidade = formatacao::decimal(d.cpu_velocidade_ghz, 2, idioma);
    let quantidade = d.processos.to_string();
    let cpu_detalhe = idioma::formatar(idioma, cpu_chave, &[&velocidade, &quantidade]);
    cartoes.push(montar_cartao(
        est,
        RECURSO_CPU,
        "CPU".to_string(),
        formatacao::percentual_total(d.cpu_percentual),
        cpu_detalhe,
        0,
        Some(historico.cpu.as_slice()),
        100.0,
        selecionado == RECURSO_CPU,
    ));

    let memoria_usada = formatacao::tamanho_bytes(memoria_usada_bytes(d), idioma);
    let memoria_total = formatacao::tamanho_bytes(d.memoria_total_bytes, idioma);
    let memoria_detalhe =
        idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&memoria_usada, &memoria_total]);
    cartoes.push(montar_cartao(
        est,
        RECURSO_MEMORIA,
        idioma::texto(idioma, base::COLUNA_MEMORIA).to_string(),
        formatacao::percentual_total(percentual_memoria(d)),
        memoria_detalhe,
        1,
        Some(historico.memoria_percentual.as_slice()),
        100.0,
        selecionado == RECURSO_MEMORIA,
    ));

    for disco in &d.discos {
        let indice = disco.indice.to_string();
        let titulo = if disco.letra.trim().is_empty() {
            idioma::formatar(idioma, telas::DESEMPENHO_DISCO_SEM_LETRA, &[&indice])
        } else {
            idioma::formatar(
                idioma,
                telas::DESEMPENHO_DISCO_TITULO,
                &[&indice, disco.letra.trim()],
            )
        };
        let tipo = textos::tipo_disco(idioma, &disco.tipo);
        let taxa = formatacao::velocidade_mb_s(
            disco.leitura_bytes_por_segundo + disco.escrita_bytes_por_segundo,
            idioma,
        );
        let detalhe = format!("{taxa} · {tipo}");
        let serie = historico
            .discos
            .get(&disco.chave)
            .map(|historico| historico.atividade.as_slice());
        cartoes.push(montar_cartao(
            est,
            &disco.chave,
            titulo,
            formatacao::percentual_total(disco.atividade_percentual),
            detalhe,
            2,
            serie,
            100.0,
            selecionado == disco.chave,
        ));
    }

    for rede in &d.redes {
        let (titulo, _) = textos_rede(rede, idioma);
        let envio = formatacao::velocidade_mbps(rede.envio_bytes_por_segundo, idioma);
        let recepcao = formatacao::velocidade_mbps(rede.recebimento_bytes_por_segundo, idioma);
        let detalhe =
            idioma::formatar(idioma, telas::DESEMPENHO_CARTAO_REDE_DETALHE, &[&envio, &recepcao]);
        let total = formatacao::velocidade_mbps(
            rede.envio_bytes_por_segundo + rede.recebimento_bytes_por_segundo,
            idioma,
        );
        let chave = chave_rede(&rede.nome);
        let serie = historico.redes.get(&rede.nome).map(|historico| historico.total.as_slice());
        let pico = serie
            .map(|serie| maior_valor(serie, agora, JANELA_GRAFICO_SEGUNDOS))
            .unwrap_or(0.0);
        let maximo = limite_escala_frequencia(pico, 125_000.0, 125_000.0);
        cartoes.push(montar_cartao(
            est,
            &chave,
            titulo,
            total,
            detalhe,
            3,
            serie,
            maximo,
            selecionado == chave,
        ));
    }

    let gpu_detalhe = if d.gpu_nome.trim().is_empty() {
        "—".to_string()
    } else {
        d.gpu_nome.clone()
    };
    cartoes.push(montar_cartao(
        est,
        RECURSO_GPU,
        "GPU".to_string(),
        formatacao::percentual_total(d.gpu_percentual),
        gpu_detalhe,
        5,
        Some(historico.gpu.as_slice()),
        100.0,
        selecionado == RECURSO_GPU,
    ));

    cartoes
}

#[cfg(test)]
mod test {
    use super::*;

    // Recurso que continua existindo permanece; o que sumiu volta para CPU.
    #[test]
    fn selecao_valida_mantem_recurso_ou_volta_para_cpu() {
        let chaves = vec![
            RECURSO_CPU.to_string(),
            RECURSO_MEMORIA.to_string(),
            "disco:0".to_string(),
            "rede:Rede A".to_string(),
            RECURSO_GPU.to_string(),
        ];
        assert_eq!(escolher_valida(&chaves, "disco:0"), "disco:0");
        assert_eq!(escolher_valida(&chaves, "rede:Rede A"), "rede:Rede A");
        assert_eq!(escolher_valida(&chaves, RECURSO_GPU), RECURSO_GPU);
        assert_eq!(escolher_valida(&chaves, "disco:9"), RECURSO_CPU);
        assert_eq!(escolher_valida(&[], RECURSO_MEMORIA), RECURSO_CPU);
    }

    // As setas trocam de recurso e dao a volta no inicio e no fim da lista.
    #[test]
    fn setas_percorrem_os_recursos_em_ciclo() {
        let chaves = vec![
            RECURSO_CPU.to_string(),
            RECURSO_MEMORIA.to_string(),
            RECURSO_GPU.to_string(),
        ];
        assert_eq!(
            proximo_recurso(&chaves, RECURSO_CPU, true),
            Some(RECURSO_MEMORIA.to_string())
        );
        assert_eq!(
            proximo_recurso(&chaves, RECURSO_GPU, true),
            Some(RECURSO_CPU.to_string())
        );
        assert_eq!(
            proximo_recurso(&chaves, RECURSO_CPU, false),
            Some(RECURSO_GPU.to_string())
        );
        assert_eq!(proximo_recurso(&[], RECURSO_CPU, true), None);
    }
}
