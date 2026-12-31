//! Certificado assinante de um arquivo pelo Crypt32.

use std::ffi::c_void;

use crate::assinatura::verificar_assinatura_arquivo;
use crate::hawk::winapi::para_wide;
use crate::certificado_nome::{cadeia_confiavel, nome_rdn, nome_simples_assunto, selecionar_certificado_assinante};

const CERT_QUERY_OBJECT_FILE: u32 = 1;
const CERT_QUERY_CONTENT_FLAG_ALL: u32 = 0x7FFF;
const CERT_QUERY_FORMAT_FLAG_ALL: u32 = 0x003F;
const CERT_NAME_SIMPLE_DISPLAY_TYPE: u32 = 4;
const CMSG_ENCODING_FLAG: u32 = 0x0001_0001;

unsafe extern "system" {
    fn GetLastError() -> u32;
}

#[link(name = "crypt32")]
unsafe extern "system" {
    fn CryptQueryObject(
        tipo_objeto: u32,
        objeto: *const c_void,
        conteudo_esperado: u32,
        formato_esperado: u32,
        flags: u32,
        codificacao: *mut u32,
        conteudo: *mut u32,
        formato: *mut u32,
        certificado_armazenado: *mut *mut c_void,
        mensagem: *mut *mut c_void,
        contexto: *mut *mut c_void,
    ) -> i32;
    fn CertEnumCertificatesInStore(armazenado: *mut c_void, anterior: *const CertContext) -> *const CertContext;
    fn CertFreeCertificateContext(certificado: *const CertContext) -> i32;
    fn CertGetNameStringW(
        certificado: *const CertContext,
        tipo: u32,
        flags: u32,
        tipo_para: *const c_void,
        buffer: *mut u16,
        tamanho: u32,
    ) -> u32;
    fn CertCloseStore(armazenado: *mut c_void, flags: u32) -> i32;
    fn CryptMsgClose(mensagem: *mut c_void) -> i32;
}

#[repr(C)]
pub(crate) struct CertContext {
    _privado: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct UsoChaveAvancado {
    pub(crate) quantidade: u32,
    pub(crate) identificadores: *const *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct UsoCertificado {
    pub(crate) tipo: u32,
    pub(crate) uso: UsoChaveAvancado,
}

/// Layout completo de CERT_CHAIN_PARA no x64, com os usos zerados.
#[repr(C)]
pub(crate) struct PoliticaCadeia {
    pub(crate) tamanho: u32,
    pub(crate) uso_pedido: UsoCertificado,
    pub(crate) politica_emissao_pedida: UsoCertificado,
    pub(crate) tempo_busca_url: u32,
    pub(crate) conferir_validade_revogacao: i32,
    pub(crate) tempo_validade_revogacao: u32,
    pub(crate) reservado1: u32,
    pub(crate) sincronizar_cache: *const c_void,
    pub(crate) parametros_assinatura_forte: *const c_void,
    pub(crate) flags_assinatura_forte: u32,
    pub(crate) reservado2: u32,
}

const _: () = assert!(std::mem::size_of::<PoliticaCadeia>() == 96);

/// Pacote aberto de certificado assinante, liberado ao sair de escopo.
pub(crate) struct PacoteCertificado {
    pub(crate) armazenado: *mut c_void,
    pub(crate) mensagem: *mut c_void,
    pub(crate) certificado: *const CertContext,
}

impl Drop for PacoteCertificado {
    /// Libera certificado, mensagem e armazenado abertos.
    fn drop(&mut self) {
        if !self.certificado.is_null() {
            // SAFETY: certificado enumerado do armazenado aberto por nos.
            unsafe {
                CertFreeCertificateContext(self.certificado);
            }
        }
        if !self.mensagem.is_null() {
            // SAFETY: mensagem aberta por CryptQueryObject.
            unsafe {
                CryptMsgClose(self.mensagem);
            }
        }
        if !self.armazenado.is_null() {
            // SAFETY: armazenado aberto por CryptQueryObject.
            unsafe {
                CertCloseStore(self.armazenado, 0);
            }
        }
    }
}

/// Abre o primeiro certificado do arquivo assinado, quando existir.
pub(crate) fn abrir_certificado(caminho: &str) -> Option<PacoteCertificado> {
    let caminho_wide = para_wide(caminho);
    let mut codificacao: u32 = 0;
    let mut conteudo: u32 = 0;
    let mut formato: u32 = 0;
    let mut armazenado: *mut c_void = std::ptr::null_mut();
    let mut mensagem: *mut c_void = std::ptr::null_mut();
    let mut contexto: *mut c_void = std::ptr::null_mut();
    // SAFETY: arquivo termina em zero e todas as saidas apontam para
    // variaveis locais que vivem ate o fim desta funcao.
    let ok = unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            caminho_wide.as_ptr() as *const c_void,
            CERT_QUERY_CONTENT_FLAG_ALL,
            CERT_QUERY_FORMAT_FLAG_ALL,
            0,
            &mut codificacao,
            &mut conteudo,
            &mut formato,
            &mut armazenado,
            &mut mensagem,
            &mut contexto,
        )
    };
    if ok == 0 {
        return None;
    }
    let _ = (codificacao, conteudo, formato, CMSG_ENCODING_FLAG);
    if armazenado.is_null() {
        if !mensagem.is_null() {
            // SAFETY: mensagem aberta acima.
            unsafe {
                CryptMsgClose(mensagem);
            }
        }
        return None;
    }
    // SAFETY: o armazenado foi aberto pela chamada acima.
    let certificado = selecionar_certificado_assinante(armazenado);
    if certificado.is_null() {
        // SAFETY: armazenado aberto acima, sem certificado para liberar.
        unsafe {
            CertCloseStore(armazenado, 0);
        }
        if !mensagem.is_null() {
            // SAFETY: mensagem aberta acima.
            unsafe {
                CryptMsgClose(mensagem);
            }
        }
        return None;
    }
    // O contexto generico de CryptQueryObject nao e o certificado enumerado.
    let _ = contexto;
    Some(PacoteCertificado {
        armazenado,
        mensagem,
        certificado,
    })
}

