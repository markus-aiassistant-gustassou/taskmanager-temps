//! Conta e arquitetura de um processo pelo token e pelo Wow64.

use std::ffi::c_void;

use crate::hawk::winapi::{invalido, Handle};
use crate::processo_nativo::{abrir_processo, decodificar_cstring, u64_em, HandleGuard, PROCESS_QUERY_LIMITED_INFORMATION};

unsafe extern "system" {
    fn IsWow64Process2(handle: Handle, maquina_processo: *mut u16, maquina_nativa: *mut u16) -> i32;
    fn OpenProcessToken(handle: Handle, acesso: u32, token: *mut Handle) -> i32;
    fn GetTokenInformation(
        handle: Handle,
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
    fn LookupAccountSidW(
        sistema: *const u16,
        sid: *const c_void,
        nome: *mut u16,
        tamanho_nome: *mut u32,
        dominio: *mut u16,
        tamanho_dominio: *mut u32,
        uso: *mut i32,
    ) -> i32;
}

const TOKEN_QUERY: u32 = 0x0008;

/// Dominio e nome crus da conta do processo, sem traducao.
pub fn obter_conta(pid: u32) -> (String, String) {
    if pid == 0 || pid == 4 {
        return ("NT AUTHORITY".to_string(), "SYSTEM".to_string());
    }
    let vazio = (String::new(), String::new());
    let Some(handle) = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION) else {
        return vazio;
    };
    let mut token: Handle = std::ptr::null_mut();
    // SAFETY: o handle do processo esta aberto e o token sai pela variavel.
    let ok = unsafe { OpenProcessToken(handle.bruto(), TOKEN_QUERY, &mut token) };
    if ok == 0 || invalido(token) {
        return vazio;
    }
    let token_guard = HandleGuard::novo(token);
    let mut tamanho: u32 = 0;
    // SAFETY: buffer nulo consulta o tamanho necessario do TokenUser.
    unsafe {
        GetTokenInformation(token_guard.bruto(), 1, std::ptr::null_mut(), 0, &mut tamanho);
    }
    if tamanho == 0 {
        return vazio;
    }
    let mut buffer = vec![0u8; tamanho as usize];
    let mut retorno: u32 = 0;
    // SAFETY: o buffer tem o tamanho informado pela primeira chamada.
    let ok = unsafe {
        GetTokenInformation(
            token_guard.bruto(),
            1,
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            &mut retorno,
        )
    };
    if ok == 0 {
        return vazio;
    }
    let ponteiro_sid = u64_em(&buffer, 0) as usize;
    if ponteiro_sid == 0 {
        return vazio;
    }
    let mut nome = vec![0u16; 256];
    let mut dominio = vec![0u16; 256];
    let mut tamanho_nome: u32 = 256;
    let mut tamanho_dominio: u32 = 256;
    let mut uso: i32 = 0;
    // SAFETY: o SID aponta para dentro do buffer acima, vivo durante a chamada.
    let ok = unsafe {
        LookupAccountSidW(
            std::ptr::null(),
            ponteiro_sid as *const c_void,
            nome.as_mut_ptr(),
            &mut tamanho_nome,
            dominio.as_mut_ptr(),
            &mut tamanho_dominio,
            &mut uso,
        )
    };
    if ok == 0 {
        return vazio;
    }
    (
        decodificar_cstring(&dominio),
        decodificar_cstring(&nome),
    )
}

/// Usuario do processo ja traduzido para os nomes conhecidos.
pub fn obter_usuario(pid: u32) -> String {
    let (dominio, nome) = obter_conta(pid);
    gt_core::calculos::traduzir_usuario(&dominio, &nome)
}

/// Arquitetura do processo, como `x64` ou `x86`.
pub fn obter_arquitetura(pid: u32) -> String {
    if pid <= 4 {
        return "x64".to_string();
    }
    let Some(handle) = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION) else {
        return String::new();
    };
    let mut maquina_processo: u16 = 0;
    let mut maquina_nativa: u16 = 0;
    // SAFETY: as duas variaveis locais recebem as maquinas do processo.
    let ok = unsafe {
        IsWow64Process2(handle.bruto(), &mut maquina_processo, &mut maquina_nativa)
    };
    if ok == 0 {
        return String::new();
    }
    let alvo = if maquina_processo != 0 {
        maquina_processo
    } else {
        maquina_nativa
    };
    match alvo {
        0x014C => "x86".to_string(),
        0xAA64 => "ARM64".to_string(),
        0x01C0 => "ARM".to_string(),
        _ => "x64".to_string(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // A conta dos PIDs especiais e o caminho do processo atual seguem o C#.
    #[test]
    fn conta_especial_e_caminho_atual() {
        assert_eq!(obter_conta(0), ("NT AUTHORITY".to_string(), "SYSTEM".to_string()));
        let caminho = crate::processo_nativo::obter_caminho_completo(std::process::id()).expect("caminho atual");
        assert!(caminho.to_lowercase().ends_with(".exe"), "{caminho}");
    }
}
