//! Nome do publicador e selecao do certificado assinante pelo Crypt32.

use std::ffi::c_void;

use crate::certificado::{CertContext, PoliticaCadeia};

const CERT_NAME_SIMPLE_DISPLAY_TYPE: u32 = 3;

#[link(name = "crypt32")]
unsafe extern "system" {
    fn CertEnumCertificatesInStore(armazenado: *mut c_void, anterior: *const CertContext) -> *const CertContext;
    fn CertDuplicateCertificateContext(certificado: *const CertContext) -> *const CertContext;
    fn CertGetIssuerCertificateFromStore(
        armazenado: *mut c_void,
        certificado: *const CertContext,
        emissor_conhecido: *const CertContext,
        flags: *mut u32,
    ) -> *const CertContext;
    fn CertFreeCertificateContext(certificado: *const CertContext) -> i32;
    fn CertGetNameStringW(
        certificado: *const CertContext,
        tipo: u32,
        flags: u32,
        tipo_para: *const c_void,
        buffer: *mut u16,
        tamanho: *mut u32,
    ) -> u32;
    fn CertGetCertificateChain(
        motor: *mut c_void,
        certificado: *const CertContext,
        tempo: *const c_void,
        armazenado_extra: *mut c_void,
        politica: *const PoliticaCadeia,
        flags: u32,
        parametros: *mut c_void,
        cadeia: *mut *mut c_void,
    ) -> i32;
    fn CertFreeCertificateChain(cadeia: *const c_void);
}

/// Escolhe o certificado assinante (folha) entre os do armazenado.
///
/// A enumeracao traz a cadeia; o assinante e o unico cujo assunto nao e o
/// emissor de outro certificado do pacote. O contexto devolvido e duplicado
/// e deve ser liberado pelo chamador.
pub(crate) fn selecionar_certificado_assinante(armazenado: *mut c_void) -> *const CertContext {
    let mut duplicados: Vec<*const CertContext> = Vec::new();
    let mut anterior: *const CertContext = std::ptr::null();
    loop {
        // SAFETY: enumeracao sequencial do nosso armazenado; cada retorno
        // substitui o anterior na proxima chamada.
        let atual = unsafe { CertEnumCertificatesInStore(armazenado, anterior) };
        if atual.is_null() {
            break;
        }
        // SAFETY: contexto recem-enumerado e duplicado para sobreviver a
        // enumeracao seguinte.
        let duplicado = unsafe { CertDuplicateCertificateContext(atual) };
        if !duplicado.is_null() {
            duplicados.push(duplicado);
        }
        anterior = atual;
    }
    if anterior.is_null() && duplicados.is_empty() {
        return std::ptr::null();
    }
    if !anterior.is_null() {
        // SAFETY: ultimo contexto enumerado, ainda nao liberado.
        unsafe {
            CertFreeCertificateContext(anterior);
        }
    }
    if duplicados.is_empty() {
        return std::ptr::null();
    }
    if duplicados.len() == 1 {
        return duplicados[0];
    }
    let assuntos: Vec<String> = duplicados
        .iter()
        .map(|cert| nome_com_tipo(*cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0))
        .collect();
    let emissores: Vec<String> = duplicados
        .iter()
        .map(|cert| nome_emissor(*cert, armazenado))
        .collect();
    let indice = assuntos
        .iter()
        .position(|assunto| !assunto.is_empty() && !emissores.contains(assunto))
        .unwrap_or(0);
    for (i, duplicado) in duplicados.iter().enumerate() {
        if i != indice {
            // SAFETY: duplicado nosso nao selecionado.
            unsafe {
                CertFreeCertificateContext(*duplicado);
            }
        }
    }
    duplicados[indice]
}

/// Nome do assunto do certificado emissor deste certificado, quando no pacote.
fn nome_emissor(certificado: *const CertContext, armazenado: *mut c_void) -> String {
    let mut flags: u32 = 0;
    // SAFETY: certificado e armazenado validos do nosso pacote.
    let emissor = unsafe {
        CertGetIssuerCertificateFromStore(
            armazenado,
            certificado,
            std::ptr::null(),
            &mut flags,
        )
    };
    if emissor.is_null() {
        return String::new();
    }
    let nome = nome_com_tipo(emissor, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0);
    // SAFETY: contexto do emissor recem-obtido e liberado uma unica vez.
    unsafe {
        CertFreeCertificateContext(emissor);
    }
    nome
}

