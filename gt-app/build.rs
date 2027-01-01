//! Script de compilacao: gera o codigo Rust da interface Slint, embute o
//! instalador do PawnIO quando GT_PAWNIO_SETUP_EXE aponta para o arquivo,
//! embute o driver HAWK quando GT_HAWK_SYS_FILE aponta para o arquivo e, com
//! GT_EMBUTIR_RECURSOS=1, embute manifesto, icone e versao do Windows.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

/// SHA-256 do instalador oficial do PawnIO 2.2.0.
const PAWNIO_SHA256: &str =
    "1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032";
/// SHA-256 do driver oficial HAWK 1.0.1.
const HAWK_SHA256: &str = "52bbb0da719ca46d84d51b0c387b5fe71f3547f1c2482c408bd8f083142a77d0";

/// Manifesto de execucao: DPI por monitor e abertura sem elevacao obrigatoria.
const MANIFESTO: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<assembly manifestVersion="1.0" xmlns="urn:schemas-microsoft-com:asm.v1">
  <assemblyIdentity version="1.0.0.0" name="GerenciadorTemperaturas.app" />
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v2">
    <security>
      <requestedPrivileges xmlns="urn:schemas-microsoft-com:asm.v3">
        <requestedExecutionLevel level="asInvoker" uiAccess="false" />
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

/// SHA-256 de um arquivo em hexadecimal maiusculo.
fn hash_hex(caminho: &Path) -> std::io::Result<String> {
    use std::fmt::Write as _;
    let bytes = std::fs::read(caminho)?;
    let resumo = Sha256::digest(&bytes);
    let mut texto = String::with_capacity(64);
    for byte in resumo {
        let _ = write!(texto, "{byte:02X}");
    }
    Ok(texto)
}

/// Gera o .rc de versao e icone e compila os recursos do Windows para o executavel.
fn embutir_recursos(saida: &Path, obrigatorio: bool) {
    let versao = env!("CARGO_PKG_VERSION");
    let mut partes: Vec<&str> = versao.split('.').collect();
    while partes.len() < 4 {
        partes.push("0");
    }
    let numerica = partes[..4].join(", ");
    let manifesto = saida.join("app.manifest");
    std::fs::write(&manifesto, MANIFESTO).expect("gravar app.manifest");
    let manifesto_texto = manifesto.to_string_lossy().replace('\\', "/");
    let icone = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR do build"),
    )
    .join("assets")
    .join("icone.ico");
    assert!(icone.is_file(), "icone ausente: {}", icone.display());
    let icone_texto = icone.to_string_lossy().replace('\\', "/");
    let rc = format!(
        "1 VERSIONINFO\nFILEVERSION {numerica}\nPRODUCTVERSION {numerica}\nFILEFLAGSMASK 0x3fL\nFILEFLAGS 0x0L\nFILEOS 0x40004L\nFILETYPE 0x1L\nFILESUBTYPE 0x0L\nBEGIN\n    BLOCK \"StringFileInfo\"\n    BEGIN\n        BLOCK \"040904B0\"\n        BEGIN\n            VALUE \"FileDescription\", \"Gerenciador de Tarefas com Temperaturas\"\n            VALUE \"FileVersion\", \"{versao}.0\"\n            VALUE \"InternalName\", \"taskmanager-temps\"\n            VALUE \"OriginalFilename\", \"taskmanager-temps.exe\"\n            VALUE \"ProductName\", \"Gerenciador de Tarefas com Temperaturas\"\n            VALUE \"ProductVersion\", \"{versao}.0\"\n        END\n    END\n    BLOCK \"VarFileInfo\"\n    BEGIN\n        VALUE \"Translation\", 0x409, 1200\n    END\nEND\n1 RT_MANIFEST \"{manifesto}\"\n1 ICON \"{icone}\"\n",
        manifesto = manifesto_texto,
        icone = icone_texto
    );
    let caminho_rc = saida.join("app.rc");
    let caminho_res = saida.join("app.res");
    std::fs::write(&caminho_rc, rc).expect("gravar app.rc");
    let Some(rc_exe) = encontrar_rc() else {
        if obrigatorio {
            panic!("rc.exe nao encontrado; recursos do Windows sao obrigatorios");
        }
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
            if obrigatorio {
                panic!("rc.exe falhou ({outro:?}); recursos do Windows nao embutidos");
            }
            println!("cargo:warning=rc.exe falhou ({outro:?}); recursos nao embutidos");
        }
    }
}

/// Monta a expressao Rust que embute o arquivo indicado pela variavel.
///
/// Com `obrigatorio`, exige o arquivo e confere seu SHA-256; sem ele, apenas
/// avisa e deixa o recurso vazio, como nas builds de desenvolvimento.
fn embutir_arquivo(variavel: &str, obrigatorio: bool, hash_esperado: &str) -> String {
    println!("cargo:rerun-if-env-changed={variavel}");
    match env::var_os(variavel) {
        Some(caminho) if Path::new(&caminho).is_file() => {
            let caminho = PathBuf::from(caminho);
            if obrigatorio {
                let obtido = hash_hex(&caminho).unwrap_or_else(|erro| {
                    panic!(
                        "{variavel}: nao foi possivel ler {}: {erro}",
                        caminho.display()
                    )
                });
                if !obtido.eq_ignore_ascii_case(hash_esperado) {
                    panic!(
                        "{variavel}: SHA-256 inesperado para {} (obtido {obtido}, esperado {hash_esperado})",
                        caminho.display()
                    );
                }
            }
            println!("cargo:rerun-if-changed={}", caminho.to_string_lossy());
            format!("include_bytes!(r#\"{}\"#)", caminho.to_string_lossy())
        }
        Some(caminho) => {
            let caminho = PathBuf::from(caminho);
            if obrigatorio {
                panic!(
                    "{variavel} aponta para um arquivo inexistente: {}",
                    caminho.display()
                );
            }
            println!("cargo:warning={variavel} aponta para um arquivo inexistente: {}", caminho.display());
            "&[]".to_string()
        }
        None => {
            if obrigatorio {
                panic!("{variavel} nao definido; a build de release exige o arquivo");
            }
            println!("cargo:warning={variavel} nao definido; recurso opcional nao sera embutido");
            "&[]".to_string()
        }
    }
}

/// Compila a interface, gera os arquivos embutidos e os recursos do Windows.
fn main() {
    slint_build::compile("ui/main.slint").expect("compilar ui/main.slint");
    println!("cargo:rerun-if-changed=assets/icone.ico");
    println!("cargo:rerun-if-env-changed=GT_EMBUTIR_RECURSOS");
    let recursos = env::var_os("GT_EMBUTIR_RECURSOS").is_some_and(|v| v != "0");
    let pawnio = embutir_arquivo("GT_PAWNIO_SETUP_EXE", recursos, PAWNIO_SHA256);
    let hawk = embutir_arquivo("GT_HAWK_SYS_FILE", recursos, HAWK_SHA256);
    let saida = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR do build"));
    std::fs::write(
        saida.join("pawnio_setup.rs"),
        format!("pub static PAWNIO_SETUP: &[u8] = {pawnio};\n"),
    )
    .expect("gravar pawnio_setup.rs");
    std::fs::write(
        saida.join("hawk_sys.rs"),
        format!("pub static HAWK_SYS: &[u8] = {hawk};\n"),
    )
    .expect("gravar hawk_sys.rs");
    if recursos {
        embutir_recursos(&saida, true);
    }
}
