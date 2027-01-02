//! Escolha de frequencias e caminho dos graficos da pagina Desempenho.

use crate::desempenho::DesempenhoLeitura;
use crate::sensores::SensoresLeitura;

/// Janela de tempo mostrada nos graficos de frequencia, em segundos.
pub const JANELA_GRAFICO_SEGUNDOS: f64 = 60.0;

/// Uma amostra de frequencia no instante em segundos desde a origem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmostraFrequencia {
    /// Instante da coleta em segundos desde a origem do historico.
    pub instante: f64,
    /// Valor lido, ou None quando nao houve leitura.
    pub valor: Option<f64>,
}

/// Diz se um valor de uso pode ser desenhado, inclusive zero.
fn valor_valido(valor: f64) -> bool {
    valor.is_finite() && valor >= 0.0
}

/// Diz se um valor serve como escala, passo ou frequencia positiva.
fn valor_positivo(valor: f64) -> bool {
    valor.is_finite() && valor > 0.0
}

/// Usa a janela padrao quando o valor recebido nao serve.
fn janela_valida(janela: f64) -> f64 {
    if janela.is_finite() && janela > 0.0 {
        janela
    } else {
        JANELA_GRAFICO_SEGUNDOS
    }
}

/// Intervalo maximo entre duas amostras para ligar o traco.
fn limiar_lacuna(intervalo: f64) -> f64 {
    if intervalo.is_finite() && intervalo > 0.0 {
        (intervalo * 2.0).max(1.0)
    } else {
        1.0
    }
}

/// Amostras dentro da janela de tempo, em ordem de coleta.
pub fn amostras_visiveis(
    serie: &[AmostraFrequencia],
    agora: f64,
    janela: f64,
) -> Vec<AmostraFrequencia> {
    let janela = janela_valida(janela);
    let inicio = agora - janela;
    serie
        .iter()
        .copied()
        .filter(|amostra| {
            amostra.instante.is_finite()
                && amostra.instante >= inicio
                && amostra.instante <= agora
        })
        .collect()
}

/// Ultimo valor valido dentro da janela de tempo.
pub fn valor_atual(serie: &[AmostraFrequencia], agora: f64, janela: f64) -> Option<f64> {
    amostras_visiveis(serie, agora, janela)
        .into_iter()
        .rev()
        .find_map(|amostra| {
            amostra
                .valor
                .filter(|valor| valor_valido(*valor))
        })
}

/// Maior valor valido dentro da janela de tempo.
pub fn maior_valor(serie: &[AmostraFrequencia], agora: f64, janela: f64) -> f64 {
    amostras_visiveis(serie, agora, janela)
        .into_iter()
        .filter_map(|amostra| amostra.valor)
        .filter(|valor| valor_valido(*valor))
        .fold(0.0, f64::max)
}

/// Media dos valores validos dentro da janela de tempo.
pub fn media_janela(serie: &[AmostraFrequencia], agora: f64, janela: f64) -> Option<f64> {
    let mut soma = 0.0;
    let mut quantidade = 0u64;
    for amostra in amostras_visiveis(serie, agora, janela) {
        if let Some(valor) = amostra.valor.filter(|valor| valor_valido(*valor)) {
            soma += valor;
            quantidade += 1;
        }
    }
    if quantidade == 0 {
        None
    } else {
        Some(soma / quantidade as f64)
    }
}

/// Menor valor valido dentro da janela de tempo.
pub fn menor_valor(serie: &[AmostraFrequencia], agora: f64, janela: f64) -> Option<f64> {
    amostras_visiveis(serie, agora, janela)
        .into_iter()
        .filter_map(|amostra| amostra.valor)
        .filter(|valor| valor_valido(*valor))
        .fold(None, |menor: Option<f64>, valor| {
            Some(menor.map_or(valor, |atual| atual.min(valor)))
        })
}

/// Frequencia da CPU para o grafico, com o sensor tendo prioridade.
pub fn frequencia_cpu_para_grafico(
    sensores: Option<&SensoresLeitura>,
    desempenho: Option<&DesempenhoLeitura>,
) -> Option<f64> {
    let do_sensor = sensores
        .and_then(|leitura| leitura.frequencia_cpu_ghz)
        .filter(|valor| valor_positivo(*valor));
    do_sensor.or_else(|| {
        desempenho
            .map(|leitura| leitura.cpu_velocidade_ghz)
            .filter(|valor| valor_positivo(*valor))
    })
}

/// Clock da GPU para o grafico, quando o sensor informa valor valido.
pub fn clock_gpu_para_grafico(sensores: Option<&SensoresLeitura>) -> Option<f64> {
    sensores
        .and_then(|leitura| leitura.clock_gpu_mhz)
        .filter(|valor| valor_positivo(*valor))
}

/// Limite superior da escala, com folga e arredondado pelo passo.
pub fn limite_escala_frequencia(maximo_observado: f64, passo: f64, minimo: f64) -> f64 {
    if !valor_positivo(maximo_observado) || !valor_positivo(passo) {
        return minimo;
    }
    let arredondado = (maximo_observado * 1.1 / passo).ceil() * passo;
    if arredondado.is_finite() {
        arredondado.max(minimo)
    } else {
        minimo
    }
}