/// Diagnostico curto de assinatura para sondas: codigo, assunto e cadeia.
pub fn diagnostico(caminho: &str) -> String {
    let codigo = verificar_assinatura_arquivo(caminho);
    match abrir_certificado(caminho) {
        None => format!("codigo=0x{codigo:08X} certificado=ausente"),
        Some(pacote) => {
            let assunto = nome_simples_assunto(pacote.certificado);
            let cadeia = cadeia_confiavel(pacote.certificado);
            let mut assuntos: Vec<String> = Vec::new();
            let mut atual: *const CertContext = std::ptr::null();
            for _ in 0..6 {
                // SAFETY: enumeracao do armazenado aberto pelo pacote.
                let certificado = unsafe { CertEnumCertificatesInStore(pacote.armazenado, atual) };
                if certificado.is_null() {
                    // A chamada acima ja libertou o contexto anterior.
                    atual = std::ptr::null();
                    break;
                }
                assuntos.push(nome_simples_assunto(certificado));
                atual = certificado;
            }
            if !atual.is_null() {
                // SAFETY: a parada pelo limite de 6 deixou o ultimo contexto
                // enumerado ainda aberto.
                unsafe {
                    CertFreeCertificateContext(atual);
                }
            }
            // SAFETY: diagnostico do primeiro certificado com buffer nulo e
            // tamanho zero para medir o texto.
            let necessario_debug = unsafe {
                CertGetNameStringW(
                    pacote.certificado,
                    CERT_NAME_SIMPLE_DISPLAY_TYPE,
                    0,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    0,
                )
            };
            // SAFETY: apenas le o ultimo erro da thread.
            let erro_debug = unsafe { GetLastError() };
            let mut buffer_debug = vec![0u16; necessario_debug as usize];
            let escrito_debug = if necessario_debug > 0 {
                // SAFETY: o buffer tem o tamanho medido acima.
                unsafe {
                    CertGetNameStringW(
                        pacote.certificado,
                        CERT_NAME_SIMPLE_DISPLAY_TYPE,
                        0,
                        std::ptr::null(),
                        buffer_debug.as_mut_ptr(),
                        necessario_debug,
                    )
                }
            } else {
                0
            };
            let rdn_cn = nome_rdn(pacote.certificado, "2.5.4.3");
            format!(
                "codigo=0x{codigo:08X} assunto={assunto:?} cadeia={cadeia} assuntos={assuntos:?} nomeRetorno={necessario_debug} nomeTamanho={escrito_debug} nomeErro={erro_debug} rdnCn={rdn_cn:?}"
            )
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::certificado_nome::{cadeia_confiavel, nome_simples_assunto};

    // A cadeia do certificado de um binario assinado do sistema monta sem erro.
    #[test]
    fn cadeia_de_kernel32_e_confiavel() {
        let pacote = abrir_certificado(r"C:\Windows\System32\kernel32.dll").expect("certificado");
        assert!(cadeia_confiavel(pacote.certificado));
        assert_eq!(nome_simples_assunto(pacote.certificado), "Microsoft Windows");
    }
}
