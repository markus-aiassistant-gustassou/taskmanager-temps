//! Sonda da pagina Desempenho: informacoes do sistema e tres amostras.

use gt_core::desempenho::composicao_memoria;
use gt_core::formatacao::cache_kb;
use gt_core::idioma::Idioma;
use gt_platform::desempenho_sampler::DesempenhoSampler;
use gt_platform::info_sistema;

/// Formata um numero com uma casa decimal e virgula, como na tela.
fn dec(valor: f64) -> String {
    format!("{valor:.1}").replace('.', ",")
}

/// Roda a sonda de desempenho e imprime as leituras.
pub fn sondar() {
    println!("===== INFO SISTEMA =====");
    let info = info_sistema::ler();
    println!(
        "CPU={} | Nucleos={} | Logicos={} | Base={:.3} GHz | L1={} L2={} L3={}",
        info.nome_cpu,
        info.nucleos_fisicos,
        info.processadores_logicos,
        info.velocidade_base_ghz,
        cache_kb(info.cache_l1_kb, Idioma::Portugues),
        cache_kb(info.cache_l2_kb, Idioma::Portugues),
        cache_kb(info.cache_l3_kb, Idioma::Portugues)
    );
    println!(
        "GPU={} | Placa={} | RAM slots={}/{} {:.0} MT/s {} | Virtualizacao={} | Driver={}",
        info.nome_gpu,
        info.placa_mae,
        info.memoria_slots_usados,
        info.memoria_slots_totais,
        info.memoria_velocidade_mts,
        info.memoria_formato,
        info.virtualizacao,
        info.gpu_driver_versao
    );
    println!(
        "Windows={} | MemoriaTotalMB={} | DisponivelMB={} | ConfirmadaMB={} | CacheMB={} | PagMB={} | NaoPagMB={}",
        info.windows_versao,
        dec(info.memoria_total_bytes as f64 / 1_048_576.0),
        dec(info.memoria_disponivel_bytes as f64 / 1_048_576.0),
        dec(info.memoria_confirmada_bytes as f64 / 1_048_576.0),
        dec(info.memoria_em_cache_bytes as f64 / 1_048_576.0),
        dec(info.memoria_reservada_paginavel as f64 / 1_048_576.0),
        dec(info.memoria_reservada_nao_paginavel as f64 / 1_048_576.0)
    );

    println!("===== DESEMPENHO =====");
    let mut sampler = DesempenhoSampler::new();
    for _ in 0..3 {
        let d = sampler.amostrar();
        println!(
            "CPU={}% Vel={} GHz | RAM={}% ({}/{} MB) Conf={} Cache={} Pag={} NaoPag={}",
            dec(d.cpu_percentual),
            format!("{:.2}", d.cpu_velocidade_ghz).replace('.', ","),
            dec(d.memoria_percentual),
            dec(d.memoria_em_uso_bytes as f64 / 1_048_576.0),
            dec(d.memoria_total_bytes as f64 / 1_048_576.0),
            dec(d.memoria_confirmada_bytes.unwrap_or(0) as f64 / 1_048_576.0),
            dec(d.memoria_em_cache_bytes as f64 / 1_048_576.0),
            dec(d.memoria_reservada_paginavel as f64 / 1_048_576.0),
            dec(d.memoria_reservada_nao_paginavel as f64 / 1_048_576.0)
        );
        println!(
            "  CPU_LOGICOS n={} valores={:?}",
            d.cpu_por_logico.len(),
            d.cpu_por_logico
                .iter()
                .map(|valor| dec(*valor))
                .collect::<Vec<_>>()
        );
        if let (Some(modificada), Some(livre)) =
            (d.memoria_modificada_bytes, d.memoria_livre_bytes)
        {
            match composicao_memoria(
                d.memoria_total_bytes,
                d.memoria_disponivel_bytes,
                modificada,
                livre,
            ) {
                Some(c) => println!(
                    "  MEMORIA_COMPOSICAO ativa={} MB modificada={} MB espera={} MB livre={} MB",
                    dec(c.em_uso_bytes as f64 / 1_048_576.0),
                    dec(c.modificada_bytes as f64 / 1_048_576.0),
                    dec(c.em_espera_bytes as f64 / 1_048_576.0),
                    dec(c.livre_bytes as f64 / 1_048_576.0),
                ),
                None => println!("  MEMORIA_COMPOSICAO invalida"),
            }
        } else {
            println!(
                "  MEMORIA_COMPOSICAO indisponivel modificada={:?} livre={:?}",
                d.memoria_modificada_bytes, d.memoria_livre_bytes
            );
        }
        println!(
            "GPU={}% motores=[{}] Ded={} MB Comp={} MB Temp={} ({}) nome={}",
            dec(d.gpu_percentual),
            d.gpu_motores
                .iter()
                .map(|motor| format!("{}={}%", motor.nome, dec(motor.percentual)))
                .collect::<Vec<_>>()
                .join(", "),
            dec(d.gpu_dedicada_bytes as f64 / 1_048_576.0),
            dec(d.gpu_compartilhada_bytes as f64 / 1_048_576.0),
            format!("{:.0}", d.gpu_temperatura).replace('.', ","),
            d.gpu_tem_temperatura,
            d.gpu_nome
        );
        for disco in &d.discos {
            println!(
                "  DISCO {} | {} | {} | {} | cap={} GB | ativ={}% | L={} KB/s E={} KB/s | resp={} ms | temp={} ({}) | sistema={}",
                disco.indice,
                disco.modelo,
                disco.letra,
                disco.tipo,
                format!("{:.0}", disco.capacidade_bytes as f64 / 1_073_741_824.0).replace('.', ","),
                dec(disco.atividade_percentual),
                format!("{:.0}", disco.leitura_bytes_por_segundo / 1024.0).replace('.', ","),
                format!("{:.0}", disco.escrita_bytes_por_segundo / 1024.0).replace('.', ","),
                format!("{:.2}", disco.tempo_resposta_ms).replace('.', ","),
                format!("{:.0}", disco.temperatura_c).replace('.', ","),
                disco.tem_temperatura,
                disco.disco_do_sistema
            );
        }
        for rede in &d.redes {
            println!(
                "  REDE {} | env={} Mbps | rec={} Mbps",
                rede.nome,
                format!("{:.2}", rede.envio_bytes_por_segundo * 8.0 / 1_000_000.0).replace('.', ","),
                format!("{:.2}", rede.recebimento_bytes_por_segundo * 8.0 / 1_000_000.0).replace('.', ",")
            );
        }
        println!(
            "TOTAIS processos={} threads={} handles={} discoTotal={}% redeTotal={} B/s",
            d.processos,
            d.threads,
            d.identificadores,
            dec(d.disco_total_percentual),
            format!("{:.0}", d.rede_total_bytes_por_segundo.max(0.0)).replace('.', ",")
        );
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    println!("desempenho ok");
}
