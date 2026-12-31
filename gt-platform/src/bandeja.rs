//! Icone na area de notificacao (bandeja) do Windows com menu Abrir e Sair.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::Mutex;
use std::sync::mpsc::{channel, Receiver, Sender};

use crate::hawk::winapi::{para_wide, ultimo_erro};

use crate::bandeja_ffi::*;

/// Acao pedida pelo menu da bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComandoBandeja {
    /// Mostrar a janela e trazer para frente.
    Abrir,
    /// Encerrar o aplicativo.
    Sair,
}

/// Traduz o id do item de menu para a acao correspondente.
fn comando_do_id(id: u32) -> Option<ComandoBandeja> {
    match id {
        COMANDO_ABRIR => Some(ComandoBandeja::Abrir),
        COMANDO_SAIR => Some(ComandoBandeja::Sair),
        _ => None,
    }
}

#[repr(C)]
pub(crate) struct Ponto {
    x: i32,
    y: i32,
}

#[repr(C)]
pub(crate) struct ClasseJanela {
    tamanho: u32,
    estilo: u32,
    procedimento: Option<unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize>,
    bytes_classe: i32,
    bytes_janela: i32,
    instancia: *mut c_void,
    icone: *mut c_void,
    cursor: *mut c_void,
    fundo: *mut c_void,
    nome_menu: *const u16,
    nome_classe: *const u16,
    icone_pequeno: *mut c_void,
}

#[repr(C)]
pub(crate) struct NotifyIconDataW {
    tamanho: u32,
    janela: *mut c_void,
    id: u32,
    flags: u32,
    mensagem_callback: u32,
    icone: *mut c_void,
    dica: [u16; 128],
    estado: u32,
    mascara_estado: u32,
    info: [u16; 256],
    timeout_ou_versao: u32,
    titulo_info: [u16; 64],
    flags_info: u32,
    guid: [u8; 16],
    icone_baloes: *mut c_void,
}

struct EstadoBandeja {
    remetente: Sender<ComandoBandeja>,
    rotulos: Mutex<(String, String, String)>,
}

/// Nome da classe da janela de mensagens, mantido vivo em UTF-16.
fn nome_classe() -> &'static [u16] {
    static NOME: OnceLock<Vec<u16>> = OnceLock::new();
    NOME.get_or_init(|| para_wide("GtBandejaMensagens"))
}

/// Mostra o menu suspenso e envia a acao escolhida.
unsafe fn mostrar_menu(janela: *mut c_void, estado: &EstadoBandeja) {
    // SAFETY: menu criado nesta chamada e destruido no fim.
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return;
    }
    let (abrir_texto, sair_texto) = {
        let rotulos = estado.rotulos.lock().unwrap_or_else(|erro| erro.into_inner());
        (rotulos.0.clone(), rotulos.1.clone())
    };
    let abrir = para_wide(&abrir_texto);
    let sair = para_wide(&sair_texto);
    // SAFETY: o menu e as cadeias vivem ate depois das chamadas.
    unsafe {
        AppendMenuW(menu, MF_STRING, COMANDO_ABRIR as usize, abrir.as_ptr());
        AppendMenuW(menu, MF_STRING, COMANDO_SAIR as usize, sair.as_ptr());
        SetForegroundWindow(janela);
        let mut ponto = Ponto { x: 0, y: 0 };
        GetCursorPos(&mut ponto);
        let escolhido = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            ponto.x,
            ponto.y,
            0,
            janela,
            std::ptr::null(),
        );
        PostMessageW(janela, WM_NULL, 0, 0);
        DestroyMenu(menu);
        if let Some(comando) = comando_do_id(escolhido as u32) {
            let _ = estado.remetente.send(comando);
        }
    }
}

/// Procedimento da janela de mensagens da bandeja.
unsafe extern "system" fn procedimento_janela(
    janela: *mut c_void,
    mensagem: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if mensagem == MENSAGEM_BANDEJA {
        // SAFETY: o ponteiro foi guardado em GWLP_USERDATA em Bandeja::nova
        // e a janela ainda esta viva enquanto recebe mensagens.
        let estado = unsafe { GetWindowLongPtrW(janela, GWLP_USERDATA) } as *const EstadoBandeja;
        if !estado.is_null() {
            // SAFETY: estado aponta para um Box vivo durante toda a janela.
            let estado = unsafe { &*estado };
            let evento = (lparam & 0xFFFF) as u32;
            match evento {
                WM_LBUTTONDBLCLK => {
                    let _ = estado.remetente.send(ComandoBandeja::Abrir);
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    // SAFETY: janela e estado validos nesta chamada.
                    unsafe {
                        mostrar_menu(janela, estado);
                    }
                }
                _ => {}
            }
        }
        return 0;
    }
    if mensagem == WM_COMMAND {
        if let Some(comando) = comando_do_id((wparam & 0xFFFF) as u32) {
            // SAFETY: mesma leitura de estado da mensagem da bandeja.
            let estado = unsafe { GetWindowLongPtrW(janela, GWLP_USERDATA) } as *const EstadoBandeja;
            if !estado.is_null() {
                // SAFETY: estado aponta para um Box vivo durante toda a janela.
                let _ = unsafe { (*estado).remetente.send(comando) };
            }
        }
        return 0;
    }
    // SAFETY: repassa mensagens nao tratadas ao procedimento padrao.
    unsafe { DefWindowProcW(janela, mensagem, wparam, lparam) }
}

