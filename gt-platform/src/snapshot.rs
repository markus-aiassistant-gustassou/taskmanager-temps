//! Listas em lote do sistema: processos e threads (Tool Help) e janelas visiveis.

use std::collections::HashMap;
use std::ffi::c_void;

use crate::hawk::winapi::{invalido, CloseHandle, Handle};

const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;

#[repr(C)]
struct EntradaProcesso {
    tamanho: u32,
    contagem_uso: u32,
    pid: u32,
    heap_padrao: usize,
    modulo_id: u32,
    threads: u32,
    pid_pai: u32,
    prioridade_base: i32,
    flags: u32,
    nome_exe: [u16; 260],
}

#[repr(C)]
struct EntradaThread {
    tamanho: u32,
    contagem_uso: u32,
    thread_id: u32,
    pid_dono: u32,
    prioridade_base: i32,
    delta_prioridade: i32,
    flags: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Process32FirstW(snapshot: Handle, entrada: *mut EntradaProcesso) -> i32;
    fn Process32NextW(snapshot: Handle, entrada: *mut EntradaProcesso) -> i32;
    fn Thread32First(snapshot: Handle, entrada: *mut EntradaThread) -> i32;
    fn Thread32Next(snapshot: Handle, entrada: *mut EntradaThread) -> i32;
    fn EnumWindows(callback: Option<unsafe extern "system" fn(*mut c_void, isize) -> i32>, parametro: isize) -> i32;
    fn GetWindowThreadProcessId(janela: *mut c_void, pid: *mut u32) -> u32;
    fn IsWindowVisible(janela: *mut c_void) -> i32;
    fn IsHungAppWindow(janela: *mut c_void) -> i32;
    fn GetWindowTextLengthW(janela: *mut c_void) -> i32;
    fn GetWindowTextW(janela: *mut c_void, buffer: *mut u16, tamanho: i32) -> i32;
}

/// Um processo da lista do sistema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessoSnapshot {
    /// Identificador do processo.
    pub pid: u32,
    /// Identificador do processo pai.
    pub pid_pai: u32,
    /// Nome do executavel, com extensao.
    pub nome_exe: String,
}

/// Decodifica o nome fixo do snapshot ate o primeiro zero.
fn decodificar_nome_fixo(unidades: &[u16]) -> String {
    let fim = unidades.iter().position(|u| *u == 0).unwrap_or(unidades.len());
    String::from_utf16_lossy(&unidades[..fim])
}

/// Lista todos os processos com PID, pai e nome do executavel.
pub fn listar_processos() -> Vec<ProcessoSnapshot> {
    let mut resultado: Vec<ProcessoSnapshot> = Vec::new();
    // SAFETY: snapshot de processos do sistema, sem processo especifico.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if invalido(snapshot) {
        return resultado;
    }
    let mut entrada = EntradaProcesso {
        tamanho: std::mem::size_of::<EntradaProcesso>() as u32,
        contagem_uso: 0,
        pid: 0,
        heap_padrao: 0,
        modulo_id: 0,
        threads: 0,
        pid_pai: 0,
        prioridade_base: 0,
        flags: 0,
        nome_exe: [0; 260],
    };
    // SAFETY: a estrutura tem o tamanho declarado antes de cada leitura.
    let mut ok = unsafe { Process32FirstW(snapshot, &mut entrada) };
    while ok != 0 {
        resultado.push(ProcessoSnapshot {
            pid: entrada.pid,
            pid_pai: entrada.pid_pai,
            nome_exe: decodificar_nome_fixo(&entrada.nome_exe),
        });
        entrada.tamanho = std::mem::size_of::<EntradaProcesso>() as u32;
        // SAFETY: mesma estrutura reutilizada com o tamanho restaurado.
        ok = unsafe { Process32NextW(snapshot, &mut entrada) };
    }
    // SAFETY: snapshot aberto acima e fechado uma unica vez.
    unsafe {
        CloseHandle(snapshot);
    }
    resultado
}

