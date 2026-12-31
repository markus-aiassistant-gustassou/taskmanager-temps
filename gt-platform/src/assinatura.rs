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
use crate::certificado_nome::{cadeia_confiavel, nome_simples_assunto};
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
    dados4: [0x8C, 0x22, 0x00, 0xC0, 0x4F, 0xA3, 0x1E, 0xF6],
};

#[link(name = "wintrust")]
unsafe extern "system" {
    fn WinVerifyTrust(janela: *mut c_void, acao: *const Guid, dados: *mut c_void) -> u32;
}

/// Cache de assinaturas por caminho, tamanho e data do arquivo.
fn cache_assinatura() -> &'static Mutex<HashMap<String, (String, String)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (String, String)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Escreve um inteiro sem sinal de 32 bits num buffer zerado.
fn escrever_u32(buffer: &mut [u8], deslocamento: usize, valor: u32) {
    buffer[deslocamento..deslocamento + 4].copy_from_slice(&valor.to_le_bytes());
}

/// Escreve um ponteiro num buffer zerado (x64).
fn escrever_ponteiro(buffer: &mut [u8], deslocamento: usize, valor: usize) {
    buffer[deslocamento..deslocamento + 8].copy_from_slice(&(valor as u64).to_le_bytes());
}

/// Resultado cru do `WinVerifyTrust` para um arquivo (0 = assinatura valida).
pub fn verificar_assinatura_arquivo(caminho: &str) -> u32 {
    let caminho_wide = para_wide(caminho);
    let mut info = vec![0u8; 32];
    escrever_u32(&mut info, 0, 32);
    escrever_ponteiro(&mut info, 8, caminho_wide.as_ptr() as usize);

    let mut dados = vec![0u8; 80];
    escrever_u32(&mut dados, 0, 80);
    escrever_u32(&mut dados, 24, 2);
    escrever_u32(&mut dados, 32, 1);
    escrever_ponteiro(&mut dados, 40, info.as_ptr() as usize);
    escrever_u32(&mut dados, 48, 1);

    // SAFETY: as estruturas tem os tamanhos declarados e os ponteiros de
    // texto e do bloco de arquivo vivem durante a chamada.
    unsafe { WinVerifyTrust(std::ptr::null_mut(), &ACAO_GENERICA, dados.as_mut_ptr() as *mut c_void) }
}

/// Extrai o CN do assunto do certificado, ou o assunto inteiro quando nao ha CN.
pub fn nome_do_publicador(assunto: &str) -> String {
    for parte in assunto.split(',') {
        let limpa = parte.trim();
        if limpa.len() >= 3 && limpa[..3].eq_ignore_ascii_case("CN=") {
            return limpa[3..].trim().to_string();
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
            } else if resultado == 0x800B_0001 && cadeia_confiavel(pacote.certificado) {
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

    // Arquivo do sistema tem assinatura valida e publicador na maquina de referencia.
    #[test]
    fn kernel32_tem_assinatura_valida() {
        let (estado, publicador) = verificar_assinatura(r"C:\Windows\System32\kernel32.dll");
        assert_eq!(estado, "Válida", "publicador={publicador}");
        assert!(!publicador.is_empty());
    }

    // Arquivo inexistente nao esta disponivel.
    #[test]
    fn inexistente_nao_disponivel() {
        let (estado, publicador) = verificar_assinatura(r"C:\nao-existe-gt\app.exe");
        assert_eq!(estado, "Não disponível");
        assert!(publicador.is_empty());
    }
}
