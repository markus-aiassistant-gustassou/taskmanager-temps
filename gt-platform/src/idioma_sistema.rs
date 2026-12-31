//! Idioma de exibicao configurado no Windows.

const MUI_LANGUAGE_NAME: u32 = 0x8;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserPreferredUILanguages(
        flags: u32,
        quantidade: *mut u32,
        buffer: *mut u16,
        tamanho: *mut u32,
    ) -> i32;
}

/// Primeira etiqueta da lista de idiomas de exibicao preferidos do Windows.
pub fn tag_do_idioma_do_windows() -> String {
    let mut quantidade: u32 = 0;
    let mut tamanho: u32 = 0;
    // SAFETY: o buffer nulo apenas mede o tamanho necessario.
    unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut quantidade,
            std::ptr::null_mut(),
            &mut tamanho,
        );
    }
    if tamanho == 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; tamanho as usize];
    // SAFETY: o buffer tem o tamanho medido e sera preenchido pela chamada.
    let ok = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut quantidade,
            buffer.as_mut_ptr(),
            &mut tamanho,
        )
    };
    if ok == 0 {
        return String::new();
    }
    primeiro_idioma(&buffer)
}

/// Extrai a primeira cadeia terminada em zero de um buffer de idiomas.
fn primeiro_idioma(buffer: &[u16]) -> String {
    let fim = buffer.iter().position(|&unidade| unidade == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..fim])
}

#[cfg(test)]
mod test {
    use super::primeiro_idioma;

    // A lista de idiomas do Windows vem separada por zeros e vale a primeira.
    #[test]
    fn primeiro_idioma_da_lista() {
        let lista: Vec<u16> = "pt-BR\0en-US\0"
            .encode_utf16()
            .collect();
        assert_eq!(primeiro_idioma(&lista), "pt-BR");
        assert_eq!(primeiro_idioma(&[0]), "");
        assert_eq!(primeiro_idioma(&[]), "");
    }
}
