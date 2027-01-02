//! Construcao e controle de prazos do estado das paginas.

use std::collections::VecDeque;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use gt_core::processo::{ProcessoLeitura, TotaisSistema};
use gt_platform::atualizador;
use gt_platform::desempenho_sampler::DesempenhoSampler;
use gt_platform::processo_sampler::{OpcoesAmostra, ProcessoSampler};
use gt_platform::sampler_sensores::SensorSampler;
use gt_platform::{
    historico_sampler, info_sistema, inicializacao, pawnio_instalador, processo_detalhes, sessoes,
    servicos,
};

use crate::estado_paginas::{
    BotoesAcoes, EstadoPaginas, EtapaProc, PedidoAtualizacao, PedidoProcessos,
    PedidoSensores, RespostaAtualizacao, RespostaProcessos, StatusAtualizacao,
};
use crate::ordenacao::OrdenacaoPagina;
use crate::trabalhadores::Trabalhador;

impl EstadoPaginas {
    /// Sobe os trabalhadores e prepara os campos de controle.
    /// O retrato decide se o driver HAWK é garantido em disco na subida.
    pub fn novo(
        modulos: gt_core::modulos::ModulosEfetivos,
    ) -> Self {
        let proc_worker = Trabalhador::novo(
            || ProcessoSampler::new(),
            |sampler, pedido: PedidoProcessos| match pedido {
                PedidoProcessos::Amostrar {
                    nome_completo,
                    incluir_gpu,
                    incluir_pdh,
                    completa,
                } => {
                    let opcoes = OpcoesAmostra {
                        nome_completo,
                        incluir_gpu,
                        incluir_pdh,
                        completa,
                    };
                    let (processos, totais) = sampler.amostrar(opcoes);
                    RespostaProcessos::Amostra(processos, totais)
                }
                PedidoProcessos::PausarRede => {
                    sampler.pausar_rede();
                    RespostaProcessos::Pausado
                }
                PedidoProcessos::Encerrar(aviso) => {
                    sampler.pausar_rede();
                    let _ = aviso.send(());
                    RespostaProcessos::Encerrado
                }
            },
        );
        let des_worker = Trabalhador::novo(
            || (DesempenhoSampler::new(), info_sistema::ler()),
            |estado, _: ()| {
                let (sampler, info) = estado;
                (sampler.amostrar(), info.clone())
            },
        );
        let usa_hawk = modulos.ligado(gt_core::modulos::ModuloId::SensoresPlacaMae)
            || modulos.ligado(gt_core::modulos::ModuloId::SensoresVentoinhas);
        let sen_worker = Trabalhador::novo(
            move || {
                if usa_hawk {
                    if let Err(erro) = gt_platform::hawk_instalador::garantir_driver(
                        crate::hawk_embutido::HAWK_SYS,
                    ) {
                        gt_platform::diagnostico::registrar("HAWK", &erro.to_string());
                    }
                }
                SensorSampler::new()
            },
            |sampler, pedido: PedidoSensores| match pedido {
                PedidoSensores::Ler(modo) => sampler.ler(modo),
                PedidoSensores::Recarregar(modo) => {
                    sampler.recarregar();
                    sampler.ler(modo)
                }
            },
        );
        let hist_worker = Trabalhador::novo(
            || (),
            |_, _: ()| historico_sampler::ler(None),
        );
        let ini_worker = Trabalhador::novo(|| (), |_, _: ()| inicializacao::ler_inicializacao());
        let srv_worker = Trabalhador::novo(|| (), |_, _: ()| servicos::ler_servicos());
        let srv_controle_worker = Trabalhador::novo(
            || (),
            |_, (nome, acao): (String, String)| servicos::controlar_servico(&nome, &acao),
        );
        let ses_worker = Trabalhador::novo(
            || (),
            |_, completo: bool| sessoes::ler_sessoes_para_ui(completo),
        );
        let det_worker = Trabalhador::novo(
            || (),
            |_, (pid, inicio, amostra): (u32, i64, Vec<ProcessoLeitura>)| {
                processo_detalhes::ler(pid, inicio, &amostra)
            },
        );
        let pawn_worker = Trabalhador::novo(|| (), |_, _: ()| {
            pawnio_instalador::instalar(crate::pawnio_embutido::PAWNIO_SETUP)
        });
        let atual_worker = Trabalhador::novo(|| (), |_, pedido: PedidoAtualizacao| match pedido {
            PedidoAtualizacao::Verificar(versao) => {
                let (instalado, instalacao) = atualizador::esta_instalado();
                let resultado = atualizador::verificar(&versao).map(|r| (r, instalado, instalacao));
                RespostaAtualizacao::Verificado(resultado)
            }
            PedidoAtualizacao::Baixar { info, progresso } => {
                let avisar = move |p: u32| {
                    progresso.store(p, Ordering::Relaxed);
                };
                RespostaAtualizacao::Baixado(atualizador::baixar_instalador(&info, None, Some(&avisar)))
            }
        });
        let notas_worker = Trabalhador::novo(|| (), |_, _: ()| atualizador::listar_notas());
        let icones_proc = crate::icones_processos::IconesProcessos::novo();
        let agora = Instant::now();
        Self {
            proc_worker,
            proc_pendente: false,
            rede_pausada: false,
            proc_ultima: Vec::new(),
            proc_totais: TotaisSistema::default(),
            proc_proxima: agora,
            proc_etapa: EtapaProc::NaoIniciada,
            icones_proc,
            des_worker,
            des_pendente: false,
            des_ultima: None,
            des_info: None,
            des_proxima: agora,
            hist_cpu: VecDeque::new(),
            hist_memoria: VecDeque::new(),
            hist_disco: VecDeque::new(),
            hist_rede: VecDeque::new(),
            hist_gpu: VecDeque::new(),
            hist_frequencia_cpu: VecDeque::new(),
            hist_clock_gpu: VecDeque::new(),
            origem_graficos: agora,
            cartao: 0,
            sen_worker,
            sen_pendente: false,
            sen_ultima: None,
            sen_completa: false,
            sen_restrita: false,
            sen_recarregar: false,
            sen_proxima: agora,
            hist_worker,
            hist_pendente: false,
            hist_ultima: None,
            hist_erro: None,
            hist_proxima: agora,
            hist_carregado: false,
            historico_selecionado: None,
            dica_bandeja_atual: String::new(),
            alerta: crate::alerta_temperatura::AlertaTemperatura::default(),
            ordenacao_historico: OrdenacaoPagina::padrao("cpu", true),
            ini_worker,
            ini_pendente: false,
            ini_recarregar: false,
            ini_ultima: Vec::new(),
            ini_carregada: false,
            inicializacao_selecionada: None,
            ordenacao_inicializacao: OrdenacaoPagina::padrao("nome", false),
            srv_worker,
            srv_pendente: false,
            srv_recarregar: false,
            srv_ultima: Vec::new(),
            srv_carregada: false,
            srv_proxima: agora,
            srv_controle_worker,
            srv_controle_pendente: None,
            servico_selecionado: None,
            ordenacao_servicos: OrdenacaoPagina::padrao("nome", false),
            ses_worker,
            ses_pendente: false,
            ses_recarregar: false,
            ses_ultima: Vec::new(),
            ses_carregada: false,
            ses_proxima: agora,
            usuario_selecionado: None,
            ordenacao_usuarios: OrdenacaoPagina::padrao("", false),
            det_worker,
            det_pendente: false,
            det_ultimo: None,
            det_identidade: None,
            selecionado: None,
            ordenacao_processos: OrdenacaoPagina::padrao("memoria", true),
            ordenacao_detalhes: OrdenacaoPagina::padrao("nome", false),
            atual_worker,
            atual_pendente: false,
            atual_info: None,
            atual_instalado: false,
            atual_instalacao: None,
            atual_baixando: false,
            atual_progresso: None,
            atualizacao_status: StatusAtualizacao::Inicial,
            notas_worker,
            notas_pendente: false,
            pawn_worker,
            pawn_pendente: false,
            pawn_perguntado: false,
            dialogo_pendente: None,
            menu_acoes: Vec::new(),
            afinidade: None,
            mostrar_gpu_memoria: false,
            mostrar_gpu_motor: false,
            botoes_acoes: BotoesAcoes::default(),
            caminho_inicio_cache: None,
            ultima_pagina: usize::MAX,
            pode_coletar: false,
            precarga_liberada: false,
            precarga_passo: 0,
            precarga_proxima: agora,
            precarga_inicio: agora,
        }
    }

