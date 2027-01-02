//! Linhas de estatisticas, detalhes e composicao da pagina Desempenho.

use gt_core::desempenho::{
    composicao_da_leitura, memoria_em_cache_efetiva, memoria_usada_bytes, temperatura_cpu_exibida,
    AdaptadorRedeLeitura, DesempenhoLeitura,
};
use gt_core::formatacao;
use gt_core::idioma::{self, base, telas, Idioma};
use gt_core::sensores::{InfoSistema, SensoresLeitura};

use crate::modelos_comum::{linha, texto};
use crate::textos;
use crate::SegmentoMemoria;

/// Textos e listas que formam o painel do recurso escolhido.
pub(crate) struct InformacoesRecurso {
    pub titulo: String,
    pub subtitulo: String,
    pub cor: i32,
    pub estatisticas: Vec<crate::LinhaInfo>,
    pub detalhes: Vec<crate::LinhaInfo>,
    pub composicao: Vec<SegmentoMemoria>,
}

impl InformacoesRecurso {
    /// Comeca o painel com titulo e cor e listas vazias.
    pub(crate) fn nova(titulo: impl Into<String>, cor: i32) -> Self {
        Self {
            titulo: titulo.into(),
            subtitulo: String::new(),
            cor,
            estatisticas: Vec::new(),
            detalhes: Vec::new(),
            composicao: Vec::new(),
        }
    }
}

/// Cria uma linha com rotulo traduzido e valor formatado.
pub(crate) fn linha_info(idioma: Idioma, chave: &str, valor: impl Into<String>) -> crate::LinhaInfo {
    linha(idioma::texto(idioma, chave), valor)
}

/// Traco usado quando uma leitura opcional nao existe.
pub(crate) fn traco() -> String {
    "—".to_string()
}

/// Texto nao vazio ou traco.
pub(crate) fn ou_traco(valor: &str) -> String {
    if valor.trim().is_empty() {
        traco()
    } else {
        valor.to_string()
    }
}

/// Tempo desde o inicio do sistema, como horas:minutos:segundos.
fn tempo_atividade(inicio_unix: i64) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    if inicio_unix <= 0 {
        return traco();
    }
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let segundos = (agora - inicio_unix).max(0);
    let dias = segundos / 86_400;
    let horas = (segundos % 86_400) / 3_600;
    let minutos = (segundos % 3_600) / 60;
    let resto = segundos % 60;
    if dias > 0 {
        format!("{dias}:{horas:02}:{minutos:02}:{resto:02}")
    } else {
        format!("{horas}:{minutos:02}:{resto:02}")
    }
}

/// Memoria opcional formatada, ou traco quando nao houve leitura.
fn memoria_opcional(valor: Option<i64>, idioma: Idioma) -> String {
    valor
        .map(|bytes| formatacao::tamanho_bytes(bytes, idioma))
        .unwrap_or_else(traco)
}

/// Nome curto e o nome completo de um adaptador de rede, sem repetir o mesmo texto.
pub(crate) fn textos_rede(rede: &AdaptadorRedeLeitura, idioma: Idioma) -> (String, String) {
    let nome = rede.nome.trim();
    let descricao = rede.descricao.trim();
    if nome == descricao || descricao.is_empty() {
        let curto = if nome.is_empty() {
            idioma::texto(idioma, base::COLUNA_REDE).to_string()
        } else {
            nome.to_string()
        };
        return (curto, String::new());
    }
    if nome.is_empty() {
        return (descricao.to_string(), String::new());
    }
    if nome.chars().count() <= descricao.chars().count() {
        (nome.to_string(), descricao.to_string())
    } else {
        (descricao.to_string(), nome.to_string())
    }
}