/// Diz se ha um par seguido de amostras validas dentro da janela.
pub fn serie_tem_linha(
    serie: &[AmostraFrequencia],
    agora: f64,
    janela: f64,
    intervalo: f64,
) -> bool {
    let limiar = limiar_lacuna(intervalo);
    let mut anterior: Option<f64> = None;
    for amostra in amostras_visiveis(serie, agora, janela) {
        let valido = amostra
            .valor
            .is_some_and(|valor| valor_valido(valor));
        if !valido {
            anterior = None;
            continue;
        }
        if anterior.is_some_and(|instante| {
            amostra.instante >= instante && amostra.instante - instante <= limiar
        }) {
            return true;
        }
        anterior = Some(amostra.instante);
    }
    false
}

/// Monta o caminho SVG do grafico na janela de tempo, quebrando lacunas.
pub fn caminho_serie(
    serie: &[AmostraFrequencia],
    agora: f64,
    janela: f64,
    intervalo: f64,
    maximo: f64,
) -> String {
    let maximo = if valor_positivo(maximo) { maximo } else { 1.0 };
    let janela = janela_valida(janela);
    let inicio = agora - janela;
    let limiar = limiar_lacuna(intervalo);
    let mut comandos = String::new();
    let mut anterior: Option<f64> = None;
    for amostra in amostras_visiveis(serie, agora, janela) {
        let valor = amostra
            .valor
            .filter(|valor| valor_valido(*valor));
        let Some(valor) = valor else {
            anterior = None;
            continue;
        };
        let x = ((amostra.instante - inicio) / janela * 59.0).clamp(0.0, 59.0);
        let y = 100.0 - (valor / maximo).clamp(0.0, 1.0) * 96.0;
        let conecta = anterior.is_some_and(|instante| {
            amostra.instante >= instante && amostra.instante - instante <= limiar
        });
        if !comandos.is_empty() {
            comandos.push(' ');
        }
        let comando = if conecta { "L" } else { "M" };
        comandos.push_str(&format!("{comando} {x:.2} {y:.2}"));
        anterior = Some(amostra.instante);
    }
    comandos
}

/// Fecha um trecho da serie formando uma area preenchida ate o fundo do grafico.
fn fechar_area(comandos: &mut String, pontos: &[(f64, f64)]) {
    let Some((primeiro_x, _)) = pontos.first() else {
        return;
    };
    let Some((ultimo_x, _)) = pontos.last() else {
        return;
    };
    if !comandos.is_empty() {
        comandos.push(' ');
    }
    comandos.push_str(&format!("M {primeiro_x:.2} 100.00"));
    for (x, y) in pontos {
        comandos.push_str(&format!(" L {x:.2} {y:.2}"));
    }
    comandos.push_str(&format!(" L {ultimo_x:.2} 100.00 Z"));
}

/// Monta o caminho preenchido da serie, fechado no fundo e separado nas lacunas.
pub fn caminho_area_serie(
    serie: &[AmostraFrequencia],
    agora: f64,
    janela: f64,
    intervalo: f64,
    maximo: f64,
) -> String {
    let maximo = if valor_positivo(maximo) { maximo } else { 1.0 };
    let janela = janela_valida(janela);
    let inicio = agora - janela;
    let limiar = limiar_lacuna(intervalo);
    let mut comandos = String::new();
    let mut pontos: Vec<(f64, f64)> = Vec::new();
    let mut anterior: Option<f64> = None;
    for amostra in amostras_visiveis(serie, agora, janela) {
        let Some(valor) = amostra.valor.filter(|valor| valor_valido(*valor)) else {
            fechar_area(&mut comandos, &pontos);
            pontos.clear();
            anterior = None;
            continue;
        };
        let conecta = anterior.is_some_and(|instante| {
            amostra.instante >= instante && amostra.instante - instante <= limiar
        });
        if anterior.is_some() && !conecta {
            fechar_area(&mut comandos, &pontos);
            pontos.clear();
        }
        let x = ((amostra.instante - inicio) / janela * 59.0).clamp(0.0, 59.0);
        let y = 100.0 - (valor / maximo).clamp(0.0, 1.0) * 96.0;
        pontos.push((x, y));
        anterior = Some(amostra.instante);
    }
    fechar_area(&mut comandos, &pontos);
    comandos
}

/// Ultimo ponto valido da janela, nas mesmas coordenadas do caminho da serie.
pub fn ultimo_ponto(
    serie: &[AmostraFrequencia],
    agora: f64,
    janela: f64,
    maximo: f64,
) -> Option<(f64, f64)> {
    let maximo = if valor_positivo(maximo) { maximo } else { 1.0 };
    let janela = janela_valida(janela);
    let inicio = agora - janela;
    let ultima = amostras_visiveis(serie, agora, janela)
        .into_iter()
        .rev()
        .find_map(|amostra| {
            amostra
                .valor
                .filter(|valor| valor_valido(*valor))
                .map(|valor| (amostra.instante, valor))
        })?;
    let x = ((ultima.0 - inicio) / janela * 59.0).clamp(0.0, 59.0);
    let y = 100.0 - (ultima.1 / maximo).clamp(0.0, 1.0) * 96.0;
    Some((x, y))
}

#[cfg(test)]
#[path = "grafico_testes.rs"]
mod test;
