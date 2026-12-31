//! Sessoes interativas do Windows pelas APIs WTS, com acoes revalidadas.

use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gt_core::paginas::{
    nome_usuario_sessao, traduzir_estado_sessao, SessaoUsuario, SessaoWindows,
};

use crate::processo_recursos::obter_sessao;

const CLASSE_NOME_USUARIO: i32 = 5;
const CLASSE_NOME_DOMINIO: i32 = 7;
const TTL_CACHE: Duration = Duration::from_secs(2);

#[repr(C)]
struct WtsSessionInfo {
    sessao_id: u32,
    _estacao: *mut u16,
    estado: i32,
}

#[link(name = "wtsapi32")]
unsafe extern "system" {
    fn WTSEnumerateSessionsW(
        servidor: *mut c_void,
        reservado: u32,
        versao: u32,
        informacoes: *mut *mut WtsSessionInfo,
        quantidade: *mut u32,
    ) -> i32;
    fn WTSQuerySessionInformationW(
        servidor: *mut c_void,
        sessao_id: u32,
        classe: i32,
        buffer: *mut *mut u16,
        bytes: *mut u32,
    ) -> i32;
    fn WTSFreeMemory(memoria: *mut c_void);
    fn WTSDisconnectSession(servidor: *mut c_void, sessao_id: u32, aguardar: i32) -> i32;
    fn WTSLogoffSession(servidor: *mut c_void, sessao_id: u32, aguardar: i32) -> i32;
}

/// Cache curto da enumeracao, como o cache de 2 segundos do C#.
fn cache() -> &'static Mutex<Option<(Instant, Vec<SessaoWindows>)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, Vec<SessaoWindows>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Invalida o cache depois de desconectar ou fazer logoff.
fn invalidar_cache() {
    if let Ok(mut guarda) = cache().lock() {
        *guarda = None;
    }
}

/// Consulta um texto de sessao (usuario ou dominio) pela API WTS.
fn consultar_texto(sessao_id: u32, classe: i32) -> String {
    let mut buffer: *mut u16 = std::ptr::null_mut();
    let mut bytes: u32 = 0;
    // SAFETY: a API aloca o buffer e informa o tamanho em bytes.
    let ok = unsafe {
        WTSQuerySessionInformationW(
            std::ptr::null_mut(),
            sessao_id,
            classe,
            &mut buffer,
            &mut bytes,
        )
    };
    if ok == 0 || buffer.is_null() {
        return String::new();
    }
    let texto = if bytes >= 2 {
        // SAFETY: o buffer contem `bytes` de texto UTF-16 alocado pela API.
        let unidades = unsafe { std::slice::from_raw_parts(buffer, (bytes / 2) as usize) };
        let fim = unidades
            .iter()
            .position(|u| *u == 0)
            .unwrap_or(unidades.len());
        String::from_utf16_lossy(&unidades[..fim])
    } else {
        String::new()
    };
    // SAFETY: buffer devolvido pela API WTS e liberado uma unica vez.
    unsafe {
        WTSFreeMemory(buffer as *mut c_void);
    }
    texto
}

/// Enumeracao completa das sessoes, sem cache.
fn ler_todas() -> Vec<SessaoWindows> {
    let mut resultado: Vec<SessaoWindows> = Vec::new();
    let sessao_atual = obter_sessao(std::process::id());
    let mut informacoes: *mut WtsSessionInfo = std::ptr::null_mut();
    let mut quantidade: u32 = 0;
    // SAFETY: a API devolve o vetor e a quantidade de sessoes.
    let ok = unsafe {
        WTSEnumerateSessionsW(
            std::ptr::null_mut(),
            0,
            1,
            &mut informacoes,
            &mut quantidade,
        )
    };
    if ok == 0 || informacoes.is_null() {
        return resultado;
    }
    for i in 0..quantidade as usize {
        // SAFETY: o vetor tem `quantidade` registros contiguos.
        let info = unsafe { &*informacoes.add(i) };
        if info.sessao_id == 0 {
            continue;
        }
        let usuario = consultar_texto(info.sessao_id, CLASSE_NOME_USUARIO);
        if usuario.is_empty() {
            continue;
        }
        let dominio = consultar_texto(info.sessao_id, CLASSE_NOME_DOMINIO);
        resultado.push(SessaoWindows {
            id: info.sessao_id,
            usuario,
            dominio,
            estado_codigo: info.estado as u32,
            atual: info.sessao_id == sessao_atual,
        });
    }
    // SAFETY: vetor devolvido pela API WTS e liberado uma unica vez.
    unsafe {
        WTSFreeMemory(informacoes as *mut c_void);
    }
    resultado
}

/// Sessoes do Windows com cache curto de 2 segundos.
pub fn ler_sessoes() -> Vec<SessaoWindows> {
    if let Ok(mut guarda) = cache().lock() {
        if let Some((quando, lista)) = guarda.as_ref() {
            if quando.elapsed() < TTL_CACHE && !lista.is_empty() {
                return lista.clone();
            }
        }
        let lista = ler_todas();
        *guarda = Some((Instant::now(), lista.clone()));
        return lista;
    }
    ler_todas()
}

/// Normaliza um nome de conta para comparacao: sem espacos nas pontas e em minusculas Unicode.
fn normalizar_conta(texto: &str) -> String {
    texto.trim().to_lowercase()
}

