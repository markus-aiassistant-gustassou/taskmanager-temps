//! Consultas nativas por processo: caminho, identificadores, pai e IO.

use std::ffi::c_void;

use crate::hawk::winapi::{invalido, para_wide, CloseHandle, Handle};

pub(crate) const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub(crate) const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
pub(crate) const PROCESS_VM_READ: u32 = 0x0010;

unsafe extern "system" {
    fn OpenProcess(acesso: u32, herdar: i32, pid: u32) -> Handle;
    fn QueryDosDeviceW(nome: *const u16, buffer: *mut u16, tamanho: u32) -> u32;
    fn QueryFullProcessImageNameW(handle: Handle, flags: u32, buffer: *mut u16, tamanho: *mut u32) -> i32;
    fn ReadProcessMemory(
        handle: Handle,
        endereco: *const c_void,
        buffer: *mut u8,
        tamanho: usize,
        lidos: *mut usize,
    ) -> i32;
    fn NtQueryInformationProcess(
        handle: Handle,
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
}

/// Handle do Windows fechado automaticamente ao sair de escopo.
pub(crate) struct HandleGuard {
    handle: Handle,
}

impl HandleGuard {
    /// Envolve um handle recem-aberto.
    pub(crate) fn novo(handle: Handle) -> Self {
        Self { handle }
    }

    /// Handle cru para as chamadas seguintes.
    pub(crate) fn bruto(&self) -> Handle {
        self.handle
    }
}

impl Drop for HandleGuard {
    /// Fecha o handle uma unica vez.
    fn drop(&mut self) {
        if !invalido(self.handle) {
            // SAFETY: handle aberto pelas nossas chamadas e fechado uma vez aqui.
            unsafe {
                CloseHandle(self.handle);
            }
            self.handle = std::ptr::null_mut();
        }
    }
}

/// Abre um processo com o acesso pedido, se o Windows permitir.
pub(crate) fn abrir_processo(pid: u32, acesso: u32) -> Option<HandleGuard> {
    // SAFETY: OpenProcess apenas abre o handle no processo pedido.
    let handle = unsafe { OpenProcess(acesso, 0, pid) };
    if invalido(handle) {
        None
    } else {
        Some(HandleGuard::novo(handle))
    }
}

/// Le um `u16` do inicio do buffer.
fn u16_inicio(buffer: &[u8]) -> u16 {
    u16::from_le_bytes([buffer[0], buffer[1]])
}

/// Le um `u32` na posicao informada.
fn u32_em(buffer: &[u8], deslocamento: usize) -> u32 {
    u32::from_le_bytes([
        buffer[deslocamento],
        buffer[deslocamento + 1],
        buffer[deslocamento + 2],
        buffer[deslocamento + 3],
    ])
}

/// Le um `u64` na posicao informada.
pub(crate) fn u64_em(buffer: &[u8], deslocamento: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&buffer[deslocamento..deslocamento + 8]);
    u64::from_le_bytes(bytes)
}

/// Decodifica bytes UTF-16 (2 por unidade) em texto.
fn decodificar_bytes_utf16(bytes: &[u8]) -> String {
    let unidades: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|par| u16::from_le_bytes([par[0], par[1]]))
        .collect();
    String::from_utf16_lossy(&unidades)
}

/// Decodifica unidades UTF-16 ate o primeiro zero.
pub(crate) fn decodificar_cstring(unidades: &[u16]) -> String {
    let fim = unidades.iter().position(|u| *u == 0).unwrap_or(unidades.len());
    String::from_utf16_lossy(&unidades[..fim])
}

/// Consulta `NtQueryInformationProcess` num buffer novo.
fn consultar_processo(handle: Handle, classe: i32, tamanho: usize) -> Option<(Vec<u8>, u32)> {
    let mut buffer = vec![0u8; tamanho];
    let mut retorno: u32 = 0;
    // SAFETY: o buffer tem o tamanho declarado e vive ate a copia dos dados.
    let status = unsafe {
        NtQueryInformationProcess(handle, classe, buffer.as_mut_ptr(), tamanho as u32, &mut retorno)
    };
    if status != 0 {
        return None;
    }
    Some((buffer, retorno))
}

