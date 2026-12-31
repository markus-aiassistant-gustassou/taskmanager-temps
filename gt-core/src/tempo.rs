//! Conversoes de data UTC para segundos Unix, sem dependencia externa.

/// Dias desde 1970-01-01 para uma data civil (algoritmo de Howard Hinnant).
fn dias_desde_civil(ano: i64, mes: i64, dia: i64) -> i64 {
    let ano = if mes <= 2 { ano - 1 } else { ano };
    let era = if ano >= 0 { ano } else { ano - 399 } / 400;
    let ano_era = ano - era * 400;
    let mes_ajustado = if mes > 2 { mes - 3 } else { mes + 9 };
    let dia_ano = (153 * mes_ajustado + 2) / 5 + dia - 1;
    let dia_era = ano_era * 365 + ano_era / 4 - ano_era / 100 + dia_ano;
    era * 146_097 + dia_era - 719_468
}

/// Data civil (ano, mes, dia) a partir dos dias desde 1970-01-01.
fn civil_desde_dias(dias: i64) -> (i64, i64, i64) {
    let dias = dias + 719_468;
    let era = if dias >= 0 { dias } else { dias - 146_096 } / 146_097;
    let dia_era = dias - era * 146_097;
    let ano_era = (dia_era - dia_era / 1460 + dia_era / 36_524 - dia_era / 146_096) / 365;
    let ano = ano_era + era * 400;
    let dia_ano = dia_era - (365 * ano_era + ano_era / 4 - ano_era / 100);
    let mes_ajustado = (5 * dia_ano + 2) / 153;
    let dia = dia_ano - (153 * mes_ajustado + 2) / 5 + 1;
    let mes = if mes_ajustado < 10 {
        mes_ajustado + 3
    } else {
        mes_ajustado - 9
    };
    (if mes <= 2 { ano + 1 } else { ano }, mes, dia)
}

/// Hora UTC decomposta de um instante Unix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataUtc {
    /// Ano, por exemplo 2026.
    pub ano: u16,
    /// Mes de 1 a 12.
    pub mes: u8,
    /// Dia do mes de 1 a 31.
    pub dia: u8,
    /// Hora de 0 a 23.
    pub hora: u8,
    /// Minuto de 0 a 59.
    pub minuto: u8,
    /// Segundo de 0 a 59.
    pub segundo: u8,
    /// Dia da semana no formato C#: domingo 0, segunda 1, ..., sabado 6.
    pub dia_semana: u16,
}

/// Converte segundos Unix em data e hora UTC.
pub fn unix_para_data_utc(segundos: i64) -> DataUtc {
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    let (ano, mes, dia) = civil_desde_dias(dias);
    let dia_semana = ((dias.rem_euclid(7) + 4) % 7) as u16;
    DataUtc {
        ano: ano as u16,
        mes: mes as u8,
        dia: dia as u8,
        hora: (resto / 3600) as u8,
        minuto: ((resto % 3600) / 60) as u8,
        segundo: (resto % 60) as u8,
        dia_semana,
    }
}

/// Converte data e hora UTC em segundos Unix; devolve `None` se a data ou a hora forem invalidas.
///
/// Quem converte campos inteiros maiores (como o SRUM) deve recusar valores fora
/// da faixa antes do cast para `u8`, porque o cast pode enrolar o valor.
pub fn data_utc_para_unix(data: &DataUtc) -> Option<i64> {
    if data.hora > 23 || data.minuto > 59 || data.segundo > 59 {
        return None;
    }
    validar_data(data.ano as i64, data.mes as i64, data.dia as i64)?;
    let dias = dias_desde_civil(data.ano as i64, data.mes as i64, data.dia as i64);
    let segundos = dias * 86_400
        + data.hora as i64 * 3600
        + data.minuto as i64 * 60
        + data.segundo as i64;
    Some(segundos)
}

/// Confere ano, mes e dia dentro dos limites do calendario gregoriano.
fn validar_data(ano: i64, mes: i64, dia: i64) -> Option<()> {
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return None;
    }
    let bissexto = (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0;
    let dias_mes = match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if bissexto {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if dia > dias_mes {
        return None;
    }
    Some(())
}

#[cfg(test)]
mod test {
    use super::*;

    // Epoch zero e quinta-feira; o exemplo do C# volta igual.
    #[test]
    fn conversoes_conhecidas() {
        let zero = unix_para_data_utc(0);
        assert_eq!((zero.ano, zero.mes, zero.dia, zero.dia_semana), (1970, 1, 1, 4));
        let exemplo = DataUtc {
            ano: 2026,
            mes: 12,
            dia: 28,
            hora: 10,
            minuto: 0,
            segundo: 0,
            dia_semana: 0,
        };
        let segundos = data_utc_para_unix(&exemplo).expect("data valida");
        let volta = unix_para_data_utc(segundos);
        assert_eq!(volta.ano, 2026);
        assert_eq!(volta.mes, 12);
        assert_eq!(volta.dia, 28);
        assert_eq!(volta.hora, 10);
        assert_eq!(volta.dia_semana, 1);
        assert_eq!(data_utc_para_unix(&volta), Some(segundos));
    }

    // Datas impossiveis sao recusadas e a bissexta aceita 29 de fevereiro.
    #[test]
    fn datas_invalidas() {
        let base = DataUtc {
            ano: 2026,
            mes: 2,
            dia: 29,
            hora: 0,
            minuto: 0,
            segundo: 0,
            dia_semana: 0,
        };
        assert_eq!(data_utc_para_unix(&base), None);
        let bissexta = DataUtc { ano: 2024, ..base };
        assert!(data_utc_para_unix(&bissexta).is_some());
    }

    // Horas, minutos e segundos fora da faixa sao recusados sem enganar o cast.
    #[test]
    fn horas_invalidas() {
        let base = DataUtc {
            ano: 2026,
            mes: 12,
            dia: 28,
            hora: 10,
            minuto: 0,
            segundo: 0,
            dia_semana: 0,
        };
        assert_eq!(data_utc_para_unix(&DataUtc { hora: 24, ..base }), None);
        assert_eq!(data_utc_para_unix(&DataUtc { minuto: 60, ..base }), None);
        assert_eq!(data_utc_para_unix(&DataUtc { segundo: 60, ..base }), None);
        assert_eq!(data_utc_para_unix(&DataUtc { hora: 255, ..base }), None);
        let limite = DataUtc { hora: 23, minuto: 59, segundo: 59, ..base };
        let segundos = data_utc_para_unix(&limite).expect("limite valido");
        assert_eq!(unix_para_data_utc(segundos).hora, 23);
        assert_eq!(unix_para_data_utc(segundos).minuto, 59);
        assert_eq!(unix_para_data_utc(segundos).segundo, 59);
    }
}
