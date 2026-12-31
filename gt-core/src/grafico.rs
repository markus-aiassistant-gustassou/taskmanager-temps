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

/// Diz se um valor de frequencia pode ser desenhado.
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
                .filter(|valor| valor_positivo(*valor))
        })
}

/// Maior valor valido dentro da janela de tempo.
pub fn maior_valor(serie: &[AmostraFrequencia], agora: f64, janela: f64) -> f64 {
    amostras_visiveis(serie, agora, janela)
        .into_iter()
        .filter_map(|amostra| amostra.valor)
        .filter(|valor| valor_positivo(*valor))
        .fold(0.0, f64::max)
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
            .is_some_and(|valor| valor_positivo(valor));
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
            .filter(|valor| valor_positivo(*valor));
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

#[cfg(test)]
mod test {
    use super::*;

    // Frequencia da CPU prefere o sensor e cai na velocidade do Windows.
    #[test]
    fn frequencia_cpu_prefere_sensor_e_cai_na_velocidade() {
        let mut sensores = SensoresLeitura::default();
        let mut desempenho = DesempenhoLeitura::default();
        desempenho.cpu_velocidade_ghz = 2.9;
        assert_eq!(
            frequencia_cpu_para_grafico(Some(&sensores), Some(&desempenho)),
            Some(2.9)
        );
        sensores.frequencia_cpu_ghz = Some(4.0);
        assert_eq!(
            frequencia_cpu_para_grafico(Some(&sensores), Some(&desempenho)),
            Some(4.0)
        );
        sensores.frequencia_cpu_ghz = Some(0.0);
        assert_eq!(
            frequencia_cpu_para_grafico(Some(&sensores), Some(&desempenho)),
            Some(2.9)
        );
        desempenho.cpu_velocidade_ghz = 0.0;
        assert_eq!(
            frequencia_cpu_para_grafico(Some(&sensores), Some(&desempenho)),
            None
        );
    }

    // Clock da GPU so aparece quando o sensor informa valor valido.
    #[test]
    fn clock_gpu_ausente_quando_sem_leitura() {
        let mut sensores = SensoresLeitura::default();
        assert_eq!(clock_gpu_para_grafico(None), None);
        assert_eq!(clock_gpu_para_grafico(Some(&sensores)), None);
        sensores.clock_gpu_mhz = Some(-1.0);
        assert_eq!(clock_gpu_para_grafico(Some(&sensores)), None);
        sensores.clock_gpu_mhz = Some(210.0);
        assert_eq!(clock_gpu_para_grafico(Some(&sensores)), Some(210.0));
    }

    // Escala arredonda para cima com folga e respeita o minimo.
    #[test]
    fn limite_escala_arredonda_para_cima_com_folga() {
        assert_eq!(limite_escala_frequencia(4.0, 0.5, 1.0), 4.5);
        assert_eq!(limite_escala_frequencia(210.0, 100.0, 500.0), 500.0);
        assert_eq!(limite_escala_frequencia(1000.0, 100.0, 500.0), 1100.0);
        assert_eq!(limite_escala_frequencia(0.0, 0.5, 1.0), 1.0);
        assert_eq!(limite_escala_frequencia(f64::NAN, 0.5, 1.0), 1.0);
    }

    // Cria uma amostra de frequencia para os testes.
    fn amostra(instante: f64, valor: Option<f64>) -> AmostraFrequencia {
        AmostraFrequencia { instante, valor }
    }

    // O caminho usa a janela de 60 segundos reais, nao 60 amostras.
    #[test]
    fn caminho_serie_usa_janela_de_sessenta_segundos() {
        let serie = [amostra(8.0, Some(1.0)), amostra(9.0, Some(2.0))];
        assert_eq!(
            caminho_serie(&serie, 10.0, 60.0, 1.0, 2.0),
            "M 57.03 52.00 L 58.02 4.00"
        );
    }

    // Lacuna maior que o intervalo esperado quebra o traco sem virar zero.
    #[test]
    fn lacuna_maior_que_intervalo_quebra_linha() {
        let serie = [amostra(7.0, Some(1.0)), amostra(9.5, Some(2.0))];
        assert_eq!(
            caminho_serie(&serie, 10.0, 60.0, 1.0, 2.0),
            "M 56.05 52.00 M 58.51 4.00"
        );
        assert!(!serie_tem_linha(&serie, 10.0, 60.0, 1.0));
    }

    // Amostra sem leitura quebra o seguimento e nao vira zero.
    #[test]
    fn amostra_none_quebra_linha() {
        let serie = [
            amostra(8.0, Some(1.0)),
            amostra(8.5, None),
            amostra(9.0, Some(2.0)),
        ];
        assert_eq!(
            caminho_serie(&serie, 10.0, 60.0, 1.0, 2.0),
            "M 57.03 52.00 M 58.02 4.00"
        );
        assert!(!serie_tem_linha(&serie, 10.0, 60.0, 1.0));
    }

    // Intervalo rapido liga pontos proximos e separa pontos distantes.
    #[test]
    fn intervalo_rapido_define_o_limite_da_lacuna() {
        let proximo = [amostra(8.0, Some(1.0)), amostra(8.6, Some(2.0))];
        let distante = [amostra(8.0, Some(1.0)), amostra(9.1, Some(2.0))];
        assert!(serie_tem_linha(&proximo, 10.0, 60.0, 0.5));
        assert!(!serie_tem_linha(&distante, 10.0, 60.0, 0.5));
    }

    // Amostras fora da janela nao aparecem nem contam para atual e maximo.
    #[test]
    fn amostras_fora_da_janela_sao_ignoradas() {
        let serie = [
            amostra(-51.0, Some(10.0)),
            amostra(0.0, Some(4.0)),
            amostra(8.0, Some(3.0)),
        ];
        assert_eq!(
            caminho_serie(&serie, 10.0, 60.0, 1.0, 10.0),
            "M 49.17 61.60 M 57.03 71.20"
        );
        assert_eq!(valor_atual(&serie, 10.0, 60.0), Some(3.0));
        assert_eq!(maior_valor(&serie, 10.0, 60.0), 4.0);
        assert_eq!(amostras_visiveis(&serie, 10.0, 60.0).len(), 2);
    }

    // Duas amostras validas seguidas formam linha; isoladas nao.
    #[test]
    fn serie_tem_linha_exige_par_seguido() {
        let seguidas = [amostra(8.0, Some(1.0)), amostra(9.0, Some(2.0))];
        let separadas = [amostra(7.0, Some(1.0)), amostra(9.5, Some(2.0))];
        assert!(serie_tem_linha(&seguidas, 10.0, 60.0, 1.0));
        assert!(!serie_tem_linha(&separadas, 10.0, 60.0, 1.0));
        assert!(!serie_tem_linha(&[amostra(8.0, Some(1.0))], 10.0, 60.0, 1.0));
    }
}
