use std::ffi::c_void;
use std::path::Path;

use super::*;
use crate::registro::para_wide;

const BASE_IFEO: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";

unsafe extern "system" {
    fn RegDeleteTreeW(raiz: *mut c_void, subchave: *const u16) -> i32;
}

/// Apaga a subchave temporaria ao final do teste, mesmo se houver falha.
struct ChaveTemporaria {
    caminho: String,
}

impl Drop for ChaveTemporaria {
    /// Apaga a subchave temporaria criada pelo teste.
    fn drop(&mut self) {
        let wide = para_wide(&self.caminho);
        // SAFETY: o caminho pertence a chave criada pelo teste.
        unsafe {
            RegDeleteTreeW(0x8000_0002usize as *mut c_void, wide.as_ptr());
        }
    }
}

// O valor Debugger guarda o caminho entre aspas.
#[test]
fn valor_do_debugger_vem_entre_aspas() {
    let exe = Path::new(r"C:\Program Files\Gerenciador de Temperaturas\taskmanager-temps.exe");
    assert_eq!(
        formatar_debugger(exe),
        r#""C:\Program Files\Gerenciador de Temperaturas\taskmanager-temps.exe""#
    );
}

// A comparacao ignora aspas, maiusculas e barra final.
#[test]
fn comparacao_normaliza_aspas_maiusculas_e_barra_final() {
    let exe = Path::new(r"C:\Program Files\App\taskmanager-temps.exe");
    assert!(mesmo_caminho(
        r#""c:\program files\app\TASKMANAGER-TEMPS.EXE""#,
        exe
    ));
    assert!(mesmo_caminho(r"C:\Program Files\App\taskmanager-temps.exe\", exe));
    assert!(!mesmo_caminho(r"C:\Program Files\Outro\app.exe", exe));
}

// Chave temporaria: ativa, confere conflito de outro programa e preserva valores vizinhos.
#[test]
fn ativa_desativa_e_preserva_outros_valores() {
    if !crate::elevacao::processo_elevado() {
        eprintln!("pulado: o teste da chave IFEO exige administrador");
        return;
    }
    let subchave = format!("{BASE_IFEO}\\gt-teste-{}.exe", std::process::id());
    let _guarda = ChaveTemporaria {
        caminho: subchave.clone(),
    };
    let exe = Path::new(r"C:\Program Files\Gerenciador de Temperaturas\taskmanager-temps.exe");
    let outro_exe = Path::new(r"D:\Outro\programa.exe");
    assert_eq!(
        estado_em(&subchave, exe).expect("ler estado inicial"),
        EstadoSubstituicao::Inativa
    );
    {
        let chave = ChaveRegistro::criar_em(RaizRegistro::Maquina, &subchave).expect("criar chave");
        assert!(chave.definir_texto("OutroValor", "manter"));
    }
    ativar_em(&subchave, exe).expect("ativar");
    assert_eq!(
        estado_em(&subchave, exe).expect("ler estado ativo"),
        EstadoSubstituicao::Ativa
    );
    let texto = ChaveRegistro::abrir_em(RaizRegistro::Maquina, &subchave)
        .expect("abrir chave")
        .texto(VALOR_DEBUGGER)
        .expect("valor gravado");
    assert_eq!(texto, formatar_debugger(exe));
    assert_eq!(
        estado_em(&subchave, outro_exe).expect("ler conflito"),
        EstadoSubstituicao::OutroPrograma(texto.clone())
    );
    assert!(!desativar_em(&subchave, outro_exe).expect("nao apagar de outro"));
    assert_eq!(
        ChaveRegistro::abrir_em(RaizRegistro::Maquina, &subchave)
            .expect("abrir chave")
            .texto(VALOR_DEBUGGER),
        Some(texto)
    );
    assert!(desativar_em(&subchave, exe).expect("desativar"));
    assert_eq!(
        estado_em(&subchave, exe).expect("ler estado final"),
        EstadoSubstituicao::Inativa
    );
    let chave = ChaveRegistro::abrir_em(RaizRegistro::Maquina, &subchave).expect("abrir chave");
    assert_eq!(chave.texto("OutroValor").as_deref(), Some("manter"));
    assert_eq!(chave.texto(VALOR_DEBUGGER), None);
}
