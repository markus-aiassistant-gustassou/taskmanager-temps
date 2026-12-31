//! Estado da assinatura digital de um arquivo e nome do publicador.
//!
//! Usa o certificado embutido (via Crypt32) e o `WinVerifyTrust`, sem acesso
//! a internet. O resultado fica em cache por caminho, tamanho e data.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

use crate::certificado::abrir_certificado;
use crate::certificado_nome::nome_simples_assunto;
use crate::hawk::winapi::para_wide;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    dados1: u32,
    dados2: u16,
    dados3: u16,
    dados4: [u8; 8],
}

const ACAO_GENERICA: Guid = Guid {
    dados1: 0x00AA_C56B,
    dados2: 0xCD44,
    dados3: 0x11D0,
    dados4: [0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE],
};

const WTD_UI_NONE: u32 = 2;
const WTD_REVOKE_NONE: u32 = 0;
const WTD_CHOICE_FILE: u32 = 1;
const WTD_STATEACTION_VERIFY: u32 = 1;
const WTD_STATEACTION_CLOSE: u32 = 2;

#[repr(C)]
struct WinTrustFileInfo {
    tamanho: u32,
    caminho: *const u16,
    arquivo: *mut c_void,
    assunto_conhecido: *const Guid,
}

#[repr(C)]
struct WinTrustData {
    tamanho: u32,
    dados_politica: *mut c_void,
    dados_cliente: *mut c_void,
    escolha_interface: u32,
    modo_revogacao: u32,
    escolha_uniao: u32,
    arquivo: *mut WinTrustFileInfo,
    acao_estado: u32,
    estado: *mut c_void,
    referencia_url: *mut u16,
    flags_provedor: u32,
    contexto_interface: u32,
    configuracoes_assinatura: *mut c_void,
}

#[link(name = "wintrust")]
unsafe extern "system" {
    fn WinVerifyTrust(janela: *mut c_void, acao: *const Guid, dados: *mut c_void) -> u32;
}

/// Cache de assinaturas por caminho, tamanho e data do arquivo.
fn cache_assinatura() -> &'static Mutex<HashMap<String, (String, String)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (String, String)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Resultado cru do `WinVerifyTrust` para um arquivo (0 = assinatura valida).
pub fn verificar_assinatura_arquivo(caminho: &str) -> u32 {
    let caminho_wide = para_wide(caminho);
    let mut info = WinTrustFileInfo {
        tamanho: std::mem::size_of::<WinTrustFileInfo>() as u32,
        caminho: caminho_wide.as_ptr(),
        arquivo: std::ptr::null_mut(),
        assunto_conhecido: std::ptr::null(),
    };
    let mut dados = WinTrustData {
        tamanho: std::mem::size_of::<WinTrustData>() as u32,
        dados_politica: std::ptr::null_mut(),
        dados_cliente: std::ptr::null_mut(),
        escolha_interface: WTD_UI_NONE,
        modo_revogacao: WTD_REVOKE_NONE,
        escolha_uniao: WTD_CHOICE_FILE,
        arquivo: &mut info,
        acao_estado: WTD_STATEACTION_VERIFY,
        estado: std::ptr::null_mut(),
        referencia_url: std::ptr::null_mut(),
        flags_provedor: 0,
        contexto_interface: 0,
        configuracoes_assinatura: std::ptr::null_mut(),
    };

    // SAFETY: as estruturas tem os tamanhos declarados e os ponteiros de
    // texto e do bloco de arquivo vivem durante a chamada.
    let resultado = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &ACAO_GENERICA,
            &mut dados as *mut WinTrustData as *mut c_void,
        )
    };
    if !dados.estado.is_null() {
        dados.acao_estado = WTD_STATEACTION_CLOSE;
        // SAFETY: fecha o estado criado pela chamada anterior de verificacao.
        let _ = unsafe {
            WinVerifyTrust(
                std::ptr::null_mut(),
                &ACAO_GENERICA,
                &mut dados as *mut WinTrustData as *mut c_void,
            )
        };
    }
    resultado
}

