//! Tema do sistema, moldura escura e foco da janela principal.

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU64, Ordering};
use std::sync::OnceLock;

use crate::registro::{ChaveRegistro, RaizRegistro};

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const SPI_GETHIGHCONTRAST: u32 = 0x0042;
const HCF_HIGHCONTRASTON: u32 = 0x0000_0001;
const SW_RESTORE: i32 = 9;
const COLOR_WINDOW: i32 = 5;
const COLOR_WINDOWFRAME: i32 = 6;
const COLOR_WINDOWTEXT: i32 = 8;
const COLOR_HIGHLIGHT: i32 = 13;
const COLOR_HIGHLIGHTTEXT: i32 = 14;
const COLOR_GRAYTEXT: i32 = 17;
const GWLP_WNDPROC: i32 = -4;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_LBUTTONDOWN: u32 = 0x0201;
const SW_MAXIMIZE: i32 = 3;
/// Altura da barra de titulo desenhada pelo app, espelho de main.slint.
const ALTURA_BARRA_TITULO: i32 = 46;
/// Intervalo entre dois cliques para valer como duplo clique, em milissegundos.
const INTERVALO_DUPLO_CLIQUE_MS: u64 = 500;
const WM_SETICON: u32 = 0x0080;
const ICON_SMALL: usize = 0;
const ICON_BIG: usize = 1;
const IMAGE_ICON: u32 = 1;
const LR_DEFAULTCOLOR: u32 = 0;
const SM_CXICON: i32 = 11;
const SM_CYICON: i32 = 12;
const SM_CXSMICON: i32 = 49;
const SM_CYSMICON: i32 = 50;

/// Tamanho minimo pedido pelo app, em pixels logicos.
static LARGURA_MINIMA: AtomicI32 = AtomicI32::new(720);
static ALTURA_MINIMA: AtomicI32 = AtomicI32::new(480);
static PROCEDIMENTO_ORIGINAL: AtomicIsize = AtomicIsize::new(0);
/// Ultimo clique na barra de titulo guardado para reconhecer o duplo clique.
static ULTIMO_CLIQUE_X: AtomicI32 = AtomicI32::new(-1000);
static ULTIMO_CLIQUE_Y: AtomicI32 = AtomicI32::new(-1000);
static ULTIMO_CLIQUE_TEMPO: AtomicU64 = AtomicU64::new(0);
static ICONES_JANELA: OnceLock<(isize, isize)> = OnceLock::new();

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
    fn ShowWindow(janela: *mut c_void, comando: i32) -> i32;
    fn IsZoomed(janela: *mut c_void) -> i32;
    fn GetClientRect(janela: *mut c_void, retangulo: *mut Retangulo) -> i32;
    fn SetForegroundWindow(janela: *mut c_void) -> i32;
    fn GetSysColor(indice: i32) -> u32;
    fn SystemParametersInfoW(acao: u32, parametro: u32, dados: *mut c_void, atualizar: u32) -> i32;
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
    fn GetDpiForWindow(janela: *mut c_void) -> u32;
    fn GetSystemMetrics(indice: i32) -> i32;
    fn LoadImageW(
        instancia: *mut c_void,
        nome: *const u16,
        tipo: u32,
        largura: i32,
        altura: i32,
        flags: u32,
    ) -> *mut c_void;
    fn SendMessageW(
        janela: *mut c_void,
        mensagem: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn GetTickCount64() -> u64;
    fn GetModuleHandleW(nome: *const u16) -> *mut c_void;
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

/// Carrega um dos tamanhos do icone embutido no executavel (recurso 1).
fn carregar_icone_do_recurso(largura: i32, altura: i32) -> isize {
    // SAFETY: o modulo atual tem o recurso de icone embutido pela build.
    let instancia = unsafe { GetModuleHandleW(std::ptr::null()) };
    if instancia.is_null() {
        return 0;
    }
    // SAFETY: o recurso 1 e o icone do proprio executavel e o retorno
    // fica vivo enquanto o processo existir.
    let icone = unsafe {
        LoadImageW(
            instancia,
            1 as *const u16,
            IMAGE_ICON,
            largura,
            altura,
            LR_DEFAULTCOLOR,
        )
    };
    icone as isize
}

/// Carrega os icones grande e pequeno uma unica vez por processo.
fn icones_da_janela() -> (isize, isize) {
    *ICONES_JANELA.get_or_init(|| {
        // SAFETY: consulta simples das metricas do sistema.
        let (largura_grande, altura_grande, largura_pequena, altura_pequena) = unsafe {
            (
                GetSystemMetrics(SM_CXICON).max(1),
                GetSystemMetrics(SM_CYICON).max(1),
                GetSystemMetrics(SM_CXSMICON).max(1),
                GetSystemMetrics(SM_CYSMICON).max(1),
            )
        };
        (
            carregar_icone_do_recurso(largura_grande, altura_grande),
            carregar_icone_do_recurso(largura_pequena, altura_pequena),
        )
    })
}

/// Aplica o icone do proprio executavel na barra de tarefas e no Alt+Tab.
pub fn aplicar_icone_na_janela(janela: isize) -> bool {
    if janela == 0 {
        return false;
    }
    let (grande, pequeno) = icones_da_janela();
    let endereco = janela as *mut c_void;
    let mut aplicou = false;
    if grande != 0 {
        // SAFETY: a janela e um HWND valido e o HICON vive ate o fim do processo.
        unsafe {
            SendMessageW(endereco, WM_SETICON, ICON_BIG, grande);
        }
        aplicou = true;
    }
    if pequeno != 0 {
        // SAFETY: a janela e um HWND valido e o HICON vive ate o fim do processo.
        unsafe {
            SendMessageW(endereco, WM_SETICON, ICON_SMALL, pequeno);
        }
        aplicou = true;
    }
    aplicou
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

/// Cores do Windows para o tema de alto contraste, em RGB 0x00RRGGBB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoresSistema {
    /// Fundo de janelas (WindowColor).
    pub janela: u32,
    /// Texto de janelas (WindowTextColor).
    pub texto: u32,
    /// Texto secundario (GrayTextColor).
    pub texto_cinza: u32,
    /// Moldura de janelas (WindowFrameColor).
    pub moldura: u32,
    /// Selecao (HighlightColor).
    pub destaque: u32,
    /// Texto sobre selecao (HighlightTextColor).
    pub destaque_texto: u32,
}

/// Converte um COLORREF (0x00BBGGRR) em RGB (0x00RRGGBB).
fn rgb_de_colorref(valor: u32) -> u32 {
    let vermelho = valor & 0xFF;
    let verde = (valor >> 8) & 0xFF;
    let azul = (valor >> 16) & 0xFF;
    (vermelho << 16) | (verde << 8) | azul
}

/// Le as cores de sistema usadas quando o alto contraste esta ativo.
pub fn cores_do_sistema() -> CoresSistema {
    // SAFETY: GetSysColor apenas le as cores do tema atual.
    unsafe {
        CoresSistema {
            janela: rgb_de_colorref(GetSysColor(COLOR_WINDOW)),
            texto: rgb_de_colorref(GetSysColor(COLOR_WINDOWTEXT)),
            texto_cinza: rgb_de_colorref(GetSysColor(COLOR_GRAYTEXT)),
            moldura: rgb_de_colorref(GetSysColor(COLOR_WINDOWFRAME)),
            destaque: rgb_de_colorref(GetSysColor(COLOR_HIGHLIGHT)),
            destaque_texto: rgb_de_colorref(GetSysColor(COLOR_HIGHLIGHTTEXT)),
        }
    }
}

#[repr(C)]
struct AltoContraste {
    tamanho: u32,
    flags: u32,
    esquema_padrao: *mut u16,
}

/// Verdadeiro quando o Windows esta no modo de alto contraste.
pub fn alto_contraste_ativo() -> bool {
    let mut estado = AltoContraste {
        tamanho: std::mem::size_of::<AltoContraste>() as u32,
        flags: 0,
        esquema_padrao: std::ptr::null_mut(),
    };
    // SAFETY: a estrutura tem o tamanho declarado e vive durante a chamada.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            estado.tamanho,
            &mut estado as *mut AltoContraste as *mut c_void,
            0,
        )
    };
    ok != 0 && (estado.flags & HCF_HIGHCONTRASTON) != 0
}