/// Registra a classe uma unica vez por processo.
fn registrar_classe(instancia: *mut c_void) -> bool {
    static REGISTRADA: OnceLock<bool> = OnceLock::new();
    *REGISTRADA.get_or_init(|| {
        let classe = ClasseJanela {
            tamanho: std::mem::size_of::<ClasseJanela>() as u32,
            estilo: 0,
            procedimento: Some(procedimento_janela),
            bytes_classe: 0,
            bytes_janela: 0,
            instancia,
            icone: std::ptr::null_mut(),
            cursor: std::ptr::null_mut(),
            fundo: std::ptr::null_mut(),
            nome_menu: std::ptr::null(),
            nome_classe: nome_classe().as_ptr(),
            icone_pequeno: std::ptr::null_mut(),
        };
        // SAFETY: a estrutura e a classe vivem o suficiente para o registro.
        let atomo = unsafe { RegisterClassExW(&classe) };
        atomo != 0 || ultimo_erro() == ERROR_CLASS_ALREADY_EXISTS
    })
}

/// Carrega o icone do proprio executavel; devolve tambem se deve ser destruido.
fn carregar_icone() -> (*mut c_void, bool) {
    if let Ok(caminho) = std::env::current_exe() {
        let wide = para_wide(&caminho.to_string_lossy());
        let mut grande: *mut c_void = std::ptr::null_mut();
        let mut pequeno: *mut c_void = std::ptr::null_mut();
        // SAFETY: o caminho termina em zero e os ponteiros de saida sao locais.
        let total = unsafe { ExtractIconExW(wide.as_ptr(), 0, &mut grande, &mut pequeno, 1) };
        if total > 0 {
            if !pequeno.is_null() {
                if !grande.is_null() {
                    // SAFETY: o grande foi extraido aqui e nao sera usado.
                    unsafe {
                        DestroyIcon(grande);
                    }
                }
                return (pequeno, true);
            }
            if !grande.is_null() {
                return (grande, true);
            }
        }
    }
    // SAFETY: icone padrao do sistema, compartilhado e sem destruicao.
    let padrao = unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION as *const u16) };
    (padrao, false)
}

/// Icone da bandeja ligado a uma janela de mensagens oculta.
pub struct Bandeja {
    janela: *mut c_void,
    icone: *mut c_void,
    estado: *mut EstadoBandeja,
    receptor: Receiver<ComandoBandeja>,
    visivel: Cell<bool>,
    icone_proprio: bool,
}

impl Bandeja {
    /// Cria a janela de mensagens e carrega o icone, ainda sem mostrar.
    pub fn nova() -> Option<Self> {
        // SAFETY: handle do proprio modulo.
        let instancia = unsafe { GetModuleHandleW(std::ptr::null()) };
        if !registrar_classe(instancia) {
            return None;
        }
        // SAFETY: janela apenas de mensagens, sem estilo e com pai HWND_MESSAGE.
        let janela = unsafe {
            CreateWindowExW(
                0,
                nome_classe().as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE as *mut c_void,
                std::ptr::null_mut(),
                instancia,
                std::ptr::null_mut(),
            )
        };
        if janela.is_null() {
            return None;
        }
        let (remetente, receptor) = channel();
        let estado = Box::into_raw(Box::new(EstadoBandeja {
            remetente,
            rotulos: Mutex::new((String::new(), String::new(), String::new())),
        }));
        // SAFETY: guarda o ponteiro do estado; ele e liberado no Drop.
        unsafe {
            SetWindowLongPtrW(janela, GWLP_USERDATA, estado as isize);
        }
        let (icone, icone_proprio) = carregar_icone();
        Some(Self {
            janela,
            icone,
            estado,
            receptor,
            visivel: Cell::new(false),
            icone_proprio,
        })
    }

