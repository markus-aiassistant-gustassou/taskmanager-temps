use crate::desempenho::DesempenhoLeitura;
use crate::grafico::*;
use crate::sensores::SensoresLeitura;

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

// Media e menor valor da janela ignoram amostra sem leitura e fora da janela.
#[test]
fn media_e_menor_da_janela_ignoram_invalidas_e_fora_da_janela() {
    let serie = [
        amostra(-51.0, Some(10.0)),
        amostra(0.0, Some(2.0)),
        amostra(5.0, None),
        amostra(8.0, Some(4.0)),
        amostra(9.0, Some(-1.0)),
    ];
    assert_eq!(media_janela(&serie, 10.0, 60.0), Some(3.0));
    assert_eq!(menor_valor(&serie, 10.0, 60.0), Some(2.0));
}

// Sem amostra valida na janela, media e menor valor nao existem.
#[test]
fn media_e_menor_sem_valido_na_janela_sao_none() {
    let serie = [amostra(8.0, None), amostra(9.0, Some(-1.0))];
    assert_eq!(media_janela(&serie, 10.0, 60.0), None);
    assert_eq!(menor_valor(&serie, 10.0, 60.0), None);
    assert_eq!(media_janela(&[], 10.0, 60.0), None);
    assert_eq!(menor_valor(&[], 10.0, 60.0), None);
}

// Uso igual a zero e um valor valido e fica na linha de base do grafico.
#[test]
fn zero_desenha_na_linha_de_base() {
    let serie = [amostra(8.0, Some(0.0)), amostra(9.0, Some(0.0))];
    assert_eq!(valor_atual(&serie, 10.0, 60.0), Some(0.0));
    assert_eq!(media_janela(&serie, 10.0, 60.0), Some(0.0));
    assert!(serie_tem_linha(&serie, 10.0, 60.0, 1.0));
    assert_eq!(
        caminho_serie(&serie, 10.0, 60.0, 1.0, 100.0),
        "M 57.03 100.00 L 58.02 100.00"
    );
    assert!(caminho_area_serie(&serie, 10.0, 60.0, 1.0, 100.0).ends_with('Z'));
}

// Ultimo ponto valido usa a mesma caixa 60x100 do caminho da serie.
#[test]
fn ultimo_ponto_usa_ultima_amostra_valida_da_janela() {
    let serie = [
        amostra(0.0, Some(2.0)),
        amostra(9.0, None),
        amostra(9.5, Some(4.0)),
    ];
    let ponto = ultimo_ponto(&serie, 10.0, 60.0, 4.0).expect("ultimo ponto valido");
    assert!((ponto.0 - 58.51).abs() < 0.01, "{ponto:?}");
    assert_eq!(ponto.1, 4.0);
    let ponto_sem_teto = ultimo_ponto(&serie, 10.0, 60.0, 0.0).expect("ultimo ponto valido");
    assert_eq!(ponto_sem_teto.1, 4.0);
    assert_eq!(ultimo_ponto(&[], 10.0, 60.0, 4.0), None);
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

// A area comeca e termina no fundo do grafico, mantendo o mesmo traco da linha.
#[test]
fn caminho_area_fecha_no_fundo_do_grafico() {
    let serie = [amostra(8.0, Some(1.0)), amostra(9.0, Some(2.0))];
    assert_eq!(
        caminho_area_serie(&serie, 10.0, 60.0, 1.0, 2.0),
        "M 57.03 100.00 L 57.03 52.00 L 58.02 4.00 L 58.02 100.00 Z"
    );
}

// Lacuna ou leitura ausente fecha a area e comeca outra na proxima amostra valida.
#[test]
fn caminho_area_separa_lacunas_e_ignora_invalidas() {
    let separadas = [amostra(7.0, Some(1.0)), amostra(9.5, Some(2.0))];
    let caminho = caminho_area_serie(&separadas, 10.0, 60.0, 1.0, 2.0);
    assert_eq!(
        caminho,
        "M 56.05 100.00 L 56.05 52.00 L 56.05 100.00 Z M 58.51 100.00 L 58.51 4.00 L 58.51 100.00 Z"
    );
    let com_ausente = [amostra(8.0, Some(1.0)), amostra(8.5, None), amostra(9.0, Some(2.0))];
    let caminho = caminho_area_serie(&com_ausente, 10.0, 60.0, 1.0, 2.0);
    assert_eq!(caminho.matches('Z').count(), 2);
    assert_eq!(caminho_area_serie(&[], 10.0, 60.0, 1.0, 2.0), "");
    assert_eq!(
        caminho_area_serie(&[amostra(8.0, None)], 10.0, 60.0, 1.0, 2.0),
        ""
    );
}