/// Restaura e traz para frente uma janela pelo handle nativo.
pub fn trazer_para_frente(janela: isize) -> bool {
    if janela == 0 {
        return false;
    }
    // SAFETY: o handle veio de uma janela valida do proprio processo.
    unsafe {
        ShowWindow(janela as *mut c_void, SW_RESTORE);
        SetForegroundWindow(janela as *mut c_void) != 0
    }
}

/// Verdadeiro quando o ponto cai na barra de titulo fora da busca e dos botoes.
/// As medidas espelham a barra de 46 px e a busca de gt-app/ui/main.slint.
fn zona_titulo(x: i32, y: i32, largura: i32) -> bool {
    if y < 0 || y >= ALTURA_BARRA_TITULO || largura <= 0 {
        return false;
    }
    if x >= largura - 138 {
        return false;
    }
    let largura_busca = if largura > 874 {
        480
    } else if largura > 594 {
        largura - 394
    } else {
        200
    };
    let busca_x = 240 + (largura - 378 - largura_busca) / 2;
    if (7..39).contains(&y) && x >= busca_x - 2 && x < busca_x + largura_busca + 2 {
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
        if ok != 0 && zona_titulo(x, y, retangulo.direita - retangulo.esquerda) {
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
        // SAFETY: janela e um HWND valido desta chamada.
        let dpi = unsafe { GetDpiForWindow(janela) };
        let fator = if dpi == 0 { 1.0 } else { dpi as f64 / 96.0 };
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
        assert!(!trazer_para_frente(0));
        assert!(!limitar_tamanho_minimo(0, 720, 480));
    }

    // As consultas reais respondem sem entrar em panico.
    #[test]
    fn consultas_reais_respondem() {
        let escuro = tema_do_sistema_escuro();
        let foco = primeiro_plano_e_do_processo_atual();
        let contraste = alto_contraste_ativo();
        let cores = cores_do_sistema();
        eprintln!("temaEscuro={escuro} foco={foco:?} contraste={contraste} cores={cores:?}");
    }

    // COLORREF (0x00BBGGRR) vira RGB (0x00RRGGBB).
    #[test]
    fn converte_cor_de_sistema() {
        assert_eq!(rgb_de_colorref(0x0000_00FF), 0x00FF_0000);
        assert_eq!(rgb_de_colorref(0x0012_3456), 0x0056_3412);
    }

    // A zona do duplo clique cobre a barra fora da busca e dos botoes.
    #[test]
    fn zona_titulo_exclui_busca_e_botoes() {
        assert!(zona_titulo(100, 23, 940));
        assert!(zona_titulo(780, 23, 940));
        assert!(!zona_titulo(100, 46, 940));
        assert!(!zona_titulo(400, 23, 940));
        assert!(!zona_titulo(900, 23, 940));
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
