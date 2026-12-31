//! Tempos, memorias, sessao e prioridade de um processo pelo Windows.

use crate::hawk::winapi::Handle;
use crate::processo_nativo::{abrir_processo, PROCESS_QUERY_INFORMATION};

/// Um `FILETIME` do Windows em ticks de 100 ns.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct FileTime {
    pub(crate) baixo: u32,
    pub(crate) alto: u32,
}

impl FileTime {
    /// Valor como inteiro de 64 bits.
    pub(crate) fn para_i64(self) -> i64 {
        (((self.alto as u64) << 32) | self.baixo as u64) as i64
    }

    /// Monta um `FILETIME` a partir dos ticks.
    pub(crate) fn de_ticks(ticks: i64) -> Self {
        let valor = ticks as u64;
        Self {
            baixo: (valor & 0xFFFF_FFFF) as u32,
            alto: (valor >> 32) as u32,
        }
    }
}

/// Um `SYSTEMTIME` do Windows.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SystemTime {
    pub(crate) ano: u16,
    pub(crate) mes: u16,
    pub(crate) dia_semana: u16,
    pub(crate) dia: u16,
    pub(crate) hora: u16,
    pub(crate) minuto: u16,
    pub(crate) segundo: u16,
    pub(crate) milissegundo: u16,
}

#[repr(C)]
struct ContadoresMemoria {
    tamanho: u32,
    falhas_pagina: u32,
    pico_working_set: usize,
    working_set: usize,
    pico_paginavel: usize,
    paginavel: usize,
    pico_nao_paginavel: usize,
    nao_paginavel: usize,
    arquivo_paginacao: usize,
    pico_arquivo_paginacao: usize,
}

#[repr(C)]
struct StatusMemoria {
    tamanho: u32,
    carga: u32,
    total_fisica: u64,
    disponivel_fisica: u64,
    total_arquivo_paginacao: u64,
    disponivel_arquivo_paginacao: u64,
    total_virtual: u64,
    disponivel_virtual: u64,
    disponivel_estendida: u64,
}

#[repr(C)]
struct PerformanceInformation {
    cb: u32,
    commit_total: usize,
    commit_limit: usize,
    commit_peak: usize,
    physical_total: usize,
    physical_available: usize,
    system_cache: usize,
    kernel_total: usize,
    kernel_paged: usize,
    kernel_nonpaged: usize,
    page_size: usize,
    handle_count: u32,
    process_count: u32,
    thread_count: u32,
}

/// Contadores globais do sistema devolvidos por `GetPerformanceInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PerformanceSistema {
    /// Bytes confirmados (commit total).
    pub commit_total_bytes: i64,
    /// Bytes em cache do sistema.
    pub cache_sistema_bytes: i64,
    /// Bytes do kernel paginaveis.
    pub kernel_paginavel_bytes: i64,
    /// Bytes do kernel nao paginaveis.
    pub kernel_nao_paginavel_bytes: i64,
    /// Total de identificadores abertos.
    pub handles: u32,
    /// Total de processos.
    pub processos: u32,
    /// Total de threads.
    pub threads: u32,
}

unsafe extern "system" {
    fn GetProcessTimes(
        handle: Handle,
        criacao: *mut FileTime,
        saida: *mut FileTime,
        kernel: *mut FileTime,
        usuario: *mut FileTime,
    ) -> i32;
    fn ProcessIdToSessionId(pid: u32, sessao: *mut u32) -> i32;
    fn GetPriorityClass(handle: Handle) -> u32;
    fn GlobalMemoryStatusEx(buffer: *mut StatusMemoria) -> i32;
    fn FileTimeToLocalFileTime(entrada: *const FileTime, saida: *mut FileTime) -> i32;
    fn FileTimeToSystemTime(entrada: *const FileTime, saida: *mut SystemTime) -> i32;
    fn GetLocalTime(saida: *mut SystemTime);
    fn GetPhysicallyInstalledSystemMemory(total_kb: *mut u64) -> i32;
}

