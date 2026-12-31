//! Velocidade atual da CPU pela informacao de energia do Windows.

use crate::registro;

unsafe extern "system" {
    fn GetActiveProcessorCount(grupo: u16) -> u32;
}

#[link(name = "powrprof")]
unsafe extern "system" {
    fn CallNtPowerInformation(
        nivel: i32,
        entrada: *mut std::ffi::c_void,
        tamanho_entrada: u32,
        saida: *mut std::ffi::c_void,
        tamanho_saida: u32,
    ) -> u32;
}

/// Frequencia atual da CPU em GHz pelo `CallNtPowerInformation` nivel 11.
///
/// Cada processador logico ocupa seis inteiros de 32 bits; o terceiro e a
/// frequencia atual em MHz. Devolve `None` quando a chamada falha.
pub fn velocidade_cpu_ghz() -> Option<f64> {
    // SAFETY: GetActiveProcessorCount nao tem precondicoes para o grupo all.
    let quantidade = unsafe { GetActiveProcessorCount(0xFFFF) }.max(1) as usize;
    let mut info = vec![0u32; 6 * quantidade];
    // SAFETY: o vetor tem 6 inteiros por processador logico e vive durante a chamada.
    let retorno = unsafe {
        CallNtPowerInformation(
            11,
            std::ptr::null_mut(),
            0,
            info.as_mut_ptr() as *mut std::ffi::c_void,
            (info.len() * std::mem::size_of::<u32>()) as u32,
        )
    };
    if retorno != 0 {
        return None;
    }
    let mut maior: u32 = 0;
    let mut indice = 2usize;
    while indice < info.len() {
        maior = maior.max(info[indice]);
        indice += 6;
    }
    if maior == 0 {
        None
    } else {
        Some(maior as f64 / 1000.0)
    }
}

/// Frequencia nominal da CPU gravada no registro, em GHz.
pub fn frequencia_registro_ghz() -> Option<f64> {
    frequencia_registro_mhz().map(|mhz| mhz as f64 / 1000.0)
}

/// Frequencia nominal da CPU gravada no registro, em MHz.
pub fn frequencia_registro_mhz() -> Option<u32> {
    let chave = registro::ChaveRegistro::abrir(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")?;
    chave.dword("~MHz").filter(|mhz| *mhz > 0)
}

/// Maior frequencia maxima informada pela energia do Windows, em MHz.
pub fn frequencia_maxima_mhz() -> Option<u32> {
    // SAFETY: GetActiveProcessorCount nao tem precondicoes para o grupo all.
    let quantidade = unsafe { GetActiveProcessorCount(0xFFFF) }.max(1) as usize;
    let mut info = vec![0u32; 6 * quantidade];
    // SAFETY: o vetor tem 6 inteiros por processador logico e vive durante a chamada.
    let retorno = unsafe {
        CallNtPowerInformation(
            11,
            std::ptr::null_mut(),
            0,
            info.as_mut_ptr() as *mut std::ffi::c_void,
            (info.len() * std::mem::size_of::<u32>()) as u32,
        )
    };
    if retorno != 0 {
        return None;
    }
    let mut maior: u32 = 0;
    let mut indice = 1usize;
    while indice < info.len() {
        maior = maior.max(info[indice]);
        indice += 6;
    }
    if maior == 0 {
        None
    } else {
        Some(maior)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // A velocidade atual ou a do registro responde na maquina de referencia.
    #[test]
    fn velocidade_disponivel() {
        let atual = velocidade_cpu_ghz();
        let registro = frequencia_registro_ghz();
        assert!(
            atual.is_some() || registro.is_some(),
            "sem velocidade da CPU"
        );
        if let Some(ghz) = registro {
            assert!(ghz > 0.5 && ghz < 10.0, "ghz fora do esperado: {ghz}");
        }
    }
}
