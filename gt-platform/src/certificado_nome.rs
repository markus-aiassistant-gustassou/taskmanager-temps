//! Nome do publicador e selecao do certificado assinante pelo Crypt32.

use std::ffi::c_void;

use crate::certificado::{CertContext, PoliticaCadeia, UsoCertificado, UsoChaveAvancado};

const CERT_NAME_ATTR_TYPE: u32 = 3;
const CERT_NAME_SIMPLE_DISPLAY_TYPE: u32 = 4;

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
        tamanho: u32,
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
    // CertEnumCertificatesInStore liberta o contexto anterior em cada chamada,
    // inclusive na que devolve nulo; nao ha outro contexto para libertar aqui.
    if duplicados.is_empty() {
        return std::ptr::null();
    }
    if duplicados.len() == 1 {
        return duplicados[0];
    }
    let assuntos: Vec<String> = duplicados
        .iter()
        .map(|cert| nome_com_tipo(*cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, std::ptr::null()))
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
    let nome = nome_com_tipo(emissor, CERT_NAME_SIMPLE_DISPLAY_TYPE, std::ptr::null());
    // SAFETY: contexto do emissor recem-obtido e liberado uma unica vez.
    unsafe {
        CertFreeCertificateContext(emissor);
    }
    nome
}

/// Nome simples do assunto do certificado, como a_CN_.
pub(crate) fn nome_simples_assunto(certificado: *const CertContext) -> String {
    let nome = nome_com_tipo(certificado, CERT_NAME_SIMPLE_DISPLAY_TYPE, std::ptr::null());
    if !nome.is_empty() {
        return nome;
    }
    for oid in ["2.5.4.3", "2.5.4.10"] {
        let nome = nome_rdn(certificado, oid);
        if !nome.is_empty() {
            return nome;
        }
    }
    String::new()
}

/// Nome do certificado num tipo informado, com o parametro do tipo quando houver.
fn nome_com_tipo(certificado: *const CertContext, tipo: u32, tipo_para: *const c_void) -> String {
    // SAFETY: certificado valido do nosso armazenado; buffer nulo e tamanho
    // zero medem o texto, incluindo o terminador.
    let necessario = unsafe {
        CertGetNameStringW(
            certificado,
            tipo,
            0,
            tipo_para,
            std::ptr::null_mut(),
            0,
        )
    };
    if necessario == 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; necessario as usize];
    // SAFETY: o buffer tem o tamanho medido acima, incluindo o terminador.
    let escritos = unsafe {
        CertGetNameStringW(
            certificado,
            tipo,
            0,
            tipo_para,
            buffer.as_mut_ptr(),
            buffer.len() as u32,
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
    let Ok(oid_bytes) = std::ffi::CString::new(oid) else {
        return String::new();
    };
    nome_com_tipo(
        certificado,
        CERT_NAME_ATTR_TYPE,
        oid_bytes.as_ptr() as *const c_void,
    )
}

/// Verdadeiro quando a cadeia do certificado monta sem erro de confianca.
pub(crate) fn cadeia_confiavel(certificado: *const CertContext) -> bool {
    let sem_uso = UsoCertificado {
        tipo: 0,
        uso: UsoChaveAvancado {
            quantidade: 0,
            identificadores: std::ptr::null(),
        },
    };
    let politica = PoliticaCadeia {
        tamanho: std::mem::size_of::<PoliticaCadeia>() as u32,
        uso_pedido: sem_uso,
        politica_emissao_pedida: sem_uso,
        tempo_busca_url: 0,
        conferir_validade_revogacao: 0,
        tempo_validade_revogacao: 0,
        reservado1: 0,
        sincronizar_cache: std::ptr::null(),
        parametros_assinatura_forte: std::ptr::null(),
        flags_assinatura_forte: 0,
        reservado2: 0,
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
