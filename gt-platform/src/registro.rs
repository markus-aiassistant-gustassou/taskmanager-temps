//! Leitura simples de valores e subchaves do registro do Windows.

use std::ffi::c_void;

pub(crate) type HandleRegistro = *mut c_void;

const HKEY_LOCAL_MACHINE: HandleRegistro = 0x8000_0002u32 as usize as HandleRegistro;
const HKEY_CURRENT_USER: HandleRegistro = 0x8000_0001u32 as usize as HandleRegistro;
const KEY_READ: u32 = 0x20019;
const KEY_WRITE: u32 = 0x20006;
const KEY_ALL_ACCESS: u32 = 0x000F_003F;
pub(crate) const ERROR_SUCCESS: i32 = 0;
pub(crate) const ERROR_MORE_DATA: i32 = 234;
pub(crate) const REG_SZ: u32 = 1;
pub(crate) const REG_EXPAND_SZ: u32 = 2;
pub(crate) const REG_BINARY: u32 = 3;
pub(crate) const REG_DWORD: u32 = 4;
pub(crate) const REG_QWORD: u32 = 11;
pub(crate) const REG_MULTI_SZ: u32 = 7;

/// Raiz do registro usada para abrir chaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaizRegistro {
    /// HKEY_CURRENT_USER.
    Usuario,
    /// HKEY_LOCAL_MACHINE.
    Maquina,
}

impl RaizRegistro {
    /// Handle nativo da raiz.
    fn handle(self) -> HandleRegistro {
        match self {
            RaizRegistro::Usuario => HKEY_CURRENT_USER,
            RaizRegistro::Maquina => HKEY_LOCAL_MACHINE,
        }
    }
}

unsafe extern "system" {
    fn RegOpenKeyExW(
        chave: HandleRegistro,
        subchave: *const u16,
        opcoes: u32,
        acesso: u32,
        resultado: *mut HandleRegistro,
    ) -> i32;
    pub(crate) fn RegQueryValueExW(
        chave: HandleRegistro,
        nome: *const u16,
        reservado: *mut u32,
        tipo: *mut u32,
        dados: *mut u8,
        tamanho: *mut u32,
    ) -> i32;
    fn RegEnumKeyExW(
        chave: HandleRegistro,
        indice: u32,
        nome: *mut u16,
        tamanho_nome: *mut u32,
        reservado: *mut u32,
        classe: *mut u16,
        tamanho_classe: *mut u32,
        ultima_escrita: *mut c_void,
    ) -> i32;
    pub(crate) fn RegEnumValueW(
        chave: HandleRegistro,
        indice: u32,
        nome: *mut u16,
        tamanho_nome: *mut u32,
        reservado: *mut u32,
        tipo: *mut u32,
        dados: *mut u8,
        tamanho_dados: *mut u32,
    ) -> i32;
    fn RegCreateKeyExW(
        chave: HandleRegistro,
        subchave: *const u16,
        reservado: u32,
        classe: *const u16,
        opcoes: u32,
        acesso: u32,
        seguranca: *mut c_void,
        resultado: *mut HandleRegistro,
        disposicao: *mut u32,
    ) -> i32;
    pub(crate) fn RegSetValueExW(
        chave: HandleRegistro,
        nome: *const u16,
        reservado: u32,
        tipo: u32,
        dados: *const u8,
        tamanho: u32,
    ) -> i32;
    pub(crate) fn RegDeleteValueW(chave: HandleRegistro, nome: *const u16) -> i32;
    fn RegCloseKey(chave: HandleRegistro) -> i32;
}

/// Converte um texto para UTF-16 terminado em zero.
pub(crate) fn para_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Chave aberta no registro, fechada ao sair de escopo.
pub struct ChaveRegistro {
    pub(crate) handle: HandleRegistro,
}

impl ChaveRegistro {
    /// Abre uma subchave de HKLM com acesso de leitura.
    pub fn abrir(subchave: &str) -> Option<Self> {
        Self::abrir_em(RaizRegistro::Maquina, subchave)
    }

