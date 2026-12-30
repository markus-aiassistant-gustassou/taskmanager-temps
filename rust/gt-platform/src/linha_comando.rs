//! Linha de comando de um processo pela classe 60 do NT.
//!
//! O texto pode conter argumentos sensiveis e nunca deve ser gravado em log.

use crate::processo_nativo::{abrir_processo, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};

unsafe extern "system" {
    fn NtQueryInformationProcess(
        handle: *mut std::ffi::c_void,
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
    fn ReadProcessMemory(
        handle: *mut std::ffi::c_void,
        endereco: *const std::ffi::c_void,
        buffer: *mut u8,
        tamanho: usize,
        lidos: *mut usize,
    ) -> i32;
}

/// Linha de comando do processo, ou `None` quando o Windows nega o acesso.
pub fn obter_linha_comando(pid: u32) -> Option<String> {
    if pid == std::process::id() {
        let linha = std::env::args_os()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<String>>()
            .join(" ");
        if !linha.is_empty() {
            return Some(linha);
        }
    }
    if pid == 0 {
        return None;
    }
    let handle = abrir_processo(pid, PROCESS_QUERY_INFORMATION | PROCESS_VM_READ)?;
    let mut cabeca = vec![0u8; 16];
    let mut retorno: u32 = 0;
    // SAFETY: o buffer tem 16 bytes para a cabeca retornada pela classe 60.
    let status = unsafe {
        NtQueryInformationProcess(
            handle.bruto(),
            60,
            cabeca.as_mut_ptr(),
            cabeca.len() as u32,
            &mut retorno,
        )
    };
    if status != 0 || retorno < 16 {
        return None;
    }
    let comprimento = u16::from_le_bytes([cabeca[0], cabeca[1]]) as usize;
    let mut bytes_ponteiro = [0u8; 8];
    bytes_ponteiro.copy_from_slice(&cabeca[8..16]);
    let ponteiro = u64::from_le_bytes(bytes_ponteiro) as usize;
    if ponteiro == 0 || comprimento == 0 || comprimento > 32766 {
        return None;
    }
    let mut texto = vec![0u8; comprimento];
    let mut lidos: usize = 0;
    // SAFETY: endereco e comprimento vieram da classe 60 e o destino tem
    // exatamente esse tamanho.
    let ok = unsafe {
        ReadProcessMemory(
            handle.bruto(),
            ponteiro as *const std::ffi::c_void,
            texto.as_mut_ptr(),
            comprimento,
            &mut lidos,
        )
    };
    if ok == 0 || lidos == 0 {
        return None;
    }
    let unidades: Vec<u16> = texto[..lidos]
        .chunks_exact(2)
        .map(|par| u16::from_le_bytes([par[0], par[1]]))
        .collect();
    let texto = String::from_utf16_lossy(&unidades);
    let texto = texto.trim_end_matches('\0');
    if texto.is_empty() {
        None
    } else {
        Some(texto.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::obter_linha_comando;

    // A linha de comando do proprio processo de teste esta disponivel.
    #[test]
    fn linha_do_processo_atual() {
        let linha = obter_linha_comando(std::process::id()).expect("linha atual");
        assert!(!linha.is_empty());
    }

    // PID inexistente devolve None sem erro.
    #[test]
    fn linha_de_pid_inexistente() {
        assert_eq!(obter_linha_comando(999_999), None);
    }
}
