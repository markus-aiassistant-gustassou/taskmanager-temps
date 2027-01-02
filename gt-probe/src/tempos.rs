//! Medicao de tempo de cada fonte usada pelas paginas.

use std::time::{Duration, Instant};
use std::ffi::c_void;

use gt_platform::desempenho_sampler::DesempenhoSampler;
use gt_platform::processo_sampler::{OpcoesAmostra, ProcessoSampler};
use gt_platform::sampler_sensores::SensorSampler;
use gt_platform::{
    historico_sampler, info_sistema, inicializacao, servicos, sessoes,
};

/// Milissegundos decorridos desde um instante, com uma casa decimal.
fn ms(inicio: Instant) -> String {
    format!("{:.1}", inicio.elapsed().as_secs_f64() * 1000.0)
}

#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    /// Ticks de 100 ns como inteiro de 64 bits.
    fn ticks(&self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetProcessTimes(
        processo: *mut c_void,
        criacao: *mut FileTime,
        saida: *mut FileTime,
        kernel: *mut FileTime,
        usuario: *mut FileTime,
    ) -> i32;
}

/// Tempo de CPU do processo, em milissegundos.
fn cpu_ms() -> f64 {
    let mut criacao = FileTime { low: 0, high: 0 };
    let mut saida = FileTime { low: 0, high: 0 };
    let mut kernel = FileTime { low: 0, high: 0 };
    let mut usuario = FileTime { low: 0, high: 0 };
    // SAFETY: as estruturas locais recebem os tempos do proprio processo.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut criacao,
            &mut saida,
            &mut kernel,
            &mut usuario,
        )
    };
    if ok == 0 {
        return 0.0;
    }
    (kernel.ticks() + usuario.ticks()) as f64 / 10_000.0
}

/// Roda a bateria de tempos e imprime uma linha por fonte.
pub fn sondar() {
    println!("===== TEMPOS =====");
    medir_processos();
    medir_desempenho();
    medir_listas();
}

/// Processos: amostra rapida, complemento, GPU em bloco e uma coleta fria.
fn medir_processos() {
    let rapida = OpcoesAmostra {
        completa: false,
        incluir_gpu: false,
        incluir_pdh: false,
        nome_completo: false,
    };
    let completa = OpcoesAmostra {
        completa: true,
        incluir_gpu: false,
        incluir_pdh: false,
        nome_completo: false,
    };
    let com_gpu = OpcoesAmostra {
        completa: true,
        incluir_gpu: true,
        incluir_pdh: true,
        nome_completo: false,
    };
    let mut sampler = ProcessoSampler::new();
    let mut cpu = cpu_ms();
    let inicio = Instant::now();
    let (itens, _) = sampler.amostrar(rapida);
    println!(
        "PROCESSOS rapida_ms={} cpu_ms={:.1} itens={} gpu_ms={} loop_ms={} etw_ms={} servicos_ms={}",
        ms(inicio),
        cpu_ms() - cpu,
        itens.len(),
        sampler.diag_gpu_ms,
        sampler.diag_loop_ms,
        sampler.diag_etw_ms,
        sampler.diag_servicos_ms
    );
    cpu = cpu_ms();
    let inicio = Instant::now();
    let (itens, _) = sampler.amostrar(completa);
    println!(
        "PROCESSOS complemento_ms={} cpu_ms={:.1} itens={} gpu_ms={} loop_ms={} etw_ms={} servicos_ms={}",
        ms(inicio),
        cpu_ms() - cpu,
        itens.len(),
        sampler.diag_gpu_ms,
        sampler.diag_loop_ms,
        sampler.diag_etw_ms,
        sampler.diag_servicos_ms
    );
    std::thread::sleep(Duration::from_millis(1100));
    cpu = cpu_ms();
    let inicio = Instant::now();
    let (itens, _) = sampler.amostrar(com_gpu);
    println!(
        "PROCESSOS segunda_gpu_ms={} cpu_ms={:.1} itens={} gpu_ms={} loop_ms={} etw_ms={} servicos_ms={}",
        ms(inicio),
        cpu_ms() - cpu,
        itens.len(),
        sampler.diag_gpu_ms,
        sampler.diag_loop_ms,
        sampler.diag_etw_ms,
        sampler.diag_servicos_ms
    );
    let mut frio = ProcessoSampler::new();
    cpu = cpu_ms();
    let inicio = Instant::now();
    let (itens, _) = frio.amostrar(com_gpu);
    let com_gpu_em = itens
        .iter()
        .filter(|item| item.gpu_memoria_bytes > 0 || item.gpu_motor_percentual > 0.0)
        .count();
    println!(
        "PROCESSOS frio_gpu_ms={} cpu_ms={:.1} itens={} gpu_ms={} loop_ms={} etw_ms={} servicos_ms={} com_gpu={}",
        ms(inicio),
        cpu_ms() - cpu,
        itens.len(),
        frio.diag_gpu_ms,
        frio.diag_loop_ms,
        frio.diag_etw_ms,
        frio.diag_servicos_ms,
        com_gpu_em
    );
    frio.pausar_rede();
    sampler.pausar_rede();
}

/// Desempenho: informacao estatica do sistema e primeira amostra.
fn medir_desempenho() {
    let cpu = cpu_ms();
    let inicio = Instant::now();
    let _info = info_sistema::ler();
    println!("INFO_SISTEMA ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
    let mut sampler = DesempenhoSampler::new();
    let cpu = cpu_ms();
    let inicio = Instant::now();
    let leitura = sampler.amostrar();
    println!(
        "DESEMPENHO primeira_ms={} cpu_ms={:.1} cpu={:.0}% gpu={:.0}% discos={} redes={}",
        ms(inicio),
        cpu_ms() - cpu,
        leitura.cpu_percentual,
        leitura.gpu_percentual,
        leitura.discos.len(),
        leitura.redes.len()
    );
}

/// Listas das outras abas e leitura completa de sensores.
fn medir_listas() {
    let mut cpu = cpu_ms();
    let inicio = Instant::now();
    let _ = servicos::ler_servicos();
    println!("SERVICOS ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
    cpu = cpu_ms();
    let inicio = Instant::now();
    let _ = inicializacao::ler_inicializacao();
    println!("INICIALIZACAO ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
    cpu = cpu_ms();
    let inicio = Instant::now();
    let _ = sessoes::ler_sessoes_para_ui(false);
    println!("SESSOES ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
    cpu = cpu_ms();
    let inicio = Instant::now();
    let _ = historico_sampler::ler(None);
    println!("HISTORICO ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
    let mut sensores = SensorSampler::new();
    cpu = cpu_ms();
    let inicio = Instant::now();
    let _ = sensores.ler(gt_core::politica::ModoSensores::Completo(
        gt_core::politica::GruposSensores {
            placa: true,
            video: true,
            discos: true,
            ventoinhas: true,
        },
    ));
    println!("SENSORES_COMPLETOS ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
    cpu = cpu_ms();
    let inicio = Instant::now();
    let _ = sensores.ler(gt_core::politica::ModoSensores::Restrito);
    println!("SENSORES_CPU_GPU ms={} cpu_ms={:.1}", ms(inicio), cpu_ms() - cpu);
}
