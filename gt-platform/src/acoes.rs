//! Acoes sobre processos: finalizar, prioridade, afinidade, despejo e aberturas.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::c_void;
use std::path::PathBuf;

use gt_core::arvore::pai_valido;
use gt_core::processo::{IdentidadeProcesso, ProcessoLeitura};

use crate::processo_nativo::{abrir_processo, PROCESS_QUERY_INFORMATION};
use crate::processo_recursos::{componentes_agora_local, obter_classe_prioridade};
use crate::processo_identidade::{abrir_identificado, identidade_confere};
use crate::acoes_shell::caminho_area_trabalho;
use crate::{processo_recursos, retrato, snapshot};

const PROCESS_TERMINATE: u32 = 0x0001;
const PROCESS_SET_INFORMATION: u32 = 0x0200;

unsafe extern "system" {
    fn TerminateProcess(handle: *mut c_void, codigo_saida: u32) -> i32;
    fn SetPriorityClass(handle: *mut c_void, classe: u32) -> i32;
    fn GetProcessAffinityMask(handle: *mut c_void, mascara_processo: *mut usize, mascara_sistema: *mut usize) -> i32;
    fn SetProcessAffinityMask(handle: *mut c_void, mascara: usize) -> i32;
}

#[link(name = "dbghelp")]
unsafe extern "system" {
    fn MiniDumpWriteDump(
        processo: *mut c_void,
        pid: u32,
        arquivo: *mut c_void,
        tipo_despejo: u32,
        excecao: *mut c_void,
        definicoes: *mut c_void,
        info_usuario: *mut c_void,
    ) -> i32;
}

/// Classe de prioridade de um processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassePrioridade {
    /// Baixa, modo de eficiencia.
    Baixa,
    /// Abaixo do normal.
    AbaixoDoNormal,
    /// Normal.
    Normal,
    /// Acima do normal.
    AcimaDoNormal,
    /// Alta.
    Alta,
    /// Tempo real.
    TempoReal,
}

impl ClassePrioridade {
    /// Codigo da classe no Windows.
    pub fn codigo(&self) -> u32 {
        match self {
            ClassePrioridade::Baixa => 0x0040,
            ClassePrioridade::AbaixoDoNormal => 0x4000,
            ClassePrioridade::Normal => 0x0020,
            ClassePrioridade::AcimaDoNormal => 0x8000,
            ClassePrioridade::Alta => 0x0080,
            ClassePrioridade::TempoReal => 0x0100,
        }
    }

    /// Classe a partir do codigo do Windows, quando reconhecida.
    pub fn do_codigo(codigo: u32) -> Option<Self> {
        match codigo {
            0x0040 => Some(ClassePrioridade::Baixa),
            0x4000 => Some(ClassePrioridade::AbaixoDoNormal),
            0x0020 => Some(ClassePrioridade::Normal),
            0x8000 => Some(ClassePrioridade::AcimaDoNormal),
            0x0080 => Some(ClassePrioridade::Alta),
            0x0100 => Some(ClassePrioridade::TempoReal),
            _ => None,
        }
    }
}

/// Descendentes de uma raiz na amostra, em ordem de travessia.
pub fn obter_descendentes(todos: &[ProcessoLeitura], pid_raiz: u32) -> Vec<u32> {
    let mut filhos_por_pai: HashMap<u32, Vec<u32>> = HashMap::new();
    for processo in todos.iter().filter(|p| p.pid != p.parent_pid) {
        filhos_por_pai
            .entry(processo.parent_pid)
            .or_default()
            .push(processo.pid);
    }
    let mut resultado: Vec<u32> = Vec::new();
    let mut vistos: HashSet<u32> = HashSet::new();
    vistos.insert(pid_raiz);
    let mut fila: VecDeque<u32> = VecDeque::new();
    fila.push_back(pid_raiz);
    while let Some(atual) = fila.pop_front() {
        if let Some(filhos) = filhos_por_pai.get(&atual) {
            for filho in filhos {
                if vistos.insert(*filho) {
                    resultado.push(*filho);
                    fila.push_back(*filho);
                }
            }
        }
    }
    resultado
}

/// Monta uma amostra com PID, pai e inicio para conferir a arvore.
fn processos_com_inicio() -> Vec<ProcessoLeitura> {
    let retratos = retrato::tentar_ler();
    snapshot::listar_processos()
        .into_iter()
        .map(|p| {
            let inicio_ticks = retratos
                .as_ref()
                .and_then(|mapa| mapa.get(&p.pid))
                .map(|registro| registro.inicio_ticks)
                .or_else(|| processo_recursos::obter_tempos(p.pid).map(|(inicio, _)| inicio))
                .unwrap_or(0);
            ProcessoLeitura {
                pid: p.pid,
                parent_pid: p.pid_pai,
                inicio_ticks,
                ..Default::default()
            }
        })
        .collect()
}

