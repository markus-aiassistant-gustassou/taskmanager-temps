//! Ponto de entrada do aplicativo e ligacao dos callbacks da janela Slint.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acoes_paginas;
mod acoes_processos;
mod acoes_sistema;
mod abertura;
mod alerta_temperatura;
mod callbacks;
mod callbacks_atualizacao;
mod callbacks_lista;
mod callbacks_dialogos;
mod colunas;
mod copiar;
mod config_avancada;
mod dialogos;
mod dica_bandeja;
mod diagnostico_interface;
mod estado;
mod estado_paginas;
mod estado_paginas_novo;
mod exportar_csv;
mod historico_desempenho;
mod idioma_app;
mod icones_processos;
mod janela_app;
mod marcas;
mod menus;
mod menus_processos;
mod modelos_comum;
mod modelos_desempenho;
mod modelos_desempenho_cartoes;
mod modelos_desempenho_detalhe;
mod modelos_desempenho_detalhe_outros;
mod modelos_desempenho_graficos;
mod modelos_desempenho_info;
mod modelos_desempenho_info_outros;
mod modelos_estado;
mod modelos_listas;
mod modelos_processos;
mod modelos_selecao;
mod modelos_temperaturas;
mod notas;
mod ordenacao;
mod paginas;
mod paginas_respostas;
mod precarga;
mod teclas;
mod tema;
mod textos;
mod trabalhadores;
/// Bytes do instalador do PawnIO embutido, gerados pelo script de compilacao.
mod pawnio_embutido {
    include!(concat!(env!("OUT_DIR"), "/pawnio_setup.rs"));
}

/// Bytes do driver HAWK embutido, gerados pelo script de compilacao.
mod hawk_embutido {
    include!(concat!(env!("OUT_DIR"), "/hawk_sys.rs"));
}

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gt_core::configuracao::{Configuracao, JANELA_ALTURA_MINIMA, JANELA_LARGURA_MINIMA};
use gt_platform::bandeja::{Bandeja, ComandoBandeja};
use gt_platform::{diagnostico, janela, janela_geometria};
use slint::{ComponentHandle, SharedString, Timer, TimerMode};

slint::include_modules!();

// Abre a janela, liga os callbacks e executa o loop da interface.
fn main() {
    if let Some(codigo) = abertura::limpar_se_pedido() {
        std::process::exit(codigo);
    }
    marcas::iniciar();
    let mut config = match Configuracao::carregar() {
        Ok(config) => config,
        Err(erro) => {
            diagnostico::registrar("Configuracao", &erro.to_string());
            let caminho = Configuracao::caminho_padrao();
            let backup = caminho.with_extension("json.invalido");
            if let Err(falha) = std::fs::copy(&caminho, &backup) {
                diagnostico::registrar(
                    "Configuracao",
                    &format!("nao foi possivel guardar copia da configuracao invalida: {falha}"),
                );
            }
            Configuracao::default()
        }
    };
    if let Ok(valor) = std::env::var("GT_IDIOMA") {
        if !valor.trim().is_empty() {
            config.idioma = gt_core::idioma::normalizar_preferencia(&valor);
        }
    }
    let idioma = gt_core::idioma::resolver(
        &config.idioma,
        &gt_platform::idioma_sistema::tag_do_idioma_do_windows(),
    );
    if abertura::preparar(&config, idioma) != abertura::AcaoAbertura::AbrirJanela {
        return;
    }
    if let Err(erro) = executar(config, idioma) {
        eprintln!("Nao foi possivel abrir o Gerenciador de Tarefas: {erro}");
        diagnostico::registrar("Aplicativo", &erro.to_string());
        std::process::exit(1);
    }
}

