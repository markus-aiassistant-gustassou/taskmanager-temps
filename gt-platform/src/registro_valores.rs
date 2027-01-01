//! Leitura e gravacao de valores das chaves do registro do Windows.

use crate::registro::{
    para_wide, ChaveRegistro, RegDeleteValueW, RegEnumValueW, RegQueryValueExW, RegSetValueExW,
    ERROR_MORE_DATA, ERROR_SUCCESS, REG_BINARY, REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_QWORD,
    REG_SZ,
};

/// Erro do Windows quando o valor nao existe.
const ERROR_FILE_NOT_FOUND: i32 = 2;

impl ChaveRegistro {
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

    /// Le um valor binario da chave.
    pub fn binario(&self, nome: &str) -> Option<Vec<u8>> {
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
        if retorno != ERROR_SUCCESS || tipo != REG_BINARY {
            return None;
        }
        if tamanho == 0 {
            return Some(Vec::new());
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
        buffer.truncate(tamanho2 as usize);
        Some(buffer)
    }

    /// Grava um valor binario na chave.
    pub fn definir_binario(&self, nome: &str, dados: &[u8]) -> bool {
        let wide = para_wide(nome);
        // SAFETY: nome termina em zero e os dados vivem durante a chamada.
        let retorno = unsafe {
            RegSetValueExW(
                self.handle,
                wide.as_ptr(),
                0,
                REG_BINARY,
                dados.as_ptr(),
                dados.len() as u32,
            )
        };
        retorno == ERROR_SUCCESS
    }

    /// Grava um valor de texto na chave.
    pub fn definir_texto(&self, nome: &str, texto: &str) -> bool {
        let nome_wide = para_wide(nome);
        let valor_wide = para_wide(texto);
        // SAFETY: nome e valor terminam em zero e vivem durante a chamada.
        let retorno = unsafe {
            RegSetValueExW(
                self.handle,
                nome_wide.as_ptr(),
                0,
                REG_SZ,
                valor_wide.as_ptr() as *const u8,
                (valor_wide.len() * 2) as u32,
            )
        };
        retorno == ERROR_SUCCESS
    }

    /// Apaga um valor da chave; valor ausente tambem conta como sucesso.
    pub fn apagar_valor(&self, nome: &str) -> bool {
        let wide = para_wide(nome);
        // SAFETY: o nome termina em zero e a chave esta aberta.
        let retorno = unsafe { RegDeleteValueW(self.handle, wide.as_ptr()) };
        retorno == ERROR_SUCCESS || retorno == ERROR_FILE_NOT_FOUND
    }

    /// Lista os nomes dos valores da chave, em ordem de enumeracao.
    pub fn valores_nomes(&self) -> Vec<String> {
        let mut nomes: Vec<String> = Vec::new();
        let mut indice = 0u32;
        loop {
            let mut buffer = vec![0u16; 512];
            let mut tamanho = buffer.len() as u32;
            // SAFETY: buffer valido para o nome e os ponteiros de dados nulos
            // pedem apenas o nome.
            let retorno = unsafe {
                RegEnumValueW(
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
            if retorno == ERROR_SUCCESS {
                nomes.push(String::from_utf16_lossy(&buffer[..tamanho as usize]));
            } else if retorno == ERROR_MORE_DATA && (tamanho as usize) > buffer.len() {
                buffer = vec![0u16; tamanho as usize + 1];
                let mut tamanho2 = buffer.len() as u32;
                // SAFETY: buffer redimensionado para o tamanho pedido.
                let retorno2 = unsafe {
                    RegEnumValueW(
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
            } else {
                break;
            }
            indice += 1;
        }
        nomes
    }

}