    /// Define os textos do menu e da dica no idioma atual.
    pub fn definir_textos(&self, abrir: &str, sair: &str, dica: &str) {
        // SAFETY: o estado aponta para um Box vivo durante toda a janela.
        if let Some(estado) = unsafe { self.estado.as_ref() } {
            let mut rotulos = estado.rotulos.lock().unwrap_or_else(|erro| erro.into_inner());
            rotulos.0 = abrir.to_string();
            rotulos.1 = sair.to_string();
            rotulos.2 = dica.to_string();
        }
        if self.visivel.get() {
            let mut dados = self.dados();
            // SAFETY: o icone esta registrado nesta janela viva.
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &mut dados);
            }
        }
    }

    /// Estrutura com o texto e o icone usados nas mensagens da bandeja.
    fn dados(&self) -> NotifyIconDataW {
        let mut dica = [0u16; 128];
        // SAFETY: o estado aponta para um Box vivo durante toda a janela.
        let texto_dica = unsafe {
            let estado = self.estado.as_ref().expect("estado da bandeja");
            let rotulos = estado.rotulos.lock().unwrap_or_else(|erro| erro.into_inner());
            rotulos.2.clone()
        };
        for (destino, origem) in dica
            .iter_mut()
            .zip(texto_dica.encode_utf16())
        {
            *destino = origem;
        }
        NotifyIconDataW {
            tamanho: std::mem::size_of::<NotifyIconDataW>() as u32,
            janela: self.janela,
            id: 1,
            flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            mensagem_callback: MENSAGEM_BANDEJA,
            icone: self.icone,
            dica,
            estado: 0,
            mascara_estado: 0,
            info: [0; 256],
            timeout_ou_versao: 0,
            titulo_info: [0; 64],
            flags_info: 0,
            guid: [0; 16],
            icone_baloes: std::ptr::null_mut(),
        }
    }

    /// Mostra o icone na bandeja; falso quando a barra de tarefas nao responde.
    pub fn mostrar(&self) -> bool {
        let mut dados = self.dados();
        // SAFETY: a estrutura vem de uma janela viva desta bandeja.
        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &mut dados) } != 0;
        if ok {
            self.visivel.set(true);
        }
        ok
    }
    /// Esconde o icone da bandeja.
    pub fn ocultar(&self) -> bool {
        let mut dados = self.dados();
        // SAFETY: a estrutura vem de uma janela viva desta bandeja.
        let ok = unsafe { Shell_NotifyIconW(NIM_DELETE, &mut dados) } != 0;
        self.visivel.set(false);
        ok
    }
    /// Comando escolhido no menu desde a ultima consulta, se houver.
    pub fn tentar_comando(&self) -> Option<ComandoBandeja> {
        self.receptor.try_recv().ok()
    }
}
impl Drop for Bandeja {
    /// Remove o icone, destroi a janela e libera o estado.
    fn drop(&mut self) {
        if self.visivel.get() {
            let mut dados = self.dados();
            // SAFETY: o icone esta registrado nesta janela viva.
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &mut dados);
            }
        }
        // SAFETY: a janela foi criada em nova e ainda nao foi destruida.
        unsafe {
            DestroyWindow(self.janela);
        }
        if self.icone_proprio && !self.icone.is_null() {
            // SAFETY: o HICON foi extraido por esta bandeja.
            unsafe {
                DestroyIcon(self.icone);
            }
        }
        if !self.estado.is_null() {
            // SAFETY: o ponteiro veio de Box::into_raw e a janela ja morreu.
            unsafe {
                drop(Box::from_raw(self.estado));
            }
        }
    }
}
#[cfg(test)]
mod test {
    use super::*;
    // Os ids do menu viram as duas acoes da bandeja.
    #[test]
    fn comando_do_menu() {
        assert_eq!(comando_do_id(COMANDO_ABRIR), Some(ComandoBandeja::Abrir));
        assert_eq!(comando_do_id(COMANDO_SAIR), Some(ComandoBandeja::Sair));
        assert_eq!(comando_do_id(99), None);
    }
    // Criar, mostrar (quando houver barra de tarefas) e destruir nao falha.
    #[test]
    fn cria_mostra_e_destroi() {
        let bandeja = Bandeja::nova().expect("janela da bandeja");
        assert_eq!(bandeja.tentar_comando(), None);
        let mostrou = bandeja.mostrar();
        eprintln!("bandeja mostrou={mostrou}");
        if mostrou {
            assert!(bandeja.ocultar());
        }
        assert_eq!(bandeja.tentar_comando(), None);
    }
}
