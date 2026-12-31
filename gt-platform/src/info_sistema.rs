//! Informacoes estaticas do computador para a pagina Desempenho.
//!
//! Usa registro, SMBIOS e APIs do Windows no lugar das consultas WMI do C#.

use std::time::{SystemTime, UNIX_EPOCH};

use gt_core::sensores::{reserva_hardware_disponivel, reserva_paginavel_bytes, InfoSistema};

use crate::processo_recursos;
use crate::registro::ChaveRegistro;
use crate::smbios;

const CLASSE_ADAPTADORES: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
const CHAVE_CPU: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
const CHAVE_WINDOWS: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

unsafe extern "system" {
    fn GetLogicalProcessorInformation(buffer: *mut u8, retorno: *mut u32) -> i32;
    fn GetActiveProcessorCount(grupo: u16) -> u32;
    fn GetTickCount64() -> u64;
    fn IsProcessorFeaturePresent(feature: u32) -> i32;
}

/// Bytes de cache por nivel presentes na maquina (10 = nucleos, 20 = L2, 30 = L3).
fn caches_por_nivel(buffer: &[u8]) -> (f64, f64, f64) {
    use std::collections::HashSet;
    let mut vistos: [HashSet<(u64, u32, u32)>; 4] = [
        HashSet::new(),
        HashSet::new(),
        HashSet::new(),
        HashSet::new(),
    ];
    let mut totais = [0u64; 4];
    const TAMANHO_REGISTRO: usize = 32;
    let mut desloc = 0usize;
    while desloc + TAMANHO_REGISTRO <= buffer.len() {
        let mascara = u64::from_le_bytes(match buffer[desloc..desloc + 8].try_into() {
            Ok(bytes) => bytes,
            Err(_) => break,
        });
        let relacao = u32::from_le_bytes([
            buffer[desloc + 8],
            buffer[desloc + 9],
            buffer[desloc + 10],
            buffer[desloc + 11],
        ]);
        let nivel = buffer[desloc + 16] as usize;
        let tamanho = u32::from_le_bytes([
            buffer[desloc + 20],
            buffer[desloc + 21],
            buffer[desloc + 22],
            buffer[desloc + 23],
        ]);
        let tipo = u32::from_le_bytes([
            buffer[desloc + 24],
            buffer[desloc + 25],
            buffer[desloc + 26],
            buffer[desloc + 27],
        ]);
        if relacao == 2 && (1..=3).contains(&nivel) && tamanho > 0 {
            if vistos[nivel].insert((mascara, tamanho, tipo)) {
                totais[nivel] += tamanho as u64;
            }
        }
        desloc += TAMANHO_REGISTRO;
    }
    (
        totais[1] as f64 / 1024.0,
        totais[2] as f64 / 1024.0,
        totais[3] as f64 / 1024.0,
    )
}

/// Le os registros de cache do Windows e devolve (L1, L2, L3) em KB.
fn caches_sistema() -> (f64, f64, f64) {
    let mut tamanho: u32 = 0;
    // SAFETY: buffer nulo mede o tamanho necessario e devolve em `tamanho`.
    unsafe {
        GetLogicalProcessorInformation(std::ptr::null_mut(), &mut tamanho);
    }
    if tamanho == 0 {
        return (0.0, 0.0, 0.0);
    }
    let mut buffer = vec![0u8; tamanho as usize];
    let mut tamanho2 = tamanho;
    // SAFETY: o buffer tem o tamanho medido acima.
    let ok = unsafe { GetLogicalProcessorInformation(buffer.as_mut_ptr(), &mut tamanho2) };
    if ok == 0 {
        return (0.0, 0.0, 0.0);
    }
    caches_por_nivel(&buffer)
}

