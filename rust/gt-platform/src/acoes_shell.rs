//! Aberturas pelo Shell do Windows: propriedades, pesquisa e nova tarefa.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use gt_core::processo::ProcessoLeitura;

use crate::hawk::winapi::{para_wide, ultimo_erro};
use crate::processo_externo;

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteExW(informacao: *mut InfoShell) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reservado: *mut c_void, tipo: u32) -> i32;
    fn CoUninitialize();
}

const COINIT_APARTMENTTHREADED: u32 = 0x2;
const COINIT_DISABLE_OLE1DDE: u32 = 0x4;

#[link(name = "user32")]
unsafe extern "system" {
    fn ShowWindow(janela: *mut c_void, comando: i32) -> i32;
    fn SetForegroundWindow(janela: *mut c_void) -> i32;
}

#[repr(C)]
struct InfoShell {
    tamanho: u32,
    mascara: u32,
    janela: *mut c_void,
    verbo: *const u16,
    arquivo: *const u16,
    parametros: *const u16,
    pasta: *const u16,
    mostrar: i32,
    app_instancia: *mut c_void,
    lista_id: *mut c_void,
    classe: *const u16,
    chave_classe: *mut c_void,
    tecla_atalho: u32,
    _reservado: u32,
    icone: *mut c_void,
    processo: *mut c_void,
}

/// Pasta da Area de Trabalho do usuario atual.
pub(crate) fn caminho_area_trabalho() -> PathBuf {
    match std::env::var_os("USERPROFILE") {
        Some(base) => PathBuf::from(base).join("Desktop"),
        None => PathBuf::from("Desktop"),
    }
}

/// Executa o ShellExecute com verbo, arquivo, parametros e pasta opcionais.
pub(crate) fn executar_shell(
    verbo: Option<&str>,
    arquivo: &str,
    parametros: Option<&str>,
    pasta: Option<&str>,
) -> bool {
    let verbo_wide = verbo.map(para_wide);
    let arquivo_wide = para_wide(arquivo);
    let parametros_wide = parametros.map(para_wide);
    let pasta_wide = pasta.map(para_wide);
    let mut info = InfoShell {
        tamanho: std::mem::size_of::<InfoShell>() as u32,
        mascara: 0,
        janela: std::ptr::null_mut(),
        verbo: verbo_wide.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null()),
        arquivo: arquivo_wide.as_ptr(),
        parametros: parametros_wide
            .as_ref()
            .map(|v| v.as_ptr())
            .unwrap_or(std::ptr::null()),
        pasta: pasta_wide.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null()),
        mostrar: 1,
        app_instancia: std::ptr::null_mut(),
        lista_id: std::ptr::null_mut(),
        classe: std::ptr::null(),
        chave_classe: std::ptr::null_mut(),
        tecla_atalho: 0,
        _reservado: 0,
        icone: std::ptr::null_mut(),
        processo: std::ptr::null_mut(),
    };
    // SAFETY: todas as cadeias vivem ate o fim da chamada e a estrutura tem
    // o tamanho declarado no primeiro campo.
    // ShellExecuteEx pode chamar extensoes do Shell, que esperam o thread
    // em apartamento STA. Se o thread ja estiver em outro modo, so segue.
    let inicializou = unsafe {
        let resultado = CoInitializeEx(
            std::ptr::null_mut(),
            COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE,
        );
        resultado == 0 || resultado == 1
    };
    let ok = unsafe { ShellExecuteExW(&mut info) };
    if inicializou {
        // SAFETY: este thread recebeu a inicializacao acima e ainda nao saiu.
        unsafe {
            CoUninitialize();
        }
    }
    ok != 0
}

/// Abre o Explorer mostrando o arquivo selecionado.
pub fn abrir_local_do_arquivo(caminho: &str) -> bool {
    if caminho.trim().is_empty() || !Path::new(caminho).exists() {
        return false;
    }
    std::process::Command::new("explorer.exe")
        .arg(format!("/select,\"{caminho}\""))
        .spawn()
        .is_ok()
}

/// Abre a janela Propriedades do arquivo.
pub fn abrir_propriedades(caminho: &str) -> bool {
    if caminho.trim().is_empty() {
        return false;
    }
    executar_shell(Some("properties"), caminho, None, None)
}