    /// Reinicia os prazos das proximas coletas.
    pub fn reiniciar_prazos(&mut self, agora: Instant) {
        self.proc_proxima = agora;
        self.des_proxima = agora;
        self.sen_proxima = agora;
        self.srv_proxima = agora;
        self.ses_proxima = agora;
    }

    /// Pede ao trabalhador de processos que encerre a rede e aguarda um pouco.
    pub fn encerrar(&mut self) {
        if self.proc_worker.iniciado() {
            let (aviso, espera) = mpsc::channel();
            if self.proc_worker.pedir(PedidoProcessos::Encerrar(aviso)) {
                // Prazo curto: fechar nao pode esperar a parada da sessao ETW,
                // que pode demorar se o trabalhador estiver no meio de uma
                // amostra. A sessao esquecida e limpa na proxima abertura.
                let _ = espera.recv_timeout(Duration::from_millis(400));
            }
        }
        self.rede_pausada = true;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Trocar de pagina reinicia os prazos, mas preserva a janela de 60 s do historico.
    #[test]
    fn troca_de_pagina_preserva_prazo_do_historico() {
        let mut paginas =
            EstadoPaginas::novo(gt_core::modulos::ModulosEfetivos::padrao());
        let base = Instant::now();
        let futuro = base + Duration::from_secs(60);
        paginas.hist_proxima = futuro;
        paginas.reiniciar_prazos(base + Duration::from_secs(5));
        assert_eq!(paginas.hist_proxima, futuro);
        assert_eq!(paginas.proc_proxima, base + Duration::from_secs(5));
    }
}
