use std::fs;
use std::path::{Path, PathBuf};

use gt_core::atualizacao::APP_ID_INSTALADOR;

/// Raiz do workspace, um nivel acima de gt-core.
fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("pai de gt-core")
        .to_path_buf()
}

/// Le um arquivo do workspace como texto.
fn ler(relativo: &str) -> String {
    fs::read_to_string(raiz().join(relativo)).unwrap_or_else(|erro| panic!("{relativo}: {erro}"))
}

/// Valor entre aspas da primeira linha que comeca com o prefixo.
fn valor_entre_aspas(texto: &str, prefixo: &str) -> String {
    texto
        .lines()
        .find_map(|linha| linha.trim().strip_prefix(prefixo))
        .and_then(|resto| resto.trim().strip_prefix('"'))
        .and_then(|resto| resto.split('"').next())
        .unwrap_or_else(|| panic!("prefixo ausente: {prefixo}"))
        .to_string()
}

/// Versao do pacote gt-app declarada no Cargo.lock.
fn versao_no_lock(texto: &str) -> String {
    let inicio = texto
        .find("name = \"gt-app\"")
        .expect("pacote gt-app no Cargo.lock");
    let bloco = &texto[inicio..];
    valor_entre_aspas(bloco, "version = ")
}

// A versao atual e o AppId precisam bater entre manifesto, lock, instalador e documentos.
#[test]
fn versao_e_appid_consistentes() {
    let manifesto = ler("gt-app/Cargo.toml");
    let versao = valor_entre_aspas(&manifesto, "version = ");
    assert_eq!(versao, "0.20.0");
    assert_eq!(versao_no_lock(&ler("Cargo.lock")), versao);
    assert_eq!(
        valor_entre_aspas(&ler("installer/taskmanager-temps.iss"), "#define MyAppVersion "),
        versao
    );
    assert!(ler("AGENTS.md").contains(&format!("({versao})")));
    assert!(ler("README.md").contains(&format!("/DMyAppVersion={versao} ")));
    assert!(
        ler("docs/instalacao-atualizacao.md")
            .contains(&format!("/DMyAppVersion={versao} "))
    );
    assert!(ler("docs/sensores.md").contains(&format!("A versão Rust ({versao})")));
    assert!(ler("docs/revisao-codigo.md").contains(&format!("A versão vigente é a Rust {versao}")));
    let iss = ler("installer/taskmanager-temps.iss");
    assert!(iss.contains(&format!("AppId={{{APP_ID_INSTALADOR}")));
}
