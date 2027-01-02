//! Ciclo de coleta das paginas: prazos, pedidos e recebimento das respostas.

use std::time::Instant;

use gt_core::idioma;
use slint::{ComponentHandle, SharedString};

use crate::estado::EstadoApp;
use crate::estado_paginas::{EtapaProc, PedidoProcessos};
use crate::modelos_desempenho_cartoes;
use crate::modelos_listas;
use crate::modelos_temperaturas;
use crate::precarga;
use crate::paginas_respostas::{
    limpar_pendencias_mortas, receber_controle_servico, receber_desempenho, receber_detalhes,
    receber_historico, receber_inicializacao, receber_pawnio, receber_processos,
    receber_sensores, receber_servicos, receber_sessoes,
};
use crate::{Dados, MainWindow};
/// Converte um texto comum em texto compartilhado da interface.
pub(crate) fn texto(valor: impl Into<String>) -> SharedString {
    SharedString::from(valor.into())
}

/// Copia os valores da configuração para o modelo da página Configurações.
pub(crate) fn aplicar_config_dados(dados: &Dados, config: &gt_core::configuracao::Configuracao) {
    dados.set_config_tema(texto(config.tema.clone()));
    dados.set_config_idioma(texto(idioma::normalizar_preferencia(&config.idioma)));
    dados.set_config_pagina_inicial(texto(config.pagina_inicial.clone()));
    dados.set_config_velocidade(texto(config.velocidade_atualizacao.clone()));
    dados.set_config_sempre_visivel(config.sempre_visivel);
    dados.set_config_minimizar_em_uso(config.minimizar_em_uso);
    dados.set_config_ocultar_ao_minimizar(config.ocultar_ao_minimizar);
    dados.set_config_nome_completo(config.mostrar_nome_completo_da_conta);
    dados.set_config_historico_todos(config.mostrar_historico_todos);
    dados.set_config_perguntar_eficiencia(config.perguntar_antes_eficiencia);
    dados.set_config_seguir_selecionado(config.seguir_selecionado);
    dados.set_config_iniciar_windows(config.iniciar_com_windows);
    dados.set_config_alertar_temperatura(config.alerta_temperatura_ligado);
    dados.set_config_limite_alerta(config.limite_alerta_temperatura_c);
}

/// Preenche os textos iniciais da pagina de configuracoes.
pub fn iniciar(ui: &MainWindow, est: &EstadoApp) {
    let dados = ui.global::<Dados>();
    crate::idioma_app::aplicar_textos_gerais(ui, est);
    aplicar_config_dados(&dados, &est.config);
    crate::colunas::aplicar_larguras(&dados, &est.config);
    crate::modelos_estado::publicar_inicial(ui, est);
    if est.pagina == 8 {
        crate::config_avancada::atualizar(ui, est);
    }
}

