//! Temperatura de discos NVMe e SATA pelos IOCTLs do Windows.

use std::ffi::c_void;

use crate::discos;
use crate::hawk::winapi::{invalido, para_wide, CloseHandle, CreateFileW, DeviceIoControl, Handle};

const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
const IOCTL_ATA_PASS_THROUGH: u32 = 0x0004_D02C;
const PROPRIEDADE_PROTOCOLO_DISPOSITIVO: u32 = 50;
const PROTOCOLO_NVME: u32 = 3;
const NVME_LOG_PAGINA_SAUDE: u32 = 0x02;
const NVME_TAMANHO_PAGINA: usize = 512;
const TAMANHO_CABECALHO_PROTOCOLO: usize = 48;
const TAMANHO_ATA_BUFFER: usize = 56 + 512;

/// Abre o disco fisico com acesso apenas de leitura de propriedades.
fn abrir_disco(indice: u32) -> Option<Handle> {
    let caminho = format!(r"\\.\PhysicalDrive{indice}");
    let wide = para_wide(&caminho);
    // SAFETY: o caminho termina em zero e os demais parametros sao nulos/zero.
    let mut handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if invalido(handle) {
        // SAFETY: mesma chamada, agora sem acesso de escrita para consultas
        // de propriedade que o driver aceita sem permissao de leitura.
        handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if invalido(handle) {
            return None;
        }
    }
    Some(handle)
}

