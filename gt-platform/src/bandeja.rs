//! Icone na area de notificacao (bandeja) do Windows com menu Abrir e Sair.

use std::ffi::c_void;
use std::sync::mpsc::{channel, Receiver};

use crate::bandeja_ffi::*;
use crate::bandeja_janela::{
    EstadoBandeja, carregar_icone, dados_icone, nome_classe, preencher, registrar_classe,
};

/// Acao pedida pelo menu da bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComandoBandeja {
    /// Mostrar a janela e trazer para frente.
    Abrir,
    /// Encerrar o aplicativo.
    Sair,
}

/// Traduz o id do item de menu para a acao correspondente.
pub(crate) fn comando_do_id(id: u32) -> Option<ComandoBandeja> {
    match id {
        COMANDO_ABRIR => Some(ComandoBandeja::Abrir),
        COMANDO_SAIR => Some(ComandoBandeja::Sair),
        _ => None,
    }
}

#[repr(C)]
pub(crate) struct Ponto {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[repr(C)]
pub(crate) struct ClasseJanela {
    pub(crate) tamanho: u32,
    pub(crate) estilo: u32,
    pub(crate) procedimento: Option<unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize>,
    pub(crate) bytes_classe: i32,
    pub(crate) bytes_janela: i32,
    pub(crate) instancia: *mut c_void,
    pub(crate) icone: *mut c_void,
    pub(crate) cursor: *mut c_void,
    pub(crate) fundo: *mut c_void,
    pub(crate) nome_menu: *const u16,
    pub(crate) nome_classe: *const u16,
    pub(crate) icone_pequeno: *mut c_void,
}

#[repr(C)]
pub(crate) struct NotifyIconDataW {
    pub(crate) tamanho: u32,
    pub(crate) janela: *mut c_void,
    pub(crate) id: u32,
    pub(crate) flags: u32,
    pub(crate) mensagem_callback: u32,
    pub(crate) icone: *mut c_void,
    pub(crate) dica: [u16; 128],
    pub(crate) estado: u32,
    pub(crate) mascara_estado: u32,
    pub(crate) info: [u16; 256],
    pub(crate) timeout_ou_versao: u32,
    pub(crate) titulo_info: [u16; 64],
    pub(crate) flags_info: u32,
    pub(crate) guid: [u8; 16],
    pub(crate) icone_baloes: *mut c_void,
}

/// Icone da bandeja ligado a uma janela oculta de nivel superior.
pub struct Bandeja {
    janela: *mut c_void,
    icone: *mut c_void,
    estado: *mut EstadoBandeja,
    receptor: Receiver<ComandoBandeja>,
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
        // SAFETY: janela oculta de nivel superior; estilo zero nao a exibe.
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
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instancia,
                std::ptr::null_mut(),
            )
        };
        if janela.is_null() {
            return None;
        }
        let (remetente, receptor) = channel();
        let estado = Box::into_raw(Box::new(EstadoBandeja::novo(remetente)));
        // SAFETY: guarda o ponteiro do estado; ele e liberado no Drop.
        unsafe {
            SetWindowLongPtrW(janela, GWLP_USERDATA, estado as isize);
        }
        let (icone, icone_proprio) = carregar_icone();
        // SAFETY: o estado foi criado acima e a janela ainda nao foi mostrada.
        unsafe {
            (*estado).definir_icone(icone);
        }
        Some(Self {
            janela,
            icone,
            estado,
            receptor,
            icone_proprio,
        })
    }

    /// Estado vivo da bandeja.
    fn estado(&self) -> &EstadoBandeja {
        // SAFETY: o ponteiro veio de Box::into_raw e so e liberado no Drop.
        unsafe { &*self.estado }
    }

    /// Define os textos do menu e da dica no idioma atual.
    pub fn definir_textos(&self, abrir: &str, sair: &str, dica: &str) {
        self.estado().definir_rotulos(abrir, sair, dica);
        if self.estado().esta_visivel() {
            let mut dados = self.dados();
            // SAFETY: o icone esta registrado nesta janela viva.
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &mut dados);
            }
        }
    }

    /// Define so a dica, preservando os textos do menu.
    pub fn definir_dica(&self, dica: &str) {
        self.estado().definir_dica(dica);
        if self.estado().esta_visivel() {
            let mut dados = self.dados();
            // SAFETY: o icone esta registrado nesta janela viva.
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &mut dados);
            }
        }
    }

    /// Mostra um balao de aviso com titulo e texto; falso sem icone visivel.
    pub fn avisar(&self, titulo: &str, texto: &str) -> bool {
        if !self.estado().esta_visivel() {
            return false;
        }
        let mut dados = self.dados();
        preencher(&mut dados.info, texto);
        preencher(&mut dados.titulo_info, titulo);
        dados.flags |= NIF_INFO;
        dados.flags_info = NIIF_WARNING;
        dados.timeout_ou_versao = 5000;
        // SAFETY: o icone esta registrado nesta janela viva.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut dados) != 0 }
    }

    /// Estrutura com o texto e o icone usados nas mensagens da bandeja.
    fn dados(&self) -> NotifyIconDataW {
        dados_icone(self.janela, self.icone, self.estado())
    }

    /// Mostra o icone na bandeja; falso quando a barra de tarefas nao responde.
    pub fn mostrar(&self) -> bool {
        let mut dados = self.dados();
        // SAFETY: a estrutura vem de uma janela viva desta bandeja.
        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &mut dados) } != 0;
        if ok {
            self.estado().marcar_visivel(true);
        }
        ok
    }

    /// Esconde o icone da bandeja.
    pub fn ocultar(&self) -> bool {
        let mut dados = self.dados();
        // SAFETY: a estrutura vem de uma janela viva desta bandeja.
        let ok = unsafe { Shell_NotifyIconW(NIM_DELETE, &mut dados) } != 0;
        self.estado().marcar_visivel(false);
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
        if self.estado().esta_visivel() {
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

    #[test]
    fn comando_do_menu() {
        assert_eq!(comando_do_id(COMANDO_ABRIR), Some(ComandoBandeja::Abrir));
        assert_eq!(comando_do_id(COMANDO_SAIR), Some(ComandoBandeja::Sair));
        assert_eq!(comando_do_id(99), None);
    }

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
