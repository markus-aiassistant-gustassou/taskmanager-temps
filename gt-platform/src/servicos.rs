//! Servicos do Windows: detalhes em cache e controle pelo SCM.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gt_core::paginas::{
    traduzir_conta, traduzir_estado_servico, traduzir_tipo_inicio, ItemServico,
};

use crate::hawk::winapi::{
    invalido, para_wide, ultimo_erro, CloseServiceHandle, Handle, OpenSCManagerW, OpenServiceW,
};
use crate::inicializacao::expandir_ambiente;
use crate::registro::{ChaveRegistro, RaizRegistro};
use crate::servicos_scm;

const SERVICOS: &str = r"SYSTEM\CurrentControlSet\Services";
const SC_MANAGER_CONNECT: u32 = 0x0001;
const SERVICE_QUERY_STATUS: u32 = 0x0004;
const SERVICE_START: u32 = 0x0010;
const SERVICE_STOP: u32 = 0x0020;
const SERVICE_CONTROL_STOP: u32 = 1;
const SERVICE_STOPPED: u32 = 1;
const TTL_DETALHES: Duration = Duration::from_secs(60);

#[repr(C)]
struct ServiceStatus {
    service_type: u32,
    current_state: u32,
    controls_accepted: u32,
    win32_exit_code: u32,
    service_specific_exit_code: u32,
    check_point: u32,
    wait_hint: u32,
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn StartServiceW(servico: Handle, quantidade: u32, argumentos: *const *const u16) -> i32;
    fn ControlService(servico: Handle, controle: u32, status: *mut ServiceStatus) -> i32;
    fn QueryServiceStatus(servico: Handle, status: *mut ServiceStatus) -> i32;
}

#[link(name = "shlwapi")]
unsafe extern "system" {
    fn SHLoadIndirectString(
        origem: *const u16,
        destino: *mut u16,
        tamanho: u32,
        reservado: *mut c_void,
    ) -> i32;
}

/// Detalhes estaticos de um servico lidos do registro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct DetalheServico {
    exibicao: String,
    descricao: String,
    tipo_inicio: String,
    conta: String,
    grupo: String,
}

/// Resolve textos indiretos como `@%SystemRoot%\...,-1234` pelo Windows.
fn resolver_texto(texto: &str) -> String {
    let limpo = texto.trim();
    if !limpo.starts_with('@') {
        return limpo.to_string();
    }
    let expandido = expandir_ambiente(limpo);
    let origem = para_wide(&expandido);
    let mut destino = vec![0u16; 1024];
    // SAFETY: origem termina em zero e o buffer tem espaco para o texto.
    let hr = unsafe {
        SHLoadIndirectString(
            origem.as_ptr(),
            destino.as_mut_ptr(),
            destino.len() as u32,
            std::ptr::null_mut(),
        )
    };
    if hr < 0 {
        return limpo.to_string();
    }
    let fim = destino.iter().position(|u| *u == 0).unwrap_or(destino.len());
    String::from_utf16_lossy(&destino[..fim]).trim().to_string()
}

/// Cache dos detalhes de servico do registro.
fn cache_detalhes() -> &'static Mutex<Option<(Instant, HashMap<String, DetalheServico>)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, HashMap<String, DetalheServico>)>>> =
        OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Le os detalhes de todos os servicos do registro, em cache de 60 segundos.
fn obter_detalhes() -> HashMap<String, DetalheServico> {
    if let Ok(guarda) = cache_detalhes().lock() {
        if let Some((quando, mapa)) = guarda.as_ref() {
            if quando.elapsed() < TTL_DETALHES {
                return mapa.clone();
            }
        }
    }
    let mut mapa: HashMap<String, DetalheServico> = HashMap::new();
    if let Some(raiz) = ChaveRegistro::abrir_em(RaizRegistro::Maquina, SERVICOS) {
        for nome in raiz.subchaves() {
            let caminho = format!(r"{SERVICOS}\{nome}");
            let Some(chave) = ChaveRegistro::abrir_em(RaizRegistro::Maquina, &caminho) else {
                continue;
            };
            let inicio = chave.dword("Start").map(|v| v as i32).unwrap_or(-1);
            let atraso = chave.dword("DelayedAutostart").map(|v| v as i32).unwrap_or(0);
            let conta = chave
                .texto("ObjectName")
                .map(|texto| traduzir_conta(Some(&texto)))
                .unwrap_or_default();
            let grupo = chave.texto("Group").unwrap_or_default();
            let exibicao = chave
                .texto("DisplayName")
                .map(|texto| resolver_texto(&texto))
                .unwrap_or_default();
            let descricao = chave
                .texto("Description")
                .map(|texto| resolver_texto(&texto))
                .unwrap_or_default();
            mapa.insert(
                nome.to_lowercase(),
                DetalheServico {
                    exibicao,
                    descricao,
                    tipo_inicio: traduzir_tipo_inicio(inicio, atraso),
                    conta,
                    grupo,
                },
            );
        }
    }
    if let Ok(mut guarda) = cache_detalhes().lock() {
        *guarda = Some((Instant::now(), mapa.clone()));
    }
    mapa
}

