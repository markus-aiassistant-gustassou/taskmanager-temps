//! Barra de titulo, duplo clique e tamanho minimo da janela principal.

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU64, Ordering};

const GWLP_WNDPROC: i32 = -4;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_LBUTTONDOWN: u32 = 0x0201;
const SW_RESTORE: i32 = 9;
const SW_MAXIMIZE: i32 = 3;
/// Altura da barra de titulo desenhada pelo app, espelho de main.slint.
const ALTURA_BARRA_TITULO: i32 = 46;
/// Intervalo entre dois cliques para valer como duplo clique, em milissegundos.
const INTERVALO_DUPLO_CLIQUE_MS: u64 = 500;

/// Tamanho minimo pedido pelo app, em pixels logicos.
static LARGURA_MINIMA: AtomicI32 = AtomicI32::new(720);
static ALTURA_MINIMA: AtomicI32 = AtomicI32::new(480);
static PROCEDIMENTO_ORIGINAL: AtomicIsize = AtomicIsize::new(0);
/// Ultimo clique na barra de titulo guardado para reconhecer o duplo clique.
static ULTIMO_CLIQUE_X: AtomicI32 = AtomicI32::new(-1000);
static ULTIMO_CLIQUE_Y: AtomicI32 = AtomicI32::new(-1000);
static ULTIMO_CLIQUE_TEMPO: AtomicU64 = AtomicU64::new(0);

#[repr(C)]
struct Ponto {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Retangulo {
    esquerda: i32,
    topo: i32,
    direita: i32,
    baixo: i32,
}

#[repr(C)]
struct MinMaxInfo {
    reservado: Ponto,
    tamanho_maximo: Ponto,
    posicao_maxima: Ponto,
    tamanho_minimo: Ponto,
    tamanho_maximo_permitido: Ponto,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetClientRect(janela: *mut c_void, retangulo: *mut Retangulo) -> i32;
    fn GetDpiForWindow(janela: *mut c_void) -> u32;
    fn IsZoomed(janela: *mut c_void) -> i32;
    fn ShowWindow(janela: *mut c_void, comando: i32) -> i32;
    fn GetWindowLongPtrW(janela: *mut c_void, indice: i32) -> isize;
    fn SetWindowLongPtrW(janela: *mut c_void, indice: i32, valor: isize) -> isize;
    fn CallWindowProcW(
        anterior: isize,
        janela: *mut c_void,
        mensagem: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
    fn DefWindowProcW(janela: *mut c_void, mensagem: u32, wparam: usize, lparam: isize) -> isize;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTickCount64() -> u64;
}

/// Fator de escala da janela (96 DPI equivale a 1.0).
fn fator_dpi(janela: *mut c_void) -> f64 {
    // SAFETY: a janela e um HWND valido desta mensagem.
    let dpi = unsafe { GetDpiForWindow(janela) };
    if dpi == 0 {
        1.0
    } else {
        dpi as f64 / 96.0
    }
}

/// Verdadeiro quando o ponto cai na barra de titulo fora da busca e dos botoes.
/// As medidas espelham a barra de 46 px e a busca de gt-app/ui/main.slint.
/// Sem fator de DPI, fica so para comparar com `zona_titulo_em` nos testes.
#[cfg(test)]
fn zona_titulo(x: i32, y: i32, largura: i32) -> bool {
    zona_titulo_em(x, y, largura, 1.0)
}

/// Como `zona_titulo`, convertendo coordenadas e largura fisicas pelo fator de DPI.
fn zona_titulo_em(x: i32, y: i32, largura: i32, fator: f64) -> bool {
    let fator = if fator > 0.0 { fator } else { 1.0 };
    let x = x as f64 / fator;
    let y = y as f64 / fator;
    let largura = largura as f64 / fator;
    if y < 0.0 || y >= ALTURA_BARRA_TITULO as f64 || largura <= 0.0 {
        return false;
    }
    if x >= largura - 138.0 {
        return false;
    }
    let largura_busca = if largura > 874.0 {
        480.0
    } else if largura > 594.0 {
        largura - 394.0
    } else {
        200.0
    };
    let busca_x = 240.0 + (largura - 378.0 - largura_busca) / 2.0;
    if (7.0..39.0).contains(&y) && x >= busca_x - 2.0 && x < busca_x + largura_busca + 2.0 {
        return false;
    }
    true
}

/// Verdadeiro quando dois cliques seguidos contam como duplo clique.
fn eh_duplo_clique(x: i32, y: i32, agora: u64, anterior: (i32, i32, u64)) -> bool {
    let (ax, ay, at) = anterior;
    at != 0
        && agora.saturating_sub(at) <= INTERVALO_DUPLO_CLIQUE_MS
        && (x - ax).abs() <= 4
        && (y - ay).abs() <= 4
}

/// Trata o tamanho minimo da janela e repassa o resto ao procedimento anterior.
unsafe extern "system" fn procedimento_minimo(
    janela: *mut c_void,
    mensagem: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if mensagem == WM_LBUTTONDOWN {
        let x = (lparam & 0xFFFF) as i16 as i32;
        let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
        let mut retangulo = Retangulo {
            esquerda: 0,
            topo: 0,
            direita: 0,
            baixo: 0,
        };
        // SAFETY: o retangulo local tem o tamanho que a chamada preenche.
        let ok = unsafe { GetClientRect(janela, &mut retangulo) };
        if ok != 0
            && zona_titulo_em(
                x,
                y,
                retangulo.direita - retangulo.esquerda,
                fator_dpi(janela),
            )
        {
            // SAFETY: GetTickCount64 apenas le o relogio do sistema.
            let agora = unsafe { GetTickCount64() };
            let anterior = (
                ULTIMO_CLIQUE_X.load(Ordering::Relaxed),
                ULTIMO_CLIQUE_Y.load(Ordering::Relaxed),
                ULTIMO_CLIQUE_TEMPO.load(Ordering::Relaxed),
            );
            ULTIMO_CLIQUE_X.store(x, Ordering::Relaxed);
            ULTIMO_CLIQUE_Y.store(y, Ordering::Relaxed);
            ULTIMO_CLIQUE_TEMPO.store(agora, Ordering::Relaxed);
            if eh_duplo_clique(x, y, agora, anterior) {
                ULTIMO_CLIQUE_TEMPO.store(0, Ordering::Relaxed);
                // SAFETY: o handle e o da janela do app nesta mensagem.
                unsafe {
                    if IsZoomed(janela) != 0 {
                        ShowWindow(janela, SW_RESTORE);
                    } else {
                        ShowWindow(janela, SW_MAXIMIZE);
                    }
                }
                return 0;
            }
        }
    }
    let anterior = PROCEDIMENTO_ORIGINAL.load(Ordering::Relaxed);
    let resultado = if anterior != 0 {
        // SAFETY: o procedimento anterior foi guardado ao instalar o gancho.
        unsafe { CallWindowProcW(anterior, janela, mensagem, wparam, lparam) }
    } else {
        // SAFETY: repassa ao procedimento padrao do Windows.
        unsafe { DefWindowProcW(janela, mensagem, wparam, lparam) }
    };
    if mensagem == WM_GETMINMAXINFO && lparam != 0 {
        // SAFETY: o Windows entrega um MINMAXINFO valido durante a mensagem.
        let info = lparam as *mut MinMaxInfo;
        let fator = fator_dpi(janela);
        // SAFETY: o ponteiro foi verificado acima e pertence a esta mensagem.
        unsafe {
            (*info).tamanho_minimo.x =
                (LARGURA_MINIMA.load(Ordering::Relaxed) as f64 * fator) as i32;
            (*info).tamanho_minimo.y =
                (ALTURA_MINIMA.load(Ordering::Relaxed) as f64 * fator) as i32;
        }
    }
    resultado
}

/// Garante que a janela nao fique menor que o tamanho informado em pixels logicos.
pub fn limitar_tamanho_minimo(janela: isize, largura: i32, altura: i32) -> bool {
    if janela == 0 {
        return false;
    }
    let endereco = janela as *mut c_void;
    // SAFETY: leitura simples do procedimento atual da janela.
    let atual = unsafe { GetWindowLongPtrW(endereco, GWLP_WNDPROC) };
    let novo = procedimento_minimo as *const () as isize;
    if atual == novo {
        return true;
    }
    LARGURA_MINIMA.store(largura.max(1), Ordering::Relaxed);
    ALTURA_MINIMA.store(altura.max(1), Ordering::Relaxed);
    // SAFETY: grava o gancho e guarda o procedimento anterior para repassar.
    let anterior = unsafe { SetWindowLongPtrW(endereco, GWLP_WNDPROC, novo) };
    if anterior == 0 {
        return false;
    }
    PROCEDIMENTO_ORIGINAL.store(anterior, Ordering::Relaxed);
    true
}

#[cfg(test)]
mod test {
    use super::*;

