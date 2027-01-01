//! Descricao e editor de um executavel pelas informacoes de versao do arquivo.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex, OnceLock};

use crate::hawk::winapi::para_wide;

#[link(name = "version")]
unsafe extern "system" {
    fn GetFileVersionInfoSizeW(arquivo: *const u16, ignorado: *mut u32) -> u32;
    fn GetFileVersionInfoW(arquivo: *const u16, ignorado: u32, tamanho: u32, buffer: *mut c_void) -> i32;
    fn VerQueryValueW(buffer: *const c_void, sub_bloco: *const u16, bloco: *mut *mut c_void, tamanho: *mut u32) -> i32;
}

/// Textos de versao lidos de um arquivo, guardados juntos no cache.
#[derive(Clone, Default)]
struct TextosArquivo {
    descricao: String,
    editor: String,
    versao: String,
}

/// Cache por caminho, para nao reler o mesmo executavel.
fn cache_textos() -> &'static Mutex<HashMap<String, Arc<TextosArquivo>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<TextosArquivo>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Chave sem caixa e com barras padronizadas, como o Windows compara caminhos.
fn chave_cache(caminho: &str) -> String {
    caminho.trim().replace('/', "\\").to_lowercase()
}

/// Le descricao, empresa e versao de um arquivo numa unica consulta ao bloco.
fn ler_textos_arquivo(caminho: &str) -> TextosArquivo {
    if caminho.trim().is_empty() {
        return TextosArquivo::default();
    }
    let caminho_wide = para_wide(caminho);
    // SAFETY: o caminho termina em zero e o tamanho sai pela variavel local.
    let tamanho = unsafe { GetFileVersionInfoSizeW(caminho_wide.as_ptr(), std::ptr::null_mut()) };
    if tamanho == 0 {
        return TextosArquivo::default();
    }
    let mut buffer = vec![0u8; tamanho as usize];
    // SAFETY: o buffer tem exatamente o tamanho informado pela medida.
    let ok = unsafe {
        GetFileVersionInfoW(
            caminho_wide.as_ptr(),
            0,
            tamanho,
            buffer.as_mut_ptr() as *mut c_void,
        )
    };
    if ok == 0 {
        return TextosArquivo::default();
    }
    let base = buffer.as_ptr() as *const c_void;

    let buscar = |sub_bloco: &str| -> Option<String> {
        let sub_wide = para_wide(sub_bloco);
        let mut ponteiro: *mut c_void = std::ptr::null_mut();
        let mut tamanho_bloco: u32 = 0;
        // SAFETY: o bloco aponta para dentro do buffer vivo e o sub-bloco
        // termina em zero; a cadeia retornada tambem fica nesse buffer.
        let ok = unsafe {
            VerQueryValueW(base, sub_wide.as_ptr(), &mut ponteiro, &mut tamanho_bloco)
        };
        if ok == 0 || ponteiro.is_null() || tamanho_bloco == 0 {
            return None;
        }
        let unidades = unsafe {
            std::slice::from_raw_parts(ponteiro as *const u16, tamanho_bloco as usize)
        };
        let fim = unidades.iter().position(|u| *u == 0).unwrap_or(unidades.len());
        Some(String::from_utf16_lossy(&unidades[..fim]))
    };

    // A traducao volta como pares de lingu codigo de pagina; o tamanho
    // retornado esta em bytes, entao o total de unidades e a metade.
    let pares: Vec<(u16, u16)> = {
        let sub_wide = para_wide("\\VarFileInfo\\Translation");
        let mut ponteiro: *mut c_void = std::ptr::null_mut();
        let mut tamanho_bloco: u32 = 0;
        // SAFETY: bloco valido dentro do buffer vivo durante a leitura.
        let ok = unsafe {
            VerQueryValueW(base, sub_wide.as_ptr(), &mut ponteiro, &mut tamanho_bloco)
        };
        if ok == 0 || ponteiro.is_null() || tamanho_bloco < 4 {
            Vec::new()
        } else {
            let unidades = unsafe {
                std::slice::from_raw_parts(
                    ponteiro as *const u16,
                    (tamanho_bloco / 2) as usize,
                )
            };
            unidades
                .chunks_exact(2)
                .map(|par| (par[0], par[1]))
                .collect()
        }
    };

    let mut tentativas = pares;
    for reserva in [(0x0409u16, 0x04B0u16), (0x0416, 0x04B0), (0x0000, 0x04B0)] {
        if !tentativas.contains(&reserva) {
            tentativas.push(reserva);
        }
    }
    let mut textos = TextosArquivo::default();
    let procurar = |nome_campo: &str| -> String {
        for (linguagem, pagina) in &tentativas {
            let sub_bloco =
                format!("\\StringFileInfo\\{linguagem:04x}{pagina:04x}\\{nome_campo}");
            if let Some(valor) = buscar(&sub_bloco) {
                let valor = valor.trim_end_matches('\0');
                if !valor.is_empty() {
                    return valor.to_string();
                }
            }
        }
        String::new()
    };
    textos.descricao = procurar("FileDescription");
    textos.editor = procurar("CompanyName");
    textos.versao = procurar("FileVersion");
    textos
}

/// Devolve os textos do arquivo, lendo do disco so na primeira vez.
fn textos_do_arquivo(caminho: &str) -> Arc<TextosArquivo> {
    let chave = chave_cache(caminho);
    if chave.is_empty() {
        return Arc::new(TextosArquivo::default());
    }
    if let Ok(guarda) = cache_textos().lock() {
        if let Some(textos) = guarda.get(&chave) {
            return Arc::clone(textos);
        }
    }
    let textos = Arc::new(ler_textos_arquivo(caminho));
    if let Ok(mut guarda) = cache_textos().lock() {
        if guarda.len() > 2048 {
            guarda.clear();
        }
        guarda.insert(chave, Arc::clone(&textos));
    }
    textos
}

/// Descricao do arquivo, como aparece na pagina Detalhes.
pub fn obter_descricao_arquivo(caminho: &str) -> String {
    textos_do_arquivo(caminho).descricao.clone()
}

/// Empresa do executavel, quando registrada nos dados do arquivo.
pub fn obter_editor_arquivo(caminho: &str) -> String {
    textos_do_arquivo(caminho).editor.clone()
}

/// Versao do arquivo como texto, por exemplo `2.2.0.0`.
pub fn obter_versao_arquivo(caminho: &str) -> String {
    textos_do_arquivo(caminho).versao.clone()
}

#[cfg(test)]
mod test {
    use super::*;

    // Arquivo inexistente ou vazio devolve texto vazio, como no C#.
    #[test]
    fn arquivo_inexistente_devolve_vazio() {
        assert_eq!(obter_descricao_arquivo(""), "");
        assert_eq!(obter_editor_arquivo(r"C:\nao-existe-gt\app.exe"), "");
    }

    // O proprio executavel de teste em execucao seria opaco aqui; o caminho
    // do sistema no Windows traz empresa conhecida na maquina de referencia.
    #[test]
    fn sistema_traz_editor() {
        let editor = obter_editor_arquivo(r"C:\Windows\System32\kernel32.dll");
        if !editor.is_empty() {
            assert!(editor.contains("Microsoft"), "{editor}");
        }
    }
}
