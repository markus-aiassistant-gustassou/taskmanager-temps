//! Amostragem completa de processos e totais do sistema.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use gt_core::calculos::{nome_do_grupo, percentual_cpu, taxa_bytes_por_segundo};
use gt_core::processo::{ProcessoLeitura, TotaisSistema};

use crate::processo_nativo;
use crate::processo_recursos;
use crate::processo_sampler::{
    etapas_ligadas, ms_desde, registrar_etapa, Estado, OpcoesAmostra, ProcessoSampler,
};
use crate::processo_sampler_info::{classe_prioridade_texto, prioridade_texto_base};
use crate::rede_etw::RedePorProcessoEtw;
use crate::retrato::{self, RegistroRetrato};
use crate::servicos_scm;
use crate::snapshot::{self, ProcessoSnapshot};

/// Preenche janela, titulo e estado de travada a partir do mapa de janelas.
fn aplicar_janelas(
    janelas: &HashMap<u32, usize>,
    pid: u32,
    janela: &mut usize,
    titulo_janela: &mut String,
    status: &mut String,
) {
    if let Some(encontrada) = janelas.get(&pid) {
        *janela = *encontrada;
        *titulo_janela = snapshot::texto_janela(*encontrada);
        if snapshot::janela_travada(*encontrada) {
            *status = "Não respondendo".to_string();
        }
    }
}

impl ProcessoSampler {
    /// Leitura dos processos e dos totais do sistema.
    pub fn amostrar(
        &mut self,
        opcoes: OpcoesAmostra,
    ) -> (Vec<ProcessoLeitura>, TotaisSistema) {
        let agora = Instant::now();
        let segundos_global = match self.ultima_amostra {
            Some(ultima) => ultima.elapsed().as_secs_f64().max(0.05),
            None => 1.0,
        };
        self.ultima_amostra = Some(agora);

        if opcoes.completa && !self.etw_tentado {
            self.etw_tentado = true;
            self.etw = Some(RedePorProcessoEtw::new());
        }
        registrar_etapa(format_args!("[etapa] etw pronto disponivel={}", self.rede_disponivel()));
        let t_etapa = Instant::now();
        let rede_por_pid: HashMap<u32, f64> = match &mut self.etw {
            Some(etw) => etw.ler_bytes_por_segundo(segundos_global),
            None => HashMap::new(),
        };
        self.diag_etw_ms = ms_desde(t_etapa);

        let t_etapa = Instant::now();
        let precisa_servicos = self
            .ultima_leitura_servicos
            .is_none_or(|quando| quando.elapsed() > Duration::from_secs(30));
        if precisa_servicos {
            self.ultima_leitura_servicos = Some(agora);
            self.servicos = servicos_scm::obter_servicos_por_pid();
        }
        self.diag_servicos_ms = ms_desde(t_etapa);
        registrar_etapa(format_args!("[etapa] servicos={}", self.servicos.len()));

        let usar_pdh = opcoes.incluir_pdh || opcoes.incluir_gpu;
        if usar_pdh {
            self.pdh.registrar("Processor", "% Processor Time");
            self.pdh.registrar("PhysicalDisk", "% Disk Time");
            self.pdh.registrar("Network Interface", "Bytes Total/sec");
            if opcoes.incluir_gpu {
                self.pdh.registrar("GPU Process Memory", "Local Usage");
                self.pdh.registrar("GPU Engine", "Utilization Percentage");
            }
            self.pdh.coletar();
        }
        let t_etapa = Instant::now();
        let gpu = if opcoes.incluir_gpu {
            self.ler_gpu_por_pid()
        } else {
            HashMap::new()
        };
        self.diag_gpu_ms = ms_desde(t_etapa);
        registrar_etapa(format_args!("[etapa] gpu pids={}", gpu.len()));

        let t_etapa = Instant::now();
        let retrato = retrato::tentar_ler();
        self.diag_retrato_ms = ms_desde(t_etapa);
        registrar_etapa(format_args!("[etapa] retrato={}", retrato.as_ref().map(|m| m.len()).unwrap_or(0)));
        let t_etapa = Instant::now();
        let janelas = snapshot::mapear_janelas();
        self.diag_janelas_ms = ms_desde(t_etapa);
        registrar_etapa(format_args!("[etapa] janelas={}", janelas.len()));

        let t_etapa = Instant::now();
        let mut processos = snapshot::listar_processos();
        self.diag_get_processes_ms = ms_desde(t_etapa);
        registrar_etapa(format_args!("[etapa] snapshot={}", processos.len()));

        if !processos.iter().any(|p| p.pid == 0) {
            processos.insert(
                0,
                ProcessoSnapshot {
                    pid: 0,
                    pid_pai: 0,
                    nome_exe: "System Idle Process".to_string(),
                },
            );
        }
        let contagem_threads: HashMap<u32, u32> = if retrato.is_none() {
            snapshot::contar_threads()
        } else {
            HashMap::new()
        };
        let t_etapa = Instant::now();

        let processadores = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1)
            .max(1);
        let mut itens: Vec<ProcessoLeitura> = Vec::with_capacity(processos.len());
        let mut vistos: HashSet<u32> = HashSet::new();

