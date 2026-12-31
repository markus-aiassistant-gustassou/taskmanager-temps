//! Linha de comando de um processo pela classe 60 do NT.
//!
//! O texto pode conter argumentos sensiveis e nunca deve ser gravado em log.

use crate::processo_nativo::{abrir_processo, PROCESS_QUERY_LIMITED_INFORMATION};

unsafe extern "system" {
    fn NtQueryInformationProcess(
        handle: *mut std::ffi::c_void,
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
}

const LIMITE_BYTES: u32 = 128 * 1024;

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
    let handle = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let mut retorno: u32 = 0;
    // SAFETY: a primeira consulta mede o tamanho necessario, com buffer nulo.
    let status = unsafe {
        NtQueryInformationProcess(
            handle.bruto(),
            60,
            std::ptr::null_mut(),
            0,
            &mut retorno,
        )
    };
    let _ = status;
    if retorno < 16 || retorno > LIMITE_BYTES {
        return None;
    }
    let mut buffer = vec![0u64; (retorno as usize).div_ceil(8)];
    let bytes_len = buffer.len() * 8;
    let mut retorno2: u32 = 0;
    // SAFETY: o buffer tem tamanho suficiente em bytes e alinhamento de u64.
    let status = unsafe {
        NtQueryInformationProcess(
            handle.bruto(),
            60,
            buffer.as_mut_ptr() as *mut u8,
            bytes_len as u32,
            &mut retorno2,
        )
    };
    let _ = retorno2;
    if status < 0 {
        return None;
    }
    let bytes = unsafe {
        std::slice::from_raw_parts(buffer.as_ptr() as *const u8, bytes_len)
    };
    let texto = decodificar_unicode_string(bytes)?;
    let texto = texto.trim_end_matches('\0');
    if texto.is_empty() {
        None
    } else {
        Some(texto.to_string())
    }
}

/// Decodifica a UNICODE_STRING e a cadeia contida no mesmo buffer da consulta.
fn decodificar_unicode_string(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 16 {
        return None;
    }
    let comprimento = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    let mut ponteiro_bytes = [0u8; 8];
    ponteiro_bytes.copy_from_slice(&bytes[8..16]);
    let ponteiro = u64::from_le_bytes(ponteiro_bytes) as usize;
    if comprimento == 0 || comprimento % 2 != 0 || comprimento > 65534 {
        return None;
    }
    let base = bytes.as_ptr() as usize;
    let fim = base.checked_add(bytes.len())?;
    let termino = ponteiro.checked_add(comprimento)?;
    if ponteiro < base || termino > fim {
        return None;
    }
    let inicio = ponteiro - base;
    let unidades: Vec<u16> = bytes[inicio..inicio + comprimento]
        .chunks_exact(2)
        .map(|par| u16::from_le_bytes([par[0], par[1]]))
        .collect();
    Some(String::from_utf16_lossy(&unidades))
}

#[cfg(test)]
mod test {
    use super::{decodificar_unicode_string, obter_linha_comando};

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

    // A UNICODE_STRING aponta para a cadeia dentro do proprio buffer.
    #[test]
    fn le_unicode_string_no_buffer() {
        let texto = "app.exe /flag";
        let unidades: Vec<u16> = texto.encode_utf16().collect();
        let mut bytes = vec![0u8; 16 + unidades.len() * 2];
        bytes[0..2].copy_from_slice(&((unidades.len() * 2) as u16).to_le_bytes());
        let ponteiro = bytes.as_ptr() as usize + 16;
        bytes[8..16].copy_from_slice(&(ponteiro as u64).to_le_bytes());
        for (indice, unidade) in unidades.iter().enumerate() {
            let base = 16 + indice * 2;
            bytes[base..base + 2].copy_from_slice(&unidade.to_le_bytes());
        }
        assert_eq!(decodificar_unicode_string(&bytes).as_deref(), Some(texto));
    }
}