/// Descendentes validados pela identidade e pelo instante de inicio.
fn descendentes_identificados(
    todos: &[ProcessoLeitura],
    raiz: &IdentidadeProcesso,
) -> Vec<IdentidadeProcesso> {
    let por_pid: HashMap<u32, &ProcessoLeitura> =
        todos.iter().map(|item| (item.pid, item)).collect();
    let mut filhos: HashMap<u32, Vec<&ProcessoLeitura>> = HashMap::new();
    for item in todos {
        if let Some(pai) = por_pid.get(&item.parent_pid) {
            if pai_valido(item, pai) {
                filhos.entry(pai.pid).or_default().push(item);
            }
        }
    }
    let mut vistos: HashSet<u32> = HashSet::new();
    vistos.insert(raiz.pid);
    let mut fila: VecDeque<u32> = VecDeque::new();
    fila.push_back(raiz.pid);
    let mut resultado: Vec<IdentidadeProcesso> = Vec::new();
    while let Some(pid) = fila.pop_front() {
        if let Some(lista) = filhos.get(&pid) {
            for filho in lista {
                if vistos.insert(filho.pid) {
                    resultado.push(filho.identidade());
                    fila.push_back(filho.pid);
                }
            }
        }
    }
    resultado
}

/// Finaliza um processo, e a arvore inteira quando pedido.
pub fn finalizar(identidade: &IdentidadeProcesso, arvore_completa: bool) -> bool {
    if arvore_completa {
        let todos = processos_com_inicio();
        if !todos.iter().any(|item| item.tem_identidade(identidade))
            || identidade.inicio_ticks == 0
        {
            return false;
        }
        for descendente in descendentes_identificados(&todos, identidade) {
            terminar_um(&descendente);
        }
    }
    terminar_um(identidade)
}

/// Termina um processo depois de conferir a identidade no handle aberto.
fn terminar_um(identidade: &IdentidadeProcesso) -> bool {
    let Some(handle) = abrir_identificado(identidade, PROCESS_TERMINATE) else {
        return false;
    };
    // SAFETY: handle aberto e conferido, com acesso de encerramento.
    let ok = unsafe { TerminateProcess(handle.bruto(), 1) };
    ok != 0
}

/// Define a prioridade de um processo.
pub fn definir_prioridade(identidade: &IdentidadeProcesso, classe: ClassePrioridade) -> bool {
    let Some(handle) = abrir_identificado(identidade, PROCESS_SET_INFORMATION) else {
        return false;
    };
    // SAFETY: handle conferido, aberto com acesso de definicao de informacao.
    let ok = unsafe { SetPriorityClass(handle.bruto(), classe.codigo()) };
    ok != 0
}

/// Prioridade atual de um processo, quando legivel.
pub fn obter_prioridade(pid: u32) -> Option<ClassePrioridade> {
    obter_classe_prioridade(pid).and_then(ClassePrioridade::do_codigo)
}

/// Mascara de afinidade atual de um processo.
pub fn obter_afinidade(pid: u32) -> Option<usize> {
    let handle = abrir_processo(pid, PROCESS_QUERY_INFORMATION)?;
    mascarar_afinidade(handle.bruto())
}

/// Mascara de afinidade de um processo da identidade informada.
pub fn obter_afinidade_identidade(identidade: &IdentidadeProcesso) -> Option<usize> {
    let handle = abrir_identificado(identidade, 0)?;
    mascarar_afinidade(handle.bruto())
}

/// Le a mascara de afinidade de um handle aberto.
fn mascarar_afinidade(handle: *mut c_void) -> Option<usize> {
    let mut mascara_processo: usize = 0;
    let mut mascara_sistema: usize = 0;
    // SAFETY: as duas variaveis recebem as mascaras do processo aberto e sao locais.
    let ok = unsafe {
        GetProcessAffinityMask(handle, &mut mascara_processo, &mut mascara_sistema)
    };
    let _ = mascara_sistema;
    if ok == 0 {
        None
    } else {
        Some(mascara_processo)
    }
}

/// Define a mascara de afinidade de um processo depois de conferir a identidade.
pub fn definir_afinidade(identidade: &IdentidadeProcesso, mascara: usize) -> bool {
    let Some(handle) = abrir_identificado(identidade, PROCESS_SET_INFORMATION) else {
        return false;
    };
    // SAFETY: handle conferido, aberto com acesso de definicao de informacao.
    let ok = unsafe { SetProcessAffinityMask(handle.bruto(), mascara) };
    ok != 0
}