#[link(name = "psapi")]
unsafe extern "system" {
    fn GetProcessMemoryInfo(handle: Handle, contadores: *mut ContadoresMemoria, tamanho: u32) -> i32;
    fn GetPerformanceInfo(info: *mut PerformanceInformation, tamanho: u32) -> i32;
}

/// Inicio em FILETIME e ticks de CPU (kernel + usuario) do processo.
pub fn obter_tempos(pid: u32) -> Option<(i64, i64)> {
    if pid == 0 {
        return None;
    }
    let handle = abrir_processo(pid, PROCESS_QUERY_INFORMATION)?;
    let mut criacao = FileTime::default();
    let mut saida = FileTime::default();
    let mut kernel = FileTime::default();
    let mut usuario = FileTime::default();
    // SAFETY: as quatro estruturas locais recebem os tempos do processo.
    let ok = unsafe {
        GetProcessTimes(
            handle.bruto(),
            &mut criacao,
            &mut saida,
            &mut kernel,
            &mut usuario,
        )
    };
    if ok == 0 {
        return None;
    }
    let ticks = kernel
        .para_i64()
        .saturating_add(usuario.para_i64());
    Some((criacao.para_i64(), ticks))
}

/// Conjunto de trabalho e memoria privada do processo.
pub fn obter_memorias(pid: u32) -> (i64, i64) {
    if pid <= 4 {
        return (0, 0);
    }
    let Some(handle) = abrir_processo(pid, PROCESS_QUERY_INFORMATION) else {
        return (0, 0);
    };
    let mut contadores = ContadoresMemoria {
        tamanho: std::mem::size_of::<ContadoresMemoria>() as u32,
        falhas_pagina: 0,
        pico_working_set: 0,
        working_set: 0,
        pico_paginavel: 0,
        paginavel: 0,
        pico_nao_paginavel: 0,
        nao_paginavel: 0,
        arquivo_paginacao: 0,
        pico_arquivo_paginacao: 0,
    };
    // SAFETY: a estrutura tem o tamanho declarado e vive durante a chamada.
    let ok = unsafe {
        GetProcessMemoryInfo(
            handle.bruto(),
            &mut contadores,
            std::mem::size_of::<ContadoresMemoria>() as u32,
        )
    };
    if ok == 0 {
        return (0, 0);
    }
    (
        contadores.working_set as i64,
        contadores.arquivo_paginacao as i64,
    )
}

/// Sessao do Windows do processo.
pub fn obter_sessao(pid: u32) -> u32 {
    let mut sessao: u32 = 0;
    // SAFETY: a variavel local recebe a sessao do processo pedido.
    let ok = unsafe { ProcessIdToSessionId(pid, &mut sessao) };
    if ok == 0 {
        0
    } else {
        sessao
    }
}

/// Classe de prioridade crua do Windows, quando legivel.
pub fn obter_classe_prioridade(pid: u32) -> Option<u32> {
    let handle = abrir_processo(pid, PROCESS_QUERY_INFORMATION)?;
    // SAFETY: o handle esta aberto com acesso de consulta.
    let classe = unsafe { GetPriorityClass(handle.bruto()) };
    if classe == 0 {
        None
    } else {
        Some(classe)
    }
}

/// Memoria fisica total e em uso, do `GlobalMemoryStatusEx`.
pub fn totais_memoria_fisica() -> (i64, i64) {
    let mut status = StatusMemoria {
        tamanho: std::mem::size_of::<StatusMemoria>() as u32,
        carga: 0,
        total_fisica: 0,
        disponivel_fisica: 0,
        total_arquivo_paginacao: 0,
        disponivel_arquivo_paginacao: 0,
        total_virtual: 0,
        disponivel_virtual: 0,
        disponivel_estendida: 0,
    };
    // SAFETY: a estrutura tem o tamanho declarado no primeiro campo.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return (0, 0);
    }
    (
        status.total_fisica as i64,
        (status.total_fisica - status.disponivel_fisica) as i64,
    )
}

