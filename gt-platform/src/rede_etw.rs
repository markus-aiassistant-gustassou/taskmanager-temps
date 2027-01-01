//! Rede por processo pelo ETW do kernel (TCP/UDP), como no C#.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use ferrisetw::parser::Parser;
use ferrisetw::provider::kernel_providers::TCP_IP_PROVIDER;
use ferrisetw::provider::Provider;
use ferrisetw::trace::KernelTrace;
use ferrisetw::{EventRecord, SchemaLocator};

use crate::processo_externo;
use crate::snapshot;

const PREFIXO_SESSAO: &str = "GerenciadorTemperaturasEtw";
const CAMPOS_TAMANHO: [&str; 5] = ["size", "length", "byteCount", "BytesSent", "BytesReceived"];

/// Tipo numerico descoberto para o campo de tamanho de um evento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipoCampo {
    U64,
    U32,
    I64,
    I32,
    U16,
    I16,
    U8,
    I8,
}

/// Campo escolhido (nome e tipo) para um tipo de evento.
#[derive(Debug, Clone, Copy)]
struct CampoEscolhido {
    nome: &'static str,
    tipo: TipoCampo,
}

/// Tenta ler o campo nos tipos inteiros suportados, como o `ParaLong` do C#.
fn tentar_tipos(parser: &Parser, nome: &str) -> Option<(TipoCampo, i64)> {
    if let Ok(valor) = parser.try_parse::<u64>(nome) {
        return Some((TipoCampo::U64, valor as i64));
    }
    if let Ok(valor) = parser.try_parse::<u32>(nome) {
        return Some((TipoCampo::U32, valor as i64));
    }
    if let Ok(valor) = parser.try_parse::<i64>(nome) {
        return Some((TipoCampo::I64, valor));
    }
    if let Ok(valor) = parser.try_parse::<i32>(nome) {
        return Some((TipoCampo::I32, valor as i64));
    }
    if let Ok(valor) = parser.try_parse::<u16>(nome) {
        return Some((TipoCampo::U16, valor as i64));
    }
    if let Ok(valor) = parser.try_parse::<i16>(nome) {
        return Some((TipoCampo::I16, valor as i64));
    }
    if let Ok(valor) = parser.try_parse::<u8>(nome) {
        return Some((TipoCampo::U8, valor as i64));
    }
    if let Ok(valor) = parser.try_parse::<i8>(nome) {
        return Some((TipoCampo::I8, valor as i64));
    }
    None
}

/// Le o campo ja descoberto no tipo conhecido.
fn ler_campo(parser: &Parser, campo: CampoEscolhido) -> Option<i64> {
    let valor = match campo.tipo {
        TipoCampo::U64 => parser.try_parse::<u64>(campo.nome).ok()? as i64,
        TipoCampo::U32 => parser.try_parse::<u32>(campo.nome).ok()? as i64,
        TipoCampo::I64 => parser.try_parse::<i64>(campo.nome).ok()?,
        TipoCampo::I32 => parser.try_parse::<i32>(campo.nome).ok()? as i64,
        TipoCampo::U16 => parser.try_parse::<u16>(campo.nome).ok()? as i64,
        TipoCampo::I16 => parser.try_parse::<i16>(campo.nome).ok()? as i64,
        TipoCampo::U8 => parser.try_parse::<u8>(campo.nome).ok()? as i64,
        TipoCampo::I8 => parser.try_parse::<i8>(campo.nome).ok()? as i64,
    };
    Some(valor)
}

/// PID do payload do evento de rede (`PID`), com reserva para variantes de nome.
fn ler_pid_payload(parser: &Parser) -> u32 {
    for nome in ["PID", "Pid", "pid", "ProcessId", "ProcessID", "processId"] {
        if let Ok(valor) = parser.try_parse::<u32>(nome) {
            return valor;
        }
        if let Ok(valor) = parser.try_parse::<i32>(nome) {
            return valor as u32;
        }
    }
    0
}