/// Processa respostas, prazos e pedidos de coleta.
pub fn ciclo(ui: &MainWindow, est: &mut EstadoApp) {
    limpar_pendencias_mortas(est);
    receber_processos(ui, est);
    let icones_novos = est.paginas.icones_proc.coletar();
    if icones_novos && est.pagina == 0 {
        modelos_listas::definir_processos(ui, est);
    }
    receber_desempenho(ui, est);
    receber_sensores(ui, est);
    receber_historico(ui, est);
    receber_inicializacao(ui, est);
    receber_controle_servico(ui, est);
    receber_servicos(ui, est);
    receber_sessoes(ui, est);
    receber_detalhes(ui, est);
    receber_pawnio(ui, est);
    crate::callbacks_atualizacao::receber_atualizacao(ui, est);
    crate::notas::receber(ui, est);
    let agora = Instant::now();
    let pagina = est.pagina;
    let mut reiniciar = false;
    if pagina != est.paginas.ultima_pagina {
        est.paginas.ultima_pagina = pagina;
        reiniciar = true;
        match pagina {
            0 => modelos_listas::definir_processos(ui, est),
            1 => modelos_desempenho_cartoes::definir_desempenho(ui, est),
            2 => modelos_temperaturas::definir_temperaturas(ui, est),
            3 => {
                if est.paginas.hist_erro.is_some() {
                    est.paginas.hist_carregado = false;
                }
                modelos_listas::definir_historico(ui, est);
            }
            4 => modelos_listas::definir_inicializacao(ui, est),
            5 => modelos_listas::definir_usuarios(ui, est),
            6 => modelos_listas::definir_detalhes(ui, est),
            7 => {
                est.paginas.srv_proxima = agora;
                modelos_listas::definir_servicos(ui, est);
            }
            _ => {}
        }
    }
    if est.forcar && est.ativa {
        reiniciar = true;
        if pagina == 3 {
            est.paginas.hist_carregado = false;
        }
        if pagina == 4 {
            est.paginas.ini_carregada = false;
        }
    }
    if reiniciar {
        est.paginas.reiniciar_prazos(agora);
    }
    let pode = est.ativa && (!est.pausado || est.forcar);
    if pode != est.paginas.pode_coletar {
        est.paginas.pode_coletar = pode;
        if pode {
            est.paginas.reiniciar_prazos(agora);
        }
    }
    precarga::verificar_primeiro_conteudo(est);
    if pode {
        match pagina {
            0 | 5 | 6 => {
                if !est.paginas.proc_pendente
                    && est.paginas.proc_worker.vivo()
                    && agora >= est.paginas.proc_proxima
                {
                    match est.paginas.proc_etapa {
                        EtapaProc::NaoIniciada => {
                            precarga::pedir_processos(est, agora, false, false, false);
                        }
                        EtapaProc::Enriquecendo => {
                            precarga::pedir_processos(est, agora, true, false, false);
                        }
                        EtapaProc::RapidaPendente => {}
                        EtapaProc::Completa => {
                            let gpu = precarga::incluir_gpu(est);
                            precarga::pedir_processos(est, agora, true, gpu, true);
                        }
                    }
                }
                if pagina == 5
                    && !est.paginas.ses_pendente
                    && est.paginas.ses_worker.vivo()
                    && agora >= est.paginas.ses_proxima
                {
                    precarga::pedir_sessoes(est, agora);
                }
            }
            1 | 2 => {
                let pedidos = pedidos_da_pagina(pagina);
                if pedidos.desempenho
                    && !est.paginas.des_pendente
                    && est.paginas.des_worker.vivo()
                    && agora >= est.paginas.des_proxima
                {
                    precarga::pedir_desempenho(est, agora);
                }
                if pedidos.sensores {
                    let vencido = if pedidos.sensores_completos {
                        !est.paginas.sen_completa || agora >= est.paginas.sen_proxima
                    } else {
                        agora >= est.paginas.sen_proxima
                    };
                    if !est.paginas.sen_pendente && est.paginas.sen_worker.vivo() && vencido {
                        let modo = if pedidos.sensores_completos {
                            precarga::modo_completo(est)
                        } else {
                            gt_core::politica::ModoSensores::Restrito
                        };
                        precarga::pedir_sensores(est, agora, modo);
                    }
                }
            }
            3 => {
                if !est.paginas.hist_pendente
                    && est.paginas.hist_worker.vivo()
                    && (!est.paginas.hist_carregado || agora >= est.paginas.hist_proxima)
                {
                    precarga::pedir_historico(est, agora);
                }
            }
            4 => {
                if !est.paginas.ini_pendente
                    && est.paginas.ini_worker.vivo()
                    && !est.paginas.ini_carregada
                {
                    precarga::pedir_inicializacao(est, agora);
                }
            }
            7 => {
                if !est.paginas.srv_pendente
                    && est.paginas.srv_worker.vivo()
                    && agora >= est.paginas.srv_proxima
                {
                    precarga::pedir_servicos(est, agora);
                }
            }
            _ => {}
        }
    }
    let nucleo = est.modulos.ligado(gt_core::modulos::ModuloId::PaginaProcessos)
        || est.modulos.ligado(gt_core::modulos::ModuloId::PaginaDetalhes);
    let quer_rede = nucleo && est.ativa && !est.pausado && matches!(pagina, 0 | 5 | 6);
    if !quer_rede && !est.paginas.rede_pausada {
        est.paginas.rede_pausada = true;
        if est.paginas.proc_worker.iniciado()
            && !est.paginas.proc_worker.pedir(PedidoProcessos::PausarRede)
        {
            est.paginas.rede_pausada = false;
        }
    }
    if est.ativa
        && pagina == 6
        && !est.paginas.det_pendente
        && est.paginas.det_worker.vivo()
        && est.paginas.selecionado.is_some()
        && est.paginas.det_identidade != est.paginas.selecionado
    {
        if let Some(identidade) = est.paginas.selecionado {
            let encontrado = est
                .paginas
                .proc_ultima
                .iter()
                .find(|p| p.tem_identidade(&identidade))
                .map(|p| (p.pid, p.inicio_ticks));
            if let Some((pid, inicio_ticks)) = encontrado {
                est.paginas.det_pendente = true;
                est.paginas.det_identidade = Some(identidade);
                let pedido = (pid, inicio_ticks, est.paginas.proc_ultima.clone());
                if !est.paginas.det_worker.pedir(pedido) {
                    est.paginas.det_pendente = false;
                    est.paginas.det_identidade = None;
                }
            }
        }
    }
    if est.ativa && !est.pausado {
        precarga::avancar_precarga(est, agora);
    }
    est.forcar = false;
    crate::acoes_paginas::atualizar_botoes(ui, est);
}

