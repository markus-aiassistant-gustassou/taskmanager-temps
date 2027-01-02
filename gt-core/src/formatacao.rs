//! Formatacao de numeros conforme o idioma do aplicativo.

use crate::idioma::Idioma;

/// Separador de milhar de cada idioma.
fn separador_milhar(idioma: Idioma) -> char {
    match idioma {
        Idioma::Portugues | Idioma::Espanhol => '.',
        Idioma::Ingles | Idioma::Chines => ',',
    }
}

/// Separador decimal de cada idioma.
fn separador_decimal(idioma: Idioma) -> char {
    match idioma {
        Idioma::Portugues | Idioma::Espanhol => ',',
        Idioma::Ingles | Idioma::Chines => '.',
    }
}

/// Insere o separador de milhar escolhido.
fn inteiro_com_milhar(valor: i64, separador: char) -> String {
    let sinal = if valor < 0 { "-" } else { "" };
    let digitos = valor.unsigned_abs().to_string();
    let mut saida = String::with_capacity(digitos.len() + digitos.len() / 3 + 1);
    saida.push_str(sinal);
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push(separador);
        }
        saida.push(c);
    }
    saida
}

/// Formata com uma casa decimal e o separador do idioma.
fn um_decimal(valor: f64, idioma: Idioma) -> String {
    let decimos = (valor * 10.0).round() as i128;
    let sinal = if decimos < 0 { "-" } else { "" };
    let absoluto = decimos.unsigned_abs();
    let inteiro = (absoluto / 10) as i64;
    let fracao = absoluto % 10;
    format!(
        "{sinal}{}{}{fracao}",
        inteiro_com_milhar(inteiro, separador_milhar(idioma)),
        separador_decimal(idioma)
    )
}

/// Arredonda para inteiro com meio para par, como o Math.Round padrao do C#.
fn arredondar_meio_par(valor: f64) -> i64 {
    let baixo = valor.floor();
    let fracao = valor - baixo;
    if fracao < 0.5 {
        baixo as i64
    } else if fracao > 0.5 {
        (baixo + 1.0) as i64
    } else if (baixo as i64) % 2 == 0 {
        baixo as i64
    } else {
        (baixo + 1.0) as i64
    }
}

/// Formata um percentual inteiro, como os totais do cabecalho.
pub fn percentual_total(valor: f64) -> String {
    format!("{}%", arredondar_meio_par(valor))
}

/// Formata o percentual de um processo com uma casa decimal.
pub fn percentual_processo(valor: f64, idioma: Idioma) -> String {
    let arredondado = (valor * 10.0).round() / 10.0;
    if arredondado <= 0.0 {
        return "0%".to_string();
    }
    format!("{}%", um_decimal(arredondado, idioma))
}

/// Formata bytes como MB com uma casa decimal.
pub fn memoria_mb(bytes: i64, idioma: Idioma) -> String {
    if bytes <= 0 {
        return "0 MB".to_string();
    }
    let mb = bytes as f64 / 1_048_576.0;
    format!("{} MB", um_decimal(mb, idioma))
}

/// Formata um tamanho em GB quando chega a 1 GiB, senao em MB.
pub fn tamanho_bytes(bytes: i64, idioma: Idioma) -> String {
    if bytes <= 0 {
        return "0 MB".to_string();
    }
    let gb = bytes as f64 / 1_073_741_824.0;
    if gb >= 1.0 {
        format!("{} GB", um_decimal(gb, idioma))
    } else {
        memoria_mb(bytes, idioma)
    }
}

/// Formata bytes como K, no padrao da pagina Detalhes.
pub fn memoria_detalhes(bytes: i64, idioma: Idioma) -> String {
    let kb = ((bytes as f64) / 1024.0).round() as i64;
    if kb <= 0 {
        return "0 K".to_string();
    }
    format!("{} K", inteiro_com_milhar(kb, separador_milhar(idioma)))
}

/// Formata uma taxa em MB/s.
pub fn velocidade_mb_s(bytes_por_segundo: f64, idioma: Idioma) -> String {
    let mb = bytes_por_segundo / 1_048_576.0;
    let arredondado = (mb * 10.0).round() / 10.0;
    if arredondado <= 0.0 {
        return "0 MB/s".to_string();
    }
    format!("{} MB/s", um_decimal(arredondado, idioma))
}

/// Formata uma taxa em Mbps.
pub fn velocidade_mbps(bytes_por_segundo: f64, idioma: Idioma) -> String {
    let mbps = bytes_por_segundo * 8.0 / 1_000_000.0;
    let arredondado = (mbps * 10.0).round() / 10.0;
    if arredondado <= 0.0 {
        return "0 Mbps".to_string();
    }
    format!("{} Mbps", um_decimal(arredondado, idioma))
}