/// Cria a janela principal, liga os callbacks e roda o loop da interface.
///
/// # Errors
///
/// Retorna erro quando a plataforma nao consegue criar a janela ou o loop
/// da interface termina com falha.
fn executar(
    config: Configuracao,
    idioma: gt_core::idioma::Idioma,
) -> Result<(), Box<dyn std::error::Error>> {
    let bandeja = Bandeja::nova();
    if bandeja.is_none() {
        diagnostico::registrar("Bandeja", "Nao foi possivel criar a janela da bandeja.");
    }
    let ui = MainWindow::new()?;
    marcas::marcar("janela_criada");
    let estado = estado::novo(config, bandeja, idioma);
    if estado.borrow().config.iniciar_com_windows
        && !gt_platform::inicio_windows::definir(true)
    {
        diagnostico::registrar(
            "IniciarComWindows",
            "Nao foi possivel repor a entrada de inicializacao.",
        );
    }
    idioma_app::registrar(&ui);
    paginas::iniciar(&ui, &estado.borrow());
    callbacks::registrar_callbacks(&ui, &estado);
    config_avancada::registrar(&ui, &estado);
    callbacks_dialogos::registrar_callbacks_dialogos(&ui, &estado);
    notas::registrar(&ui, &estado);
    let (tema_config, sempre_visivel, pagina_inicial, barra_recolhida) = {
        let est = estado.borrow();
        (
            est.config.tema.clone(),
            est.config.sempre_visivel,
            est.pagina,
            est.config.barra_recolhida,
        )
    };
    let escuro = tema::escuro_pela_configuracao(&tema_config);
    let contraste = janela::alto_contraste_ativo();
    tema::aplicar(&ui, escuro, contraste);
    ui.set_pagina_atual(pagina_inicial as i32);
    ui.set_sempre_visivel(sempre_visivel);
    ui.set_colapsada(barra_recolhida);

    let estado_pagina = Rc::clone(&estado);
    let ui_pagina = ui.as_weak();
    ui.on_pagina_mudou(move |indice| {
        let mut est = estado_pagina.borrow_mut();
        let pagina = if indice < 0 { 0 } else { indice as usize };
        est.pagina = pagina;
        if pagina == 8 {
            if let Some(ui) = ui_pagina.upgrade() {
                config_avancada::atualizar(&ui, &est);
            }
        }
    });

    diagnostico_interface::preparar_janela(&ui);

    let estado_barra = Rc::clone(&estado);
    ui.on_barra_mudou(move |recolhida| {
        let mut est = estado_barra.borrow_mut();
        est.config.barra_recolhida = recolhida;
        crate::callbacks_atualizacao::salvar_config(&mut est);
    });

    let ui_busca = ui.as_weak();
    let estado_busca = Rc::clone(&estado);
    ui.on_busca_mudou(move |texto_busca| {
        let Some(ui) = ui_busca.upgrade() else {
            return;
        };
        let mut est = estado_busca.borrow_mut();
        est.busca = texto_busca.to_string();
        paginas_respostas::ao_buscar(&ui, &mut est);
    });

    let estado_pausa = Rc::clone(&estado);
    ui.on_pausa_mudou(move |pausado| {
        estado_pausa.borrow_mut().pausado = pausado;
    });

    let estado_forcar = Rc::clone(&estado);
    ui.on_atualizar_uma_vez(move || {
        estado_forcar.borrow_mut().forcar = true;
    });

    let ui_nova_tarefa = ui.as_weak();
    let estado_nova_tarefa = Rc::clone(&estado);
    ui.on_nova_tarefa_clicado(move || {
        let Some(ui) = ui_nova_tarefa.upgrade() else {
            return;
        };
        let mut est = estado_nova_tarefa.borrow_mut();
        dialogos::abrir_nova_tarefa(&ui, &mut est);
    });

    let ui_minimizar = ui.as_weak();
    let estado_minimizar = Rc::clone(&estado);
    ui.on_minimizar(move || {
        let Some(ui) = ui_minimizar.upgrade() else {
            return;
        };
        ui.window().set_minimized(true);
        let mut est = estado_minimizar.borrow_mut();
        if est.config.ocultar_ao_minimizar && !est.oculto_bandeja {
            janela_app::ocultar_para_bandeja(&ui, &mut est);
        }
    });

    let ui_maximizar = ui.as_weak();
    ui.on_maximizar(move || {
        if let Some(ui) = ui_maximizar.upgrade() {
            let janela = ui.window();
            janela.set_maximized(!janela.is_maximized());
        }
    });

    let ui_fechar = ui.as_weak();
    let estado_fechar = Rc::clone(&estado);
    ui.on_fechar(move || {
        if let Some(ui) = ui_fechar.upgrade() {
            let mut est = estado_fechar.borrow_mut();
            janela_app::fechar_e_salvar(&ui, &mut est);
        }
    });

    let ui_fechar_sistema = ui.as_weak();
    let estado_fechar_sistema = Rc::clone(&estado);
    ui.window().on_close_requested(move || {
        if let Some(ui) = ui_fechar_sistema.upgrade() {
            let mut est = estado_fechar_sistema.borrow_mut();
            janela_app::fechar_e_salvar(&ui, &mut est);
        }
        slint::CloseRequestResponse::KeepWindowShown
    });

    let ultimo_tema = Rc::new(Cell::new((escuro, contraste)));
    let timer_tema = Timer::default();
    let ui_tema = ui.as_weak();
    let estado_tema = Rc::clone(&estado);
    let tema_guardado = Rc::clone(&ultimo_tema);
    timer_tema.start(TimerMode::Repeated, Duration::from_millis(1500), move || {
        let Some(ui) = ui_tema.upgrade() else {
            return;
        };
        let config_tema = estado_tema.borrow().config.tema.clone();
        let novo_escuro = tema::escuro_pela_configuracao(&config_tema);
        let novo_contraste = janela::alto_contraste_ativo();
        if tema_guardado.get() == (novo_escuro, novo_contraste) {
            return;
        }
        tema_guardado.set((novo_escuro, novo_contraste));
        tema::aplicar(&ui, novo_escuro, novo_contraste);
        if let Some(alca) = janela_app::alca_da_janela(&ui) {
            let _ = janela::aplicar_modo_escuro_na_moldura(alca, novo_escuro);
        }
    });

    let timer = Timer::default();
    let ui_poll = ui.as_weak();
    let estado_poll = Rc::clone(&estado);
    let mut janela_preparada = false;
    timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
        let Some(ui) = ui_poll.upgrade() else {
            return;
        };
        if !janela_preparada {
            if let Some(alca) = janela_app::alca_da_janela(&ui) {
                let tema_config = estado_poll.borrow().config.tema.clone();
                let escuro =
                    tema::escuro_pela_configuracao(&tema_config);
                let _ = janela::aplicar_icone_na_janela(alca);
                let _ = janela::aplicar_modo_escuro_na_moldura(alca, escuro);
                let _ = janela::limitar_tamanho_minimo(
                    alca,
                    JANELA_LARGURA_MINIMA,
                    JANELA_ALTURA_MINIMA,
                );
                let retangulo = estado_poll.borrow().config.retangulo_janela();
                if let Some((x, y, largura, altura)) = retangulo {
                    let _ = janela_geometria::restaurar(alca, x, y, largura, altura);
                }
                janela_preparada = true;
            }
        }
        let mut est = estado_poll.borrow_mut();
        loop {
            let comando = est.bandeja.as_ref().and_then(|bandeja| bandeja.tentar_comando());
            let Some(comando) = comando else {
                break;
            };
            match comando {
                ComandoBandeja::Abrir => janela_app::restaurar_da_bandeja(&ui, &mut est),
                ComandoBandeja::Sair => {
                    janela_app::fechar_e_salvar(&ui, &mut est);
                    return;
                }
            }
        }
        let visivel = ui.window().is_visible();
        let minimizada = ui.window().is_minimized();
        if minimizada && est.config.ocultar_ao_minimizar && !est.oculto_bandeja && visivel {
            janela_app::ocultar_para_bandeja(&ui, &mut est);
        }
        let ativa = visivel && !minimizada && !est.oculto_bandeja;
        if ativa != est.ativa {
            est.ativa = ativa;
        }
        if est.config.minimizar_em_uso && est.ativa {
            match janela::primeiro_plano_e_do_processo_atual() {
                Some(true) => est.foco_anterior = Some(true),
                Some(false) if est.foco_anterior == Some(true) => {
                    est.foco_anterior = Some(false);
                    ui.window().set_minimized(true);
                }
                _ => {}
            }
        } else {
            est.foco_anterior = None;
        }
        paginas::ciclo(&ui, &mut est);
    });

    {
        let mut est = estado.borrow_mut();
        precarga::preparar_inicio(&mut est);
    }
    ui.show()?;
    marcas::marcar("janela_mostrada");
    diagnostico_interface::iniciar_atualizacao(&ui, &estado);
    // Captura diagnostica para testes visuais: GT_CAPTURA=<arquivo.ppm> e
    // GT_CAPTURA_MS=<atraso> salvam um instantaneo e fecham o aplicativo.
    let timer_captura = Timer::default();
    if let Ok(caminho) = std::env::var("GT_CAPTURA") {
        if !caminho.trim().is_empty() {
            let atraso = std::env::var("GT_CAPTURA_MS")
                .ok()
                .and_then(|valor| valor.parse::<u64>().ok())
                .unwrap_or(1500);
            let ui_captura = ui.as_weak();
            timer_captura.start(
                TimerMode::SingleShot,
                Duration::from_millis(atraso),
                move || {
                    let Some(ui) = ui_captura.upgrade() else {
                        return;
                    };
                    let Ok(quadro) = ui.window().take_snapshot() else {
                        janela_app::fechar(&ui);
                        return;
                    };
                    let mut ppm =
                        format!("P6\n{} {}\n255\n", quadro.width(), quadro.height()).into_bytes();
                    for pixel in quadro.as_slice() {
                        ppm.extend_from_slice(&[pixel.r, pixel.g, pixel.b]);
                    }
                    let _ = std::fs::write(&caminho, ppm);
                    janela_app::fechar(&ui);
                },
            );
        }
    }
    if let Some(alca) = janela_app::alca_da_janela(&ui) {
        let _ = janela::aplicar_icone_na_janela(alca);
        let _ = janela::aplicar_modo_escuro_na_moldura(alca, escuro);
    }
    // Captura diagnostica: GT_TROCAR_IDIOMA troca o idioma depois de abrir.
    let timer_troca = Timer::default();
    if let Ok(destino) = std::env::var("GT_TROCAR_IDIOMA") {
        if !destino.trim().is_empty() {
            let ui_troca = ui.as_weak();
                    timer_troca.start(TimerMode::SingleShot, Duration::from_millis(1000), move || {
                if let Some(ui) = ui_troca.upgrade() {
                    ui.global::<Dados>()
                        .invoke_config_idioma_mudou(SharedString::from(destino.clone()));
                }
            });
        }
    }
    let resultado = slint::run_event_loop_until_quit();
    estado.borrow_mut().paginas.encerrar();
    resultado?;
    Ok(())
}
