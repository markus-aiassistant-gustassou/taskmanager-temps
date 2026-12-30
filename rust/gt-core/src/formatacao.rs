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
    let arredondado = (valor * 10.0).round() / 10.0;
    let sinal = if arredondado < 0.0 && arredondado != 0.0 {
        "-"
    } else {
        ""
    };
    let absoluto = arredondado.abs();
    let inteiro = absoluto.floor() as i64;
    let fracao = ((absoluto - inteiro as f64) * 10.0).round() as i64;
    if fracao >= 10 {
        format!("{sinal}{}.0", inteiro_com_milhar(inteiro + 1)).replace('.', ",")
    } else {
        format!("{sinal}{},{fracao}", inteiro_com_milhar(inteiro))
    }
}

/// Formata um percentual inteiro, como os totais do cabecalho.
pub fn percentual_total(valor: f64) -> String {
    format!("{}%", valor.round() as i64)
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

    // Percentual total arredonda para inteiro.
    #[test]
    fn percentual_total_arredonda() {
        assert_eq!(percentual_total(23.4), "23%");
        assert_eq!(percentual_total(23.6), "24%");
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
}