/// Extrai o CN do assunto do certificado, ou o assunto inteiro quando nao ha CN.
pub fn nome_do_publicador(assunto: &str) -> String {
    for parte in assunto.split(',') {
        let limpa = parte.trim();
        let Some(prefixo) = limpa.get(..3) else {
            continue;
        };
        if prefixo.eq_ignore_ascii_case("CN=") {
            return limpa.get(3..).unwrap_or("").trim().to_string();
        }
    }
    assunto.trim().to_string()
}

/// Estado da assinatura digital do arquivo e nome do publicador, com cache.
pub fn verificar_assinatura(caminho: &str) -> (String, String) {
    if caminho.trim().is_empty() || !Path::new(caminho).exists() {
        return ("Não disponível".to_string(), String::new());
    }

    let chave = match std::fs::metadata(caminho) {
        Ok(meta) => {
            let modificado = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| (d.as_secs(), d.subsec_nanos()))
                .unwrap_or((0, 0));
            format!("{caminho}|{}|{}|{}", meta.len(), modificado.0, modificado.1)
        }
        Err(_) => caminho.to_string(),
    };
    if let Ok(cache) = cache_assinatura().lock() {
        if let Some(par) = cache.get(&chave) {
            return par.clone();
        }
    }

    let pacote = abrir_certificado(caminho);
    let (estado, publicador) = match pacote {
        None => ("Sem assinatura".to_string(), String::new()),
        Some(pacote) => {
            let assunto = nome_simples_assunto(pacote.certificado);
            let publicador = nome_do_publicador(&assunto);
            let resultado = verificar_assinatura_arquivo(caminho);
            let estado = if resultado == 0 {
                "Válida".to_string()
            } else {
                "Inválida ou não verificada".to_string()
            };
            (estado, publicador)
        }
    };

    let par = (estado, publicador);
    if let Ok(mut cache) = cache_assinatura().lock() {
        cache.insert(chave, par.clone());
    }
    par
}

#[cfg(test)]
mod test {
    use super::*;

    // O CN do assunto vira o publicador; sem CN volta o assunto aparado.
    #[test]
    fn publicador_do_assunto() {
        assert_eq!(
            nome_do_publicador("CN=Microsoft Windows, O=Microsoft Corporation"),
            "Microsoft Windows"
        );
        assert_eq!(nome_do_publicador("  O=Empresa Teste  "), "O=Empresa Teste");
    }

    // Assunto acentuado, cirilico ou curto demais nao pode ser cortado no meio.
    #[test]
    fn publicador_com_acentos_e_cirilico() {
        assert_eq!(nome_do_publicador("CN=João Ação, O=Empresa Teste"), "João Ação");
        assert_eq!(nome_do_publicador("CN=ООО Ромашка, O=Teste"), "ООО Ромашка");
        assert_eq!(nome_do_publicador("CN=测试公司, O=Teste"), "测试公司");
        assert_eq!(nome_do_publicador("cn=Minúsculo, O=Teste"), "Minúsculo");
        assert_eq!(nome_do_publicador("éé"), "éé");
    }

    // Arquivo do sistema tem assinatura valida e publicador na maquina de referencia.
    #[test]
    fn kernel32_tem_assinatura_valida() {
        let (estado, publicador) = verificar_assinatura(r"C:\Windows\System32\kernel32.dll");
        assert_eq!(estado, "Válida", "publicador={publicador}");
        assert_eq!(publicador, "Microsoft Windows");
    }

    // Arquivo inexistente nao esta disponivel.
    #[test]
    fn inexistente_nao_disponivel() {
        let (estado, publicador) = verificar_assinatura(r"C:\nao-existe-gt\app.exe");
        assert_eq!(estado, "Não disponível");
        assert!(publicador.is_empty());
    }
}
