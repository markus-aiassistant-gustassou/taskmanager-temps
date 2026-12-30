//! Extracao de icones de executaveis do Windows para uso na interface.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use crate::hawk::winapi::para_wide;

/// Imagem de icone em RGBA, pronta para a interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagemIcone {
    /// Largura em pixels.
    pub largura: u32,
    /// Altura em pixels.
    pub altura: u32,
    /// Pixels RGBA em linhas de cima para baixo.
    pub rgba: Vec<u8>,
}

#[repr(C)]
#[derive(Default)]
struct IconeInfo {
    icone: i32,
    x_hotspot: u32,
    y_hotspot: u32,
    mascara: *mut c_void,
    cor: *mut c_void,
}

#[repr(C)]
#[derive(Default)]
struct Bitmap {
    tipo: i32,
    largura: i32,
    altura: i32,
    bytes_linha: i32,
    planos: u16,
    bits_pixel: u16,
    bits: *mut c_void,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct BitmapInfoHeader {
    tamanho: u32,
    largura: i32,
    altura: i32,
    planos: u16,
    bits: u16,
    compressao: u32,
    tamanho_imagem: u32,
    x: i32,
    y: i32,
    usadas: u32,
    importantes: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct BitmapInfo {
    cabecalho: BitmapInfoHeader,
    cores: [u32; 2],
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ExtractIconExW(
        arquivo: *const u16,
        indice: i32,
        grande: *mut *mut c_void,
        pequeno: *mut *mut c_void,
        quantos: u32,
    ) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn DestroyIcon(icone: *mut c_void) -> i32;
    fn GetIconInfo(icone: *mut c_void, informacao: *mut IconeInfo) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn GetObjectW(objeto: *mut c_void, tamanho: i32, buffer: *mut c_void) -> i32;
    fn CreateCompatibleDC(dc: *mut c_void) -> *mut c_void;
    fn DeleteDC(dc: *mut c_void) -> i32;
    fn DeleteObject(objeto: *mut c_void) -> i32;
    fn GetDIBits(
        dc: *mut c_void,
        bitmap: *mut c_void,
        inicio: u32,
        linhas: u32,
        bits: *mut c_void,
        informacao: *mut BitmapInfo,
        uso: u32,
    ) -> i32;
}

/// Bitmaps e DC copiados do icone, liberados ao sair de escopo.
struct RecursosIcone {
    cor: *mut c_void,
    mascara: *mut c_void,
    dc: *mut c_void,
}

impl Drop for RecursosIcone {
    /// Libera os bitmaps e o DC uma unica vez.
    fn drop(&mut self) {
        // SAFETY: os handles foram criados por este fluxo e ainda nao liberados.
        unsafe {
            if !self.cor.is_null() {
                DeleteObject(self.cor);
            }
            if !self.mascara.is_null() {
                DeleteObject(self.mascara);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
        }
    }
}

/// Monta o cabecalho de um bitmap de 32 bits ou de mascara de 1 bit.
fn cabecalho(largura: u32, altura: u32, bits: u16) -> BitmapInfoHeader {
    BitmapInfoHeader {
        tamanho: std::mem::size_of::<BitmapInfoHeader>() as u32,
        largura: largura as i32,
        altura: altura as i32,
        planos: 1,
        bits,
        compressao: 0,
        tamanho_imagem: 0,
        x: 0,
        y: 0,
        usadas: 0,
        importantes: 0,
    }
}

/// Converte um HICON em RGBA usando a cor e a mascara do proprio icone.
fn converter_icone(icone: *mut c_void) -> Option<ImagemIcone> {
    let mut informacao = IconeInfo::default();
    // SAFETY: o HICON veio de ExtractIconExW e a estrutura local tem o
    // layout que GetIconInfo preenche.
    if unsafe { GetIconInfo(icone, &mut informacao) } == 0 {
        return None;
    }
    let mut recursos = RecursosIcone {
        cor: informacao.cor,
        mascara: informacao.mascara,
        dc: std::ptr::null_mut(),
    };
    if recursos.cor.is_null() {
        return None;
    }
    let mut bitmap = Bitmap::default();
    // SAFETY: o bitmap de cor e um HBITMAP valido do GetIconInfo.
    let lido = unsafe {
        GetObjectW(
            recursos.cor,
            std::mem::size_of::<Bitmap>() as i32,
            &mut bitmap as *mut Bitmap as *mut c_void,
        )
    };
    if lido == 0 {
        return None;
    }
    let largura = bitmap.largura;
    let altura = bitmap.altura.abs();
    if !(1..=512).contains(&largura) || !(1..=512).contains(&altura) {
        return None;
    }
    let largura = largura as u32;
    let altura = altura as u32;
    // SAFETY: DC compativel temporario, liberado no Drop de RecursosIcone.
    recursos.dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
    if recursos.dc.is_null() {
        return None;
    }

    let mut info_cor = BitmapInfo {
        cabecalho: cabecalho(largura, altura, 32),
        cores: [0; 2],
    };
    let mut cor = vec![0u8; largura as usize * altura as usize * 4];
    // SAFETY: os buffers tem o tamanho pedido por largura, altura e 32 bits.
    let linhas_cor = unsafe {
        GetDIBits(
            recursos.dc,
            recursos.cor,
            0,
            altura,
            cor.as_mut_ptr() as *mut c_void,
            &mut info_cor,
            0,
        )
    };
    if linhas_cor == 0 {
        return None;
    }
    let tem_alfa = bitmap.bits_pixel == 32 && cor.chunks_exact(4).any(|pixel| pixel[3] != 0);

    let mut mascara: Vec<u8> = Vec::new();
    let mut bytes_linha_mascara = 0usize;
    let mut tem_mascara = false;
    if !recursos.mascara.is_null() {
        let mut info_mascara = BitmapInfo {
            cabecalho: cabecalho(largura, altura, 1),
            cores: [0; 2],
        };
        bytes_linha_mascara = (((largura + 31) / 32) * 4) as usize;
        mascara = vec![0u8; bytes_linha_mascara * altura as usize];
        // SAFETY: o buffer da mascara tem as linhas alinhadas em 4 bytes.
        let linhas_mascara = unsafe {
            GetDIBits(
                recursos.dc,
                recursos.mascara,
                0,
                altura,
                mascara.as_mut_ptr() as *mut c_void,
                &mut info_mascara,
                0,
            )
        };
        tem_mascara = linhas_mascara != 0;
    }

    let mut rgba = vec![0u8; largura as usize * altura as usize * 4];
    for y in 0..altura as usize {
        // GetDIBits com altura positiva devolve de baixo para cima.
        let linha_origem = altura as usize - 1 - y;
        for x in 0..largura as usize {
            let origem = (linha_origem * largura as usize + x) * 4;
            let destino = (y * largura as usize + x) * 4;
            let transparece = if tem_mascara {
                let byte = mascara[linha_origem * bytes_linha_mascara + x / 8];
                (byte >> (7 - (x % 8))) & 1 == 1
            } else {
                false
            };
            let alfa = if tem_alfa {
                cor[origem + 3]
            } else if transparece {
                0
            } else {
                255
            };
            rgba[destino] = cor[origem + 2];
            rgba[destino + 1] = cor[origem + 1];
            rgba[destino + 2] = cor[origem];
            rgba[destino + 3] = alfa;
        }
    }
    Some(ImagemIcone {
        largura,
        altura,
        rgba,
    })
}

/// Extrai o primeiro icone do arquivo como HICON; quem chama deve destruir.
fn carregar_icone(arquivo: &str) -> Option<*mut c_void> {
    let wide = para_wide(arquivo);
    let mut grande: *mut c_void = std::ptr::null_mut();
    let mut pequeno: *mut c_void = std::ptr::null_mut();
    // SAFETY: o caminho termina em zero e os ponteiros de saida sao locais.
    let total = unsafe { ExtractIconExW(wide.as_ptr(), 0, &mut grande, &mut pequeno, 1) };
    if total == 0 {
        return None;
    }
    if !grande.is_null() {
        if !pequeno.is_null() {
            // SAFETY: o pequeno tambem foi extraido aqui e nao sera usado.
            unsafe {
                DestroyIcon(pequeno);
            }
        }
        Some(grande)
    } else if !pequeno.is_null() {
        Some(pequeno)
    } else {
        None
    }
}

/// Extrai o primeiro icone do arquivo em RGBA, sem cache.
pub fn icone_do_arquivo(arquivo: &str) -> Option<ImagemIcone> {
    if arquivo.trim().is_empty() || !Path::new(arquivo).exists() {
        return None;
    }
    let icone = carregar_icone(arquivo)?;
    let imagem = converter_icone(icone);
    // SAFETY: o HICON foi criado por carregar_icone e ainda nao foi liberado.
    unsafe {
        DestroyIcon(icone);
    }
    imagem
}

/// Cache de icones por caminho, como o IconeProvider do C#.
fn cache() -> &'static Mutex<HashMap<String, Option<ImagemIcone>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<ImagemIcone>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Extrai o icone do arquivo reaproveitando o resultado em cache.
pub fn obter_icone(arquivo: &str) -> Option<ImagemIcone> {
    if arquivo.trim().is_empty() || !Path::new(arquivo).exists() {
        return None;
    }
    let chave = arquivo.to_lowercase();
    if let Some(valor) = cache()
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .get(&chave)
    {
        return valor.clone();
    }
    let valor = icone_do_arquivo(arquivo);
    cache()
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .insert(chave, valor.clone());
    valor
}

#[cfg(test)]
mod test {
    use super::*;

    // Caminho vazio ou inexistente nao produz imagem.
    #[test]
    fn arquivo_vazio_ou_inexistente() {
        assert!(icone_do_arquivo("").is_none());
        assert!(icone_do_arquivo(r"C:\PastaQueNaoExiste\programa.exe").is_none());
    }

    // O Explorer tem icone real com parte transparente e parte visivel.
    #[test]
    fn icone_real_do_explorer() {
        let imagem = icone_do_arquivo(r"C:\Windows\explorer.exe").expect("icone do explorer");
        let pixels = imagem.rgba.chunks_exact(4);
        let visiveis = pixels.clone().filter(|pixel| pixel[3] > 0).count();
        let transparentes = pixels.clone().filter(|pixel| pixel[3] == 0).count();
        eprintln!(
            "icone {}x{} rgba={} visiveis={} transparentes={}",
            imagem.largura,
            imagem.altura,
            imagem.rgba.len(),
            visiveis,
            transparentes
        );
        assert!(imagem.largura >= 16 && imagem.largura <= 256);
        assert_eq!(
            imagem.rgba.len(),
            (imagem.largura * imagem.altura * 4) as usize
        );
        assert!(visiveis > 0, "icone sem pixels visiveis");
        assert!(transparentes > 0, "esperava pixels transparentes");
    }

    // O cache devolve a mesma imagem na segunda leitura.
    #[test]
    fn cache_devolve_mesmo_icone() {
        let primeira = obter_icone(r"C:\Windows\explorer.exe");
        let segunda = obter_icone(r"C:\Windows\EXPLORER.EXE");
        assert!(primeira.is_some());
        assert_eq!(primeira, segunda);
    }
}
