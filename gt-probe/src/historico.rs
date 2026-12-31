//! Sonda do historico de aplicativos (SRUM).

use gt_core::formatacao;
use gt_core::historico_aplicativos::TipoAplicativoHistorico;
use gt_core::idioma::Idioma;
use gt_core::tempo;
use gt_platform::historico_sampler;
use gt_platform::srum;

/// Roda a sonda do historico e imprime os dez maiores por CPU.
pub fn sondar() {
    println!(
        "tamanhosNativosCorretos={} ciclosPorSegundo={:.0}",
        srum::tamanhos_corretos(),
        historico_sampler::ciclos_por_segundo()
    );
    let inicio = std::time::Instant::now();
    match historico_sampler::ler(None) {
        Ok(leitura) => {
            let data = tempo::unix_para_data_utc(leitura.desde_unix);
            println!(
                "escopoTodosUsuarios={} desdeUtc={:04}-{:02}-{:02} itens={} tempoMs={}",
                leitura.inclui_contas_sistema,
                data.ano,
                data.mes,
                data.dia,
                leitura.itens.len(),
                inicio.elapsed().as_millis()
            );
            let mut itens = leitura.itens.clone();
            itens.sort_by(|a, b| b.cpu_segundos.total_cmp(&a.cpu_segundos));
            for item in itens.iter().take(10) {
                let tipo = match item.tipo {
                    TipoAplicativoHistorico::Programa => "Programa",
                    TipoAplicativoHistorico::Servico => "Servico",
                    TipoAplicativoHistorico::Pacote => "Pacote",
                };
                println!(
                    "  {} | cpu={} ({:.0}s) | rede={} | notif={} | tipo={} | caminho={}",
                    item.nome_exibicao,
                    formatacao::tempo_cpu(item.cpu_segundos),
                    item.cpu_segundos,
                    formatacao::uso_mb(item.bytes_rede(), Idioma::Portugues),
                    formatacao::uso_mb(item.bytes_notificacoes, Idioma::Portugues),
                    tipo,
                    item.caminho_imagem
                );
            }
            println!("historico ok");
        }
        Err(erro) => {
            println!("HISTORICO_ERRO {erro} tempoMs={}", inicio.elapsed().as_millis());
            std::process::exit(1);
        }
    }
}