/// Nome simples do assunto do certificado, como a_CN_.
pub(crate) fn nome_simples_assunto(certificado: *const CertContext) -> String {
    for flags in [0u32, 2u32] {
        let nome = nome_simples_com_flags(certificado, flags);
        if !nome.is_empty() {
            return nome;
        }
    }
    for oid in ["2.5.4.3", "2.5.4.10"] {
        let nome = nome_rdn(certificado, oid);
        if !nome.is_empty() {
            return nome;
        }
    }
    String::new()
}

/// Nome simples do assunto com as flags informadas.
fn nome_simples_com_flags(certificado: *const CertContext, flags: u32) -> String {
    nome_com_tipo(certificado, CERT_NAME_SIMPLE_DISPLAY_TYPE, flags)
}

/// Nome do certificado num tipo informado (assunto ou emissor), com flags.
fn nome_com_tipo(certificado: *const CertContext, tipo: u32, flags: u32) -> String {
    let mut tamanho: u32 = 0;
    // SAFETY: certificado valido do nosso armazenado; buffer nulo mede o texto.
    let necessario = unsafe {
        CertGetNameStringW(
            certificado,
            tipo,
            flags,
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut tamanho,
        )
    };
    let dimensao = if tamanho > 0 { tamanho } else { necessario };
    if dimensao == 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; dimensao as usize];
    let mut total = buffer.len() as u32;
    // SAFETY: o buffer tem o tamanho medido acima.
    let escritos = unsafe {
        CertGetNameStringW(
            certificado,
            tipo,
            flags,
            std::ptr::null(),
            buffer.as_mut_ptr(),
            &mut total,
        )
    };
    if escritos == 0 {
        return String::new();
    }
    let limite = (escritos as usize).min(buffer.len());
    let fim = buffer[..limite]
        .iter()
        .position(|u| *u == 0)
        .unwrap_or(limite);
    String::from_utf16_lossy(&buffer[..fim])
}

/// Valor de um atributo RDN do assunto pelo OID em texto, como reserva.
pub(crate) fn nome_rdn(certificado: *const CertContext, oid: &str) -> String {
    let oid_bytes = std::ffi::CString::new(oid).unwrap_or_default();
    let mut tamanho: u32 = 0;
    // SAFETY: certificado valido e OID ANSI terminado em zero.
    let necessario = unsafe {
        CertGetNameStringW(
            certificado,
            2,
            0,
            oid_bytes.as_ptr() as *const c_void,
            std::ptr::null_mut(),
            &mut tamanho,
        )
    };
    let dimensao = if tamanho > 0 { tamanho } else { necessario };
    if dimensao == 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; dimensao as usize];
    let mut total = buffer.len() as u32;
    // SAFETY: o buffer tem o tamanho medido acima.
    let escritos = unsafe {
        CertGetNameStringW(
            certificado,
            2,
            0,
            oid_bytes.as_ptr() as *const c_void,
            buffer.as_mut_ptr(),
            &mut total,
        )
    };
    if escritos == 0 {
        return String::new();
    }
    let limite = (escritos as usize).min(buffer.len());
    let fim = buffer[..limite]
        .iter()
        .position(|u| *u == 0)
        .unwrap_or(limite);
    String::from_utf16_lossy(&buffer[..fim])
}

/// Verdadeiro quando a cadeia do certificado monta sem erro de confianca.
pub(crate) fn cadeia_confiavel(certificado: *const CertContext) -> bool {
    let politica = PoliticaCadeia {
        tamanho: std::mem::size_of::<PoliticaCadeia>() as u32,
        flags: 0,
        extra: std::ptr::null(),
    };
    let mut cadeia: *mut c_void = std::ptr::null_mut();
    // SAFETY: certificado valido e politica com o tamanho declarado; tempo
    // nulo usa o instante atual na montagem da cadeia.
    let ok = unsafe {
        CertGetCertificateChain(
            std::ptr::null_mut(),
            certificado,
            std::ptr::null(),
            std::ptr::null_mut(),
            &politica,
            0,
            std::ptr::null_mut(),
            &mut cadeia,
        )
    };
    if ok == 0 || cadeia.is_null() {
        return false;
    }
    // CERT_CHAIN_CONTEXT: cbSize (0), TrustStatus.dwErrorStatus (4).
    let erro = {
        // SAFETY: a cadeia recem-montada tem pelo menos os dois primeiros
        // campos do contexto documentado.
        let bytes = unsafe { std::slice::from_raw_parts(cadeia as *const u8, 8) };
        u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])
    };
    // SAFETY: cadeia montada acima e liberada uma unica vez.
    unsafe {
        CertFreeCertificateChain(cadeia);
    }
    erro == 0
}
