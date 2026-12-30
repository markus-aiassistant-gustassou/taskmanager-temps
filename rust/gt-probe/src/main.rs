//! Sonda de diagnostico de sensores, sem abrir a interface.

use std::path::Path;

use gt_platform::hawk::Hawk;
use gt_platform::placa_hawk::SensorPlacaHawk;
use gt_platform::sensores_cpu::SensorCpu;
use gt_platform::sensores_placa::SensorPlaca;

/// Ponto de entrada da sonda: sensores por padrao, processos com o argumento.
fn main() {
    if std::env::args().any(|arg| arg == "processos") {
        sondar_processos();
        return;
    }
    println!("===== CPU INTEL =====");
    match SensorCpu::abrir() {
        Ok(mut sensor) => {
            for vez in 0..2 {
                let leitura = sensor.ler();
                println!(
                    "vez={vez} tjmax={} pacote={:?} nucleos={:?} freq={:?} potencia={:?} tensao={:?}",
                    leitura.tj_max,
                    leitura.pacote,
                    leitura.nucleos,
                    leitura.frequencia_ghz,
                    leitura.potencia_pacote_w,
                    leitura.tensao_v
                );
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
        Err(erro) => println!("erro cpu: {erro}"),
    }

    println!("===== PLACA MAE IT87 =====");
    match SensorPlaca::abrir() {
        Ok(sensor) => {
            let leitura = sensor.ler();
            println!(
                "chip={} endereco=0x{:03X} temperaturas={:?} ventoinhas={:?}",
                leitura.chip, leitura.endereco, leitura.temperaturas, leitura.ventoinhas_rpm
            );
            let crus: Vec<String> = (0x00..=0x2Eu8)
                .map(|r| {
                    format!(
                        "{:02X}={:02X}",
                        r,
                        sensor.ler_registrador_cru(r).unwrap_or(0xEE)
                    )
                })
                .collect();
            println!("registradores base: {}", crus.join(" "));
            let indice: Vec<String> = (0x00..=0x2Eu8)
                .map(|r| {
                    format!(
                        "{:02X}={:02X}",
                        r,
                        sensor.ler_registrador_indice(r).unwrap_or(0xEE)
                    )
                })
                .collect();
            println!("registradores indice: {}", indice.join(" "));
            println!(
                "portas 2E={:?} 2F={:?} A40={:?} A45={:?} A46={:?}",
                sensor.ler_porta_cru(0x2E),
                sensor.ler_porta_cru(0x2F),
                sensor.ler_porta_cru(0xA40),
                sensor.ler_porta_cru(0xA45),
                sensor.ler_porta_cru(0xA46)
            );
            for porta in [0x2Eu16, 0xA40, 0xA45, 0xA46] {
                println!(
                    "pio_inb {:03X} = {:?}",
                    porta,
                    sensor.chamar_cru("ioctl_pio_inb", &[porta as i64], 1)
                );
            }
            println!(
                "find_bars = {:?}",
                sensor.chamar_cru("ioctl_find_bars", &[], 4)
            );
            println!("modo_config temps+fan = {:?}", sensor.ler_modo_config());
        }
        Err(erro) => println!("erro placa: {erro}"),
    }

    println!("===== PLACA MAE IT87 VIA HAWK =====");
    let caminho_sys = std::env::var("GT_HAWK_SYS")
        .unwrap_or_else(|_| r"C:\ProgramData\BlackSharp\HAWK\HAWK.sys".to_string());
    println!("sys={caminho_sys}");
    match SensorPlacaHawk::abrir(Path::new(&caminho_sys)) {
        Ok(sensor) => {
            println!("inicializacao={:?}", sensor.inicializacao());
            println!("versao={:?}", sensor.hawk().versao());
            let _guarda = Hawk::travar_isa_bus();
            println!("mutex_isa={}", _guarda.is_ok());
            let nosso = sensor.handle_chip();
            println!(
                "handle nosso={} reg29={:?} reg0C={:?}",
                nosso,
                sensor.hawk().ler_registrador_chip(nosso, 0x29),
                sensor.hawk().ler_registrador_chip(nosso, 0x0C)
            );
            for vez in 0..2 {
                let leitura = sensor.ler();
                println!(
                    "vez={vez} chip={} endereco=0x{:03X} temperaturas={:?} ventoinhas={:?}",
                    leitura.chip, leitura.endereco, leitura.temperaturas, leitura.ventoinhas_rpm
                );
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
            let crus: Vec<String> = (0x00..=0x2Eu8)
                .map(|r| {
                    format!(
                        "{:02X}={:02X}",
                        r,
                        sensor.ler_registrador_cru(r).unwrap_or(0xEE)
                    )
                })
                .collect();
            println!("registradores hawk: {}", crus.join(" "));
            for porta in [0x2Eu16, 0x2F, 0xA40, 0xA45, 0xA46] {
                println!("porta {:03X} = {:?}", porta, sensor.hawk().ler_porta(porta));
            }
            // Diagnostico por ultimo: detectar invalida o handle registrado acima.
            println!("detectar={:?}", sensor.hawk().detectar_chips());
            let ident = sensor.hawk().identificar_chips();
            println!("identificar={ident:?}");
            if let Ok(chips) = &ident {
                if let Some(c) = chips.first() {
                    println!(
                        "handle ident={} reg29={:?} reg2A={:?} reg0C={:?}",
                        c.handle,
                        sensor.hawk().ler_registrador_chip(c.handle, 0x29),
                        sensor.hawk().ler_registrador_chip(c.handle, 0x2A),
                        sensor.hawk().ler_registrador_chip(c.handle, 0x0C)
                    );
                }
            }
        }
        Err(erro) => println!("erro hawk placa: {erro}"),
    }
}

/// Sonda de processos: duas amostras, detalhes do atual e assinatura do sistema.
fn sondar_processos() {
    use gt_platform::processo_sampler::ProcessoSampler;

    println!("===== PROCESSOS =====");
    let mut sampler = ProcessoSampler::new();
    let (itens, totais) = sampler.amostrar(false);
    println!(
        "itens={} processos={} threads={} identificadores={} cpuTotal={:.1}% discoTotal={:.1}% redeTotal={:.0} gpu={:.1}% gpuMemoria={} redeDisponivel={}",
        itens.len(),
        totais.processos,
        totais.threads,
        totais.identificadores,
        totais.cpu_percentual,
        totais.disco_percentual,
        totais.rede_bytes_por_segundo,
        totais.gpu_percentual,
        totais.gpu_memoria_bytes,
        sampler.rede_disponivel()
    );
    println!(
        "memoriaTotalMB={:.0} memoriaEmUsoMB={:.0}",
        totais.memoria_total_bytes as f64 / 1048576.0,
        totais.memoria_em_uso_bytes as f64 / 1048576.0
    );
    println!(
        "diagMs etw={} servicos={} gpu={} retrato={} janelas={} getProc={} loop={} totais={}",
        sampler.diag_etw_ms,
        sampler.diag_servicos_ms,
        sampler.diag_gpu_ms,
        sampler.diag_retrato_ms,
        sampler.diag_janelas_ms,
        sampler.diag_get_processes_ms,
        sampler.diag_loop_ms,
        sampler.diag_totais_ms
    );
    let mut por_memoria: Vec<&gt_core::processo::ProcessoLeitura> = itens.iter().collect();
    por_memoria.sort_by(|a, b| b.memoria_bytes.cmp(&a.memoria_bytes));
    for item in por_memoria.iter().take(5) {
        println!(
            "TOPO pid={} nome={} grupo={} usuario={} cpu={:.2}% memMB={:.1} disco={:.0} rede={:.0} gpuMem={} motor={:.1} caminho={}",
            item.pid,
            item.nome_amigavel,
            item.grupo,
            item.usuario,
            item.cpu_percentual,
            item.memoria_bytes as f64 / 1048576.0,
            item.disco_bytes_por_segundo,
            item.rede_bytes_por_segundo,
            item.gpu_memoria_bytes,
            item.gpu_motor_percentual,
            item.caminho
        );
    }
    let com_caminho = itens.iter().filter(|i| !i.caminho.is_empty()).count();
    let com_descricao = itens.iter().filter(|i| !i.descricao.is_empty()).count();
    let com_editor = itens.iter().filter(|i| !i.editor.is_empty()).count();
    let sem_resposta = itens.iter().filter(|i| i.status == "Não respondendo").count();
    let com_rede = itens.iter().filter(|i| i.rede_bytes_por_segundo > 0.0).count();
    let com_gpu = itens.iter().filter(|i| i.gpu_memoria_bytes > 0).count();
    println!(
        "cobertura caminho={com_caminho} descricao={com_descricao} editor={com_editor} semResposta={sem_resposta} comRede={com_rede} comGpu={com_gpu}"
    );
    if let Some(svchost) = itens.iter().find(|i| i.pid != 4 && i.nome_executavel.eq_ignore_ascii_case("svchost.exe")) {
        println!("svchost pid={} grupo={}", svchost.pid, svchost.grupo);
    }

    std::thread::sleep(std::time::Duration::from_millis(1100));
    let (itens2, _totais2) = sampler.amostrar(false);
    let mut por_rede: Vec<&gt_core::processo::ProcessoLeitura> =
        itens2.iter().filter(|i| i.rede_bytes_por_segundo > 0.0).collect();
    por_rede.sort_by(|a, b| b.rede_bytes_por_segundo.total_cmp(&a.rede_bytes_por_segundo));
    println!("cobertura2 comRede={}", por_rede.len());
    for item in por_rede.iter().take(5) {
        println!(
            "REDE_TOPO pid={} nome={} bps={:.0}",
            item.pid, item.nome_amigavel, item.rede_bytes_por_segundo
        );
    }
    let pid_atual = std::process::id();
    if let Some(atual) = itens2.iter().find(|i| i.pid == pid_atual) {
        println!(
            "ATUAL pid={} nomeExe={} amigavel={} grupo={} usuario={} sessao={} arquitetura={} prioridade={} eficiencia={} threads={} handles={} cpu={:.2}% disco={:.0} rede={:.0} inicioTicks={} janela={:?}",
            atual.pid,
            atual.nome_executavel,
            atual.nome_amigavel,
            atual.grupo,
            atual.usuario,
            atual.sessao_id,
            atual.arquitetura,
            atual.prioridade,
            atual.modo_eficiencia,
            atual.threads,
            atual.identificadores,
            atual.cpu_percentual,
            atual.disco_bytes_por_segundo,
            atual.rede_bytes_por_segundo,
            atual.inicio_ticks,
            atual.janela_principal
        );
        match gt_platform::processo_detalhes::ler(atual.pid, atual.inicio_ticks, &itens2) {
            Some(detalhes) => println!(
                "DETALHE nome={} caminho={} editor={} assinatura={} publicador={} paiPid={} paiNome={} filhos={} servicos={} linhaChars={}",
                detalhes.nome,
                detalhes.caminho,
                detalhes.editor,
                detalhes.assinatura_estado,
                detalhes.publicador,
                detalhes.pai_pid,
                detalhes.pai_nome,
                detalhes.filhos.len(),
                detalhes.servicos.len(),
                detalhes.linha_comando.len()
            ),
            None => println!("DETALHE indisponivel"),
        }
    } else {
        println!("ATUAL ausente na segunda amostra");
    }

    let (estado, publicador) = gt_platform::assinatura::verificar_assinatura(r"C:\Windows\System32\kernel32.dll");
    println!("ASSINATURA kernel32 estado={estado} publicador={publicador}");
    println!(
        "ASSINATURA_DIAG {}",
        gt_platform::certificado::diagnostico(r"C:\Windows\System32\kernel32.dll")
    );
    let por_pid = gt_platform::servicos_scm::obter_servicos_por_pid();
    println!("servicosPorPid={}", por_pid.len());
    if let Some(retrato) = gt_platform::retrato::tentar_ler() {
        if let Some(reg) = retrato.get(&pid_atual) {
            println!(
                "RETRATO_ATUAL threads={} identificadores={} sessao={} memoria={} privada={} prioridadeBase={} pai={}",
                reg.threads,
                reg.identificadores,
                reg.sessao_id,
                reg.memoria_bytes,
                reg.memoria_privada_bytes,
                reg.prioridade_base,
                reg.processo_pai
            );
        }
    }
    let contagem = gt_platform::snapshot::contar_threads();
    println!(
        "THREADS_SNAPSHOT atual={} total={}",
        contagem.get(&pid_atual).copied().unwrap_or(0),
        contagem.values().sum::<u32>()
    );
    if let Some(buffer) = gt_platform::retrato::tentar_ler_buffer() {
        let valores = gt_platform::retrato::primeiros_u32_deslocamento(&buffer, pid_atual, 80, 80);
        let texto: Vec<String> = valores
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{}:{}", i * 4, v))
            .collect();
        println!("RETRATO_U32_OFF80 pid={pid_atual} {}", texto.join(" "));
    }
    println!("processos ok");
}
