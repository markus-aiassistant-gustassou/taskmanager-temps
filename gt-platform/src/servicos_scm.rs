//! Enumeracao de servicos do SCM em uma chamada so.

use std::collections::HashMap;

use crate::hawk::winapi::{invalido, CloseServiceHandle, Handle, OpenSCManagerW};

/// Parte de status de um servico, como o `SERVICE_STATUS_PROCESS` do Windows.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct ServiceStatusProcess {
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

/// Registro de `EnumServicesStatusExW`, com os ponteiros de nome e o status.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct RegistroStatusServico {
    nome_servico: *const u16,
    nome_exibicao: *const u16,
    status: ServiceStatusProcess,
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

/// Le um registro do buffer sem exigir alinhamento.
fn ler_registro(buffer: &[u8], deslocamento: usize) -> Option<RegistroStatusServico> {
    let tamanho = std::mem::size_of::<RegistroStatusServico>();
    if deslocamento + tamanho > buffer.len() {
        return None;
    }
    // SAFETY: o intervalo foi conferido e read_unaligned aceita qualquer alinhamento.
    Some(unsafe {
        std::ptr::read_unaligned(
            buffer.as_ptr().add(deslocamento) as *const RegistroStatusServico,
        )
    })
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
            let Some(registro) = ler_registro(&buffer, deslocamento) else {
                break;
            };
            let nome = ler_cadeia_do_buffer(&buffer, registro.nome_servico as usize);
            let nome_exibicao = ler_cadeia_do_buffer(&buffer, registro.nome_exibicao as usize);
            resultado.push(RegistroServico {
                nome,
                nome_exibicao,
                estado: registro.status.estado_atual,
                pid: registro.status.pid,
            });
        }
    }

    // SAFETY: gerente aberto acima e fechado uma unica vez aqui.
    unsafe {
        CloseServiceHandle(gerente);
    }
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

    // O layout do registro e do status segue o x64 do Windows.
    #[test]
    fn layout_do_registro() {
        assert_eq!(std::mem::size_of::<ServiceStatusProcess>(), 36);
        assert_eq!(std::mem::size_of::<RegistroStatusServico>(), 56);
        assert_eq!(std::mem::offset_of!(RegistroStatusServico, nome_servico), 0);
        assert_eq!(std::mem::offset_of!(RegistroStatusServico, nome_exibicao), 8);
        assert_eq!(std::mem::offset_of!(RegistroStatusServico, status), 16);
        assert_eq!(std::mem::offset_of!(ServiceStatusProcess, estado_atual), 4);
        assert_eq!(std::mem::offset_of!(ServiceStatusProcess, pid), 28);
        assert_eq!(std::mem::offset_of!(ServiceStatusProcess, flags), 32);
    }

    // A leitura de um registro em endereco desalinhado funciona.
    #[test]
    fn le_registro_desalinhado() {
        let tamanho = std::mem::size_of::<RegistroStatusServico>();
        let mut bytes = vec![0u8; tamanho + 1];
        let estado = std::mem::offset_of!(RegistroStatusServico, status)
            + std::mem::offset_of!(ServiceStatusProcess, estado_atual);
        let pid = std::mem::offset_of!(RegistroStatusServico, status)
            + std::mem::offset_of!(ServiceStatusProcess, pid);
        bytes[1 + estado..1 + estado + 4].copy_from_slice(&4u32.to_le_bytes());
        bytes[1 + pid..1 + pid + 4].copy_from_slice(&4321u32.to_le_bytes());
        let lido = ler_registro(&bytes, 1).expect("registro no buffer");
        assert_eq!(lido.nome_servico as usize, 0);
        assert_eq!(lido.status.estado_atual, 4);
        assert_eq!(lido.status.pid, 4321);
        assert!(ler_registro(&bytes, bytes.len()).is_none());
    }

    // A enumeracao real do SCM traz servicos com nome de exibicao na maquina de referencia.
    #[test]
    fn enumera_servicos_reais() {
        let servicos = obter_todos_servicos();
        assert!(servicos.len() > 50, "total={}", servicos.len());
        assert!(servicos.iter().any(|s| !s.nome.is_empty()));
    }
}
