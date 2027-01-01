//! Uso total de CPU do sistema pelas vezes de processador do Windows.

#[repr(C)]
#[derive(Clone, Copy)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    /// Ticks de 100 ns guardados nos dois campos.
    fn ticks(self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

unsafe extern "system" {
    fn GetSystemTimes(ocioso: *mut FileTime, kernel: *mut FileTime, usuario: *mut FileTime) -> i32;
}

/// Tempos acumulados de ocioso, kernel e usuario, em ticks de 100 ns.
type Tempos = (u64, u64, u64);

/// Le os tempos de processador do sistema.
fn ler_tempos() -> Option<Tempos> {
    let mut ocioso = FileTime { low: 0, high: 0 };
    let mut kernel = FileTime { low: 0, high: 0 };
    let mut usuario = FileTime { low: 0, high: 0 };
    // SAFETY: as tres estruturas sao validas durante a chamada.
    let retorno = unsafe { GetSystemTimes(&mut ocioso, &mut kernel, &mut usuario) };
    if retorno == 0 {
        return None;
    }
    Some((ocioso.ticks(), kernel.ticks(), usuario.ticks()))
}

/// Percentual ocupado entre duas amostras; o kernel do Windows inclui o ocioso.
fn percentual(anterior: Tempos, atual: Tempos) -> f64 {
    let ocioso = atual.0.saturating_sub(anterior.0);
    let kernel = atual.1.saturating_sub(anterior.1);
    let usuario = atual.2.saturating_sub(anterior.2);
    let total = kernel.saturating_add(usuario);
    if total == 0 {
        return 0.0;
    }
    let ocupado = total.saturating_sub(ocioso);
    (100.0 * ocupado as f64 / total as f64).clamp(0.0, 100.0)
}

/// Medidor persistente de uso total da CPU da maquina.
#[derive(Debug, Default)]
pub struct CpuSistema {
    anterior: Option<Tempos>,
}

impl CpuSistema {
    /// Medidor novo, sem amostra anterior.
    pub fn new() -> Self {
        Self::default()
    }

    /// Uso total desde a chamada anterior; a primeira medicao devolve `None`.
    pub fn medir(&mut self) -> Option<f64> {
        let atual = ler_tempos()?;
        let anterior = self.anterior.replace(atual)?;
        Some(percentual(anterior, atual))
    }
}

#[cfg(test)]
mod test {
    use super::percentual;

    // Metade do intervalo ocupada resulta em 50%, descontando o tempo ocioso.
    #[test]
    fn percentual_calcula_ocupado_descontando_ocioso() {
        assert!((percentual((1_000, 1_000, 1_000), (1_250, 1_500, 1_000)) - 50.0).abs() < 1e-9);
    }

    // Sem intervalo ou com todo o tempo ocioso, o uso e zero.
    #[test]
    fn percentual_sem_delta_ou_tudo_ocioso_e_zero() {
        assert_eq!(percentual((10, 20, 30), (10, 20, 30)), 0.0);
        assert_eq!(percentual((0, 0, 0), (100, 100, 0)), 0.0);
    }
}
