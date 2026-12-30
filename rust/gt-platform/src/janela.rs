//! Tema do sistema, moldura escura e foco da janela principal.

use std::ffi::c_void;

use crate::registro::{ChaveRegistro, RaizRegistro};

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        janela: *mut c_void,
        atributo: u32,
        valor: *const c_void,
        tamanho: u32,
    ) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(janela: *mut c_void, pid: *mut u32) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcessId() -> u32;
}

/// Interpreta o valor de AppsUseLightTheme: zero e tema escuro.
fn escuro_pelo_valor(valor: Option<u32>) -> bool {
    valor == Some(0)
}

/// Verdadeiro quando o Windows esta no tema escuro para aplicativos.
pub fn tema_do_sistema_escuro() -> bool {
    let chave = ChaveRegistro::abrir_em(
        RaizRegistro::Usuario,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
    );
    let valor = chave.and_then(|chave| chave.dword("AppsUseLightTheme"));
    escuro_pelo_valor(valor)
}

/// Aplica a moldura escura (ou clara) na janela; falha nao quebra o aplicativo.
pub fn aplicar_modo_escuro_na_moldura(janela: isize, escuro: bool) -> bool {
    if janela == 0 {
        return false;
    }
    let valor: i32 = if escuro { 1 } else { 0 };
    // SAFETY: a janela veio de um HWND valido e o valor vive durante a chamada.
    let retorno = unsafe {
        DwmSetWindowAttribute(
            janela as *mut c_void,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &valor as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        )
    };
    retorno == 0
}

/// Diz se a janela em primeiro plano pertence a este processo.
///
/// Devolve `None` quando nao ha janela em primeiro plano, como no C#.
pub fn primeiro_plano_e_do_processo_atual() -> Option<bool> {
    // SAFETY: consulta simples de estado do sistema.
    let frente = unsafe { GetForegroundWindow() };
    if frente.is_null() {
        return None;
    }
    let mut pid: u32 = 0;
    // SAFETY: a janela e o ponteiro de pid sao validos durante a chamada.
    unsafe {
        GetWindowThreadProcessId(frente, &mut pid);
    }
    // SAFETY: consulta simples do proprio pid.
    let proprio = unsafe { GetCurrentProcessId() };
    Some(pid == proprio)
}

#[cfg(test)]
mod test {
    use super::*;

    // Zero no registro significa tema escuro; ausente ou diferente e claro.
    #[test]
    fn interpreta_tema_pelo_registro() {
        assert!(escuro_pelo_valor(Some(0)));
        assert!(!escuro_pelo_valor(Some(1)));
        assert!(!escuro_pelo_valor(None));
    }

    // Sem janela, aplicar a moldura apenas devolve falso.
    #[test]
    fn moldura_sem_janela_nao_falha() {
        assert!(!aplicar_modo_escuro_na_moldura(0, true));
        assert!(!aplicar_modo_escuro_na_moldura(0, false));
    }

    // As consultas reais respondem sem entrar em panico.
    #[test]
    fn consultas_reais_respondem() {
        let escuro = tema_do_sistema_escuro();
        let foco = primeiro_plano_e_do_processo_atual();
        eprintln!("temaEscuro={escuro} foco={foco:?}");
    }
}