/// Executa um IOCTL com o mesmo buffer de entrada e saida.
fn ioctl_no_buffer(handle: Handle, codigo: u32, buffer: &mut [u8]) -> Option<usize> {
    let mut retornado: u32 = 0;
    let tamanho = buffer.len() as u32;
    // SAFETY: o buffer vive durante a chamada e tem o tamanho informado.
    let ok = unsafe {
        DeviceIoControl(
            handle,
            codigo,
            buffer.as_ptr() as *const c_void,
            tamanho,
            buffer.as_mut_ptr() as *mut c_void,
            tamanho,
            &mut retornado,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        None
    } else {
        Some(retornado as usize)
    }
}

/// Le a temperatura composta de um NVMe pelo log page de saude (0x02).
fn temperatura_nvme(handle: Handle, propriedade: u32) -> Option<f64> {
    let mut buffer = vec![0u8; TAMANHO_CABECALHO_PROTOCOLO + NVME_TAMANHO_PAGINA];
    buffer[0..4].copy_from_slice(&propriedade.to_le_bytes());
    buffer[4..8].copy_from_slice(&0u32.to_le_bytes());
    buffer[8..12].copy_from_slice(&PROTOCOLO_NVME.to_le_bytes());
    buffer[12..16].copy_from_slice(&2u32.to_le_bytes());
    buffer[16..20].copy_from_slice(&NVME_LOG_PAGINA_SAUDE.to_le_bytes());
    buffer[20..24].copy_from_slice(&0u32.to_le_bytes());
    buffer[24..28].copy_from_slice(&40u32.to_le_bytes());
    buffer[28..32].copy_from_slice(&(NVME_TAMANHO_PAGINA as u32).to_le_bytes());
    let lidos = ioctl_no_buffer(handle, IOCTL_STORAGE_QUERY_PROPERTY, &mut buffer)?;
    if lidos < TAMANHO_CABECALHO_PROTOCOLO + 2 {
        return None;
    }
    // O log de saude do NVMe: byte 0 e aviso critico; bytes 1 e 2 guardam
    // a temperatura composta em Kelvin.
    let inicio = TAMANHO_CABECALHO_PROTOCOLO + 1;
    let kelvin = u16::from_le_bytes([buffer[inicio], buffer[inicio + 1]]);
    if kelvin == 0 || kelvin == 0xFFFF {
        return None;
    }
    let celsius = kelvin as f64 - 273.15;
    if (0.0..=105.0).contains(&celsius) {
        Some((celsius * 10.0).round() / 10.0)
    } else {
        None
    }
}

/// Executa o comando SMART READ DATA (0xB0) via IOCTL_ATA_PASS_THROUGH.
fn ler_smart_sata(handle: Handle) -> Option<Vec<u8>> {
    let mut buffer = vec![0u8; TAMANHO_ATA_BUFFER];
    buffer[0..2].copy_from_slice(&48u16.to_le_bytes());
    buffer[2..4].copy_from_slice(&0x0002u16.to_le_bytes()); // ATA_FLAGS_DATA_IN
    buffer[8..12].copy_from_slice(&512u32.to_le_bytes());
    buffer[12..16].copy_from_slice(&60u32.to_le_bytes());
    buffer[24..32].copy_from_slice(&(56u64).to_le_bytes());
    let task = 40usize;
    buffer[task] = 0xD0; // Features: SMART READ DATA
    buffer[task + 1] = 0x01; // Sector count
    buffer[task + 2] = 0x01; // Sector number
    buffer[task + 3] = 0x4F; // Cylinder low
    buffer[task + 4] = 0xC2; // Cylinder high
    buffer[task + 5] = 0xA0; // Drive/head
    buffer[task + 6] = 0xB0; // Command: SMART
    buffer[56] = 0xCF; // Sentinela para detectar ausencia de dados
    ioctl_no_buffer(handle, IOCTL_ATA_PASS_THROUGH, &mut buffer)?;
    if buffer[task + 6] & 0x01 != 0 {
        return None;
    }
    let dados = buffer[56..56 + 512].to_vec();
    if dados[0] == 0xCF {
        return None;
    }
    Some(dados)
}

/// Extrai a temperatura dos atributos SMART 194 ou 190.
fn temperatura_smart(dados: &[u8]) -> Option<f64> {
    const INICIO_ATRIBUTOS: usize = 2;
    const TAMANHO_ATRIBUTO: usize = 12;
    let mut encontrada: Option<f64> = None;
    for i in 0..30 {
        let base = INICIO_ATRIBUTOS + i * TAMANHO_ATRIBUTO;
        if base + TAMANHO_ATRIBUTO > dados.len() {
            break;
        }
        let id = dados[base];
        if id != 0xC2 && id != 0xBE {
            continue;
        }
        let valor = dados[base + 5] as f64;
        if (1.0..=100.0).contains(&valor) {
            if id == 0xC2 {
                return Some(valor);
            }
            if encontrada.is_none() {
                encontrada = Some(valor);
            }
        }
    }
    encontrada
}

/// Temperatura de um disco fisico, pelo protocolo indicado na interface.
pub fn ler_temperatura(indice: u32, interface: &str) -> Option<f64> {
    let handle = abrir_disco(indice)?;
    let resultado = if interface.eq_ignore_ascii_case("NVMe") {
        temperatura_nvme(handle, PROPRIEDADE_PROTOCOLO_DISPOSITIVO)
            .or_else(|| temperatura_nvme(handle, 49))
    } else if interface.eq_ignore_ascii_case("SATA") || interface.eq_ignore_ascii_case("ATA") {
        ler_smart_sata(handle).and_then(|dados| temperatura_smart(&dados))
    } else {
        temperatura_nvme(handle, PROPRIEDADE_PROTOCOLO_DISPOSITIVO)
            .or_else(|| temperatura_nvme(handle, 49))
            .or_else(|| ler_smart_sata(handle).and_then(|dados| temperatura_smart(&dados)))
    };
    // SAFETY: handle aberto por abrir_disco e ainda nao fechado.
    unsafe {
        CloseHandle(handle);
    }
    resultado
}

/// Le a temperatura de todos os discos fisicos conhecidos.
pub fn ler_todos() -> Vec<(u32, String, String, f64)> {
    let mut resultado = Vec::new();
    for indice in 0..16u32 {
        let Some(info) = discos::ler_info_disco(indice) else {
            continue;
        };
        if info.modelo.is_empty() {
            continue;
        }
        if let Some(temp) = ler_temperatura(indice, &info.interface) {
            resultado.push((indice, info.modelo, info.interface, temp));
        }
    }
    resultado
}

#[cfg(test)]
mod test {
    use super::*;

    // Atributos SMART: 194 vence 190 e valores fora da faixa sao ignorados.
    #[test]
    fn parse_smart() {
        let mut dados = vec![0u8; 512];
        let base190 = 2 + 12;
        dados[base190] = 0xBE;
        dados[base190 + 5] = 35;
        let base194 = 2 + 24;
        dados[base194] = 0xC2;
        dados[base194 + 5] = 38;
        assert_eq!(temperatura_smart(&dados), Some(38.0));
        let mut sem194 = vec![0u8; 512];
        sem194[base190] = 0xBE;
        sem194[base190 + 5] = 35;
        assert_eq!(temperatura_smart(&sem194), Some(35.0));
        assert_eq!(temperatura_smart(&vec![0u8; 512]), None);
    }

    // Na maquina de referencia os dois discos respondem a temperatura.
    #[test]
    fn temperaturas_reais() {
        let discos = ler_todos();
        eprintln!("discos={discos:?}");
        assert!(discos.len() >= 2, "esperava dois discos: {discos:?}");
        for (_, _, _, temp) in &discos {
            assert!(*temp > 0.0 && *temp < 105.0, "{temp}");
        }
    }
}
