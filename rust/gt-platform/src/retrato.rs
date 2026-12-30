//! Retrato unico do sistema via `NtQuerySystemInformation`.
//!
//! Uma so chamada devolve pai, sessao, threads, identificadores, ticks de
//! CPU, inicio, IO, memorias e prioridade base de todos os processos, em
//! vez de abrir cada processo. Os deslocamentos sao os do
//! `SYSTEM_PROCESS_INFORMATION` x64.

use std::collections::HashMap;

const OF_NEXT: usize = 0x00;
const OF_THREADS: usize = 0x04;
const OF_KERNEL: usize = 0x30;
const OF_USER: usize = 0x28;
const OF_CREATE: usize = 0x20;
const OF_PRIORIDADE_BASE: usize = 0x48;
const OF_PID: usize = 0x50;
const OF_PAI: usize = 0x58;
const OF_HANDLES: usize = 0x60;
const OF_SESSAO: usize = 0x64;
const OF_WORKING_SET: usize = 0x90;
const OF_WORKING_SET_PRIVADO: usize = 0xC8;
const OF_IO_LEITURA: usize = 0xE8;
const OF_IO_ESCRITA: usize = 0xF0;
const TAMANHO_MINIMO: usize = 0xF8;
const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004u32 as i32;
const TAMANHO_INICIAL_MINIMO: usize = 1 << 20;

unsafe extern "system" {
    fn NtQuerySystemInformation(
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
}

/// Dados de um processo lidos do retrato unico do sistema.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegistroRetrato {
    /// Identificador do processo pai.
    pub processo_pai: u32,
    /// Sessao do Windows.
    pub sessao_id: u32,
    /// Numero de threads.
    pub threads: u32,
    /// Numero de identificadores abertos.
    pub identificadores: u32,
    /// Ticks de CPU (kernel + usuario) em unidades de 100 ns.
    pub ticks_cpu: i64,
    /// Inicio do processo em FILETIME.
    pub inicio_ticks: i64,
    /// Bytes lidos acumulados.
    pub leitura_bytes: u64,
    /// Bytes escritos acumulados.
    pub escrita_bytes: u64,
    /// Conjunto de trabalho em bytes.
    pub memoria_bytes: i64,
    /// Memoria privada em bytes.
    pub memoria_privada_bytes: i64,
    /// Prioridade base.
    pub prioridade_base: i32,
}

/// Le um inteiro sem sinal de 32 bits do buffer na posicao informada.
fn u32_em(buffer: &[u8], deslocamento: usize) -> u32 {
    u32::from_le_bytes([
        buffer[deslocamento],
        buffer[deslocamento + 1],
        buffer[deslocamento + 2],
        buffer[deslocamento + 3],
    ])
}

/// Le um inteiro sem sinal de 64 bits do buffer na posicao informada.
fn u64_em(buffer: &[u8], deslocamento: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&buffer[deslocamento..deslocamento + 8]);
    u64::from_le_bytes(bytes)
}

/// Interpreta um buffer de `SystemProcessInformation` em registros por PID.
pub fn ler_do_buffer(buffer: &[u8]) -> HashMap<u32, RegistroRetrato> {
    let mut resultado: HashMap<u32, RegistroRetrato> = HashMap::new();
    let mut deslocamento = 0usize;
    while deslocamento + TAMANHO_MINIMO <= buffer.len() {
        let proximo = u32_em(buffer, deslocamento + OF_NEXT);
        let pid = u64_em(buffer, deslocamento + OF_PID) as u32;
        resultado.entry(pid).or_insert_with(|| RegistroRetrato {
            threads: u32_em(buffer, deslocamento + OF_THREADS),
            ticks_cpu: u64_em(buffer, deslocamento + OF_KERNEL) as i64
                + u64_em(buffer, deslocamento + OF_USER) as i64,
            inicio_ticks: u64_em(buffer, deslocamento + OF_CREATE) as i64,
            prioridade_base: u32_em(buffer, deslocamento + OF_PRIORIDADE_BASE) as i32,
            processo_pai: u64_em(buffer, deslocamento + OF_PAI) as u32,
            identificadores: u32_em(buffer, deslocamento + OF_HANDLES),
            sessao_id: u32_em(buffer, deslocamento + OF_SESSAO),
            memoria_bytes: u64_em(buffer, deslocamento + OF_WORKING_SET) as i64,
            memoria_privada_bytes: u64_em(buffer, deslocamento + OF_WORKING_SET_PRIVADO) as i64,
            leitura_bytes: u64_em(buffer, deslocamento + OF_IO_LEITURA),
            escrita_bytes: u64_em(buffer, deslocamento + OF_IO_ESCRITA),
        });
        if proximo == 0 {
            break;
        }
        deslocamento += proximo as usize;
    }
    resultado
}

/// Retrato atual do sistema, ou `None` quando a leitura nativa falha.
pub fn tentar_ler() -> Option<HashMap<u32, RegistroRetrato>> {
    let buffer = tentar_ler_buffer()?;
    let resultado = ler_do_buffer(&buffer);
    if resultado.is_empty() {
        None
    } else {
        Some(resultado)
    }
}

