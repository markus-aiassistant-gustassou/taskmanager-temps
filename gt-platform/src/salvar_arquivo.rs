//! Seletor de salvar arquivo do Windows, para exportar textos.

use std::ffi::c_void;

use crate::acoes_shell::caminho_area_trabalho;
use crate::registro::para_wide;

unsafe extern "system" {
    fn GetSaveFileNameW(estrutura: *mut EstruturaSalvarArquivo) -> i32;
}

#[repr(C)]
struct EstruturaSalvarArquivo {
    tamanho: u32,
    janela_dona: *mut c_void,
    instancia: *const c_void,
    filtro: *const u16,
    filtro_personalizado: *mut u16,
    maximo_filtro_personalizado: u32,
    indice_filtro: u32,
    arquivo: *mut u16,
    maximo_arquivo: u32,
    titulo_arquivo: *mut u16,
    maximo_titulo_arquivo: u32,
    pasta_inicial: *const u16,
    titulo: *const u16,
    flags: u32,
    deslocamento_arquivo: u16,
    extensao_arquivo: u16,
    extensao_padrao: *const u16,
    dados_personalizados: isize,
    gancho: Option<unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize>,
    nome_modelo: *const u16,
    reservado: *mut c_void,
    reservado_dw: u32,
    flags_extra: u32,
}

/// Abre o seletor de salvar com nome sugerido e devolve o caminho escolhido.
pub fn salvar_arquivo(titulo: &str, filtro_texto: &str, nome_sugerido: &str) -> Option<String> {
    let mut filtro: Vec<u16> = filtro_texto.encode_utf16().collect();
    filtro.push(0);
    let titulo_wide = para_wide(titulo);
    let pasta = caminho_area_trabalho();
    let pasta_wide = para_wide(&pasta.to_string_lossy());
    let extensao = para_wide("csv");
    let mut buffer = vec![0u16; 32768];
    for (destino, origem) in buffer.iter_mut().zip(nome_sugerido.encode_utf16()) {
        *destino = origem;
    }
    let mut estrutura = EstruturaSalvarArquivo {
        tamanho: std::mem::size_of::<EstruturaSalvarArquivo>() as u32,
        janela_dona: std::ptr::null_mut(),
        instancia: std::ptr::null(),
        filtro: filtro.as_ptr(),
        filtro_personalizado: std::ptr::null_mut(),
        maximo_filtro_personalizado: 0,
        indice_filtro: 1,
        arquivo: buffer.as_mut_ptr(),
        maximo_arquivo: buffer.len() as u32,
        titulo_arquivo: std::ptr::null_mut(),
        maximo_titulo_arquivo: 0,
        pasta_inicial: pasta_wide.as_ptr(),
        titulo: titulo_wide.as_ptr(),
        // OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST
        flags: 0x2 | 0x8 | 0x800,
        deslocamento_arquivo: 0,
        extensao_arquivo: 0,
        extensao_padrao: extensao.as_ptr(),
        dados_personalizados: 0,
        gancho: None,
        nome_modelo: std::ptr::null(),
        reservado: std::ptr::null_mut(),
        reservado_dw: 0,
        flags_extra: 0,
    };
    // SAFETY: buffer, filtro e pastas vivem ate o fim da chamada.
    let ok = unsafe { GetSaveFileNameW(&mut estrutura) };
    if ok == 0 {
        return None;
    }
    let fim = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    let caminho = String::from_utf16_lossy(&buffer[..fim]);
    if caminho.trim().is_empty() {
        None
    } else {
        Some(caminho)
    }
}
