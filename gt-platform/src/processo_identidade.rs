//! Conferencia da identidade de um processo pelo handle aberto.

use gt_core::processo::IdentidadeProcesso;

use crate::hawk::winapi::Handle;
use crate::processo_nativo::{
    HandleGuard, PROCESS_QUERY_LIMITED_INFORMATION, abrir_processo,
};

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileTime {
    baixo: u32,
    alto: u32,
}

unsafe extern "system" {
    fn GetProcessTimes(
        processo: Handle,
        criacao: *mut FileTime,
        saida: *mut FileTime,
        kernel: *mut FileTime,
        usuario: *mut FileTime,
    ) -> i32;
}

/// Inicio do processo em ticks de 100 ns, lido do handle informado.
pub(crate) fn tempo_criacao_handle(processo: Handle) -> Option<i64> {
    let mut criacao = FileTime::default();
    let mut saida = FileTime::default();
    let mut kernel = FileTime::default();
    let mut usuario = FileTime::default();
    // SAFETY: o handle foi aberto para consulta e as quatro estruturas sao locais.
    let ok = unsafe {
        GetProcessTimes(processo, &mut criacao, &mut saida, &mut kernel, &mut usuario)
    };
    if ok == 0 {
        return None;
    }
    Some((((criacao.alto as u64) << 32) | criacao.baixo as u64) as i64)
}

/// Abre o processo e confere se o inicio e o mesmo da identidade esperada.
pub(crate) fn abrir_identificado(
    identidade: &IdentidadeProcesso,
    acesso: u32,
) -> Option<HandleGuard> {
    if identidade.pid <= 4 || identidade.inicio_ticks == 0 {
        return None;
    }
    let handle = abrir_processo(
        identidade.pid,
        acesso | PROCESS_QUERY_LIMITED_INFORMATION,
    )?;
    let inicio = tempo_criacao_handle(handle.bruto())?;
    if inicio != identidade.inicio_ticks {
        return None;
    }
    Some(handle)
}

/// Verdadeiro quando o PID ainda pertence a identidade informada.
pub fn identidade_confere(identidade: &IdentidadeProcesso) -> bool {
    abrir_identificado(identidade, 0).is_some()
}
