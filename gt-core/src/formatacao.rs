//! Formatacao de numeros em portugues do Brasil.

/// Insere ponto como separador de milhar em pt-BR.
fn inteiro_com_milhar(valor: i64) -> String {
    let sinal = if valor < 0 { "-" } else { "" };
    let digitos = valor.unsigned_abs().to_string();
    let mut saida = String::with_capacity(digitos.len() + digitos.len() / 3 + 1);
    saida.push_str(sinal);
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

/// Formata com uma casa decimal e virgula em pt-BR.
fn um_decimal(valor: f64) -> String {
    let decimos = (valor * 10.0).round() as i128;
    let sinal = if decimos < 0 {
        "-"
    } else {
        ""
    };
    let absoluto = decimos.unsigned_abs();
    let inteiro = (absoluto / 10) as i64;
    let fracao = absoluto % 10;
    format!("{sinal}{},{fracao}", inteiro_com_milhar(inteiro))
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
pub fn percentual_processo(valor: f64) -> String {
    let arredondado = (valor * 10.0).round() / 10.0;
    if arredondado <= 0.0 {
        return "0%".to_string();
    }
    format!("{}%", um_decimal(arredondado))
}

/// Formata bytes como MB com uma casa decimal.
pub fn memoria_mb(bytes: i64) -> String {
    if bytes <= 0 {
        return "0 MB".to_string();
    }
    let mb = bytes as f64 / 1_048_576.0;
    format!("{} MB", um_decimal(mb))
}

/// Formata bytes como K, no padrao da pagina Detalhes.
pub fn memoria_detalhes(bytes: i64) -> String {
    let kb = ((bytes as f64) / 1024.0).round() as i64;
    if kb <= 0 {
        return "0 K".to_string();
    }
    format!("{} K", inteiro_com_milhar(kb))
}

/// Formata uma taxa em MB/s.
pub fn velocidade_mb_s(bytes_por_segundo: f64) -> String {
    let mb = bytes_por_segundo / 1_048_576.0;
    let arredondado = (mb * 10.0).round() / 10.0;
    if arredondado <= 0.0 {
        return "0 MB/s".to_string();
    }
    format!("{} MB/s", um_decimal(arredondado))
}

/// Formata uma taxa em Mbps.
pub fn velocidade_mbps(bytes_por_segundo: f64) -> String {
    let mbps = bytes_por_segundo * 8.0 / 1_000_000.0;
    let arredondado = (mbps * 10.0).round() / 10.0;
    if arredondado <= 0.0 {
        return "0 Mbps".to_string();
    }
    format!("{} Mbps", um_decimal(arredondado))
}

/// Formata um inteiro com separador de milhar.
pub fn inteiro(valor: i64) -> String {
    inteiro_com_milhar(valor)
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
pub fn uso_mb(bytes: u64) -> String {
    if bytes == 0 {
        return "0 MB".to_string();
    }
    let mb = bytes as f64 / 1_048_576.0;
    format!("{} MB", um_decimal(mb))
}

/// Formata um tamanho de cache informado em KB: MB com uma casa acima de 1024 KB.
pub fn cache_kb(kb: f64) -> String {
    if kb >= 1024.0 {
        format!("{} MB", um_decimal(kb / 1024.0))
    } else {
        format!("{} KB", kb.round() as i64)
    }
}

/// Formata uma temperatura em Celsius arredondada para inteiro.
pub fn temperatura_c(valor: f64) -> String {
    format!("{} °C", arredondar_meio_par(valor))
}

#[cfg(test)]
mod test {
    use super::*;

    // Percentual de processo sai com uma casa e sem fracao insignificante.
    #[test]
    fn percentual_um_decimal() {
        assert_eq!(percentual_processo(3.84), "3,8%");
        assert_eq!(percentual_processo(0.01), "0%");
        assert_eq!(percentual_processo(0.0), "0%");
    }

    // Percentual total arredonda para inteiro com meio para par.
    #[test]
    fn percentual_total_arredonda() {
        assert_eq!(percentual_total(23.4), "23%");
        assert_eq!(percentual_total(23.6), "24%");
        assert_eq!(percentual_total(22.5), "22%");
        assert_eq!(percentual_total(23.5), "24%");
    }

    // Memoria em MB e em K segue os padroes das paginas correspondentes.
    #[test]
    fn memoria_em_mb_e_k() {
        assert_eq!(memoria_mb(160_851_968), "153,4 MB");
        assert_eq!(memoria_mb(0), "0 MB");
        assert_eq!(memoria_detalhes(1100 * 1024), "1.100 K");
        assert_eq!(memoria_detalhes(0), "0 K");
    }

    // Velocidades em Mbps e MB por segundo seguem a pagina de desempenho.
    #[test]
    fn velocidades() {
        assert_eq!(velocidade_mbps(125_000.0), "1,0 Mbps");
        assert_eq!(velocidade_mb_s(1_000.0), "0 MB/s");
        assert_eq!(velocidade_mb_s(1_258_291.2), "1,2 MB/s");
    }

    // Inteiro ganha ponto de milhar em pt-BR.
    #[test]
    fn inteiro_com_milhar_pt() {
        assert_eq!(inteiro(1_234_567), "1.234.567");
        assert_eq!(inteiro(999), "999");
    }

    // Valores abaixo de um mantem o zero antes da virgula.
    #[test]
    fn abaixo_de_um_mantem_zero() {
        assert_eq!(percentual_processo(0.4), "0,4%");
        assert_eq!(memoria_mb(524_288), "0,5 MB");
        assert_eq!(velocidade_mb_s(524_288.0), "0,5 MB/s");
        assert_eq!(velocidade_mbps(62_500.0), "0,5 Mbps");
    }

    // Tempo de CPU segue horas:minutos:segundos, inclusive horas longas.
    #[test]
    fn tempo_cpu_formata() {
        assert_eq!(tempo_cpu(0.0), "0:00:00");
        assert_eq!(tempo_cpu(0.2), "0:00:01");
        assert_eq!(tempo_cpu(59.9), "0:00:59");
        assert_eq!(tempo_cpu(698_594.7), "194:03:14");
    }

    // Uso em MB sem sinal segue o padrao do historico.
    #[test]
    fn uso_mb_formata() {
        assert_eq!(uso_mb(0), "0 MB");
        assert_eq!(uso_mb(1_048_576), "1,0 MB");
        assert_eq!(uso_mb(200_000), "0,2 MB");
    }

    // Cache abaixo de 1024 KB sai em KB e acima sai em MB com uma casa.
    #[test]
    fn cache_formata() {
        assert_eq!(cache_kb(384.0), "384 KB");
        assert_eq!(cache_kb(1536.0), "1,5 MB");
        assert_eq!(cache_kb(12288.0), "12,0 MB");
    }

    // Temperatura em Celsius sai arredondada para inteiro com meio para par.
    #[test]
    fn temperatura_formata() {
        assert_eq!(temperatura_c(56.4), "56 °C");
        assert_eq!(temperatura_c(56.5), "56 °C");
        assert_eq!(temperatura_c(57.5), "58 °C");
    }
}