/// Caminho completo da imagem do processo, convertido para letra de unidade.
pub fn obter_caminho_imagem(pid: u32) -> Option<String> {
    if pid <= 4 {
        return None;
    }
    let handle = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let (buffer, retorno) = consultar_processo(handle.bruto(), 27, 1032)?;
    if retorno < 16 {
        return None;
    }
    let comprimento = u16_inicio(&buffer) as usize;
    let ponteiro = u64_em(&buffer, 8) as usize;
    if ponteiro == 0 || comprimento < 2 || comprimento > 1024 {
        return None;
    }
    let base = buffer.as_ptr() as usize;
    if ponteiro >= base && ponteiro + comprimento <= base + buffer.len() {
        let inicio = ponteiro - base;
        let texto = decodificar_bytes_utf16(&buffer[inicio..inicio + comprimento]);
        return Some(converter_caminho_dispositivo(&texto));
    }
    if let Some(completo) = abrir_processo(pid, PROCESS_QUERY_INFORMATION | PROCESS_VM_READ) {
        let mut bytes = vec![0u8; comprimento];
        let mut lidos: usize = 0;
        // SAFETY: endereco e comprimento vieram da resposta do NT para este
        // processo e o buffer destino tem exatamente esse tamanho.
        let ok = unsafe {
            ReadProcessMemory(
                completo.bruto(),
                ponteiro as *const c_void,
                bytes.as_mut_ptr(),
                comprimento,
                &mut lidos,
            )
        };
        if ok != 0 && lidos > 0 {
            let texto = decodificar_bytes_utf16(&bytes[..lidos]);
            return Some(converter_caminho_dispositivo(&texto));
        }
    }
    obter_caminho_completo(pid)
}

/// Caminho DOS direto por `QueryFullProcessImageNameW`.
pub fn obter_caminho_completo(pid: u32) -> Option<String> {
    if pid <= 4 {
        return None;
    }
    let handle = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let mut buffer = vec![0u16; 1024];
    let mut tamanho = buffer.len() as u32;
    // SAFETY: o buffer tem `tamanho` unidades e o total e atualizado pela API.
    let ok = unsafe {
        QueryFullProcessImageNameW(handle.bruto(), 0, buffer.as_mut_ptr(), &mut tamanho)
    };
    if ok == 0 && (tamanho as usize) > buffer.len() {
        buffer = vec![0u16; tamanho as usize + 1];
        let mut tamanho2 = buffer.len() as u32;
        // SAFETY: o buffer foi redimensionado para o total informado.
        let ok2 = unsafe {
            QueryFullProcessImageNameW(handle.bruto(), 0, buffer.as_mut_ptr(), &mut tamanho2)
        };
        if ok2 == 0 {
            return None;
        }
        tamanho = tamanho2;
    } else if ok == 0 {
        return None;
    }
    let limite = (tamanho as usize).min(buffer.len());
    Some(decodificar_cstring(&buffer[..limite]))
}

/// Verdadeiro quando o dispositivo cobre o inicio do caminho e o prefixo termina
/// no fim do texto ou antes de uma barra invertida.
fn dispositivo_cobre(caminho: &str, dispositivo: &str) -> bool {
    let bytes_caminho = caminho.as_bytes();
    let bytes_dispositivo = dispositivo.as_bytes();
    if bytes_dispositivo.is_empty() || bytes_caminho.len() < bytes_dispositivo.len() {
        return false;
    }
    if !bytes_caminho[..bytes_dispositivo.len()].eq_ignore_ascii_case(bytes_dispositivo) {
        return false;
    }
    matches!(bytes_caminho.get(bytes_dispositivo.len()), None | Some(&b'\\'))
}