        for registro_snap in &processos {
            let pid = registro_snap.pid;
            vistos.insert(pid);
            if etapas_ligadas() && pid % 50 == 0 {
                registrar_etapa(format_args!("[etapa] laco pid={pid}"));
            }

            let mut inicio_ticks: i64 = 0;
            let mut ticks: i64 = 0;
            let leitura: u64;
            let escrita: u64;
            let mut memoria: i64 = 0;
            let mut memoria_privada: i64 = 0;
            let mut threads: u32 = 0;
            let mut identificadores: u32 = 0;
            let mut sessao: u32 = 0;
            let mut janela: usize = 0;
            let mut titulo_janela = String::new();
            let mut status = "Em execução".to_string();
            let mut prioridade_texto = String::new();
            let mut eficiencia = false;

            let registro_retrato: Option<&RegistroRetrato> =
                retrato.as_ref().and_then(|mapa| mapa.get(&pid));
            let usar_retrato = registro_retrato.is_some();

            if let Some(reg) = registro_retrato {
                inicio_ticks = reg.inicio_ticks;
                ticks = reg.ticks_cpu;
                leitura = reg.leitura_bytes;
                escrita = reg.escrita_bytes;
                memoria = reg.memoria_bytes;
                memoria_privada = reg.memoria_privada_bytes;
                threads = reg.threads;
                identificadores = reg.identificadores;
                sessao = reg.sessao_id;
                aplicar_janelas(
                    &janelas,
                    pid,
                    &mut janela,
                    &mut titulo_janela,
                    &mut status,
                );
                prioridade_texto = prioridade_texto_base(reg.prioridade_base).to_string();
                eficiencia = reg.prioridade_base <= 4;
            } else {
                if let Some((inicio, ticks_cpu)) = processo_recursos::obter_tempos(pid) {
                    inicio_ticks = inicio;
                    ticks = ticks_cpu;
                }
                let (lida, escrita_io) = processo_nativo::obter_io(pid);
                leitura = lida;
                escrita = escrita_io;
            }

            let mut cpu = 0.0;
            let mut disco = 0.0;
            let tempo_cpu = ticks as f64 / 10_000_000.0;
            if let Some(antes) = self.anterior.get(&pid) {
                if antes.inicio_ticks == inicio_ticks {
                    let decorrido = agora.duration_since(antes.hora).as_secs_f64();
                    if decorrido > 0.02 {
                        cpu = percentual_cpu(ticks - antes.ticks, decorrido, processadores);
                        let delta_leitura = leitura.checked_sub(antes.leitura).unwrap_or(0);
                        let delta_escrita = escrita.checked_sub(antes.escrita).unwrap_or(0);
                        disco = taxa_bytes_por_segundo(
                            delta_leitura.saturating_add(delta_escrita),
                            decorrido,
                        );
                    }
                }
            }
            self.anterior.insert(
                pid,
                Estado {
                    ticks,
                    leitura,
                    escrita,
                    hora: agora,
                    inicio_ticks,
                },
            );

            let info = self.obter_info(
                registro_snap,
                inicio_ticks,
                opcoes.nome_completo,
                opcoes.completa,
            );

            if !usar_retrato {
                if let Some(classe) = processo_recursos::obter_classe_prioridade(pid) {
                    let (texto, modo) = classe_prioridade_texto(classe);
                    prioridade_texto = texto.to_string();
                    eficiencia = modo;
                }
                aplicar_janelas(
                    &janelas,
                    pid,
                    &mut janela,
                    &mut titulo_janela,
                    &mut status,
                );
                if memoria == 0 && memoria_privada == 0 {
                    let (ws, privada) = processo_recursos::obter_memorias(pid);
                    memoria = ws;
                    memoria_privada = privada;
                }
                if threads == 0 {
                    threads = contagem_threads.get(&pid).copied().unwrap_or(0);
                }
                if sessao == 0 {
                    sessao = processo_recursos::obter_sessao(pid);
                }
                identificadores = processo_nativo::obter_quantidade_identificadores(pid);
            }

            let (gpu_memoria, gpu_motor) = match gpu.get(&pid) {
                Some((mem, motor)) => (*mem, motor.min(100.0)),
                None => (0, 0.0),
            };

            let mut item = ProcessoLeitura {
                pid,
                parent_pid: info.parent_pid,
                grupo: String::new(),
                nome_executavel: info.nome_exe.clone(),
                nome_amigavel: info.amigavel.clone(),
                caminho: info.caminho.clone(),
                descricao: info.descricao.clone(),
                editor: info.editor.clone(),
                usuario: info.usuario.clone(),
                sessao_id: sessao,
                status,
                arquitetura: info.arquitetura.clone(),
                prioridade: prioridade_texto,
                cpu_percentual: if pid == 0 { 0.0 } else { cpu },
                memoria_bytes: memoria,
                memoria_privada_bytes: memoria_privada,
                disco_bytes_por_segundo: disco,
                rede_bytes_por_segundo: rede_por_pid.get(&pid).copied().unwrap_or(0.0),
                gpu_memoria_bytes: gpu_memoria,
                gpu_motor_percentual: gpu_motor,
                threads,
                identificadores,
                modo_eficiencia: eficiencia,
                tempo_cpu_segundos: tempo_cpu,
                janela_principal: if janela == 0 { None } else { Some(janela) },
                titulo_janela,
                inicio_ticks,
            };

            if pid == 0 {
                item.nome_executavel = "Interrupções do Sistema".to_string();
                item.nome_amigavel = "NT Kernel & System".to_string();
                item.descricao =
                    "Chamadas de procedimento deferidas e rotinas de serviço interrompidas".to_string();
                item.usuario = "SISTEMA".to_string();
                item.arquitetura = "x64".to_string();
                item.status = "Em execução".to_string();
            } else if pid == 4 {
                item.nome_executavel = "ntoskrnl.exe".to_string();
                item.nome_amigavel = "NT Kernel & System".to_string();
                item.descricao = "NT Kernel & System".to_string();
                item.usuario = "SISTEMA".to_string();
                item.arquitetura = "x64".to_string();
            }
            item.grupo = nome_do_grupo(
                pid,
                &item.nome_executavel,
                &item.nome_amigavel,
                info.primeiro_servico.as_deref(),
            );
            itens.push(item);
        }
        self.diag_loop_ms = ms_desde(t_etapa);

