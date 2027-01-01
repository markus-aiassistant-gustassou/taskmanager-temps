//! Entrada deste programa na inicializacao do Windows.

use std::path::Path;

use crate::registro::{ChaveRegistro, RaizRegistro};

/// Chave Run do usuario atual, lida na pagina Inicializacao.
const SUBCHAVE_RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Nome do valor deste programa na chave Run.
const NOME_VALOR: &str = "GerenciadorTemperaturas";

/// Linha de comando do executavel, entre aspas para caminhos com espaco.
pub fn comando(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

/// Liga ou desliga o valor na subchave informada.
fn definir_em(
    raiz: RaizRegistro,
    subchave: &str,
    nome: &str,
    comando: &str,
    ligar: bool,
) -> bool {
    if ligar {
        match ChaveRegistro::criar_em(raiz, subchave) {
            Some(chave) => chave.definir_texto(nome, comando),
            None => false,
        }
    } else {
        match ChaveRegistro::abrir_escrita_em(raiz, subchave) {
            Some(chave) => chave.apagar_valor(nome),
            None => true,
        }
    }
}

/// Liga ou desliga a entrada do executavel atual na inicializacao do Windows.
pub fn definir(ligar: bool) -> bool {
    match std::env::current_exe() {
        Ok(exe) => definir_em(
            RaizRegistro::Usuario,
            SUBCHAVE_RUN,
            NOME_VALOR,
            &comando(&exe),
            ligar,
        ),
        Err(_) => false,
    }
}

#[cfg(test)]
mod test {
    use super::{comando, definir_em, NOME_VALOR};
    use crate::registro::{para_wide, ChaveRegistro, RaizRegistro};
    use std::path::Path;

    unsafe extern "system" {
        fn RegDeleteTreeW(raiz: *mut std::ffi::c_void, subchave: *const u16) -> i32;
    }

    /// Apaga a subchave temporaria de HKCU ao sair do teste.
    struct ChaveTemporaria {
        caminho: String,
    }

    impl Drop for ChaveTemporaria {
        /// Apaga a subchave temporaria de HKCU ao sair do teste.
    fn drop(&mut self) {
            let wide = para_wide(&self.caminho);
            // SAFETY: o caminho pertence a chave criada pelo teste.
            unsafe {
                RegDeleteTreeW(0x8000_0001usize as *mut std::ffi::c_void, wide.as_ptr());
            }
        }
    }

    // Comando do exe vem entre aspas para caminhos com espaco.
    #[test]
    fn comando_vem_entre_aspas() {
        assert_eq!(
            comando(Path::new(r"C:\Program Files\Gerenciador\app.exe")),
            "\"C:\\Program Files\\Gerenciador\\app.exe\""
        );
    }

    // Ligar grava o valor e desligar apaga na chave temporaria.
    #[test]
    fn liga_e_desliga_em_chave_temporaria() {
        let subchave = format!(
            r"Software\GerenciadorTemperaturasTestes\{}",
            std::process::id()
        );
        let _guarda = ChaveTemporaria {
            caminho: subchave.clone(),
        };
        assert!(definir_em(
            RaizRegistro::Usuario,
            &subchave,
            NOME_VALOR,
            "\"C:\\app.exe\"",
            true
        ));
        let chave = ChaveRegistro::abrir_em(RaizRegistro::Usuario, &subchave).expect("abrir");
        assert_eq!(chave.texto(NOME_VALOR).as_deref(), Some("\"C:\\app.exe\""));
        drop(chave);
        assert!(definir_em(
            RaizRegistro::Usuario,
            &subchave,
            NOME_VALOR,
            "",
            false
        ));
        let chave = ChaveRegistro::abrir_em(RaizRegistro::Usuario, &subchave).expect("abrir");
        assert_eq!(chave.texto(NOME_VALOR), None);
    }
}
