//! Script de compilacao: gera o codigo Rust da interface Slint, embute o
//! instalador do PawnIO quando GT_PAWNIO_SETUP_EXE aponta para o arquivo e,
//! com GT_EMBUTIR_RECURSOS=1, embute manifesto e versao do Windows.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Manifesto de execucao: exige administrador e DPI por monitor.
const MANIFESTO: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<assembly manifestVersion="1.0" xmlns="urn:schemas-microsoft-com:asm.v1">
  <assemblyIdentity version="1.0.0.0" name="GerenciadorTemperaturas.app" />
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v2">
    <security>
      <requestedPrivileges xmlns="urn:schemas-microsoft-com:asm.v3">
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;

/// Encontra o rc.exe do Windows SDK ou do PATH, quando existe.
fn encontrar_rc() -> Option<PathBuf> {
    if let Some(caminho) = env::var_os("RC") {
        let caminho = PathBuf::from(caminho);
        if caminho.exists() {
            return Some(caminho);
        }
    }
    let mut versoes: Vec<PathBuf> = Vec::new();
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entradas) = kits.read_dir() {
        for entrada in entradas.flatten() {
            versoes.push(entrada.path());
        }
    }
    versoes.sort_by(|a, b| b.cmp(a));
    for versao in versoes {
        let candidato = versao.join("x64").join("rc.exe");
        if candidato.exists() {
            return Some(candidato);
        }
    }
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    None
}

/// Gera o .rc de versao e compila os recursos do Windows para o executavel.
fn embutir_recursos(saida: &Path) {
    let versao = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.9.0".to_string());
    let mut partes: Vec<&str> = versao.split('.').collect();
    while partes.len() < 4 {
        partes.push("0");
    }
    let numerica = partes[..4].join(", ");
    let manifesto = saida.join("app.manifest");
    std::fs::write(&manifesto, MANIFESTO).expect("gravar app.manifest");
    let manifesto_texto = manifesto.to_string_lossy().replace('\\', "/");
    let rc = format!(
        "1 VERSIONINFO\nFILEVERSION {numerica}\nPRODUCTVERSION {numerica}\nFILEFLAGSMASK 0x3fL\nFILEFLAGS 0x0L\nFILEOS 0x40004L\nFILETYPE 0x1L\nFILESUBTYPE 0x0L\nBEGIN\n    BLOCK \"StringFileInfo\"\n    BEGIN\n        BLOCK \"040904B0\"\n        BEGIN\n            VALUE \"FileDescription\", \"Gerenciador de Tarefas com Temperaturas\"\n            VALUE \"FileVersion\", \"{versao}.0\"\n            VALUE \"InternalName\", \"taskmanager-temps\"\n            VALUE \"OriginalFilename\", \"taskmanager-temps.exe\"\n            VALUE \"ProductName\", \"Gerenciador de Tarefas com Temperaturas\"\n            VALUE \"ProductVersion\", \"{versao}.0\"\n        END\n    END\n    BLOCK \"VarFileInfo\"\n    BEGIN\n        VALUE \"Translation\", 0x409, 1200\n    END\nEND\n1 RT_MANIFEST \"{manifesto}\"\n",
        manifesto = manifesto_texto
    );
    let caminho_rc = saida.join("app.rc");
    let caminho_res = saida.join("app.res");
    std::fs::write(&caminho_rc, rc).expect("gravar app.rc");
    let Some(rc_exe) = encontrar_rc() else {
        println!("cargo:warning=rc.exe nao encontrado; recursos do Windows nao embutidos");
        return;
    };
    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&caminho_res)
        .arg(&caminho_rc)
        .status();
    match status {
        Ok(s) if s.success() && caminho_res.exists() => {
            println!("cargo:rustc-link-arg={}", caminho_res.to_string_lossy());
        }
        outro => {
            println!("cargo:warning=rc.exe falhou ({outro:?}); recursos nao embutidos");
        }
    }
}

fn main() {
    slint_build::compile("ui/main.slint").expect("compilar ui/main.slint");
    println!("cargo:rerun-if-env-changed=GT_PAWNIO_SETUP_EXE");
    println!("cargo:rerun-if-env-changed=GT_EMBUTIR_RECURSOS");
    let expressao = match env::var_os("GT_PAWNIO_SETUP_EXE") {
        Some(caminho) if Path::new(&caminho).exists() => {
            println!("cargo:rerun-if-changed={}", caminho.to_string_lossy());
            format!("include_bytes!(r#\"{}\"#)", caminho.to_string_lossy())
        }
        _ => "&[]".to_string(),
    };
    let saida = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR do build"));
    std::fs::write(
        saida.join("pawnio_setup.rs"),
        format!("pub static PAWNIO_SETUP: &[u8] = {expressao};\n"),
    )
    .expect("gravar pawnio_setup.rs");
    if env::var_os("GT_EMBUTIR_RECURSOS").is_some_and(|v| v != "0") {
        embutir_recursos(&saida);
    }
}