/// Acumula os bytes de um evento de rede no mapa compartilhado.
fn acumular(
    bytes: &Arc<Mutex<HashMap<u32, i64>>>,
    cache: &Arc<Mutex<HashMap<String, Option<CampoEscolhido>>>>,
    registro: &EventRecord,
    localizador: &SchemaLocator,
) {
    let pid_cabecalho = registro.process_id();
    let chave_evento = format!("{}:{}:{}", registro.event_id(), registro.opcode(), registro.version());
    let conhecido = {
        let guarda = cache.lock().unwrap_or_else(|erro| erro.into_inner());
        guarda.get(&chave_evento).copied().flatten()
    };

    let esquema = match localizador.event_schema(registro) {
        Ok(esquema) => esquema,
        Err(_) => {
            return;
        }
    };
    let parser = Parser::create(registro, &esquema);
    let pid_payload = ler_pid_payload(&parser);
    let pid = if pid_payload != 0 {
        pid_payload
    } else {
        pid_cabecalho
    };
    if pid == 0 || pid == u32::MAX {
        return;
    }

    let (campo, tamanho) = match conhecido {
        Some(campo) => match ler_campo(&parser, campo) {
            Some(valor) => (Some(campo), valor),
            None => (Some(campo), 0),
        },
        None => {
            let mut achado: Option<(CampoEscolhido, i64)> = None;
            for nome in CAMPOS_TAMANHO {
                if let Some((tipo, valor)) = tentar_tipos(&parser, nome) {
                    achado = Some((
                        CampoEscolhido {
                            nome,
                            tipo,
                        },
                        valor,
                    ));
                    break;
                }
            }
            match achado {
                Some((campo, valor)) => (Some(campo), valor),
                None => (None, 0),
            }
        }
    };

    {
        let mut guarda = cache.lock().unwrap_or_else(|erro| erro.into_inner());
        guarda.insert(chave_evento, campo);
    }

    if tamanho <= 0 {
        return;
    }
    let mut guarda = bytes.lock().unwrap_or_else(|erro| erro.into_inner());
    let atual = guarda.get(&pid).copied().unwrap_or(0);
    guarda.insert(pid, atual.saturating_add(tamanho));
}

/// Rede por processo acumulada de uma sessao ETW propria.
pub struct RedePorProcessoEtw {
    bytes: Arc<Mutex<HashMap<u32, i64>>>,
    trace: Option<KernelTrace>,
    pub disponivel: bool,
    pub ultimo_erro: String,
}

impl RedePorProcessoEtw {
    /// Abre a sessao ETW de rede. A limpeza de sessoes antigas fica para
    /// depois da abertura do aplicativo.
    pub fn new() -> Self {
        agendar_limpeza_de_sessoes_orfas();
        let bytes: Arc<Mutex<HashMap<u32, i64>>> = Arc::new(Mutex::new(HashMap::new()));
        let cache: Arc<Mutex<HashMap<String, Option<CampoEscolhido>>>> =
            Arc::new(Mutex::new(HashMap::new()));

        let montar_provedor = |bytes: Arc<Mutex<HashMap<u32, i64>>>,
                               cache: Arc<Mutex<HashMap<String, Option<CampoEscolhido>>>>| {
            Provider::kernel(&TCP_IP_PROVIDER)
                .add_callback(move |registro: &EventRecord, localizador: &SchemaLocator| {
                    acumular(&bytes, &cache, registro, localizador);
                })
                .build()
        };

        let nome_sessao = format!("{}{}", PREFIXO_SESSAO, std::process::id());
        let mut trace: Option<KernelTrace> = None;
        let mut ultimo_erro = String::new();
        match KernelTrace::new()
            .named(nome_sessao)
            .enable(montar_provedor(bytes.clone(), cache.clone()))
            .start_and_process()
        {
            Ok(abre) => trace = Some(abre),
            Err(erro) => ultimo_erro = format!("{erro}"),
        }
        if trace.is_none() {
            match KernelTrace::new()
                .enable(montar_provedor(bytes.clone(), cache.clone()))
                .start_and_process()
            {
                Ok(abre) => {
                    trace = Some(abre);
                    ultimo_erro.clear();
                }
                Err(erro) => {
                    if !ultimo_erro.is_empty() {
                        ultimo_erro.push_str("; ");
                    }
                    ultimo_erro.push_str(&format!("{erro}"));
                }
            }
        }

        Self {
            disponivel: trace.is_some(),
            bytes,
            trace,
            ultimo_erro,
        }
    }

