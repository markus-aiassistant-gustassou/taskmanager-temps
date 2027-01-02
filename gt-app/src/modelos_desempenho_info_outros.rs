//! Informacoes de disco, rede e GPU para a pagina Desempenho.

use gt_core::desempenho::{
    temperatura_gpu_exibida, AdaptadorRedeLeitura, DesempenhoLeitura, DiscoLeitura,
};
use gt_core::formatacao;
use gt_core::idioma::{self, telas, Idioma};
use gt_core::sensores::{InfoSistema, SensoresLeitura};

use crate::modelos_comum::linha;
use crate::modelos_desempenho_info::{
    linha_info, ou_traco, textos_rede, traco, InformacoesRecurso,
};
use crate::textos;

/// Informacoes de um disco fisico, com titulo, atividade e capacidade.
pub(crate) fn informacoes_disco(
    idioma: Idioma,
    disco: &DiscoLeitura,
) -> InformacoesRecurso {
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
    let mut dados = InformacoesRecurso::nova(titulo, 2);
    let tipo = textos::tipo_disco(idioma, &disco.tipo);
    dados.subtitulo = if disco.modelo.trim().is_empty() {
        tipo
    } else {
        format!("{} · {tipo}", disco.modelo.trim())
    };
    let resposta = formatacao::decimal(disco.tempo_resposta_ms, 2, idioma);
    let temperatura = if disco.tem_temperatura {
        formatacao::temperatura_c(disco.temperatura_c)
    } else {
        traco()
    };
    dados.estatisticas = vec![
        linha_info(
            idioma,
            telas::DESEMPENHO_ATIVIDADE,
            formatacao::percentual_total(disco.atividade_percentual),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_TEMPO_RESPOSTA,
            format!("{resposta} ms"),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_LEITURA,
            formatacao::velocidade_mb_s(disco.leitura_bytes_por_segundo, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_ESCRITA,
            formatacao::velocidade_mb_s(disco.escrita_bytes_por_segundo, idioma),
        ),
        linha_info(idioma, telas::DESEMPENHO_TEMPERATURA, temperatura),
    ];
    dados.detalhes = vec![
        linha_info(
            idioma,
            telas::DESEMPENHO_CAPACIDADE,
            formatacao::tamanho_bytes(disco.capacidade_bytes, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_INTERFACE,
            ou_traco(&disco.interface),
        ),
    ];
    dados
}

/// Informacoes de um adaptador de rede.
pub(crate) fn informacoes_rede(
    idioma: Idioma,
    rede: &AdaptadorRedeLeitura,
) -> InformacoesRecurso {
    let (titulo, subtitulo) = textos_rede(rede, idioma);
    let mut dados = InformacoesRecurso::nova(titulo, 3);
    dados.subtitulo = subtitulo;
    let total = rede.envio_bytes_por_segundo + rede.recebimento_bytes_por_segundo;
    dados.estatisticas = vec![
        linha_info(
            idioma,
            telas::DESEMPENHO_ENVIO,
            formatacao::velocidade_mbps(rede.envio_bytes_por_segundo, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_RECEPCAO,
            formatacao::velocidade_mbps(rede.recebimento_bytes_por_segundo, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_TOTAL,
            formatacao::velocidade_mbps(total, idioma),
        ),
    ];
    let descricao = rede.descricao.trim();
    if !descricao.is_empty() && descricao != dados.titulo && descricao != dados.subtitulo {
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_ADAPTADOR,
            descricao.to_string(),
        ));
    }
    dados
}

/// Informacoes da GPU: uso, memoria, temperatura, potencia e driver.
pub(crate) fn informacoes_gpu(
    idioma: Idioma,
    d: &DesempenhoLeitura,
    info: Option<&InfoSistema>,
    sensores: Option<&SensoresLeitura>,
) -> InformacoesRecurso {
    let mut dados = InformacoesRecurso::nova("GPU", 5);
    let nome = if !d.gpu_nome.trim().is_empty() {
        d.gpu_nome.clone()
    } else {
        info.map(|i| i.nome_gpu.clone()).unwrap_or_default()
    };
    dados.subtitulo = nome;
    let usada = formatacao::tamanho_bytes(d.gpu_dedicada_bytes, idioma);
    let total = formatacao::tamanho_bytes(d.gpu_dedicada_total_bytes, idioma);
    let dedicada = if d.gpu_dedicada_total_bytes > 0 {
        idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&usada, &total])
    } else {
        usada
    };
    let temperatura = temperatura_gpu_exibida(sensores, Some(d))
        .map(formatacao::temperatura_c)
        .unwrap_or_else(traco);
    dados.estatisticas = vec![
        linha_info(
            idioma,
            telas::DESEMPENHO_UTILIZACAO,
            formatacao::percentual_total(d.gpu_percentual),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_MEMORIA_DEDICADA,
            dedicada,
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_MEMORIA_COMPARTILHADA,
            formatacao::tamanho_bytes(d.gpu_compartilhada_bytes, idioma),
        ),
        linha_info(idioma, telas::DESEMPENHO_TEMPERATURA, temperatura),
    ];
    if let Some(potencia) = sensores.and_then(|s| s.potencia_gpu_w).or(d.gpu_potencia_w) {
        let valor = formatacao::decimal(potencia, 1, idioma);
        dados.estatisticas.push(linha_info(
            idioma,
            telas::DESEMPENHO_POTENCIA,
            format!("{valor} W"),
        ));
    }
    if let Some(clock) = sensores.and_then(|s| s.clock_gpu_mhz) {
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_CLOCK,
            format!("{} MHz", formatacao::decimal(clock, 0, idioma)),
        ));
    }
    if let Some(info) = info {
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_DRIVER,
            ou_traco(&info.gpu_driver_versao),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_DATA_DRIVER,
            ou_traco(&info.gpu_driver_data),
        ));
        dados.detalhes.push(linha(
            "DirectX",
            ou_traco(&info.gpu_directx),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_LOCAL_FISICO,
            ou_traco(&info.gpu_local_fisico),
        ));
    }
    dados
}

