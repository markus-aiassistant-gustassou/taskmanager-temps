//! Leitura e restauração do retângulo salvo da janela principal.

use std::ffi::c_void;
use std::ptr::null_mut;

const MONITOR_DEFAULTTONULL: u32 = 0;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;

#[repr(C)]
struct Retangulo {
    esquerda: i32,
    topo: i32,
    direita: i32,
    baixo: i32,
}

#[repr(C)]
struct Ponto {
    x: i32,
    y: i32,
}

unsafe extern "system" {
    fn GetWindowRect(janela: *mut c_void, retangulo: *mut Retangulo) -> i32;
    fn IsZoomed(janela: *mut c_void) -> i32;
    fn MonitorFromPoint(ponto: Ponto, bandeira: u32) -> *mut c_void;
    fn SetWindowPos(
        janela: *mut c_void,
        depois: *mut c_void,
        x: i32,
        y: i32,
        largura: i32,
        altura: i32,
        bandeiras: u32,
    ) -> i32;
}

/// Retângulo atual da janela como (x, y, largura, altura); None quando maximizada.
pub fn retangulo_atual(janela: isize) -> Option<(i32, i32, i32, i32)> {
    if janela == 0 {
        return None;
    }
    // SAFETY: o handle vem da janela criada pelo app e o retângulo é uma
    // estrutura de quatro inteiros que o Windows preenche por completo.
    unsafe {
        let alvo = janela as *mut c_void;
        if IsZoomed(alvo) != 0 {
            return None;
        }
        let mut retangulo = Retangulo {
            esquerda: 0,
            topo: 0,
            direita: 0,
            baixo: 0,
        };
        if GetWindowRect(alvo, &mut retangulo) == 0 {
            return None;
        }
        Some((
            retangulo.esquerda,
            retangulo.topo,
            retangulo.direita - retangulo.esquerda,
            retangulo.baixo - retangulo.topo,
        ))
    }
}

/// Verdadeiro quando o ponto cai dentro de algum monitor ligado.
pub fn ponto_em_monitor(x: i32, y: i32) -> bool {
    // SAFETY: MonitorFromPoint só consulta o ponto; nenhum ponteiro é tocado.
    unsafe { !MonitorFromPoint(Ponto { x, y }, MONITOR_DEFAULTTONULL).is_null() }
}

/// Move e redimensiona a janela para o retângulo salvo, se ele estiver visível.
pub fn restaurar(janela: isize, x: i32, y: i32, largura: i32, altura: i32) -> bool {
    if janela == 0 || !ponto_em_monitor(x, y) {
        return false;
    }
    // SAFETY: o handle é o da janela do app; as bandeiras mantêm a ordem Z
    // e não ativam a janela durante a restauração.
    unsafe {
        SetWindowPos(
            janela as *mut c_void,
            null_mut(),
            x,
            y,
            largura,
            altura,
            SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0
    }
}
