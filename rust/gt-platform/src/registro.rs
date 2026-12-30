//! Leitura simples de valores e subchaves do registro do Windows.

use std::ffi::c_void;

type HandleRegistro = *mut c_void;

const HKEY_LOCAL_MACHINE: HandleRegistro = 0x8000_0002u32 as usize as HandleRegistro;
const KEY_READ: u32 = 0x20019;
const ERROR_SUCCESS: i32 = 0;
const ERROR_MORE_DATA: i32 = 234;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_DWORD: u32 = 4;
const REG_QWORD: u32 = 11;
const REG_MULTI_SZ: u32 = 7;

unsafe extern "system" {
    fn RegOpenKeyExW(
        chave: HandleRegistro,
        subchave: *const u16,
        opcoes: u32,
        acesso: u32,
        resultado: *mut HandleRegistro,
    ) -> i32;
    fn RegQueryValueExW(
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
    fn RegCloseKey(chave: HandleRegistro) -> i32;
}

/// Converte um texto para UTF-16 terminado em zero.
fn para_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Chave aberta no registro, fechada ao sair de escopo.
pub struct ChaveRegistro {
    handle: HandleRegistro,
}

impl ChaveRegistro {
    /// Abre uma subchave de HKLM com acesso de leitura.
    pub fn abrir(subchave: &str) -> Option<Self> {
        let wide = para_wide(subchave);
        let mut handle: HandleRegistro = std::ptr::null_mut();
        // SAFETY: a subchave termina em zero e o handle sai pela variavel local.
        let retorno = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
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

    /// Le um valor de texto da chave, sem expandir variaveis de ambiente.
    pub fn texto(&self, nome: &str) -> Option<String> {
        let wide = para_wide(nome);
        let mut tipo: u32 = 0;
        let mut tamanho: u32 = 0;
        // SAFETY: nome termina em zero; buffer nulo mede o tamanho necessario.
        let retorno = unsafe {
            RegQueryValueExW(
                self.handle,
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut tipo,
                std::ptr::null_mut(),
                &mut tamanho,
            )
        };
        if retorno != ERROR_SUCCESS || tamanho == 0 || (tipo != REG_SZ && tipo != REG_EXPAND_SZ) {
            return None;
        }
        let mut buffer = vec![0u8; tamanho as usize];
        let mut tamanho2 = tamanho;
        // SAFETY: o buffer tem o tamanho medido acima.
        let retorno = unsafe {
            RegQueryValueExW(
                self.handle,
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut tipo,
                buffer.as_mut_ptr(),
                &mut tamanho2,
            )
        };
        if retorno != ERROR_SUCCESS {
            return None;
        }
        let unidades: Vec<u16> = buffer
            .chunks_exact(2)
            .map(|par| u16::from_le_bytes([par[0], par[1]]))
            .collect();
        let fim = unidades.iter().position(|u| *u == 0).unwrap_or(unidades.len());
        Some(String::from_utf16_lossy(&unidades[..fim]))
    }

    /// Le um valor DWORD da chave.
    pub fn dword(&self, nome: &str) -> Option<u32> {
        let wide = para_wide(nome);
        let mut tipo: u32 = 0;
        let mut dados: u32 = 0;
        let mut tamanho: u32 = 4;
        // SAFETY: o buffer de saida tem quatro bytes e o nome termina em zero.
        let retorno = unsafe {
            RegQueryValueExW(
                self.handle,
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut tipo,
                &mut dados as *mut u32 as *mut u8,
                &mut tamanho,
            )
        };
        if retorno == ERROR_SUCCESS && tipo == REG_DWORD && tamanho == 4 {
            Some(dados)
        } else {
            None
        }
    }

    /// Le um valor QWORD da chave.
    pub fn qword(&self, nome: &str) -> Option<u64> {
        let wide = para_wide(nome);
        let mut tipo: u32 = 0;
        let mut dados: u64 = 0;
        let mut tamanho: u32 = 8;
        // SAFETY: o buffer de saida tem oito bytes e o nome termina em zero.
        let retorno = unsafe {
            RegQueryValueExW(
                self.handle,
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut tipo,
                &mut dados as *mut u64 as *mut u8,
                &mut tamanho,
            )
        };
        if retorno == ERROR_SUCCESS && tipo == REG_QWORD && tamanho == 8 {
            Some(dados)
        } else {
            None
        }
    }

    /// Le um valor REG_MULTI_SZ da chave, como as tabelas do Perflib.
    pub fn multi_string(&self, nome: &str) -> Option<Vec<String>> {
        let wide = para_wide(nome);
        let mut tipo: u32 = 0;
        let mut tamanho: u32 = 0;
        // SAFETY: nome termina em zero; buffer nulo mede o tamanho necessario.
        let retorno = unsafe {
            RegQueryValueExW(
                self.handle,
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut tipo,
                std::ptr::null_mut(),
                &mut tamanho,
            )
        };
        if retorno != ERROR_SUCCESS || tamanho == 0 || tipo != REG_MULTI_SZ {
            return None;
        }
        let mut buffer = vec![0u8; tamanho as usize];
        let mut tamanho2 = tamanho;
        // SAFETY: o buffer tem o tamanho medido acima.
        let retorno = unsafe {
            RegQueryValueExW(
                self.handle,
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut tipo,
                buffer.as_mut_ptr(),
                &mut tamanho2,
            )
        };
        if retorno != ERROR_SUCCESS {
            return None;
        }
        let unidades: Vec<u16> = buffer
            .chunks_exact(2)
            .map(|par| u16::from_le_bytes([par[0], par[1]]))
            .collect();
        let mut textos: Vec<String> = Vec::new();
        let mut inicio = 0usize;
        for (i, unidade) in unidades.iter().enumerate() {
            if *unidade == 0 {
                if i == inicio {
                    break;
                }
                textos.push(String::from_utf16_lossy(&unidades[inicio..i]));
                inicio = i + 1;
            }
        }
        Some(textos)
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