/// Formata um inteiro com separador de milhar.
pub fn inteiro(valor: i64, idioma: Idioma) -> String {
    inteiro_com_milhar(valor, separador_milhar(idioma))
}

/// Formata um numero com a quantidade pedida de casas decimais.
pub fn decimal(valor: f64, casas: usize, idioma: Idioma) -> String {
    let texto = format!("{valor:.casas$}");
    let separador = separador_decimal(idioma);
    if separador == '.' {
        texto
    } else {
        texto.replace('.', ",")
    }
}

/// Formata um tempo de CPU como horas:minutos:segundos.
pub fn tempo_cpu(segundos: f64) -> String {
    if segundos <= 0.0 {
        return "0:00:00".to_string();
    }
    let inteiro = if segundos < 1.0 { 1 } else { segundos as i64 };
    let horas = inteiro / 3600;
    let minutos = inteiro / 60 % 60;
    let resto = inteiro % 60;
    format!("{horas}:{minutos:02}:{resto:02}")
}

/// Formata bytes de uso (sem sinal) como MB com uma casa decimal.
pub fn uso_mb(bytes: u64, idioma: Idioma) -> String {
    if bytes == 0 {
        return "0 MB".to_string();
    }
    let mb = bytes as f64 / 1_048_576.0;
    format!("{} MB", um_decimal(mb, idioma))
}

/// Formata um tamanho de cache informado em KB: MB com uma casa acima de 1024 KB.
pub fn cache_kb(kb: f64, idioma: Idioma) -> String {
    if kb >= 1024.0 {
        format!("{} MB", um_decimal(kb / 1024.0, idioma))
    } else {
        format!("{} KB", kb.round() as i64)
    }
}

/// Formata uma temperatura em Celsius arredondada para inteiro.
pub fn temperatura_c(valor: f64) -> String {
    format!("{} °C", arredondar_meio_par(valor))
}

/// Formata uma rotacao em RPM arredondada para inteiro com meio para par.
pub fn rpm(valor: f64) -> String {
    format!("{} RPM", arredondar_meio_par(valor))
}

