//! Sonda de processos: amostras, detalhes do atual e assinatura.

/// Roda a sonda de processos e imprime as leituras.
pub fn sondar() {
    use gt_platform::processo_sampler::{OpcoesAmostra, ProcessoSampler};

    println!("===== PROCESSOS =====");
    let mut sampler = ProcessoSampler::new();
    let opcoes = OpcoesAmostra {
        completa: true,
        incluir_gpu: true,
        incluir_pdh: true,
        ..Default::default()
    };
    let (itens, totais) = sampler.amostrar(opcoes);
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
    let (itens2, _totais2) = sampler.amostrar(opcoes);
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