/// Conta os nucleos fisicos pelos registros de processador do Windows.
fn contar_nucleos_fisicos() -> u32 {
    let mut tamanho: u32 = 0;
    // SAFETY: buffer nulo apenas informa o tamanho necessario.
    unsafe {
        GetLogicalProcessorInformation(std::ptr::null_mut(), &mut tamanho);
    }
    if tamanho == 0 {
        return 0;
    }
    let mut buffer = vec![0u8; tamanho as usize];
    let mut tamanho2 = tamanho;
    // SAFETY: o buffer tem o tamanho medido acima.
    let ok = unsafe { GetLogicalProcessorInformation(buffer.as_mut_ptr(), &mut tamanho2) };
    if ok == 0 {
        return 0;
    }
    let mut nucleos = 0u32;
    const TAMANHO_REGISTRO: usize = 32;
    let mut desloc = 0usize;
    while desloc + TAMANHO_REGISTRO <= buffer.len() {
        let relacao = u32::from_le_bytes([
            buffer[desloc + 8],
            buffer[desloc + 9],
            buffer[desloc + 10],
            buffer[desloc + 11],
        ]);
        if relacao == 0 {
            nucleos += 1;
        }
        desloc += TAMANHO_REGISTRO;
    }
    nucleos
}

/// Nome e versao do driver da placa de video pela classe de adaptadores.
fn adaptador_video() -> (String, String) {
    let Some(classe) = ChaveRegistro::abrir(CLASSE_ADAPTADORES) else {
        return (String::new(), String::new());
    };
    for subchave in classe.subchaves() {
        let caminho = format!(r"{CLASSE_ADAPTADORES}\{subchave}");
        let Some(chave) = ChaveRegistro::abrir(&caminho) else {
            continue;
        };
        let descricao = chave.texto("DriverDesc").unwrap_or_default();
        if descricao.is_empty() || descricao.to_lowercase().contains("basic display") {
            continue;
        }
        let driver = chave.texto("DriverVersion").unwrap_or_default();
        return (descricao, driver);
    }
    (String::new(), String::new())
}

/// Versao do Windows como o C# mostrava: nome, edicao e build.
fn versao_windows() -> String {
    let Some(chave) = ChaveRegistro::abrir(CHAVE_WINDOWS) else {
        return String::new();
    };
    let produto = chave.texto("ProductName").unwrap_or_default();
    let build = chave.texto("CurrentBuildNumber").unwrap_or_default();
    if produto.is_empty() {
        return String::new();
    }
    let mut nome = if produto.to_lowercase().starts_with("windows") {
        format!("Microsoft {produto}")
    } else {
        produto
    };
    if let Ok(numero) = build.parse::<u32>() {
        if numero >= 22_000 {
            nome = nome.replace("Windows 10", "Windows 11");
        }
    }
    format!("{nome} build {build}").trim().to_string()
}

/// Aplica os contadores de `GetPerformanceInfo` sem inventar ausentes.
fn aplicar_performance(
    info: &mut InfoSistema,
    performance: Option<processo_recursos::PerformanceSistema>,
) {
    let Some(pi) = performance else {
        return;
    };
    info.memoria_confirmada_bytes = pi.commit_total_bytes;
    info.memoria_em_cache_bytes = pi.cache_sistema_bytes;
    info.memoria_reservada_nao_paginavel = pi.kernel_nao_paginavel_bytes.max(0);
    info.memoria_reservada_paginavel = reserva_paginavel_bytes(pi.kernel_paginavel_bytes);
}