/// Informacoes do processador: uso, velocidade, contagens e hardware.
pub(crate) fn informacoes_cpu(
    idioma: Idioma,
    d: &DesempenhoLeitura,
    info: Option<&InfoSistema>,
    sensores: Option<&SensoresLeitura>,
) -> InformacoesRecurso {
    let mut dados = InformacoesRecurso::nova("CPU", 0);
    let velocidade = formatacao::decimal(d.cpu_velocidade_ghz, 2, idioma);
    dados.estatisticas = vec![
        linha_info(
            idioma,
            telas::DESEMPENHO_UTILIZACAO,
            formatacao::percentual_total(d.cpu_percentual),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_VELOCIDADE,
            format!("{velocidade} GHz"),
        ),
        linha_info(
            idioma,
            base::PAGINA_PROCESSOS,
            formatacao::inteiro(d.processos, idioma),
        ),
        linha_info(
            idioma,
            telas::INFO_THREADS,
            formatacao::inteiro(d.threads, idioma),
        ),
        linha_info(
            idioma,
            telas::INFO_IDENTIFICADORES,
            formatacao::inteiro(d.identificadores, idioma),
        ),
    ];
    if let Some(info) = info {
        dados.subtitulo = info.nome_cpu.clone();
        dados.estatisticas.push(linha_info(
            idioma,
            telas::DESEMPENHO_TEMPO_ATIVIDADE,
            tempo_atividade(info.inicio_sistema_unix),
        ));
    }
    let temperatura = temperatura_cpu_exibida(sensores, Some(d))
        .map(formatacao::temperatura_c)
        .unwrap_or_else(traco);
    dados.detalhes.push(linha_info(
        idioma,
        telas::DESEMPENHO_TEMPERATURA,
        temperatura,
    ));
    if let Some(s) = sensores {
        if let Some(frequencia) = s.frequencia_cpu_ghz {
            let valor = formatacao::decimal(frequencia, 2, idioma);
            dados.detalhes.push(linha_info(
                idioma,
                telas::DESEMPENHO_FREQ_ATUAL,
                format!("{valor} GHz"),
            ));
        }
        if let Some(potencia) = s.potencia_cpu_w {
            let valor = formatacao::decimal(potencia, 1, idioma);
            dados.detalhes.push(linha_info(
                idioma,
                telas::DESEMPENHO_POTENCIA,
                format!("{valor} W"),
            ));
        }
    }
    if let Some(info) = info {
        let base = formatacao::decimal(info.velocidade_base_ghz, 2, idioma);
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_VELOCIDADE_BASE,
            format!("{base} GHz"),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_NUCLEOS,
            info.nucleos_fisicos.to_string(),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_PROC_LOGICOS,
            info.processadores_logicos.to_string(),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_VIRTUALIZACAO,
            textos::habilitado(idioma, &info.virtualizacao),
        ));
        let cache = |kb: f64| {
            if kb > 0.0 {
                formatacao::cache_kb(kb, idioma)
            } else {
                traco()
            }
        };
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_CACHE_L1,
            cache(info.cache_l1_kb),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_CACHE_L2,
            cache(info.cache_l2_kb),
        ));
        dados.detalhes.push(linha_info(
            idioma,
            telas::DESEMPENHO_CACHE_L3,
            cache(info.cache_l3_kb),
        ));
    }
    dados
}

/// Segmentos da barra de composicao da memoria, quando os contadores fecham.
fn montar_composicao(idioma: Idioma, d: &DesempenhoLeitura) -> Vec<SegmentoMemoria> {
    let Some(composicao) = composicao_da_leitura(d) else {
        return Vec::new();
    };
    if d.memoria_total_bytes <= 0 {
        return Vec::new();
    }
    let total = d.memoria_total_bytes as f64;
    let partes = [
        (telas::DESEMPENHO_MEMORIA_EM_USO, composicao.em_uso_bytes, 1),
        (
            telas::DESEMPENHO_MEMORIA_MODIFICADA,
            composicao.modificada_bytes,
            4,
        ),
        (
            telas::DESEMPENHO_MEMORIA_EM_ESPERA,
            composicao.em_espera_bytes,
            3,
        ),
        (telas::DESEMPENHO_MEMORIA_LIVRE, composicao.livre_bytes, 7),
    ];
    let mut inicio = 0.0f32;
    let mut segmentos = Vec::with_capacity(partes.len());
    for (chave, bytes, cor) in partes {
        let fracao = (bytes as f64 / total) as f32;
        segmentos.push(SegmentoMemoria {
            rotulo: texto(idioma::texto(idioma, chave)),
            valor: texto(formatacao::tamanho_bytes(bytes, idioma)),
            inicio,
            fracao,
            cor,
        });
        inicio += fracao;
    }
    segmentos
}