/// Codifica um texto para consulta em URL (percentual em UTF-8).
fn codificar_consulta(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for byte in texto.bytes() {
        let livre = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if livre {
            saida.push(byte as char);
        } else {
            saida.push_str(&format!("%{byte:02X}"));
        }
    }
    saida
}

/// Pesquisa o processo no Bing e abre no navegador padrao.
pub fn pesquisar_online(item: &ProcessoLeitura) -> bool {
    let consulta = format!("{} {}", item.nome_amigavel, item.nome_executavel);
    let consulta = consulta.trim();
    let url = format!(
        "https://www.bing.com/search?q={}",
        codificar_consulta(consulta)
    );
    executar_shell(Some("open"), &url, None, None)
}

/// Restaura e traz para frente a janela principal do processo.
pub fn alternar_para(janela: usize) -> bool {
    if janela == 0 {
        return false;
    }
    let ponteiro = janela as *mut c_void;
    // SAFETY: o valor veio da enumeracao de janelas do sistema.
    unsafe {
        ShowWindow(ponteiro, 9);
    }
    // SAFETY: mesmo HWND valido da chamada acima.
    let ok = unsafe { SetForegroundWindow(ponteiro) };
    ok != 0
}

/// Pasta de trabalho derivada do arquivo pedido, ou a Area de Trabalho.
fn pasta_de_trabalho(arquivo: &str) -> PathBuf {
    if let Ok(absoluto) = std::path::absolute(arquivo) {
        if let Some(pai) = absoluto.parent() {
            if pai.is_dir() {
                return pai.to_path_buf();
            }
        }
    }
    caminho_area_trabalho()
}

/// Junta os argumentos com aspas quando preciso, como no C#.
fn quotar_se_precisar(texto: &str) -> String {
    if texto.is_empty() {
        return "\"\"".to_string();
    }
    if texto.chars().any(|c| c.is_whitespace()) {
        format!("\"{}\"", texto.replace('"', "\\\""))
    } else {
        texto.to_string()
    }
}

/// Executa uma nova tarefa pelo Shell, alta ou nao conforme o pedido.
pub fn executar_nova_tarefa(comando: &str, como_administrador: bool) -> Result<(), String> {
    let comando = comando.trim();
    if comando.is_empty() {
        return Err("Digite o nome de um programa, pasta ou documento.".to_string());
    }
    let partes = processo_externo::dividir_comando(comando);
    if partes.is_empty() {
        return Err("Comando vazio.".to_string());
    }
    let arquivo = partes[0].clone();
    let argumentos = partes[1..]
        .iter()
        .map(|parte| quotar_se_precisar(parte))
        .collect::<Vec<String>>()
        .join(" ");
    let pasta = pasta_de_trabalho(&arquivo);
    let pasta_texto = pasta.to_string_lossy().into_owned();
    let verbo = if como_administrador {
        Some("runas")
    } else {
        None
    };
    let parametros = if argumentos.is_empty() {
        None
    } else {
        Some(argumentos.as_str())
    };
    if executar_shell(verbo, &arquivo, parametros, Some(&pasta_texto)) {
        Ok(())
    } else if ultimo_erro() == 1223 {
        Err("A elevação foi cancelada.".to_string())
    } else {
        Err(format!(
            "Não foi possível abrir '{arquivo}'. Verifique o nome e tente de novo."
        ))
    }
}

#[cfg(test)]
mod test {
    use super::executar_nova_tarefa;
    use super::quotar_se_precisar;

    // Argumento com espaco ganha aspas e meio vazio vira aspas vazias.
    #[test]
    fn quotar_argumentos() {
        assert_eq!(quotar_se_precisar("simples"), "simples");
        assert_eq!(quotar_se_precisar("com espaco"), "\"com espaco\"");
        assert_eq!(quotar_se_precisar(""), "\"\"");
    }

    // Comando vazio e recusado sem tocar no Shell.
    #[test]
    fn nova_tarefa_vazia_recusa() {
        assert!(executar_nova_tarefa("   ", false).is_err());
    }
}