    // A zona do duplo clique cobre a barra fora da busca e dos botoes.
    #[test]
    fn zona_titulo_exclui_busca_e_botoes() {
        assert!(zona_titulo(100, 23, 940));
        assert!(zona_titulo(780, 23, 940));
        assert!(!zona_titulo(100, 46, 940));
        assert!(!zona_titulo(400, 23, 940));
        assert!(!zona_titulo(900, 23, 940));
    }

    // Em 125% e 150%, a classificacao usa o fator de DPI e nao as medidas fisicas.
    #[test]
    fn zona_titulo_aplica_fator_de_dpi() {
        assert!(zona_titulo(100, 23, 940));
        // Em 125%, y=50 fisico equivale a 40 logicos, dentro da barra de 46.
        assert!(zona_titulo_em(100, 50, 1175, 1.25));
        assert!(!zona_titulo(100, 50, 1175));
        // O limite inferior da barra acompanha a escala.
        assert!(zona_titulo_em(100, 57, 1175, 1.25));
        assert!(!zona_titulo_em(100, 58, 1175, 1.25));
        // Busca e botoes continuam fora da zona de duplo clique em 125%.
        assert!(!zona_titulo_em(600, 25, 1175, 1.25));
        assert!(!zona_titulo_em(1100, 25, 1175, 1.25));
        // Em 150%, y=60 fisico equivale a 40 logicos.
        assert!(zona_titulo_em(100, 60, 1410, 1.5));
        assert!(!zona_titulo(100, 60, 1410));
        // Fator invalido ou zero cai para 100%.
        assert!(zona_titulo_em(100, 23, 940, 0.0));
    }

    // Dois cliques contam como duplo clique so perto no tempo e no lugar.
    #[test]
    fn duplo_clique_exige_proximidade() {
        assert!(eh_duplo_clique(100, 23, 1_400, (100, 23, 1_000)));
        assert!(eh_duplo_clique(103, 25, 1_500, (100, 23, 1_000)));
        assert!(!eh_duplo_clique(100, 23, 1_501, (100, 23, 1_000)));
        assert!(!eh_duplo_clique(120, 23, 1_400, (100, 23, 1_000)));
        assert!(!eh_duplo_clique(100, 23, 1_400, (100, 23, 0)));
    }
}
