//! Enumeracao de servicos do SCM em uma chamada so.

use std::collections::HashMap;
use std::ffi::c_void;

use crate::hawk::winapi::{invalido, CloseServiceHandle, Handle, OpenSCManagerW};

#[repr(C)]
struct RegistroStatusServico {
    nome_servico: *const u16,
    nome_exibicao: *const u16,
    tipo_servico: u32,
    estado_atual: u32,
    controles_aceitos: u32,
    codigo_saida_win32: u32,
    codigo_especifico: u32,
    ponto_verificacao: u32,
    tempo_espera: u32,
    pid: u32,
    flags: u32,
}

/// Um servico enumerado do SCM: nome, exibicao, estado e PID.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistroServico {
    /// Nome interno do servico.
    pub nome: String,
    /// Nome de exibicao.
    pub nome_exibicao: String,
    /// Estado atual (codigo SERVICE_STATUS).
    pub estado: u32,
    /// PID quando ha processo hospedeiro.
    pub pid: u32,
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn EnumServicesStatusExW(
        gerente: Handle,
        nivel: i32,
        tipo_servico: u32,
        estado_servico: u32,
        buffer: *mut u8,
        tamanho_buffer: u32,
        bytes_necessarios: *mut u32,
        servicos_retornados: *mut u32,
        reserva: *mut u32,
        grupo: *const u16,
    ) -> i32;
}

/// Le uma cadeia UTF-16 terminada em zero dentro do buffer da enumeracao.
fn ler_cadeia_do_buffer(buffer: &[u8], ponteiro: usize) -> String {
    let base = buffer.as_ptr() as usize;
    if ponteiro < base || ponteiro >= base + buffer.len() {
        return String::new();
    }
    let inicio = ponteiro - base;
    let mut unidades: Vec<u16> = Vec::new();
    let mut posicao = inicio;
    while posicao + 1 < buffer.len() {
        let unidade = u16::from_le_bytes([buffer[posicao], buffer[posicao + 1]]);
        if unidade == 0 {
            break;
        }
        unidades.push(unidade);
        posicao += 2;
    }
    String::from_utf16_lossy(&unidades)
}

/// Todos os servicos do SCM (nome, exibicao, estado e PID) numa enumeracao so.
pub fn obter_todos_servicos() -> Vec<RegistroServico> {
    let mut resultado: Vec<RegistroServico> = Vec::new();
    // SAFETY: maquina e banco nulos usam o SCM local com o acesso pedido.
    let gerente = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), 0x0004) };
    if invalido(gerente) {
        return resultado;
    }

    let mut tamanho: usize = 64 * 1024;
    let mut buffer = vec![0u8; tamanho];
    let mut retornados: u32 = 0;
    let mut ok = false;
    for _ in 0..4 {
        let mut necessarios: u32 = 0;
        let mut devolvidos: u32 = 0;
        let mut reserva: u32 = 0;
        // SAFETY: o buffer tem `tamanho` bytes para a enumeracao escrever.
        let retorno = unsafe {
            EnumServicesStatusExW(
                gerente,
                0,
                0x30,
                0x03,
                buffer.as_mut_ptr(),
                tamanho as u32,
                &mut necessarios,
                &mut devolvidos,
                &mut reserva,
                std::ptr::null(),
            )
        };
        retornados = devolvidos;
        ok = retorno != 0;
        if ok {
            break;
        }
        if (necessarios as usize) > tamanho {
            tamanho = necessarios as usize;
            buffer = vec![0u8; tamanho];
        }
    }

    if ok {
        let tamanho_registro = std::mem::size_of::<RegistroStatusServico>();
        let total = retornados as usize;
        for i in 0..total {
            let deslocamento = i * tamanho_registro;
            if deslocamento + tamanho_registro > buffer.len() {
                break;
            }
            // SAFETY: o registro esta dentro do buffer devolvido pela API.
            let registro = unsafe {
                &*(buffer.as_ptr().add(deslocamento) as *const RegistroStatusServico)
            };
            let nome = ler_cadeia_do_buffer(&buffer, registro.nome_servico as usize);
            let nome_exibicao = ler_cadeia_do_buffer(&buffer, registro.nome_exibicao as usize);
            resultado.push(RegistroServico {
                nome,
                nome_exibicao,
                estado: registro.estado_atual,
                pid: registro.pid,
            });
        }
    }

    // SAFETY: gerente aberto acima e fechado uma unica vez aqui.
    unsafe {
        CloseServiceHandle(gerente);
    }
    let _ = std::mem::size_of::<*const c_void>();
    resultado
}

/// Servicos agrupados pelo PID hospedeiro, so com nome de exibicao.
pub fn obter_servicos_por_pid() -> HashMap<u32, Vec<String>> {
    let mut resultado: HashMap<u32, Vec<String>> = HashMap::new();
    for registro in obter_todos_servicos() {
        if registro.pid == 0 || registro.nome_exibicao.trim().is_empty() {
            continue;
        }
        resultado
            .entry(registro.pid)
            .or_default()
            .push(registro.nome_exibicao);
    }
    resultado
}

#[cfg(test)]
mod test {
    use super::*;

    // A enumeracao real do SCM traz servicos com nome de exibicao na maquina de referencia.
    #[test]
    fn enumera_servicos_reais() {
        let servicos = obter_todos_servicos();
        assert!(servicos.len() > 50, "total={}", servicos.len());
        assert!(servicos.iter().any(|s| !s.nome.is_empty()));
    }
}