/// Converte um caminho de dispositivo `\Device\...` para `C:\...` quando possivel.
pub fn converter_caminho_dispositivo(caminho: &str) -> String {
    let caminho = caminho.strip_prefix(r"\??\").unwrap_or(caminho);
    let bytes = caminho.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return caminho.to_string();
    }
    let mut melhor_letra = String::new();
    let mut melhor_dispositivo = String::new();
    for letra in b'C'..=b'Z' {
        let nome = format!("{}:", letra as char);
        let nome_wide = para_wide(&nome);
        let mut buffer = vec![0u16; 512];
        // SAFETY: o buffer tem 512 unidades para a API escrever a cadeia.
        let tamanho =
            unsafe { QueryDosDeviceW(nome_wide.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32) };
        if tamanho == 0 {
            continue;
        }
        let limite = (tamanho as usize).min(buffer.len());
        let dispositivo = decodificar_cstring(&buffer[..limite]);
        if dispositivo_cobre(caminho, &dispositivo)
            && dispositivo.len() > melhor_dispositivo.len()
        {
            melhor_dispositivo = dispositivo;
            melhor_letra = nome;
        }
    }
    if !melhor_dispositivo.is_empty() {
        return format!("{melhor_letra}{}", &caminho[melhor_dispositivo.len()..]);
    }
    caminho.to_string()
}

/// Quantidade de identificadores abertos pelo processo.
pub fn obter_quantidade_identificadores(pid: u32) -> u32 {
    if pid <= 4 {
        return 0;
    }
    let Some(handle) = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION) else {
        return 0;
    };
    match consultar_processo(handle.bruto(), 20, 4) {
        Some((buffer, _)) => u32_em(&buffer, 0),
        None => 0,
    }
}

/// Identificador do processo pai.
pub fn obter_processo_pai(pid: u32) -> u32 {
    if pid <= 4 {
        return 0;
    }
    let Some(handle) = abrir_processo(pid, PROCESS_QUERY_LIMITED_INFORMATION) else {
        return 0;
    };
    match consultar_processo(handle.bruto(), 0, 48) {
        Some((buffer, _)) => u32_em(&buffer, 40),
        None => 0,
    }
}

/// Bytes lidos e escritos acumulados pelo processo.
pub fn obter_io(pid: u32) -> (u64, u64) {
    if pid <= 4 {
        return (0, 0);
    }
    let Some(handle) = abrir_processo(pid, PROCESS_QUERY_INFORMATION) else {
        return (0, 0);
    };
    match consultar_processo(handle.bruto(), 2, 48) {
        Some((buffer, _)) => (u64_em(&buffer, 24), u64_em(&buffer, 32)),
        None => (0, 0),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Caminho DOS ja convertido nao muda.
    #[test]
    fn caminho_dos_nao_muda() {
        assert_eq!(converter_caminho_dispositivo(r"C:\Apps\app.exe"), r"C:\Apps\app.exe");
    }

    // O volume 1 nao pode casar com o inicio do volume 10 nem com outro sufixo.
    #[test]
    fn volumes_1_e_10_nao_se_confundem() {
        let volume1 = r"\Device\HarddiskVolume1";
        let volume10 = r"\Device\HarddiskVolume10";
        assert!(dispositivo_cobre(r"\Device\HarddiskVolume1\Windows", volume1));
        assert!(dispositivo_cobre(volume1, volume1));
        assert!(dispositivo_cobre(r"\device\harddiskvolume1\Windows", volume1));
        assert!(dispositivo_cobre(r"\Device\HarddiskVolume10\Windows", volume10));
        assert!(!dispositivo_cobre(r"\Device\HarddiskVolume10\Windows", volume1));
        assert!(!dispositivo_cobre(r"\Device\HarddiskVolume1\Windows", volume10));
        assert!(!dispositivo_cobre(r"\Device\HarddiskVolume1x", volume1));
        assert!(!dispositivo_cobre(r"\Device\HarddiskVolume1", ""));
    }

    // O dispositivo real da unidade C: vira C:\ e um volume parecido nao casa.
    #[test]
    fn volume_real_da_unidade_c() {
        let mut buffer = vec![0u16; 512];
        let nome = para_wide("C:");
        // SAFETY: o buffer tem 512 unidades para a API escrever a cadeia.
        let tamanho =
            unsafe { QueryDosDeviceW(nome.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32) };
        assert!(tamanho > 0, "unidade C: sem dispositivo");
        let limite = (tamanho as usize).min(buffer.len());
        let dispositivo = decodificar_cstring(&buffer[..limite]);
        let caminho = format!(r"{dispositivo}\Windows\System32");
        assert_eq!(converter_caminho_dispositivo(&caminho), r"C:\Windows\System32");
        let parecido = format!(r"{dispositivo}x\Windows");
        assert_eq!(converter_caminho_dispositivo(&parecido), parecido);
    }
}