/// Pedidos de coleta de uma pagina: pagina Desempenho ou pagina Temperaturas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PedidosDaPagina {
    /// Pede amostra do amostrador de desempenho.
    pub desempenho: bool,
    /// Pede leitura de sensores.
    pub sensores: bool,
    /// Pede a leitura completa, com placa mae e discos.
    pub sensores_completos: bool,
}

/// Temperaturas nao pede desempenho; Desempenho pede sensores so de CPU e GPU.
pub(crate) fn pedidos_da_pagina(pagina: usize) -> PedidosDaPagina {
    match pagina {
        1 => PedidosDaPagina {
            desempenho: true,
            sensores: true,
            sensores_completos: false,
        },
        2 => PedidosDaPagina {
            desempenho: false,
            sensores: true,
            sensores_completos: true,
        },
        _ => PedidosDaPagina {
            desempenho: false,
            sensores: false,
            sensores_completos: false,
        },
    }
}

#[cfg(test)]
mod test {
    use super::pedidos_da_pagina;

    // Temperaturas pede so sensores completos, nunca o desempenho.
    #[test]
    fn temperaturas_nao_pede_desempenho() {
        let pedidos = pedidos_da_pagina(2);
        assert!(!pedidos.desempenho);
        assert!(pedidos.sensores);
        assert!(pedidos.sensores_completos);
    }

    // Desempenho pede a amostra e os sensores restritos de CPU e GPU.
    #[test]
    fn desempenho_pede_sensores_restritos() {
        let pedidos = pedidos_da_pagina(1);
        assert!(pedidos.desempenho);
        assert!(pedidos.sensores);
        assert!(!pedidos.sensores_completos);
    }

    // As demais paginas nao pedem desempenho nem sensores.
    #[test]
    fn demais_paginas_nao_pedem_desempenho_nem_sensores() {
        for pagina in [0, 3, 4, 5, 6, 7, 8] {
            let pedidos = pedidos_da_pagina(pagina);
            assert!(!pedidos.desempenho, "pagina {pagina}");
            assert!(!pedidos.sensores, "pagina {pagina}");
        }
    }
}
