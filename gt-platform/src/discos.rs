//! Discos fisicos por IOCTL: modelo, capacidade, tipo real e letras de unidade.

use std::collections::HashMap;

use crate::hawk::winapi::{
    para_wide, CloseHandle, CreateFileW, DeviceIoControl, Handle,
};

const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;
const IOCTL_DISK_GET_DRIVE_GEOMETRY_EX: u32 = 0x0007_00A0;
const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;
const PROPRIEDADE_DISPOSITIVO: u32 = 0;
const PROPRIEDADE_PENALIDADE_BUSCA: u32 = 7;
const CONSULTA_PADRAO: u32 = 0;

/// Informacoes estaticas de um disco fisico.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InfoDisco {
    /// Numero do disco fisico.
    pub indice: u32,
    /// Modelo montado a partir de fabricante e produto.
    pub modelo: String,
    /// Capacidade em bytes.
    pub capacidade_bytes: i64,
    /// Barramento ou interface, como NVMe ou SATA.
    pub interface: String,
    /// Midia real: SSD ou HDD, quando conhecida.
    pub media: String,
}

/// Abre um caminho de dispositivo com acesso zero e compartilhamento total.
fn abrir_dispositivo(caminho: &str) -> Option<Handle> {
    let wide = para_wide(caminho);
    // SAFETY: caminho termina em zero e os demais parametros sao nulos/zero.
    let handle = unsafe {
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
    if handle.is_null() || handle as isize == -1 {
        None
    } else {
        Some(handle)
    }
}

/// Executa um IOCTL de entrada e saida buffers, devolvendo os bytes lidos.
fn ioctl(handle: Handle, codigo: u32, entrada: &[u8], saida: &mut [u8]) -> Option<usize> {
    let mut retornado: u32 = 0;
    // SAFETY: handle aberto por abrir_dispositivo e os buffers vivem ate o fim.
    let ok = unsafe {
        DeviceIoControl(
            handle,
            codigo,
            if entrada.is_empty() {
                std::ptr::null()
            } else {
                entrada.as_ptr() as *const std::ffi::c_void
            },
            entrada.len() as u32,
            saida.as_mut_ptr() as *mut std::ffi::c_void,
            saida.len() as u32,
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

/// Le uma cadeia ANSI terminada em zero dentro de um buffer.
fn texto_ansi(buffer: &[u8], deslocamento: i32) -> String {
    if deslocamento <= 0 || deslocamento as usize >= buffer.len() {
        return String::new();
    }
    let inicio = deslocamento as usize;
    let fim = buffer[inicio..]
        .iter()
        .position(|b| *b == 0)
        .map(|pos| inicio + pos)
        .unwrap_or(buffer.len());
    String::from_utf8_lossy(&buffer[inicio..fim]).trim().to_string()
}

/// Nome do barramento a partir do enum STORAGE_BUS_TYPE.
fn nome_barramento(tipo: u32) -> String {
    match tipo {
        1 => "SCSI",
        3 => "ATA",
        7 => "USB",
        8 => "RAID",
        10 => "SAS",
        11 => "SATA",
        14 | 15 => "Virtual",
        17 => "NVMe",
        _ => "",
    }
    .to_string()
}

/// Consulta a propriedade de um dispositivo de armazenamento.
fn consultar_propriedade(handle: Handle, propriedade: u32, saida: &mut [u8]) -> Option<usize> {
    let mut entrada = [0u8; 12];
    entrada[0..4].copy_from_slice(&propriedade.to_le_bytes());
    entrada[4..8].copy_from_slice(&CONSULTA_PADRAO.to_le_bytes());
    ioctl(handle, IOCTL_STORAGE_QUERY_PROPERTY, &entrada, saida)
}

/// Le as informacoes de um disco fisico pelo numero informado.
pub fn ler_info_disco(indice: u32) -> Option<InfoDisco> {
    let caminho = format!(r"\\.\PhysicalDrive{indice}");
    let handle = abrir_dispositivo(&caminho)?;

    let mut geometria = vec![0u8; 256];
    let mut capacidade_bytes: i64 = 0;
    if let Some(lidos) = ioctl(handle, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], &mut geometria) {
        if lidos >= 32 {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&geometria[24..32]);
            capacidade_bytes = i64::from_le_bytes(bytes);
        }
    }

    let mut descritor = vec![0u8; 1024];
    let mut modelo = String::new();
    let mut interface = String::new();
    let mut media = String::new();
    if let Some(lidos) = consultar_propriedade(handle, PROPRIEDADE_DISPOSITIVO, &mut descritor) {
        let limite = lidos.min(descritor.len());
        if limite >= 0x24 {
            let ler_i32 = |pos: usize| -> i32 {
                let mut b = [0u8; 4];
                b.copy_from_slice(&descritor[pos..pos + 4]);
                i32::from_le_bytes(b)
            };
            let fabricante = texto_ansi(&descritor, ler_i32(0x0C));
            let produto = texto_ansi(&descritor, ler_i32(0x10));
            modelo = format!("{fabricante} {produto}").trim().to_string();
            let mut b = [0u8; 4];
            b.copy_from_slice(&descritor[0x1C..0x20]);
            interface = nome_barramento(u32::from_le_bytes(b));
        }
    }

    let mut penalidade = vec![0u8; 16];
    if consultar_propriedade(handle, PROPRIEDADE_PENALIDADE_BUSCA, &mut penalidade).is_some() {
        let tamanho = u32::from_le_bytes([
            penalidade[4],
            penalidade[5],
            penalidade[6],
            penalidade[7],
        ]);
        if tamanho >= 9 {
            media = if penalidade[8] != 0 {
                "HDD".to_string()
            } else {
                "SSD".to_string()
            };
        }
    }
    if media.is_empty() && interface == "NVMe" {
        media = "SSD".to_string();
    }

    // SAFETY: handle aberto por abrir_dispositivo e ainda nao fechado.
    unsafe {
        CloseHandle(handle);
    }
    if modelo.is_empty() && capacidade_bytes == 0 {
        return None;
    }
    Some(InfoDisco {
        indice,
        modelo,
        capacidade_bytes,
        interface,
        media,
    })
}

/// Mapa de numero do disco fisico para as letras de unidade montadas.
pub fn letras_por_disco() -> HashMap<u32, String> {
    let mut letras: HashMap<u32, Vec<String>> = HashMap::new();
    for codigo in b'A'..=b'Z' {
        let letra = format!("{}:", codigo as char);
        let caminho = format!(r"\\.\{letra}");
        let Some(handle) = abrir_dispositivo(&caminho) else {
            continue;
        };
        let mut saida = vec![0u8; 1024];
        if let Some(lidos) = ioctl(
            handle,
            IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
            &[],
            &mut saida,
        ) {
            if lidos >= 8 {
                let quantidade =
                    u32::from_le_bytes([saida[0], saida[1], saida[2], saida[3]]) as usize;
                for i in 0..quantidade.min(16) {
                    let base = 8 + i * 24;
                    if base + 4 > lidos {
                        break;
                    }
                    let disco = u32::from_le_bytes([
                        saida[base],
                        saida[base + 1],
                        saida[base + 2],
                        saida[base + 3],
                    ]);
                    let lista = letras.entry(disco).or_default();
                    if !lista.contains(&letra) {
                        lista.push(letra.clone());
                    }
                }
            }
        }
        // SAFETY: handle aberto acima e ainda nao fechado.
        unsafe {
            CloseHandle(handle);
        }
    }
    let mut resultado: HashMap<u32, String> = HashMap::new();
    for (disco, mut lista) in letras {
        lista.sort();
        resultado.insert(disco, lista.join(" "));
    }
    resultado
}

#[cfg(test)]
mod test {
    use super::*;

    // O disco do sistema aparece na tabela real com capacidade e modelo.
    #[test]
    fn disco_zero_tem_info() {
        let info = ler_info_disco(0).expect("disco 0 presente");
        assert!(info.capacidade_bytes > 0 || !info.modelo.is_empty());
    }

    // Letras de unidade montadas apontam para algum disco fisico.
    #[test]
    fn letras_tem_c() {
        let letras = letras_por_disco();
        assert!(
            letras.values().any(|l| l.split(' ').any(|parte| parte == "C:")),
            "C: nao encontrada em {letras:?}"
        );
    }

    // Disco inexistente devolve None sem erro.
    #[test]
    fn disco_inexistente() {
        assert!(ler_info_disco(999).is_none());
    }
}
