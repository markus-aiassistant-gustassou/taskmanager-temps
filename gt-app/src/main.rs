//! Ponto de entrada do aplicativo e ligacao dos callbacks da janela Slint.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod acoes_paginas;
mod acoes_processos;
mod acoes_sistema;
mod callbacks;
mod callbacks_atualizacao;
mod callbacks_dialogos;
mod dialogos;
mod estado;
mod estado_paginas;
mod estado_paginas_novo;
mod idioma_app;
mod menus;
mod menus_processos;
mod modelos_comum;
mod modelos_desempenho;
mod modelos_desempenho_cartoes;
mod modelos_desempenho_info;
mod modelos_listas;
mod modelos_processos;
mod modelos_selecao;
mod modelos_temperaturas;
mod notas;
mod paginas;
mod paginas_respostas;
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

use gt_core::configuracao::Configuracao;
use gt_platform::bandeja::{Bandeja, ComandoBandeja};
use gt_platform::{diagnostico, janela};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{ComponentHandle, SharedString, Timer, TimerMode};

use estado::EstadoApp;

slint::include_modules!();

// Abre a janela, liga os callbacks e executa o loop da interface.
fn main() {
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
    if !gt_platform::elevacao::processo_elevado() {
        match gt_platform::elevacao::reabrir_elevado() {
            Ok(()) => return,
            Err(erro) => {
                gt_platform::elevacao::avisar_erro(&erro, idioma);
                return;
            }
        }
    }
    if let Err(erro) = executar(config, idioma) {
        eprintln!("Nao foi possivel abrir o Gerenciador de Tarefas: {erro}");
        diagnostico::registrar("Aplicativo", &erro.to_string());
        std::process::exit(1);
    }
}

/// Handle nativo da janela, para as chamadas do Windows.
pub(crate) fn alca_da_janela(ui: &MainWindow) -> Option<isize> {
    let janela = ui.window();
    let alca = janela.window_handle();
    let bruto = HasWindowHandle::window_handle(&alca).ok()?;
    match bruto.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get() as isize),
        _ => None,
    }
}

/// Esconde a janela minimizada e mostra o icone na bandeja.
fn ocultar_para_bandeja(ui: &MainWindow, est: &mut EstadoApp) {
    if est.oculto_bandeja {
        return;
    }
    let mostrou = est
        .bandeja
        .as_ref()
        .is_some_and(|bandeja| bandeja.mostrar());
    if mostrou {
        est.oculto_bandeja = true;
        est.ativa = false;
        if ui.hide().is_err() {
            est.oculto_bandeja = false;
            est.ativa = true;
            if let Some(bandeja) = est.bandeja.as_ref() {
                let _ = bandeja.ocultar();
            }
        }
    } else {
        diagnostico::registrar("Bandeja", "Nao foi possivel mostrar o icone da bandeja.");
    }
}

/// Volta com a janela escondida na bandeja.
fn restaurar_da_bandeja(ui: &MainWindow, est: &mut EstadoApp) {
    if !est.oculto_bandeja {
        return;
    }
    est.oculto_bandeja = false;
    if let Some(bandeja) = est.bandeja.as_ref() {
        let _ = bandeja.ocultar();
    }
    ui.window().set_minimized(false);
    let _ = ui.show();
    if let Some(alca) = alca_da_janela(ui) {
        let _ = janela::trazer_para_frente(alca);
    }
    est.foco_anterior = None;
}

/// Fecha o aplicativo e encerra o loop da interface.
fn fechar(ui: &MainWindow) {
    let _ = ui.hide();
    let _ = slint::quit_event_loop();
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
    if let Err(erro) =
        gt_platform::hawk_instalador::garantir_driver(crate::hawk_embutido::HAWK_SYS)
    {
        diagnostico::registrar("HAWK", &erro.to_string());
    }
    let bandeja = Bandeja::nova();
    if bandeja.is_none() {
        diagnostico::registrar("Bandeja", "Nao foi possivel criar a janela da bandeja.");
    }
    let ui = MainWindow::new()?;
    let estado = estado::novo(config, bandeja, idioma);
    idioma_app::registrar(&ui);
    paginas::iniciar(&ui, &estado.borrow());
    callbacks::registrar_callbacks(&ui, &estado);
    callbacks_dialogos::registrar_callbacks_dialogos(&ui, &estado);
    notas::registrar(&ui, &estado);
    // Captura diagnostica: GT_ABRIR_NOTAS abre a janela de notas ao iniciar.
    if std::env::var_os("GT_ABRIR_NOTAS").is_some() {
        ui.global::<Dados>().invoke_abrir_notas_atualizacao();
    }
    let (tema_config, sempre_visivel, pagina_inicial) = {
        let est = estado.borrow();
        (est.config.tema.clone(), est.config.sempre_visivel, est.pagina)
    };
    let escuro = tema::escuro_pela_configuracao(&tema_config);
    let contraste = janela::alto_contraste_ativo();
    tema::aplicar(&ui, escuro, contraste);
    ui.set_pagina_atual(pagina_inicial as i32);
    ui.set_sempre_visivel(sempre_visivel);

    let estado_pagina = Rc::clone(&estado);
    ui.on_pagina_mudou(move |indice| {
        estado_pagina.borrow_mut().pagina = if indice < 0 { 0 } else { indice as usize };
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
            ocultar_para_bandeja(&ui, &mut est);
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
    ui.on_fechar(move || {
        if let Some(ui) = ui_fechar.upgrade() {
            fechar(&ui);
        }
    });

    let ui_fechar_sistema = ui.as_weak();
    ui.window().on_close_requested(move || {
        if let Some(ui) = ui_fechar_sistema.upgrade() { fechar(&ui); }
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
        if let Some(alca) = alca_da_janela(&ui) {
            let _ = janela::aplicar_modo_escuro_na_moldura(alca, novo_escuro);
        }
    });

    let timer = Timer::default();
    let ui_poll = ui.as_weak();
    let estado_poll = Rc::clone(&estado);
    let mut janela_preparada = false;
    timer.start(TimerMode::Repeated, Duration::from_millis(200), move || {
        let Some(ui) = ui_poll.upgrade() else {
            return;
        };
        if !janela_preparada {
            if let Some(alca) = alca_da_janela(&ui) {
                let tema_config = estado_poll.borrow().config.tema.clone();
                let escuro =
                    tema::escuro_pela_configuracao(&tema_config);
                let _ = janela::aplicar_icone_na_janela(alca);
                let _ = janela::aplicar_modo_escuro_na_moldura(alca, escuro);
                let _ = janela::limitar_tamanho_minimo(alca, 940, 480);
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
                ComandoBandeja::Abrir => restaurar_da_bandeja(&ui, &mut est),
                ComandoBandeja::Sair => {
                    fechar(&ui);
                    return;
                }
            }
        }
        let visivel = ui.window().is_visible();
        let minimizada = ui.window().is_minimized();
        if minimizada && est.config.ocultar_ao_minimizar && !est.oculto_bandeja && visivel {
            ocultar_para_bandeja(&ui, &mut est);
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

    ui.show()?;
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
                        fechar(&ui);
                        return;
                    };
                    let mut ppm =
                        format!("P6\n{} {}\n255\n", quadro.width(), quadro.height()).into_bytes();
                    for pixel in quadro.as_slice() {
                        ppm.extend_from_slice(&[pixel.r, pixel.g, pixel.b]);
                    }
                    let _ = std::fs::write(&caminho, ppm);
                    fechar(&ui);
                },
            );
        }
    }
    if let Some(alca) = alca_da_janela(&ui) {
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