/// Formata uma data numerica na ordem do idioma.
pub fn data(dia: u8, mes: u8, ano: u16, idioma: Idioma) -> String {
    match idioma {
        Idioma::Portugues | Idioma::Espanhol => format!("{dia:02}/{mes:02}/{ano:04}"),
        Idioma::Ingles => format!("{mes:02}/{dia:02}/{ano:04}"),
        Idioma::Chines => format!("{ano:04}/{mes:02}/{dia:02}"),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const PT: Idioma = Idioma::Portugues;
    const EN: Idioma = Idioma::Ingles;
    const ES: Idioma = Idioma::Espanhol;
    const ZH: Idioma = Idioma::Chines;

    // Percentual de processo sai com uma casa e sem fracao insignificante.
    #[test]
    fn percentual_um_decimal() {
        assert_eq!(percentual_processo(3.84, PT), "3,8%");
        assert_eq!(percentual_processo(3.84, EN), "3.8%");
        assert_eq!(percentual_processo(3.84, ZH), "3.8%");
        assert_eq!(percentual_processo(0.01, PT), "0%");
        assert_eq!(percentual_processo(0.0, PT), "0%");
    }

    // Percentual total arredonda para inteiro com meio para par.
    #[test]
    fn percentual_total_arredonda() {
        assert_eq!(percentual_total(23.4), "23%");
        assert_eq!(percentual_total(23.6), "24%");
        assert_eq!(percentual_total(22.5), "22%");
        assert_eq!(percentual_total(23.5), "24%");
    }

    // Memoria em MB e em K segue os separadores do idioma.
    #[test]
    fn memoria_em_mb_e_k() {
        assert_eq!(memoria_mb(160_851_968, PT), "153,4 MB");
        assert_eq!(memoria_mb(160_851_968, EN), "153.4 MB");
        assert_eq!(memoria_mb(160_851_968, ES), "153,4 MB");
        assert_eq!(memoria_mb(0, PT), "0 MB");
        assert_eq!(memoria_detalhes(1100 * 1024, PT), "1.100 K");
        assert_eq!(memoria_detalhes(1100 * 1024, EN), "1,100 K");
        assert_eq!(memoria_detalhes(0, PT), "0 K");
    }

    // Tamanhos grandes saem em GB e os menores continuam em MB, no idioma ativo.
    #[test]
    fn tamanho_grande_em_gb() {
        assert_eq!(tamanho_bytes(26_288_865_280, PT), "24,5 GB");
        assert_eq!(tamanho_bytes(26_288_865_280, EN), "24.5 GB");
        assert_eq!(tamanho_bytes(160_851_968, PT), "153,4 MB");
        assert_eq!(tamanho_bytes(0, PT), "0 MB");
    }

    // Velocidades em Mbps e MB por segundo seguem o idioma.
    #[test]
    fn velocidades() {
        assert_eq!(velocidade_mbps(125_000.0, PT), "1,0 Mbps");
        assert_eq!(velocidade_mbps(125_000.0, EN), "1.0 Mbps");
        assert_eq!(velocidade_mb_s(1_000.0, PT), "0 MB/s");
        assert_eq!(velocidade_mb_s(1_258_291.2, EN), "1.2 MB/s");
    }

    // Inteiro ganha o separador de milhar do idioma.
    #[test]
    fn inteiro_com_milhar_por_idioma() {
        assert_eq!(inteiro(1_234_567, PT), "1.234.567");
        assert_eq!(inteiro(1_234_567, EN), "1,234,567");
        assert_eq!(inteiro(1_234_567, ZH), "1,234,567");
        assert_eq!(inteiro(999, EN), "999");
    }

    // Valores abaixo de um mantem o zero antes do separador.
    #[test]
    fn abaixo_de_um_mantem_zero() {
        assert_eq!(percentual_processo(0.4, PT), "0,4%");
        assert_eq!(percentual_processo(0.4, EN), "0.4%");
        assert_eq!(memoria_mb(524_288, PT), "0,5 MB");
        assert_eq!(velocidade_mb_s(524_288.0, ES), "0,5 MB/s");
        assert_eq!(velocidade_mbps(62_500.0, EN), "0.5 Mbps");
    }

    // Decimal com casas fixas respeita o separador.
    #[test]
    fn decimal_por_idioma() {
        assert_eq!(decimal(3.14159, 2, PT), "3,14");
        assert_eq!(decimal(3.14159, 2, EN), "3.14");
        assert_eq!(decimal(3.14159, 2, ES), "3,14");
        assert_eq!(decimal(3.14159, 2, ZH), "3.14");
    }

    // Tempo de CPU segue horas:minutos:segundos, inclusive horas longas.
    #[test]
    fn tempo_cpu_formata() {
        assert_eq!(tempo_cpu(0.0), "0:00:00");
        assert_eq!(tempo_cpu(0.2), "0:00:01");
        assert_eq!(tempo_cpu(59.9), "0:00:59");
        assert_eq!(tempo_cpu(698_594.7), "194:03:14");
    }

    // Uso em MB sem sinal segue o idioma.
    #[test]
    fn uso_mb_formata() {
        assert_eq!(uso_mb(0, PT), "0 MB");
        assert_eq!(uso_mb(1_048_576, PT), "1,0 MB");
        assert_eq!(uso_mb(1_048_576, EN), "1.0 MB");
        assert_eq!(uso_mb(200_000, PT), "0,2 MB");
    }

    // Cache abaixo de 1024 KB sai em KB e acima sai em MB com uma casa.
    #[test]
    fn cache_formata() {
        assert_eq!(cache_kb(384.0, PT), "384 KB");
        assert_eq!(cache_kb(1536.0, PT), "1,5 MB");
        assert_eq!(cache_kb(1536.0, EN), "1.5 MB");
        assert_eq!(cache_kb(12288.0, PT), "12,0 MB");
    }

    // Temperatura em Celsius sai arredondada para inteiro com meio para par.
    #[test]
    fn temperatura_formata() {
        assert_eq!(temperatura_c(56.4), "56 °C");
        assert_eq!(temperatura_c(56.5), "56 °C");
        assert_eq!(temperatura_c(57.5), "58 °C");
    }

    // Rotacao em RPM sai arredondada para inteiro com meio para par.
    #[test]
    fn rpm_formata() {
        assert_eq!(rpm(1500.4), "1500 RPM");
        assert_eq!(rpm(1500.5), "1500 RPM");
        assert_eq!(rpm(1501.5), "1502 RPM");
    }

    // A data segue a ordem do idioma.
    #[test]
    fn data_por_idioma() {
        assert_eq!(data(5, 3, 2026, PT), "05/03/2026");
        assert_eq!(data(5, 3, 2026, EN), "03/05/2026");
        assert_eq!(data(5, 3, 2026, ES), "05/03/2026");
        assert_eq!(data(5, 3, 2026, ZH), "2026/03/05");
    }
}