/// Alterna entre o modo de eficiencia e a prioridade normal.
pub fn alternar_modo_eficiencia(item: &ProcessoLeitura) -> bool {
    let nova = if item.modo_eficiencia {
        ClassePrioridade::Normal
    } else {
        ClassePrioridade::Baixa
    };
    definir_prioridade(&item.identidade(), nova)
}

/// Nome seguro de despejo, trocando caracteres invalidos por sublinhado.
fn nome_seguro_despejo(nome_executavel: &str) -> String {
    const INVALIDOS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    let partes: Vec<&str> = nome_executavel
        .split(|c: char| INVALIDOS.contains(&c) || c.is_control())
        .filter(|parte| !parte.is_empty())
        .collect();
    let nome = partes.join("_");
    if nome.trim().is_empty() {
        "processo".to_string()
    } else {
        nome
    }
}

/// Cria o despejo de memoria completo na Area de Trabalho e devolve o caminho.
pub fn criar_despejo_memoria(item: &ProcessoLeitura) -> Option<PathBuf> {
    let handle = abrir_identificado(&item.identidade(), PROCESS_QUERY_INFORMATION | 0x0010)?;
    let nome_seguro = nome_seguro_despejo(&item.nome_executavel);
    let (ano, mes, dia, hora, minuto, segundo) = componentes_agora_local();
    let caminho = caminho_area_trabalho().join(format!(
        "{}_{}_{:04}{:02}{:02}-{:02}{:02}{:02}.dmp",
        nome_seguro, item.pid, ano, mes, dia, hora, minuto, segundo
    ));
    let arquivo = std::fs::File::create(&caminho).ok()?;
    use std::os::windows::io::AsRawHandle;
    let arquivo_handle = arquivo.as_raw_handle() as *mut c_void;
    // Completo com dados de identificadores e encadeamentos, em linhas gerais.
    const DESPEJO_COMPLETO: u32 = 0x0000_0002 | 0x0000_0200 | 0x0000_1000;
    // SAFETY: processo aberto com leitura de memoria e arquivo recem-criado.
    let ok = unsafe {
        MiniDumpWriteDump(
            handle.bruto(),
            item.pid,
            arquivo_handle,
            DESPEJO_COMPLETO,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        let _ = std::fs::remove_file(&caminho);
        return None;
    }
    Some(caminho)
}

/// Abre o Visual Studio para depurar o processo, depois de conferir a identidade.
pub fn depurar_processo(identidade: &IdentidadeProcesso) -> bool {
    if !identidade_confere(identidade) {
        return false;
    }
    std::process::Command::new("devenv.exe")
        .arg(format!("/p {}", identidade.pid))
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod test {
    use super::*;

    // Nome de despejo troca invalidos e cai no padrao quando fica vazio.
    #[test]
    fn nome_seguro_de_despejo() {
        assert_eq!(nome_seguro_despejo("app.exe"), "app.exe");
        assert_eq!(nome_seguro_despejo("a/b:c*d"), "a_b_c_d");
        assert_eq!(nome_seguro_despejo(""), "processo");
        assert_eq!(nome_seguro_despejo("///"), "processo");
    }

    // Descendentes seguem a arvore da amostra e ignoram a raiz repetida.
    #[test]
    fn descendentes_da_amostra() {
        let todos = vec![
            ProcessoLeitura {
                pid: 1,
                parent_pid: 0,
                ..Default::default()
            },
            ProcessoLeitura {
                pid: 2,
                parent_pid: 1,
                ..Default::default()
            },
            ProcessoLeitura {
                pid: 3,
                parent_pid: 2,
                ..Default::default()
            },
            ProcessoLeitura {
                pid: 4,
                parent_pid: 1,
                ..Default::default()
            },
        ];
        assert_eq!(obter_descendentes(&todos, 1), vec![2, 4, 3]);
        assert!(obter_descendentes(&todos, 99).is_empty());
    }

    // Identidade com inicio errado nao pode finalizar outro processo do mesmo PID.
    #[test]
    fn inicio_errado_nao_encerra_filho() {
        let mut filho = std::process::Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("filho de teste");
        let pid = filho.id();
        let (inicio, _) = processo_recursos::obter_tempos(pid).expect("tempo do filho");
        let correta = IdentidadeProcesso {
            pid,
            inicio_ticks: inicio,
        };
        let errada = IdentidadeProcesso {
            pid,
            inicio_ticks: inicio + 1,
        };
        assert!(identidade_confere(&correta));
        assert!(!identidade_confere(&errada));
        assert!(!finalizar(&errada, false));
        assert!(filho.try_wait().expect("estado do filho").is_none());
        assert!(finalizar(&correta, false));
        let _ = filho.wait();
    }
}