/// Le todas as informacoes estaticas do sistema.
pub fn ler() -> InfoSistema {
    let mut info = InfoSistema::default();

    // Inicio do sistema a partir do tempo ligado.
    // SAFETY: GetTickCount64 nao tem precondicoes.
    let ligado_ms = unsafe { GetTickCount64() };
    let agora_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    info.inicio_sistema_unix = agora_unix - (ligado_ms / 1000) as i64;

    if let Some(cpu) = ChaveRegistro::abrir(CHAVE_CPU) {
        info.nome_cpu = cpu.texto("ProcessorNameString").unwrap_or_default().trim().to_string();
        if let Some(mhz) = cpu.dword("~MHz") {
            if mhz > 0 {
                info.velocidade_base_ghz = mhz as f64 / 1000.0;
            }
        }
    }
    info.nucleos_fisicos = contar_nucleos_fisicos();
    // SAFETY: GetActiveProcessorCount nao tem precondicoes para o grupo all.
    info.processadores_logicos = unsafe { GetActiveProcessorCount(0xFFFF) };
    let (l1, l2, l3) = caches_sistema();
    info.cache_l1_kb = l1;
    info.cache_l2_kb = l2;
    info.cache_l3_kb = l3;
    // SAFETY: IsProcessorFeaturePresent nao tem precondicoes; 21 = firmware de virtualizacao.
    let virt = unsafe { IsProcessorFeaturePresent(21) } != 0;
    info.virtualizacao = if virt { "Habilitado" } else { "Desabilitado" }.to_string();

    let estruturas = smbios::ler();
    info.placa_mae = smbios::placa_mae(&estruturas);
    let memoria = smbios::memoria(&estruturas);
    info.memoria_slots_totais = memoria.slots_totais;
    info.memoria_slots_usados = memoria.slots_usados;
    info.memoria_velocidade_mts = memoria.velocidade_mts;
    info.memoria_formato = memoria.formato;

    let (total, em_uso) = processo_recursos::totais_memoria_fisica();
    info.memoria_total_bytes = total;
    info.memoria_disponivel_bytes = (total - em_uso).max(0);
    aplicar_performance(&mut info, processo_recursos::performance_sistema());
    info.memoria_reservada_hardware = reserva_hardware_disponivel(
        processo_recursos::memoria_instalada_kb(),
        Some(total),
    );

    let (gpu, driver) = adaptador_video();
    info.nome_gpu = gpu;
    info.gpu_driver_versao = driver;
    info.windows_versao = versao_windows();
    info
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::processo_recursos;
    use gt_core::sensores::InfoSistema;

    // Leitura real preenche CPU, GPU, placa e Windows na maquina de referencia.
    #[test]
    fn info_real_preenchida() {
        let info = ler();
        assert!(!info.nome_cpu.is_empty(), "sem nome da CPU");
        assert!(info.nucleos_fisicos >= 1, "sem nucleos");
        assert!(info.processadores_logicos >= 1, "sem logicos");
        assert!(info.cache_l1_kb > 0.0, "sem L1");
        assert!(!info.windows_versao.is_empty(), "sem versao do Windows");
        assert!(info.memoria_total_bytes > 0, "sem memoria total");
        assert!(!info.placa_mae.is_empty(), "sem placa mae");
        assert!(info.memoria_slots_totais > 0, "sem slots");
        assert!(!info.virtualizacao.is_empty());
    }

    // Sem contadores de performance a memoria fica zerada e sem inventar reserva.
    #[test]
    fn performance_ausente_nao_inventa_memoria() {
        let mut info = InfoSistema::default();
        aplicar_performance(&mut info, None);
        assert_eq!(info.memoria_confirmada_bytes, 0);
        assert_eq!(info.memoria_em_cache_bytes, 0);
        assert_eq!(info.memoria_reservada_paginavel, 0);
        assert_eq!(info.memoria_reservada_nao_paginavel, 0);
        assert_eq!(info.memoria_reservada_hardware, None);
    }

    // KernelPaged ja e a reserva paginavel, sem subtrair KernelNonpaged.
    #[test]
    fn performance_paginavel_nao_subtrai_nao_paginavel() {
        let mut info = InfoSistema::default();
        let performance = processo_recursos::PerformanceSistema {
            commit_total_bytes: 8_000,
            cache_sistema_bytes: 1_000,
            kernel_paginavel_bytes: 500,
            kernel_nao_paginavel_bytes: 300,
            handles: 1,
            processos: 2,
            threads: 3,
        };
        aplicar_performance(&mut info, Some(performance));
        assert_eq!(info.memoria_confirmada_bytes, 8_000);
        assert_eq!(info.memoria_em_cache_bytes, 1_000);
        assert_eq!(info.memoria_reservada_paginavel, 500);
        assert_eq!(info.memoria_reservada_nao_paginavel, 300);
    }
}