/// Verdadeiro quando o texto esperado identifica a conta crua da sessao.
///
/// Aceita o usuario bruto sozinho (`usuario`) ou com dominio (`dominio\usuario`),
/// sem diferenciar maiusculas e minusculas Unicode e sem usar o nome exibido.
fn identidade_confere(dominio: &str, usuario: &str, esperado: &str) -> bool {
    let esperado = normalizar_conta(esperado);
    let usuario = normalizar_conta(usuario);
    if esperado.is_empty() || usuario.is_empty() {
        return false;
    }
    if esperado == usuario {
        return true;
    }
    let dominio = normalizar_conta(dominio);
    !dominio.is_empty() && esperado == format!(r"{dominio}\{usuario}")
}

/// Verdadeiro quando a sessao existe e pertence ao usuario esperado.
fn sessao_confere(sessao_id: u32, usuario_esperado: &str) -> bool {
    if usuario_esperado.trim().is_empty() {
        return false;
    }
    for sessao in ler_todas() {
        if sessao.id != sessao_id {
            continue;
        }
        return identidade_confere(&sessao.dominio, &sessao.usuario, usuario_esperado);
    }
    false
}

/// Desconecta uma sessao depois de conferir o usuario bruto esperado (`usuario` ou `dominio\usuario`).
pub fn desconectar(sessao_id: u32, usuario_esperado: &str) -> bool {
    if !sessao_confere(sessao_id, usuario_esperado) {
        return false;
    }
    // SAFETY: sessao conferida na lista atual do Windows.
    let ok = unsafe { WTSDisconnectSession(std::ptr::null_mut(), sessao_id, 0) };
    if ok != 0 {
        invalidar_cache();
        true
    } else {
        false
    }
}

/// Faz logoff de uma sessao depois de conferir o usuario bruto esperado (`usuario` ou `dominio\usuario`).
pub fn fazer_logoff(sessao_id: u32, usuario_esperado: &str) -> bool {
    if !sessao_confere(sessao_id, usuario_esperado) {
        return false;
    }
    // SAFETY: sessao conferida na lista atual do Windows.
    let ok = unsafe { WTSLogoffSession(std::ptr::null_mut(), sessao_id, 0) };
    if ok != 0 {
        invalidar_cache();
        true
    } else {
        false
    }
}

/// Linhas da pagina Usuarios a partir das sessoes WTS, com reserva local.
pub fn ler_sessoes_para_ui(nome_completo: bool) -> Vec<SessaoUsuario> {
    let mut resultado: Vec<SessaoUsuario> = Vec::new();
    for sessao in ler_sessoes() {
        let exibido = nome_usuario_sessao(&sessao.dominio, &sessao.usuario, nome_completo);
        resultado.push(SessaoUsuario {
            sessao_id: sessao.id as i32,
            usuario: exibido,
            usuario_bruto: sessao.usuario,
            dominio: sessao.dominio,
            status: traduzir_estado_sessao(sessao.estado_codigo).to_string(),
            estado_codigo: sessao.estado_codigo,
            atual: sessao.atual,
            ..Default::default()
        });
    }
    if resultado.is_empty() {
        let usuario = std::env::var("USERNAME").unwrap_or_default();
        let dominio = std::env::var("USERDOMAIN").unwrap_or_default();
        let exibido = nome_usuario_sessao(&dominio, &usuario, nome_completo);
        resultado.push(SessaoUsuario {
            sessao_id: obter_sessao(std::process::id()) as i32,
            usuario: exibido,
            usuario_bruto: usuario,
            dominio,
            status: "Em execução".to_string(),
            estado_codigo: 0,
            atual: true,
            ..Default::default()
        });
    }
    resultado
}

#[cfg(test)]
mod test {
    use super::*;

    // Sessoes reais nao incluem a sessao 0 e tem usuario.
    #[test]
    fn sessoes_reais() {
        let sessoes = ler_sessoes();
        for sessao in &sessoes {
            assert_ne!(sessao.id, 0);
            assert!(!sessao.usuario.is_empty());
        }
        let para_ui = ler_sessoes_para_ui(false);
        assert!(!para_ui.is_empty());
        assert!(para_ui.iter().all(|s| !s.usuario.is_empty() && !s.status.is_empty()));
    }

    // Sessao inexistente e recusada nas duas acoes.
    #[test]
    fn acoes_recusam_sessao_inexistente() {
        assert!(!desconectar(999_999, "ninguem"));
        assert!(!fazer_logoff(999_999, "ninguem"));
    }

    // Comparacao usa a identidade crua, sem caixa, com dominio opcional e conta de sistema.
    #[test]
    fn identidade_crua_compara_sem_depender_do_nome_exibido() {
        assert!(identidade_confere("", "éder", "ÉDER"));
        assert!(identidade_confere("", "Éder", "éder"));
        assert!(identidade_confere("DESKTOP-X", "éder", r"desktop-x\ÉDER"));
        assert!(identidade_confere("DESKTOP-X", "éder", "éder"));
        assert!(!identidade_confere("DESKTOP-X", "éder", "eder"));
        assert!(!identidade_confere("DESKTOP-X", "éder", r"OUTRO\éder"));
        assert!(!identidade_confere("DESKTOP-X", "éder", ""));
        assert!(!identidade_confere("", "", "éder"));
        assert!(identidade_confere("NT AUTHORITY", "SYSTEM", r"nt authority\system"));
        assert!(identidade_confere("NT AUTHORITY", "SYSTEM", "SYSTEM"));
        assert!(!identidade_confere("NT AUTHORITY", "SYSTEM", "Sistema local"));
    }
}