/// Informacoes da memoria: uso, cache, reservas, composicao e hardware.
pub(crate) fn informacoes_memoria(
    idioma: Idioma,
    d: &DesempenhoLeitura,
    info: Option<&InfoSistema>,
) -> InformacoesRecurso {
    let mut dados = InformacoesRecurso::nova(
        idioma::texto(idioma, base::COLUNA_MEMORIA).to_string(),
        1,
    );
    dados.subtitulo = formatacao::tamanho_bytes(d.memoria_total_bytes, idioma);
    let em_uso = formatacao::tamanho_bytes(memoria_usada_bytes(d), idioma);
    let (chave_em_uso, valor_em_uso) = match d.memoria_compactada_bytes {
        Some(compactada) => (
            telas::DESEMPENHO_EM_USO_COMPACTADA,
            format!("{em_uso} ({})", formatacao::tamanho_bytes(compactada, idioma)),
        ),
        None => (telas::DESEMPENHO_MEMORIA_EM_USO, em_uso),
    };
    dados.estatisticas = vec![
        linha_info(idioma, chave_em_uso, valor_em_uso),
        linha_info(
            idioma,
            telas::DESEMPENHO_DISPONIVEL,
            formatacao::tamanho_bytes(d.memoria_disponivel_bytes, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_CONFIRMADO,
            memoria_opcional(d.memoria_confirmada_bytes, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_EM_CACHE,
            formatacao::tamanho_bytes(memoria_em_cache_efetiva(d), idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_RESERVA_PAGINAVEL,
            formatacao::tamanho_bytes(d.memoria_reservada_paginavel, idioma),
        ),
        linha_info(
            idioma,
            telas::DESEMPENHO_RESERVA_NAO_PAGINAVEL,
            formatacao::tamanho_bytes(d.memoria_reservada_nao_paginavel, idioma),
        ),
    ];
    if let Some(info) = info {
        let velocidade = formatacao::decimal(info.memoria_velocidade_mts, 0, idioma);
        let usados = info.memoria_slots_usados.to_string();
        let totais = info.memoria_slots_totais.to_string();
        let slots = if info.memoria_slots_totais > 0 {
            idioma::formatar(idioma, telas::DESEMPENHO_DE, &[&usados, &totais])
        } else {
            traco()
        };
        dados.detalhes = vec![
            linha_info(
                idioma,
                telas::DESEMPENHO_VELOCIDADE,
                format!("{velocidade} MT/s"),
            ),
            linha_info(idioma, telas::DESEMPENHO_SLOTS_USADOS, slots),
            linha_info(
                idioma,
                telas::DESEMPENHO_FORMATO,
                ou_traco(&info.memoria_formato),
            ),
            linha_info(
                idioma,
                telas::DESEMPENHO_RESERVADA_HARDWARE,
                memoria_opcional(info.memoria_reservada_hardware, idioma),
            ),
            linha_info(
                idioma,
                telas::TEMP_GRUPO_PLACA_MAE,
                ou_traco(&info.placa_mae),
            ),
        ];
    }
    dados.composicao = montar_composicao(idioma, d);
    dados
}

#[cfg(test)]
#[path = "modelos_desempenho_info_testes.rs"]
mod test;
