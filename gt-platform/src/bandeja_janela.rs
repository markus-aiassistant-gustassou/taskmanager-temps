//! Janela oculta e estado da bandeja, incluindo a recriacao do icone.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

use crate::hawk::winapi::{para_wide, ultimo_erro};

use crate::bandeja::{ClasseJanela, ComandoBandeja, NotifyIconDataW, Ponto, comando_do_id};
use crate::bandeja_ffi::*;

/// Estado compartilhado com o procedimento da janela de mensagens.
pub(crate) struct EstadoBandeja {
    pub(crate) remetente: Sender<ComandoBandeja>,
    rotulos: Mutex<(String, String, String)>,
    visivel: AtomicBool,
    icone: AtomicIsize,
}

impl EstadoBandeja {
    /// Cria o estado inicial da bandeja.
    pub(crate) fn novo(remetente: Sender<ComandoBandeja>) -> Self {
        Self {
            remetente,
            rotulos: Mutex::new((String::new(), String::new(), String::new())),
            visivel: AtomicBool::new(false),
            icone: AtomicIsize::new(0),
        }
    }

    /// Guarda os textos do menu e da dica.
    pub(crate) fn definir_rotulos(&self, abrir: &str, sair: &str, dica: &str) {
        let mut rotulos = self.rotulos.lock().unwrap_or_else(|erro| erro.into_inner());
        rotulos.0 = abrir.to_string();
        rotulos.1 = sair.to_string();
        rotulos.2 = dica.to_string();
    }

    /// Guarda so a dica, preservando os textos Abrir e Sair.
    pub(crate) fn definir_dica(&self, dica: &str) {
        let mut rotulos = self.rotulos.lock().unwrap_or_else(|erro| erro.into_inner());
        rotulos.2 = dica.to_string();
    }

    /// Diz se o icone esta registrado na barra de tarefas.
    pub(crate) fn esta_visivel(&self) -> bool {
        self.visivel.load(Ordering::SeqCst)
    }

    /// Atualiza a visibilidade usada no procedimento da janela.
    pub(crate) fn marcar_visivel(&self, visivel: bool) {
        self.visivel.store(visivel, Ordering::SeqCst);
    }

    /// Registra o manipulador de icone que sera reaplicado no TaskbarCreated.
    pub(crate) fn definir_icone(&self, icone: *mut c_void) {
        self.icone.store(icone as isize, Ordering::SeqCst);
    }
}

/// Mensagem registrada pelo Windows quando o Explorer recria a barra de tarefas.
pub(crate) fn mensagem_taskbar_criada() -> u32 {
    static MENSAGEM: OnceLock<u32> = OnceLock::new();
    *MENSAGEM.get_or_init(|| {
        let nome = para_wide("TaskbarCreated");
        // SAFETY: o nome termina em zero e a mensagem e registrada uma unica vez.
        unsafe { RegisterWindowMessageW(nome.as_ptr()) }
    })
}

/// Nome da classe da janela de mensagens, mantido vivo em UTF-16.
pub(crate) fn nome_classe() -> &'static [u16] {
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
    let estado = unsafe { GetWindowLongPtrW(janela, GWLP_USERDATA) } as *const EstadoBandeja;
    if mensagem == mensagem_taskbar_criada() {
        if !estado.is_null() {
            // SAFETY: o estado aponta para um Box vivo enquanto a janela existir.
            let estado = unsafe { &*estado };
            if estado.esta_visivel() {
                let icone = estado.icone.load(Ordering::SeqCst) as *mut c_void;
                let mut dados = dados_icone(janela, icone, estado);
                // SAFETY: a janela e o icone sao os registrados por esta bandeja.
                unsafe {
                    Shell_NotifyIconW(NIM_ADD, &mut dados);
                }
            }
        }
        return 0;
    }
    if mensagem == MENSAGEM_BANDEJA {
        if !estado.is_null() {
            // SAFETY: o estado aponta para um Box vivo durante toda a janela.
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
            if !estado.is_null() {
                // SAFETY: o estado aponta para um Box vivo enquanto a janela existir.
                let _ = unsafe { (*estado).remetente.send(comando) };
            }
        }
        return 0;
    }
    // SAFETY: repassa mensagens nao tratadas ao procedimento padrao.
    unsafe { DefWindowProcW(janela, mensagem, wparam, lparam) }
}