/// Contadores globais de memoria, processo e threads do sistema.
pub fn performance_sistema() -> Option<PerformanceSistema> {
    let mut pi = PerformanceInformation {
        cb: std::mem::size_of::<PerformanceInformation>() as u32,
        commit_total: 0,
        commit_limit: 0,
        commit_peak: 0,
        physical_total: 0,
        physical_available: 0,
        system_cache: 0,
        kernel_total: 0,
        kernel_paged: 0,
        kernel_nonpaged: 0,
        page_size: 0,
        handle_count: 0,
        process_count: 0,
        thread_count: 0,
    };
    // SAFETY: a estrutura tem o tamanho declarado no primeiro campo.
    let ok = unsafe { GetPerformanceInfo(&mut pi, std::mem::size_of::<PerformanceInformation>() as u32) };
    if ok == 0 {
        return None;
    }
    let pagina = pi.page_size as i64;
    Some(PerformanceSistema {
        commit_total_bytes: pi.commit_total as i64 * pagina,
        cache_sistema_bytes: pi.system_cache as i64 * pagina,
        kernel_paginavel_bytes: pi.kernel_paged as i64 * pagina,
        kernel_nao_paginavel_bytes: pi.kernel_nonpaged as i64 * pagina,
        handles: pi.handle_count,
        processos: pi.process_count,
        threads: pi.thread_count,
    })
}

/// Memoria fisica instalada em KB informada pelo firmware, quando disponivel.
pub fn memoria_instalada_kb() -> Option<i64> {
    let mut kb: u64 = 0;
    // SAFETY: a variavel local recebe a memoria instalada em kilobytes.
    let ok = unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) };
    if ok == 0 || kb == 0 {
        return None;
    }
    i64::try_from(kb).ok()
}

/// Componentes da hora local atual: ano, mes, dia, hora, minuto e segundo.
pub(crate) fn componentes_agora_local() -> (u16, u16, u16, u16, u16, u16) {
    let mut tempo = SystemTime::default();
    // SAFETY: a estrutura local recebe a hora local do sistema.
    unsafe {
        GetLocalTime(&mut tempo);
    }
    (
        tempo.ano,
        tempo.mes,
        tempo.dia,
        tempo.hora,
        tempo.minuto,
        tempo.segundo,
    )
}

/// Formata um FILETIME como data e hora locais `dd/MM/aaaa HH:mm:ss`.
pub fn formatar_filetime_local(ticks: i64) -> String {
    if ticks <= 0 {
        return String::new();
    }
    let entrada = FileTime::de_ticks(ticks);
    let mut local = FileTime::default();
    // SAFETY: as duas estruturas sao FILETIME validos para a conversao.
    let ok = unsafe { FileTimeToLocalFileTime(&entrada, &mut local) };
    if ok == 0 {
        return String::new();
    }
    let mut sistema = SystemTime::default();
    // SAFETY: a saida e um SYSTEMTIME valido para a conversao.
    let ok = unsafe { FileTimeToSystemTime(&local, &mut sistema) };
    if ok == 0 {
        return String::new();
    }
    format!(
        "{:02}/{:02}/{} {:02}:{:02}:{:02}",
        sistema.dia, sistema.mes, sistema.ano, sistema.hora, sistema.minuto, sistema.segundo
    )
}

#[cfg(test)]
mod test {
    use super::*;

    // FILETIME zero formata vazio e a hora local atual tem ano plausivel.
    #[test]
    fn arquivo_zero_e_agora_local() {
        assert_eq!(formatar_filetime_local(0), "");
        let (ano, mes, dia, hora, minuto, segundo) = componentes_agora_local();
        assert!(ano >= 2024 && mes >= 1 && dia >= 1);
        assert!(hora <= 23 && minuto <= 59 && segundo <= 60);
    }
}