/// Lista os servicos com estado e PID do SCM e detalhes do registro.
pub fn ler_servicos() -> Vec<ItemServico> {
    let detalhes = obter_detalhes();
    let mut resultado: Vec<ItemServico> = Vec::new();
    for registro in servicos_scm::obter_todos_servicos() {
        let detalhe = detalhes.get(&registro.nome.to_lowercase()).cloned().unwrap_or_default();
        let nome_exibicao = if !detalhe.exibicao.is_empty() {
            detalhe.exibicao.clone()
        } else if !registro.nome_exibicao.is_empty() {
            registro.nome_exibicao.clone()
        } else {
            registro.nome.clone()
        };
        let em_execucao = registro.estado == 4;
        resultado.push(ItemServico {
            nome: registro.nome,
            descricao: detalhe.descricao,
            pid: registro.pid as i32,
            status: traduzir_estado_servico(registro.estado).to_string(),
            grupo: detalhe.grupo,
            tipo_inicio: detalhe.tipo_inicio,
            conta: detalhe.conta,
            em_execucao,
            nome_exibicao,
            pode_iniciar: !em_execucao,
            pode_parar: em_execucao,
            pode_reiniciar: em_execucao,
        });
    }
    resultado.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    resultado
}

/// Abre o servico no SCM com os acessos necessarios para controle.
fn abrir_servico(nome: &str) -> Result<(Handle, Handle), i32> {
    // SAFETY: maquina e banco nulos usam o SCM local.
    let gerente = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT) };
    if invalido(gerente) {
        return Err(ultimo_erro());
    }
    let nome_wide = para_wide(nome);
    // SAFETY: nome termina em zero e o gerente esta aberto.
    let servico = unsafe {
        OpenServiceW(
            gerente,
            nome_wide.as_ptr(),
            SERVICE_QUERY_STATUS | SERVICE_START | SERVICE_STOP,
        )
    };
    if invalido(servico) {
        let codigo = ultimo_erro();
        // SAFETY: gerente aberto acima e ainda nao fechado.
        unsafe {
            CloseServiceHandle(gerente);
        }
        return Err(codigo);
    }
    Ok((gerente, servico))
}

/// Inicia um servico.
fn iniciar(servico: Handle) -> bool {
    // SAFETY: handle aberto com SERVICE_START.
    unsafe { StartServiceW(servico, 0, std::ptr::null()) != 0 }
}

/// Para um servico.
fn parar(servico: Handle) -> bool {
    let mut status = ServiceStatus {
        service_type: 0,
        current_state: 0,
        controls_accepted: 0,
        win32_exit_code: 0,
        service_specific_exit_code: 0,
        check_point: 0,
        wait_hint: 0,
    };
    // SAFETY: handle aberto com SERVICE_STOP e a estrutura local recebe o estado.
    unsafe { ControlService(servico, SERVICE_CONTROL_STOP, &mut status) != 0 }
}