#[cfg(test)]
mod test {
    use super::*;

    // Nome do disco, tipo e capacidade aparecem no painel do disco.
    #[test]
    fn disco_tem_titulo_com_numero_e_letra() {
        let disco = DiscoLeitura {
            indice: 0,
            letra: "C:".to_string(),
            modelo: "SSD Teste".to_string(),
            tipo: "SSD (NVMe)".to_string(),
            capacidade_bytes: 1_073_741_824,
            ..Default::default()
        };
        let dados = informacoes_disco(Idioma::Portugues, &disco);
        assert_eq!(dados.titulo, "Disco 0 (C:)");
        assert_eq!(dados.cor, 2);
        assert!(dados.subtitulo.contains("SSD Teste"));
        assert!(dados
            .detalhes
            .iter()
            .any(|linha| linha.rotulo.to_string() == "Capacidade"));
    }

    // O rotulo DirectX e um nome fixo, nunca uma chave sem traducao.
    #[test]
    fn gpu_mostra_directx_no_lugar_de_interrogacao() {
        let leitura = DesempenhoLeitura {
            gpu_dedicada_bytes: 583 * 1_048_576,
            gpu_dedicada_total_bytes: 12 * 1_073_741_824,
            ..Default::default()
        };
        let info = InfoSistema::default();
        let dados = informacoes_gpu(Idioma::Portugues, &leitura, Some(&info), None);
        assert!(dados
            .detalhes
            .iter()
            .any(|linha| linha.rotulo.to_string() == "DirectX"));
        assert!(dados
            .detalhes
            .iter()
            .all(|linha| linha.rotulo.to_string() != "?"));
        assert!(dados
            .estatisticas
            .iter()
            .any(|linha| linha.valor.to_string().contains("de 12,0 GB")));
    }
}