/// Buffer cru do retrato atual, ou `None` quando a leitura nativa falha.
pub fn tentar_ler_buffer() -> Option<Vec<u8>> {
    let mut tamanho: usize = 1 << 20;
    for _ in 0..6 {
        let mut buffer = vec![0u8; tamanho];
        let mut retorno: u32 = 0;
        // SAFETY: o buffer tem `tamanho` bytes validos para escrita e
        // `retorno` aponta para um inteiro nosso na thread atual.
        let status = unsafe {
            NtQuerySystemInformation(
                5,
                buffer.as_mut_ptr(),
                tamanho as u32,
                &mut retorno as *mut u32,
            )
        };
        if status == 0 {
            let valido = (retorno as usize).min(buffer.len());
            buffer.truncate(valido);
            return Some(buffer);
        }
        // STATUS_INFO_LENGTH_MISMATCH: o retrato cresceu; tenta de novo maior.
        if status != STATUS_INFO_LENGTH_MISMATCH && (retorno as usize) <= tamanho {
            return None;
        }
        tamanho = ((tamanho * 2).max(retorno as usize)).max(TAMANHO_INICIAL_MINIMO);
        if tamanho > (16 << 20) {
            return None;
        }
    }
    None
}

/// Primeiros inteiros de 32 bits da entrada de um PID, para diagnostico de sonda.
pub fn primeiros_u32(buffer: &[u8], pid_procurado: u32, total: usize) -> Vec<u32> {
    primeiros_u32_deslocamento(buffer, pid_procurado, OF_PID, total)
}

/// Primeiros inteiros de 32 bits da entrada de um PID num deslocamento informado.
pub fn primeiros_u32_deslocamento(
    buffer: &[u8],
    pid_procurado: u32,
    deslocamento_pid: usize,
    total: usize,
) -> Vec<u32> {
    let mut deslocamento = 0usize;
    while deslocamento + TAMANHO_MINIMO <= buffer.len() {
        let proximo = u32_em(buffer, deslocamento + OF_NEXT);
        if deslocamento + deslocamento_pid + 8 > buffer.len() {
            break;
        }
        let pid = u64_em(buffer, deslocamento + deslocamento_pid) as u32;
        if pid == pid_procurado {
            let mut valores: Vec<u32> = Vec::with_capacity(total);
            for i in 0..total {
                let pos = deslocamento + i * 4;
                if pos + 4 <= buffer.len() {
                    valores.push(u32_em(buffer, pos));
                }
            }
            return valores;
        }
        if proximo == 0 {
            break;
        }
        deslocamento += proximo as usize;
    }
    Vec::new()
}

#[cfg(test)]
mod test {
    use super::*;

    // Escreve um inteiro sem sinal de 32 bits no buffer de teste.
    fn escrever_u32(buffer: &mut [u8], deslocamento: usize, valor: u32) {
        buffer[deslocamento..deslocamento + 4].copy_from_slice(&valor.to_le_bytes());
    }

    // Escreve um inteiro sem sinal de 64 bits no buffer de teste.
    fn escrever_u64(buffer: &mut [u8], deslocamento: usize, valor: u64) {
        buffer[deslocamento..deslocamento + 8].copy_from_slice(&valor.to_le_bytes());
    }

    // O buffer sintético com dois processos produz os mesmos campos do C#.
    #[test]
    fn dois_processos_do_buffer() {
        let mut buffer = vec![0u8; 1024];
        escrever_u32(&mut buffer, 0x00, 256);
        escrever_u32(&mut buffer, 0x04, 17);
        escrever_u64(&mut buffer, 0x20, 123_456_789);
        escrever_u64(&mut buffer, 0x28, 2000);
        escrever_u64(&mut buffer, 0x30, 1000);
        escrever_u32(&mut buffer, 0x48, 8);
        escrever_u64(&mut buffer, 0x50, 4321);
        escrever_u64(&mut buffer, 0x58, 111);
        escrever_u32(&mut buffer, 0x60, 222);
        escrever_u32(&mut buffer, 0x64, 1);
        escrever_u64(&mut buffer, 0x90, 777_000);
        escrever_u64(&mut buffer, 0xC8, 555_000);
        escrever_u64(&mut buffer, 0xE8, 9000);
        escrever_u64(&mut buffer, 0xF0, 3000);

        let base2 = 256usize;
        escrever_u32(&mut buffer, base2 + 0x04, 3);
        escrever_u64(&mut buffer, base2 + 0x20, 999);
        escrever_u64(&mut buffer, base2 + 0x28, 20);
        escrever_u64(&mut buffer, base2 + 0x30, 10);
        escrever_u32(&mut buffer, base2 + 0x48, 4);
        escrever_u64(&mut buffer, base2 + 0x50, 4);
        escrever_u64(&mut buffer, base2 + 0x90, 1000);
        escrever_u64(&mut buffer, base2 + 0xC8, 900);

        let retrato = ler_do_buffer(&buffer);
        assert_eq!(retrato.len(), 2);
        let primeiro = retrato[&4321];
        assert_eq!(primeiro.processo_pai, 111);
        assert_eq!(primeiro.sessao_id, 1);
        assert_eq!(primeiro.threads, 17);
        assert_eq!(primeiro.identificadores, 222);
        assert_eq!(primeiro.ticks_cpu, 3000);
        assert_eq!(primeiro.inicio_ticks, 123_456_789);
        assert_eq!(primeiro.prioridade_base, 8);
        assert_eq!(primeiro.memoria_bytes, 777_000);
        assert_eq!(primeiro.memoria_privada_bytes, 555_000);
        assert_eq!(primeiro.leitura_bytes, 9000);
        assert_eq!(primeiro.escrita_bytes, 3000);
        let segundo = retrato[&4];
        assert_eq!(segundo.ticks_cpu, 30);
        assert_eq!(segundo.inicio_ticks, 999);
        assert_eq!(segundo.leitura_bytes, 0);
        assert_eq!(segundo.escrita_bytes, 0);
    }
}
