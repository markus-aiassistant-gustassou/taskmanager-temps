//! Resolve o destino de um atalho `.lnk` pelo COM IShellLinkW.

use std::ffi::c_void;

use crate::hawk::winapi::para_wide;

#[repr(C)]
struct Guid {
    dados1: u32,
    dados2: u16,
    dados3: u16,
    dados4: [u8; 8],
}

const CLSID_SHELL_LINK: Guid = Guid {
    dados1: 0x0002_1401,
    dados2: 0x0000,
    dados3: 0x0000,
    dados4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_ISHELL_LINK_W: Guid = Guid {
    dados1: 0x0002_14F9,
    dados2: 0x0000,
    dados3: 0x0000,
    dados4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_IPERSIST_FILE: Guid = Guid {
    dados1: 0x0000_010B,
    dados2: 0x0000,
    dados3: 0x0000,
    dados4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const COINIT_APARTMENTTHREADED: u32 = 0x2;
const CLSCTX_INPROC_SERVER: u32 = 0x1;
const STGM_READ: u32 = 0x0;

type FuncaoIUnknown = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
type FuncaoSimples = unsafe extern "system" fn(*mut c_void) -> u32;

/// Primeiros slots da vtable de IShellLinkW (IUnknown + GetPath).
#[repr(C)]
struct VtblShellLink {
    query_interface: FuncaoIUnknown,
    add_ref: FuncaoSimples,
    release: FuncaoSimples,
    get_path: unsafe extern "system" fn(
        *mut c_void,
        *mut u16,
        i32,
        *mut c_void,
        u32,
    ) -> i32,
}

/// Slots da vtable de IPersistFile ate Load.
#[repr(C)]
struct VtblPersistFile {
    query_interface: FuncaoIUnknown,
    add_ref: FuncaoSimples,
    release: FuncaoSimples,
    get_class_id: unsafe extern "system" fn(*mut c_void, *mut Guid) -> i32,
    is_dirty: unsafe extern "system" fn(*mut c_void) -> i32,
    load: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32,
}

unsafe extern "system" {
    fn CoInitializeEx(reservado: *mut c_void, modelo: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        classe: *const Guid,
        externo: *mut c_void,
        contexto: u32,
        interface: *const Guid,
        saida: *mut *mut c_void,
    ) -> i32;
}

/// Le o primeiro campo da vtable de um objeto COM.
unsafe fn vtable<T>(objeto: *mut c_void) -> *const T {
    // SAFETY: todo objeto COM comeca por um ponteiro para a vtable.
    unsafe { *(objeto as *const *const T) }
}

/// Destino de um atalho `.lnk`, ou `None` quando nao foi possivel resolver.
pub fn obter_destino_atalho(caminho_atalho: &str) -> Option<String> {
    if caminho_atalho.trim().is_empty() || !std::path::Path::new(caminho_atalho).exists() {
        return None;
    }
    // SAFETY: CoInitializeEx sem pre-condicoes; falha apenas quando ja iniciado.
    let com = unsafe { CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED) };
    let resultado = resolver(caminho_atalho);
    if com >= 0 {
        // SAFETY: so finaliza o COM que esta chamada inicializou.
        unsafe {
            CoUninitialize();
        }
    }
    resultado
}

/// Resolve o atalho com o COM ja inicializado nesta thread.
fn resolver(caminho_atalho: &str) -> Option<String> {
    let mut shell_link: *mut c_void = std::ptr::null_mut();
    // SAFETY: GUIDs e ponteiros sao locais e validos durante a chamada.
    let hr = unsafe {
        CoCreateInstance(
            &CLSID_SHELL_LINK,
            std::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut shell_link,
        )
    };
    if hr < 0 || shell_link.is_null() {
        return None;
    }

    let mut persist: *mut c_void = std::ptr::null_mut();
    let mut resultado: Option<String> = None;
    // SAFETY: shell_link e um objeto COM valido; a vtable tem QueryInterface.
    let vtbl_link = unsafe { &*vtable::<VtblShellLink>(shell_link) };
    let hr = unsafe {
        (vtbl_link.query_interface)(shell_link, &IID_IPERSIST_FILE, &mut persist)
    };
    if hr >= 0 && !persist.is_null() {
        // SAFETY: persist e um IPersistFile valido; a vtable tem Load.
        let vtbl_persist = unsafe { &*vtable::<VtblPersistFile>(persist) };
        let caminho_wide = para_wide(caminho_atalho);
        let hr = unsafe { (vtbl_persist.load)(persist, caminho_wide.as_ptr(), STGM_READ) };
        if hr >= 0 {
            let mut buffer = vec![0u16; 1024];
            // SAFETY: shell_link continua valido e o buffer tem espaco para o caminho.
            let hr = unsafe {
                (vtbl_link.get_path)(
                    shell_link,
                    buffer.as_mut_ptr(),
                    buffer.len() as i32,
                    std::ptr::null_mut(),
                    0,
                )
            };
            if hr >= 0 {
                let fim = buffer.iter().position(|u| *u == 0).unwrap_or(buffer.len());
                let texto = String::from_utf16_lossy(&buffer[..fim]);
                let texto = texto.trim().to_string();
                if !texto.is_empty() {
                    resultado = Some(texto);
                }
            }
        }
        // SAFETY: persist obtido por QueryInterface e liberado uma unica vez.
        unsafe {
            (vtbl_persist.release)(persist);
        }
    }
    // SAFETY: shell_link criado por CoCreateInstance e liberado uma vez.
    unsafe {
        (vtbl_link.release)(shell_link);
    }
    resultado
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::processo_externo;

    // Atalho criado pelo Windows e resolvido para o destino escolhido.
    #[test]
    fn resolve_atalho_real() {
        let mut pasta = std::env::temp_dir();
        pasta.push(format!("gt-atalho-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).ok();
        let atalho = pasta.join("Teste.lnk");
        let caminho = atalho.to_string_lossy().replace('\'', "''");
        let script = format!(
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{caminho}'); $s.TargetPath='C:\\Windows\\System32\\kernel32.dll'; $s.Save()"
        );
        let saida = processo_externo::executar(
            "powershell",
            &format!("-NoProfile -Command \"{script}\""),
            15000,
        );
        let destino = obter_destino_atalho(&atalho.to_string_lossy());
        let _ = std::fs::remove_dir_all(&pasta);
        assert!(saida.is_some(), "powershell nao criou o atalho");
        let destino = destino.expect("destino do atalho");
        assert!(
            destino.eq_ignore_ascii_case(r"C:\Windows\System32\kernel32.dll"),
            "{destino}"
        );
    }

    // Atalho inexistente devolve None.
    #[test]
    fn atalho_inexistente() {
        assert_eq!(obter_destino_atalho(r"C:\nao-existe-gt\X.lnk"), None);
    }
}