    /// Bytes por segundo por PID desde a ultima leitura, esvaziando a fila.
    pub fn ler_bytes_por_segundo(&mut self, segundos: f64) -> HashMap<u32, f64> {
        let mut resultado: HashMap<u32, f64> = HashMap::new();
        if segundos <= 0.0 {
            return resultado;
        }
        let mut guarda = self.bytes.lock().unwrap_or_else(|erro| erro.into_inner());
        for (pid, total) in guarda.drain() {
            resultado.insert(pid, total as f64 / segundos);
        }
        resultado
    }

    /// Encerra a sessao ETW (janela minimizada ou escondida).
    pub fn parar(&mut self) {
        if let Some(trace) = self.trace.take() {
            let _ = trace.stop();
        }
        self.disponivel = false;
    }
}

impl Default for RedePorProcessoEtw {
    /// Sessao ETW nova, como `new`.
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RedePorProcessoEtw {
    /// Encerra a sessao ao descartar o amostrador.
    fn drop(&mut self) {
        self.parar();
    }
}

/// Verdadeiro para sessao deste programa cujo PID nao esta vivo.
pub fn eh_sessao_orfa(nome_sessao: &str, pid_atual: u32, pids_vivos: &HashSet<u32>) -> bool {
    let Some(resto) = nome_sessao.strip_prefix(PREFIXO_SESSAO) else {
        return false;
    };
    let Ok(pid) = resto.parse::<u32>() else {
        return false;
    };
    if pid == pid_atual {
        return false;
    }
    !pids_vivos.contains(&pid)
}

/// Encerra sessoes ETW deixadas por execucoes encerradas a forca.
fn limpar_sessoes_orfas() {
    let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let logman = std::path::Path::new(&raiz)
        .join("System32")
        .join("logman.exe");
    if !logman.exists() {
        return;
    }
    let logman_texto = logman.to_string_lossy().into_owned();

    let mut vivos: HashSet<u32> = HashSet::new();
    vivos.insert(std::process::id());
    for processo in snapshot::listar_processos() {
        let nome = processo.nome_exe;
        let sem_extensao = nome.strip_suffix(".exe").unwrap_or(&nome);
        if sem_extensao.eq_ignore_ascii_case("taskmanager-temps") {
            vivos.insert(processo.pid);
        }
    }

    let Some(saida) = processo_externo::executar(&logman_texto, "query -ets", 3000) else {
        return;
    };
    for linha in saida.lines() {
        let limpa = linha.trim();
        if limpa.is_empty() {
            continue;
        }
        let Some(nome) = limpa.split_whitespace().next() else {
            continue;
        };
        if eh_sessao_orfa(nome, std::process::id(), &vivos) {
            let _ = processo_externo::executar(&logman_texto, &format!("stop -ets {nome}"), 3000);
        }
    }
}

/// Agenda uma unica limpeza de sessoes antigas, fora do caminho da abertura.
pub fn agendar_limpeza_de_sessoes_orfas() {
    use std::sync::Once;
    static AGENDADA: Once = Once::new();
    AGENDADA.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("limpeza-etw".to_string())
            .spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                limpar_sessoes_orfas();
            });
    });
}

#[cfg(test)]
mod test {
    use super::*;

    // Sessao orfa: PID morto e este programa, nao a sessao propria nem outro nome.
    #[test]
    fn sessao_orfa() {
        let vivos: HashSet<u32> = [8480].into_iter().collect();
        assert!(eh_sessao_orfa("GerenciadorTemperaturasEtw9999", 8480, &vivos));
        let vivos_com_dono: HashSet<u32> = [8480, 9999].into_iter().collect();
        assert!(!eh_sessao_orfa(
            "GerenciadorTemperaturasEtw9999",
            8480,
            &vivos_com_dono
        ));
        let ninguem: HashSet<u32> = HashSet::new();
        assert!(!eh_sessao_orfa("GerenciadorTemperaturasEtw8480", 8480, &ninguem));
        assert!(!eh_sessao_orfa("OutraSessao123", 8480, &ninguem));
    }
}
