//! Conversao de instante Unix para a data local do Windows.

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileTime {
    baixo: u32,
    alto: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SystemTime {
    ano: u16,
    mes: u16,
    dia_semana: u16,
    dia: u16,
    hora: u16,
    minuto: u16,
    segundo: u16,
    milissegundo: u16,
}

unsafe extern "system" {
    fn FileTimeToSystemTime(entrada: *const FileTime, saida: *mut SystemTime) -> i32;
    fn SystemTimeToTzSpecificLocalTime(
        fuso: *const std::ffi::c_void,
        utc: *const SystemTime,
        local: *mut SystemTime,
    ) -> i32;
}

/// Data local (dia, mes, ano) de um instante em segundos Unix UTC.
pub fn data_local_de_unix(segundos: i64) -> Option<(u8, u8, u16)> {
    let ticks = segundos
        .checked_add(11_644_473_600)?
        .checked_mul(10_000_000)?;
    let filetime = FileTime {
        baixo: (ticks as u64 & 0xFFFF_FFFF) as u32,
        alto: (ticks as u64 >> 32) as u32,
    };
    let mut utc = SystemTime::default();
    // SAFETY: as duas estruturas sao locais e validas durante a chamada.
    let ok = unsafe { FileTimeToSystemTime(&filetime, &mut utc) };
    if ok == 0 {
        return None;
    }
    let mut local = SystemTime::default();
    // SAFETY: o fuso nulo usa o fuso atual e as estruturas sao locais.
    let ok = unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) };
    if ok == 0 {
        return None;
    }
    Some((local.dia as u8, local.mes as u8, local.ano))
}

#[cfg(test)]
mod test {
    use super::data_local_de_unix;

    // O relogio atual vira uma data valida no fuso local.
    #[test]
    fn devolve_data_plausivel_para_agora() {
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("relogio")
            .as_secs() as i64;
        let (dia, mes, ano) = data_local_de_unix(agora).expect("data local");
        assert!(ano >= 2024);
        assert!((1..=12).contains(&mes));
        assert!((1..=31).contains(&dia));
    }
}