/// Espera o servico parar, ate o limite em milissegundos.
fn esperar_parado(servico: Handle, limite_ms: u64) -> bool {
    let inicio = Instant::now();
    loop {
        let mut status = ServiceStatus {
            service_type: 0,
            current_state: 0,
            controls_accepted: 0,
            win32_exit_code: 0,
            service_specific_exit_code: 0,
            check_point: 0,
            wait_hint: 0,
        };
        // SAFETY: handle aberto com SERVICE_QUERY_STATUS.
        let ok = unsafe { QueryServiceStatus(servico, &mut status) != 0 };
        if ok && status.current_state == SERVICE_STOPPED {
            return true;
        }
        if inicio.elapsed().as_millis() as u64 >= limite_ms {
            return false;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Espera o servico ficar em execucao, ate o limite em milissegundos.
fn esperar_iniciado(servico: Handle, limite_ms: u64) -> bool {
    let inicio = Instant::now();
    loop {
        let mut status = ServiceStatus {
            service_type: 0,
            current_state: 0,
            controls_accepted: 0,
            win32_exit_code: 0,
            service_specific_exit_code: 0,
            check_point: 0,
            wait_hint: 0,
        };
        // SAFETY: handle aberto com SERVICE_QUERY_STATUS.
        let ok = unsafe { QueryServiceStatus(servico, &mut status) != 0 };
        if ok && status.current_state == 4 {
            return true;
        }
        if inicio.elapsed().as_millis() as u64 >= limite_ms {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Controla um servico: iniciar, parar ou reiniciar.
pub fn controlar_servico(nome: &str, acao: &str) -> bool {
    let Ok((gerente, servico)) = abrir_servico(nome) else {
        return false;
    };
    let resultado = match acao {
        "iniciar" => iniciar(servico),
        "parar" => parar(servico),
        "reiniciar" => {
            if !parar(servico) {
                false
            } else if !esperar_parado(servico, 15_000) {
                false
            } else {
                iniciar(servico)
            }
        }
        _ => false,
    };
    // SAFETY: handles abertos acima, fechados uma unica vez.
    unsafe {
        CloseServiceHandle(servico);
        CloseServiceHandle(gerente);
    }
    resultado
}

/// Verdadeiro quando o servico existe e esta em execucao.
pub fn servico_em_execucao(nome: &str) -> bool {
    // SAFETY: maquina e banco nulos usam o SCM local.
    let gerente = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT) };
    if invalido(gerente) {
        return false;
    }
    let nome_wide = para_wide(nome);
    // SAFETY: o gerente esta aberto e o nome termina em zero.
    let servico = unsafe { OpenServiceW(gerente, nome_wide.as_ptr(), SERVICE_QUERY_STATUS) };
    let mut em_execucao = false;
    if !invalido(servico) {
        let mut status = ServiceStatus {
            service_type: 0,
            current_state: 0,
            controls_accepted: 0,
            win32_exit_code: 0,
            service_specific_exit_code: 0,
            check_point: 0,
            wait_hint: 0,
        };
        // SAFETY: handle aberto com SERVICE_QUERY_STATUS.
        if unsafe { QueryServiceStatus(servico, &mut status) } != 0 {
            em_execucao = status.current_state == 4;
        }
        // SAFETY: handle aberto acima e ainda nao fechado.
        unsafe {
            CloseServiceHandle(servico);
        }
    }
    // SAFETY: gerente aberto acima e ainda nao fechado.
    unsafe {
        CloseServiceHandle(gerente);
    }
    em_execucao
}

/// Tenta iniciar um servico parado e devolve o codigo do Windows em caso de falha.
///
/// # Errors
///
/// Retorna o codigo de erro quando o servico nao existe, nao pode ser aberto
/// ou o Windows recusa a inicializacao.
pub fn iniciar_servico(nome: &str) -> Result<(), i32> {
    if servico_em_execucao(nome) {
        return Ok(());
    }
    let (gerente, servico) = abrir_servico(nome)?;
    let iniciou = iniciar(servico);
    let codigo = if iniciou { 0 } else { ultimo_erro() };
    let ficou_pronto = if iniciou {
        esperar_iniciado(servico, 5_000)
    } else {
        codigo == 1056
    };
    // SAFETY: handles abertos acima, fechados uma unica vez.
    unsafe {
        CloseServiceHandle(servico);
        CloseServiceHandle(gerente);
    }
    if ficou_pronto {
        Ok(())
    } else if codigo != 0 {
        Err(codigo)
    } else {
        Err(1053)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Servicos reais trazem tipo de inicio, conta, grupo e descricao.
    #[test]
    fn ler_servicos_reais() {
        let servicos = ler_servicos();
        assert!(servicos.len() > 100, "total={}", servicos.len());
        let com_tipo = servicos.iter().filter(|s| !s.tipo_inicio.is_empty()).count();
        assert!(com_tipo > 100, "com tipo={com_tipo}");
        assert!(servicos.iter().any(|s| !s.conta.is_empty()), "sem conta");
        assert!(servicos.iter().any(|s| !s.grupo.is_empty()), "sem grupo");
        assert!(servicos.iter().any(|s| !s.descricao.is_empty()), "sem descricao");
        assert!(servicos.iter().any(|s| !s.nome_exibicao.is_empty()));
    }

    // Servico inexistente recusa o controle sem erro.
    #[test]
    fn servico_inexistente_recusa() {
        assert!(!controlar_servico("servico-inexistente-gt", "iniciar"));
        assert!(!controlar_servico("servico-inexistente-gt", "parar"));
        assert!(iniciar_servico("servico-inexistente-gt").is_err());
    }
}