/// Conta threads por processo em uma passada pelo snapshot de threads.
pub fn contar_threads() -> HashMap<u32, u32> {
    let mut resultado: HashMap<u32, u32> = HashMap::new();
    // SAFETY: snapshot de threads do sistema inteiro.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if invalido(snapshot) {
        return resultado;
    }
    let mut entrada = EntradaThread {
        tamanho: std::mem::size_of::<EntradaThread>() as u32,
        contagem_uso: 0,
        thread_id: 0,
        pid_dono: 0,
        prioridade_base: 0,
        delta_prioridade: 0,
        flags: 0,
    };
    // SAFETY: a estrutura tem o tamanho declarado antes de cada leitura.
    let mut ok = unsafe { Thread32First(snapshot, &mut entrada) };
    while ok != 0 {
        *resultado.entry(entrada.pid_dono).or_default() += 1;
        entrada.tamanho = std::mem::size_of::<EntradaThread>() as u32;
        // SAFETY: mesma estrutura reutilizada com o tamanho restaurado.
        ok = unsafe { Thread32Next(snapshot, &mut entrada) };
    }
    // SAFETY: snapshot aberto acima e fechado uma unica vez.
    unsafe {
        CloseHandle(snapshot);
    }
    resultado
}

/// Estado passado a enumeracao de janelas.
struct EstadoJanelas {
    mapa: HashMap<u32, usize>,
}

/// Recebe cada janela visivel e guarda a primeira com titulo de cada processo.
unsafe extern "system" fn ao_enumerar_janela(janela: *mut c_void, parametro: isize) -> i32 {
    // SAFETY: o parametro aponta para o EstadoJanelas vivo durante a enumeracao.
    let estado = unsafe { &mut *(parametro as *mut EstadoJanelas) };
    // SAFETY: janela e um HWND valido entregue pela enumeracao do sistema.
    let visivel = unsafe { IsWindowVisible(janela) };
    if visivel == 0 {
        return 1;
    }
    let mut pid: u32 = 0;
    // SAFETY: a variavel local recebe o PID dono da janela.
    unsafe {
        GetWindowThreadProcessId(janela, &mut pid);
    }
    if pid == 0 || estado.mapa.contains_key(&pid) {
        return 1;
    }
    // SAFETY: o comprimento do titulo e lido do HWND valido.
    let comprimento = unsafe { GetWindowTextLengthW(janela) };
    if comprimento <= 0 {
        return 1;
    }
    estado.mapa.insert(pid, janela as usize);
    1
}

/// Mapa PID para a primeira janela visivel com titulo, numa enumeracao so.
pub fn mapear_janelas() -> HashMap<u32, usize> {
    let mut estado = EstadoJanelas {
        mapa: HashMap::new(),
    };
    // SAFETY: o estado vive durante toda a enumeracao sincrona.
    unsafe {
        EnumWindows(Some(ao_enumerar_janela), &mut estado as *mut EstadoJanelas as isize);
    }
    estado.mapa
}

/// Verdadeiro quando a janela nao respondeu (travada).
pub fn janela_travada(janela: usize) -> bool {
    if janela == 0 {
        return false;
    }
    // SAFETY: o valor veio de uma enumeracao de janelas do sistema.
    let travada = unsafe { IsHungAppWindow(janela as *mut c_void) };
    travada != 0
}

/// Titulo atual da janela.
pub fn texto_janela(janela: usize) -> String {
    if janela == 0 {
        return String::new();
    }
    // SAFETY: o valor veio de uma enumeracao de janelas do sistema.
    let comprimento = unsafe { GetWindowTextLengthW(janela as *mut c_void) };
    if comprimento <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; comprimento as usize + 1];
    // SAFETY: o buffer tem comprimento + 1 unidades para o titulo.
    let lidos = unsafe {
        GetWindowTextW(
            janela as *mut c_void,
            buffer.as_mut_ptr(),
            buffer.len() as i32,
        )
    };
    if lidos <= 0 {
        return String::new();
    }
    let limite = (lidos as usize).min(buffer.len());
    String::from_utf16_lossy(&buffer[..limite])
}

#[cfg(test)]
mod test {
    use super::*;

    // A lista real do sistema contem o processo atual com nome de executavel.
    #[test]
    fn lista_contem_processo_atual() {
        let processos = listar_processos();
        assert!(processos.len() > 10, "total={}", processos.len());
        let atual = std::process::id();
        assert!(processos.iter().any(|p| p.pid == atual));
        assert!(processos.iter().any(|p| !p.nome_exe.is_empty()));
    }
}