/// Registra a classe uma unica vez por processo.
pub(crate) fn registrar_classe(instancia: *mut c_void) -> bool {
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
pub(crate) fn carregar_icone() -> (*mut c_void, bool) {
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

/// Copia um texto para um campo UTF-16 de tamanho fixo, garantindo o zero final
/// e sem deixar metade de par substituto no corte.
pub(crate) fn preencher(destino: &mut [u16], texto: &str) {
    if destino.is_empty() {
        return;
    }
    let maximo = destino.len() - 1;
    let mut copiadas = 0usize;
    for unidade in texto.encode_utf16().take(maximo) {
        destino[copiadas] = unidade;
        copiadas += 1;
    }
    // Se o corte caiu no meio de um par substituto, descarta a metade alta.
    if copiadas > 0 && (0xD800..=0xDBFF).contains(&destino[copiadas - 1]) {
        copiadas -= 1;
    }
    // Zera do fim do texto em diante, o que garante o terminador.
    destino[copiadas..].fill(0);
}

/// Monta a estrutura de icone da bandeja com os textos atuais.
pub(crate) fn dados_icone(
    janela: *mut c_void,
    icone: *mut c_void,
    estado: &EstadoBandeja,
) -> NotifyIconDataW {
    let mut dica = [0u16; 128];
    let texto_dica = {
        let rotulos = estado.rotulos.lock().unwrap_or_else(|erro| erro.into_inner());
        rotulos.2.clone()
    };
    preencher(&mut dica, &texto_dica);
    NotifyIconDataW {
        tamanho: std::mem::size_of::<NotifyIconDataW>() as u32,
        janela,
        id: 1,
        flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        mensagem_callback: MENSAGEM_BANDEJA,
        icone,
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

#[cfg(test)]
mod test {
    use super::preencher;

    // Texto UTF-16 ate o primeiro zero, conferindo que o resultado e valido.
    fn texto_ate_zero(destino: &[u16]) -> String {
        let fim = destino
            .iter()
            .position(|unidade| *unidade == 0)
            .unwrap_or(destino.len());
        String::from_utf16(&destino[..fim]).expect("UTF-16 valido")
    }

    // Texto curto limpa o destino, deixa o zero final e nao sobra lixo antigo.
    #[test]
    fn preencher_texto_curto_limpa_e_termina() {
        let mut destino = [0x0041u16; 8];
        preencher(&mut destino, "abc");
        assert_eq!(
            destino,
            ['a' as u16, 'b' as u16, 'c' as u16, 0, 0, 0, 0, 0]
        );
        assert_eq!(destino[7], 0);
        assert_eq!(texto_ate_zero(&destino), "abc");
        let mut vazio: [u16; 0] = [];
        preencher(&mut vazio, "abc");
    }

    // Texto do tamanho exato e texto maior que o buffer mantem o zero final.
    #[test]
    fn preencher_tamanho_exato_e_maior_mantem_zero_final() {
        let mut exato = [0xFFFFu16; 5];
        preencher(&mut exato, "abcd");
        assert_eq!(
            exato,
            ['a' as u16, 'b' as u16, 'c' as u16, 'd' as u16, 0]
        );
        assert_eq!(texto_ate_zero(&exato), "abcd");

        let mut maior = [0xFFFFu16; 5];
        preencher(&mut maior, "abcdefgh");
        assert_eq!(
            maior,
            ['a' as u16, 'b' as u16, 'c' as u16, 'd' as u16, 0]
        );
        assert_eq!(texto_ate_zero(&maior), "abcd");

        let mut um = [0xFFFFu16; 1];
        preencher(&mut um, "abc");
        assert_eq!(um, [0]);
    }

    // Corte no meio de um par substituto nao deixa metade solta.
    #[test]
    fn preencher_corta_par_substituto_sem_metade_solta() {
        let mut curto = [0xFFFFu16; 2];
        preencher(&mut curto, "😀");
        assert_eq!(curto, [0, 0]);
        assert!(String::from_utf16(&curto).is_ok());

        let mut inteiro = [0u16; 3];
        preencher(&mut inteiro, "😀");
        assert_eq!(inteiro, [0xD83D, 0xDE00, 0]);
        assert_eq!(texto_ate_zero(&inteiro), "😀");

        let mut misto = [0u16; 4];
        preencher(&mut misto, "ab😀cd");
        assert_eq!(misto, ['a' as u16, 'b' as u16, 0, 0]);
        assert_eq!(texto_ate_zero(&misto), "ab");
    }
}
