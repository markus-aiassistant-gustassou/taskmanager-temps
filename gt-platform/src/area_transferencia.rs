//! Cópia de texto para a área de transferência do Windows.

use std::ffi::c_void;
use std::iter::once;
use std::ptr::null_mut;

const GMEM_MOVEABLE: u32 = 0x0002;
const CF_UNICODETEXT: u32 = 13;

unsafe extern "system" {
    fn OpenClipboard(falta_janela: *mut c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(formato: u32, dados: *mut c_void) -> *mut c_void;
    fn GlobalAlloc(quantidade: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(memoria: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(memoria: *mut c_void) -> i32;
    fn GlobalFree(memoria: *mut c_void) -> *mut c_void;
}

/// Copia o texto para a área de transferência; falso quando o Windows recusa.
pub fn copiar_texto(texto: &str) -> bool {
    let largo: Vec<u16> = texto.encode_utf16().chain(once(0)).collect();
    // SAFETY: os ponteiros abaixo vêm das chamadas do Windows com os tamanhos
    // pedidos aqui; a memória só passa a ser do sistema quando SetClipboardData
    // a aceita, e antes disso é liberada em todos os caminhos de falha.
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return false;
        }
        let mut ok = false;
        if EmptyClipboard() != 0 {
            let memoria = GlobalAlloc(GMEM_MOVEABLE, largo.len() * 2);
            if !memoria.is_null() {
                let destino = GlobalLock(memoria) as *mut u16;
                if destino.is_null() {
                    GlobalFree(memoria);
                } else {
                    std::ptr::copy_nonoverlapping(largo.as_ptr(), destino, largo.len());
                    GlobalUnlock(memoria);
                    ok = !SetClipboardData(CF_UNICODETEXT, memoria).is_null();
                    if !ok {
                        GlobalFree(memoria);
                    }
                }
            }
        }
        CloseClipboard();
        ok
    }
}
