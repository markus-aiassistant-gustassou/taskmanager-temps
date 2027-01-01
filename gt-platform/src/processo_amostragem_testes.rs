//! Testes da amostragem de processos.

use super::*;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type WndProc = unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClassW {
    estilo: u32,
    procedimento: Option<WndProc>,
    extra_classe: i32,
    extra_janela: i32,
    instancia: *mut c_void,
    icone: *mut c_void,
    cursor: *mut c_void,
    pincel: *mut c_void,
    menu: *const u16,
    nome_classe: *const u16,
}

unsafe extern "system" {
    fn GetModuleHandleW(nome: *const u16) -> *mut c_void;
    fn RegisterClassW(classe: *const WndClassW) -> u16;
    fn CreateWindowExW(
        e: u32,
        c: *const u16,
        t: *const u16,
        s: u32,
        x: i32,
        y: i32,
        l: i32,
        a: i32,
        p: *mut c_void,
        m: *mut c_void,
        i: *mut c_void,
        q: *mut c_void,
    ) -> *mut c_void;
    fn DestroyWindow(j: *mut c_void) -> i32;
    fn UnregisterClassW(c: *const u16, i: *mut c_void) -> i32;
    fn DefWindowProcW(j: *mut c_void, m: u32, w: usize, l: isize) -> isize;
    fn IsWindowVisible(j: *mut c_void) -> i32;
}

/// Procedimento minimo que repassa mensagens ao Windows.
unsafe extern "system" fn procedimento_vazio(
    j: *mut c_void,
    m: u32,
    w: usize,
    l: isize,
) -> isize {
    // SAFETY: repassa a mensagem ao procedimento padrao do Windows.
    unsafe { DefWindowProcW(j, m, w, l) }
}

/// Texto UTF-16 terminado em zero para as chamadas do Windows.
fn para_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

struct JanelaTeste {
    janela: *mut c_void,
    classe: Vec<u16>,
    instancia: *mut c_void,
}

impl Drop for JanelaTeste {
    /// Destroi a janela e desregistra a classe do teste.
    fn drop(&mut self) {
        // SAFETY: a janela e a classe foram criadas por este teste.
        unsafe {
            DestroyWindow(self.janela);
            UnregisterClassW(self.classe.as_ptr(), self.instancia);
        }
    }
}

/// Cria uma janela visivel com titulo para o teste de amostragem.
fn criar_janela(titulo: &str) -> Option<JanelaTeste> {
    let classe = para_wide(&format!("GtTesteJanela{}", std::process::id()));
    // SAFETY: modulo do executavel atual, sem precondicoes.
    let instancia = unsafe { GetModuleHandleW(null()) };
    let wndclass = WndClassW {
        estilo: 0,
        procedimento: Some(procedimento_vazio),
        extra_classe: 0,
        extra_janela: 0,
        instancia,
        icone: null_mut(),
        cursor: null_mut(),
        pincel: null_mut(),
        menu: null(),
        nome_classe: classe.as_ptr(),
    };
    // SAFETY: a estrutura e o nome da classe vivem durante a chamada.
    unsafe { RegisterClassW(&wndclass) };
    let titulo_wide = para_wide(titulo);
    // SAFETY: os textos vivem durante a criacao e o estilo inclui WS_VISIBLE.
    let janela = unsafe {
        CreateWindowExW(
            0,
            classe.as_ptr(),
            titulo_wide.as_ptr(),
            0x10CF_0000,
            0,
            0,
            320,
            120,
            null_mut(),
            null_mut(),
            instancia,
            null_mut(),
        )
    };
    if janela.is_null() {
        // SAFETY: a classe acabou de ser registrada e nao sera usada.
        unsafe { UnregisterClassW(classe.as_ptr(), instancia) };
        return None;
    }
    Some(JanelaTeste {
        janela,
        classe,
        instancia,
    })
}

// O mapa de janelas preenche titulo e handle mesmo no caminho com retrato.
#[test]
fn mapa_preenche_titulo_e_janela() {
    let titulo = format!("Janela de teste {}", std::process::id());
    let Some(teste) = criar_janela(&titulo) else {
        return;
    };
    let mut janelas = HashMap::new();
    janelas.insert(std::process::id(), teste.janela as usize);
    let mut janela = 0usize;
    let mut titulo_lido = String::new();
    let mut status = "Em execução".to_string();
    aplicar_janelas(
        &janelas,
        std::process::id(),
        &mut janela,
        &mut titulo_lido,
        &mut status,
    );
    assert_eq!(janela, teste.janela as usize);
    assert_eq!(titulo_lido, titulo);
    assert_eq!(status, "Em execução");
}

// Com area de trabalho interativa, a amostra completa traz a janela e o titulo.
#[test]
fn amostra_preenche_titulo_da_janela() {
    let titulo = format!("Janela de teste {}", std::process::id());
    let Some(teste) = criar_janela(&titulo) else {
        return;
    };
    // SAFETY: handle valido criado por este teste.
    if unsafe { IsWindowVisible(teste.janela) } == 0 {
        eprintln!("sessao sem area de trabalho visivel; amostragem real pulada");
        return;
    }
    let mut sampler = ProcessoSampler::new();
    let opcoes = OpcoesAmostra {
        completa: true,
        incluir_pdh: true,
        ..Default::default()
    };
    let (itens, _) = sampler.amostrar(opcoes);
    let atual = itens
        .iter()
        .find(|item| item.pid == std::process::id())
        .expect("processo atual ausente");
    assert_eq!(atual.janela_principal, Some(teste.janela as usize));
    assert_eq!(atual.titulo_janela, titulo);
    sampler.pausar_rede();
}