    /// Abre uma subchave de uma raiz com acesso de leitura.
    pub fn abrir_em(raiz: RaizRegistro, subchave: &str) -> Option<Self> {
        let wide = para_wide(subchave);
        let mut handle: HandleRegistro = std::ptr::null_mut();
        // SAFETY: a subchave termina em zero e o handle sai pela variavel local.
        let retorno = unsafe {
            RegOpenKeyExW(
                raiz.handle(),
                wide.as_ptr(),
                0,
                KEY_READ,
                &mut handle,
            )
        };
        if retorno != ERROR_SUCCESS || handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    /// Abre uma subchave existente com acesso de escrita.
    pub fn abrir_escrita_em(raiz: RaizRegistro, subchave: &str) -> Option<Self> {
        let wide = para_wide(subchave);
        let mut handle: HandleRegistro = std::ptr::null_mut();
        // SAFETY: a subchave termina em zero e o handle sai pela variavel local.
        let retorno = unsafe {
            RegOpenKeyExW(
                raiz.handle(),
                wide.as_ptr(),
                0,
                KEY_WRITE,
                &mut handle,
            )
        };
        if retorno != ERROR_SUCCESS || handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    /// Cria ou abre uma subchave com acesso de leitura e escrita.
    pub fn criar_em(raiz: RaizRegistro, subchave: &str) -> Option<Self> {
        let wide = para_wide(subchave);
        let mut handle: HandleRegistro = std::ptr::null_mut();
        let mut disposicao: u32 = 0;
        // SAFETY: a subchave termina em zero e o handle sai pela variavel local.
        let retorno = unsafe {
            RegCreateKeyExW(
                raiz.handle(),
                wide.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_ALL_ACCESS,
                std::ptr::null_mut(),
                &mut handle,
                &mut disposicao,
            )
        };
        let _ = disposicao;
        if retorno != ERROR_SUCCESS || handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    /// Lista os nomes das subchaves diretas, em ordem de enumeracao.
    pub fn subchaves(&self) -> Vec<String> {
        let mut nomes: Vec<String> = Vec::new();
        let mut indice = 0u32;
        loop {
            let mut buffer = vec![0u16; 256];
            let mut tamanho = buffer.len() as u32;
            // SAFETY: o buffer tem espaco para o nome e o tamanho e atualizado.
            let retorno = unsafe {
                RegEnumKeyExW(
                    self.handle,
                    indice,
                    buffer.as_mut_ptr(),
                    &mut tamanho,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if retorno == ERROR_MORE_DATA && (tamanho as usize) > buffer.len() {
                buffer = vec![0u16; tamanho as usize + 1];
                let mut tamanho2 = buffer.len() as u32;
                // SAFETY: o buffer foi redimensionado para o tamanho pedido.
                let retorno2 = unsafe {
                    RegEnumKeyExW(
                        self.handle,
                        indice,
                        buffer.as_mut_ptr(),
                        &mut tamanho2,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
                if retorno2 != ERROR_SUCCESS {
                    break;
                }
                nomes.push(String::from_utf16_lossy(&buffer[..tamanho2 as usize]));
            } else if retorno == ERROR_SUCCESS {
                nomes.push(String::from_utf16_lossy(&buffer[..tamanho as usize]));
            } else {
                break;
            }
            indice += 1;
        }
        nomes
    }
}

impl Drop for ChaveRegistro {
    /// Fecha a chave aberta uma unica vez.
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: handle aberto por RegOpenKeyExW e ainda nao fechado.
            unsafe {
                RegCloseKey(self.handle);
            }
            self.handle = std::ptr::null_mut();
        }
    }
}

/// Le um texto direto de uma subchave de HKLM.
pub fn ler_texto(subchave: &str, nome: &str) -> Option<String> {
    ChaveRegistro::abrir(subchave)?.texto(nome)
}

/// Le um DWORD direto de uma subchave de HKLM.
pub fn ler_dword(subchave: &str, nome: &str) -> Option<u32> {
    ChaveRegistro::abrir(subchave)?.dword(nome)
}

#[cfg(test)]
mod test {
    use super::*;

    // O registro real traz o nome do processador da maquina de referencia.
    #[test]
    fn le_nome_do_processador() {
        let nome = ler_texto(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString");
        assert!(nome.is_some(), "sem nome do processador no registro");
        assert!(nome.unwrap_or_default().to_lowercase().contains("intel"));
    }

    // Subchave inexistente devolve None sem erro.
    #[test]
    fn subchave_inexistente() {
        assert!(ChaveRegistro::abrir(r"Software\NaoExisteGtTeste").is_none());
    }
}
