//! Aberturas pelo Shell do Windows: propriedades, pesquisa e nova tarefa.

use std::ffi::c_void;
use std::fmt;
use std::path::{Path, PathBuf};
use gt_core::idioma::{self, erros, Idioma};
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

/// Abre o Visual Studio para depurar o processo, como o menu Depurar do C#.
pub fn depurar(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    std::process::Command::new("devenv.exe")
        .arg(format!("/p {pid}"))
        .spawn()
        .is_ok()
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(estrutura: *mut EstruturaAbrirArquivo) -> i32;
}

#[repr(C)]
struct EstruturaAbrirArquivo {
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

/// Abre o seletor de arquivos do Windows e devolve o caminho escolhido.
pub fn procurar_arquivo(titulo: &str, filtro_texto: &str) -> Option<String> {
    let mut filtro: Vec<u16> = filtro_texto.encode_utf16().collect();
    filtro.push(0);
    let titulo_wide = para_wide(titulo);
    let mut buffer = vec![0u16; 32768];
    let mut estrutura = EstruturaAbrirArquivo {
        tamanho: std::mem::size_of::<EstruturaAbrirArquivo>() as u32,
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
        pasta_inicial: std::ptr::null(),
        titulo: titulo_wide.as_ptr(),
        // OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST
        flags: 0x4 | 0x8 | 0x800 | 0x1000,
        deslocamento_arquivo: 0,
        extensao_arquivo: 0,
        extensao_padrao: std::ptr::null(),
        dados_personalizados: 0,
        gancho: None,
        nome_modelo: std::ptr::null(),
        reservado: std::ptr::null_mut(),
        reservado_dw: 0,
        flags_extra: 0,
    };
    // SAFETY: buffer e filtro vivem ate o fim da chamada e os tamanhos batem
    // com as estruturas declaradas.
    let ok = unsafe { GetOpenFileNameW(&mut estrutura) };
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

/// Abre um programa do sistema pelo Shell, como services.msc ou netplwiz.
pub fn abrir_programa_sistema(nome: &str) -> bool {
    if nome.trim().is_empty() {
        return false;
    }
    executar_shell(Some("open"), nome, None, None)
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
pub(crate) fn quotar_se_precisar(texto: &str) -> String {
    if texto.is_empty() {
        return "\"\"".to_string();
    }
    if texto.chars().any(|c| c.is_whitespace()) {
        format!("\"{}\"", texto.replace('"', "\\\""))
    } else {
        texto.to_string()
    }
}

/// Falha ao executar uma nova tarefa pelo Shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroNovaTarefa {
    /// Nome vazio.
    Vazia,
    /// Comando sem partes executaveis.
    ComandoVazio,
    /// O usuario cancelou a elevacao.
    ElevacaoCancelada,
    /// O Shell nao abriu o arquivo informado.
    Abrir(String),
}

impl ErroNovaTarefa {
    /// Texto para a interface no idioma pedido.
    pub fn mensagem(&self, idioma: Idioma) -> String {
        match self {
            Self::Vazia => idioma::texto(idioma, erros::ERRO_NOVA_TAREFA_VAZIA).to_string(),
            Self::ComandoVazio => {
                idioma::texto(idioma, erros::ERRO_NOVA_TAREFA_COMANDO_VAZIO).to_string()
            }
            Self::ElevacaoCancelada => {
                idioma::texto(idioma, erros::ERRO_NOVA_TAREFA_CANCELADA).to_string()
            }
            Self::Abrir(arquivo) => {
                idioma::formatar(idioma, erros::ERRO_NOVA_TAREFA_ABRIR, &[arquivo])
            }
        }
    }
}

impl fmt::Display for ErroNovaTarefa {
    /// Escreve a mensagem em portugues para diagnosticos.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(&self.mensagem(Idioma::Portugues))
    }
}

impl std::error::Error for ErroNovaTarefa {}

/// Executa uma nova tarefa pelo Shell, alta ou nao conforme o pedido.
pub fn executar_nova_tarefa(comando: &str, como_administrador: bool) -> Result<(), ErroNovaTarefa> {
    let comando = comando.trim();
    if comando.is_empty() {
        return Err(ErroNovaTarefa::Vazia);
    }
    let partes = processo_externo::dividir_comando(comando);
    if partes.is_empty() {
        return Err(ErroNovaTarefa::ComandoVazio);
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
        Err(ErroNovaTarefa::ElevacaoCancelada)
    } else {
        Err(ErroNovaTarefa::Abrir(arquivo))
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
    use super::{abrir_programa_sistema, depurar};
    // Depurar o PID zero e recusado sem abrir programa algum.
    #[test]
    fn depurar_pid_zero_recusa() {
        assert!(!depurar(0));
    }
    // Programa do sistema vazio e recusado sem tocar no Shell.
    #[test]
    fn programa_sistema_vazio_recusa() {
        assert!(!abrir_programa_sistema(""));
        assert!(!abrir_programa_sistema("   "));
    }
}