        let t_etapa = Instant::now();
        let mortos: Vec<u32> = self
            .anterior
            .keys()
            .filter(|pid| !vistos.contains(*pid))
            .copied()
            .collect();
        for pid in mortos {
            self.anterior.remove(&pid);
            self.info.remove(&pid);
        }

        let (cpu_total, disco_total) = self.ler_totais_pdh();
        let (memoria_total, memoria_em_uso) = processo_recursos::totais_memoria_fisica();
        let totais = TotaisSistema {
            cpu_percentual: cpu_total,
            disco_percentual: disco_total,
            memoria_total_bytes: memoria_total,
            memoria_em_uso_bytes: memoria_em_uso,
            processos: itens.len() as u32,
            threads: itens.iter().fold(0u32, |acc, i| acc.saturating_add(i.threads)),
            identificadores: itens
                .iter()
                .fold(0u32, |acc, i| acc.saturating_add(i.identificadores)),
            rede_bytes_por_segundo: self.ler_rede_total(&itens),
            gpu_percentual: gpu.values().map(|v| v.1).sum::<f64>().min(100.0),
            gpu_memoria_bytes: gpu.values().map(|v| v.0).sum(),
        };
        self.diag_totais_ms = ms_desde(t_etapa);
        (itens, totais)
    }

}

#[cfg(test)]
#[path = "processo_amostragem_testes.rs"]
mod test;
