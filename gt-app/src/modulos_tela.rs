//! Modelo da tela Configurações gerada pelo catálogo e seus callbacks.
//!
//! Este arquivo monta o modelo Slint a partir de modulos_catalogo.rs e
//! liga alternar módulo, ciclar escolha e clicar ação. Nada roda por tick:
//! a montagem acontece na abertura da página e na mudança de módulo.

use gt_core::modulos::ModuloId;
use slint::ComponentHandle;

use crate::estado::EstadoApp;
use crate::{Dados, MainWindow};

/// Texto traduzido de uma chave no idioma do estado.
fn txt(est: &EstadoApp, chave: &str) -> String {
    gt_core::idioma::texto(est.idioma, chave).to_string()
}

/// Verdadeiro quando o pai da linha está efetivamente desligado.
fn pai_desligado(est: &EstadoApp, pai: Option<ModuloId>) -> bool {
    pai.is_some_and(|id| !est.modulos.ligado(id))
}

/// Valor atual de uma escolha, já traduzido para a linha.
fn texto_escolha(est: &EstadoApp, campo: &str) -> String {
    match campo {
        "tema" => txt(
            est,
            match est.config.tema.as_str() {
                "Claro" => "CONFIG_TEMA_CLARO",
                "Escuro" => "CONFIG_TEMA_ESCURO",
                _ => "CONFIG_TEMA_SISTEMA",
            },
        ),
        "idioma" => txt(
            est,
            match est.config.idioma.as_str() {
                "pt-BR" => "IDIOMA_PORTUGUES",
                "en" => "IDIOMA_INGLES",
                "es" => "IDIOMA_ESPANHOL",
                "zh-CN" => "IDIOMA_CHINES",
                _ => "CONFIG_SEGUIR_WINDOWS",
            },
        ),
        "velocidade" => txt(
            est,
            match est.config.velocidade_atualizacao.as_str() {
                "Rápida" => "CONFIG_VEL_RAPIDA",
                "Lenta" => "CONFIG_VEL_LENTA",
                _ => "CONFIG_VEL_NORMAL",
            },
        ),
        "pagina_inicial" => txt(
            est,
            match est.config.pagina_inicial.as_str() {
                "Desempenho" => "PAGINA_DESEMPENHO",
                "Temperaturas" => "PAGINA_TEMPERATURAS",
                "Historico" => "PAGINA_HISTORICO",
                "Inicializacao" => "PAGINA_INICIALIZACAO_CURTA",
                "Usuarios" => "PAGINA_USUARIOS",
                "Detalhes" => "PAGINA_DETALHES",
                "Servicos" => "PAGINA_SERVICOS",
                "Configuracoes" => "PAGINA_CONFIGURACOES",
                _ => "PAGINA_PROCESSOS",
            },
        ),
        "limite_alerta" => format!("{} °C", est.config.limite_alerta_temperatura_c),
        _ => String::new(),
    }
}

/// Valor cru de um campo fino de preferência.
fn valor_preferencia(est: &EstadoApp, campo: &str) -> bool {
    match campo {
        "SempreVisivel" => est.config.sempre_visivel,
        "MinimizarEmUso" => est.config.minimizar_em_uso,
        "OcultarAoMinimizar" => est.config.ocultar_ao_minimizar,
        "MostrarNomeCompletoDaConta" => est.config.mostrar_nome_completo_da_conta,
        "MostrarHistoricoDeTodosOsProcessos" => est.config.mostrar_historico_todos,
        "PerguntarAntesDoModoDeEficiencia" => est.config.perguntar_antes_eficiencia,
        "SeguirSelecionado" => est.config.seguir_selecionado,
        "AlertarTemperatura" => est.config.alerta_temperatura_ligado,
        "IniciarComWindows" => est.config.iniciar_com_windows,
        _ => false,
    }
}

/// Monta uma linha do modelo a partir da linha do catálogo.
fn montar_linha(
    ui: &MainWindow,
    est: &EstadoApp,
    linha: &gt_core::modulos_catalogo::Linha,
) -> crate::LinhaConfiguracao {
    use gt_core::modulos_catalogo::TipoLinha;
    let dados = ui.global::<Dados>();
    let mut resumo = txt(est, linha.resumo_chave);
    let mut habilitado = !pai_desligado(est, linha.pai);
    if !habilitado {
        resumo = format!("{} {}", resumo, txt(est, "MOD_PAI_DESLIGADO"));
    }
    let (tipo, campo, modulo, valor, texto_valor) = match linha.tipo {
        TipoLinha::Modulo => {
            let id = linha.modulo.expect("linha de módulo tem módulo");
            let cru = gt_core::modulos::valor_cru(&est.config.modulos, id);
            if cru
                && ((id == ModuloId::PaginaProcessos
                    && !gt_core::modulos::valor_cru(&est.config.modulos, ModuloId::PaginaDetalhes))
                    || (id == ModuloId::PaginaDetalhes
                        && !gt_core::modulos::valor_cru(
                            &est.config.modulos,
                            ModuloId::PaginaProcessos,
                        )))
            {
                habilitado = false;
                resumo = format!("{} {}", resumo, txt(est, "MOD_ULTIMA_LISTA"));
            }
            ("modulo", "", id.chave(), cru, String::new())
        }
        TipoLinha::Preferencia => {
            let campo = linha.campo.unwrap_or("");
            ("preferencia", campo, "", valor_preferencia(est, campo), String::new())
        }
        TipoLinha::Escolha => {
            let campo = linha.campo.unwrap_or("");
            ("escolha", campo, "", false, texto_escolha(est, campo))
        }
        TipoLinha::Acao => {
            let campo = linha.campo.unwrap_or("");
            let (texto_valor, extra) = match campo {
                "verificar" => (txt(est, "CONFIG_VERIFICAR"), String::new()),
                "notas" => (txt(est, "CONFIG_NOTAS"), String::new()),
                "baixar" => {
                    if !dados.get_atualizacao_disponivel() {
                        habilitado = false;
                    }
                    (txt(est, "CONFIG_BAIXAR_INSTALAR"), String::new())
                }
                "substituir" => {
                    if !dados.get_avancado_substituicao_habilitado() {
                        habilitado = false;
                    }
                    (
                        dados.get_avancado_substituicao_botao().to_string(),
                        dados.get_avancado_substituicao_estado().to_string(),
                    )
                }
                "abertura" => {
                    if !dados.get_avancado_abertura_habilitado() {
                        habilitado = false;
                    }
                    (
                        dados.get_avancado_abertura_botao().to_string(),
                        dados.get_avancado_abertura_estado().to_string(),
                    )
                }
                _ => (String::new(), String::new()),
            };
            if campo == "verificar" && dados.get_atualizacao_baixando() {
                habilitado = false;
            }
            if !extra.is_empty() {
                resumo = format!("{} {}", extra, resumo);
            }
            ("acao", campo, "", false, texto_valor)
        }
    };
    crate::LinhaConfiguracao {
        tipo: slint::SharedString::from(tipo),
        titulo: slint::SharedString::from(txt(est, linha.titulo_chave)),
        resumo: slint::SharedString::from(resumo),
        campo: slint::SharedString::from(campo),
        modulo: slint::SharedString::from(modulo),
        valor,
        habilitado,
        texto_valor: slint::SharedString::from(texto_valor),
    }
}

/// Monta o modelo completo da página Configurações a partir do catálogo.
/// Chamado só na abertura da página e quando um módulo muda.
pub(crate) fn montar_modelo(ui: &MainWindow, est: &EstadoApp) {
    use gt_core::modulos_catalogo::{TipoLinha, SECOES};
    let mut altura_total: f32 = 24.0;
    let secoes: Vec<crate::SecaoConfiguracao> = SECOES
        .iter()
        .map(|secao| {
            let extras = if secao.id == "perfis" {
                est.config.perfis_modulos.len() as f32 * 84.0
            } else {
                0.0
            };
            let altura_cartao: f32 = secao
                .linhas
                .iter()
                .map(|linha| if linha.tipo == TipoLinha::Acao { 84.0 } else { 64.0 })
                .sum::<f32>()
                + extras
                + 12.0;
            altura_total += altura_cartao + 34.0;
            if secao.id == "atualizacoes" {
                altura_total += 56.0;
            }
            let (mestre, mestre_titulo, mestre_valor) = match secao.mestre {
                Some(id) => (
                    id.chave(),
                    txt(
                        est,
                        match id {
                            ModuloId::Bandeja => "MOD_BANDEJA_TITULO",
                            _ => "MOD_ATUALIZACAO_TITULO",
                        },
                    ),
                    gt_core::modulos::valor_cru(&est.config.modulos, id),
                ),
                None => ("", String::new(), false),
            };
            crate::SecaoConfiguracao {
                id: slint::SharedString::from(secao.id),
                titulo: slint::SharedString::from(txt(est, secao.titulo_chave)),
                mestre: slint::SharedString::from(mestre),
                mestre_titulo: slint::SharedString::from(mestre_titulo),
                mestre_valor,
                altura_cartao,
                linhas: {
                    let mut linhas_vec: Vec<crate::LinhaConfiguracao> = secao
                        .linhas
                        .iter()
                        .map(|linha| montar_linha(ui, est, linha))
                        .collect();
                    if secao.id == "perfis" {
                        for perfil in &est.config.perfis_modulos {
                            linhas_vec.push(crate::LinhaConfiguracao {
                                tipo: slint::SharedString::from("acao"),
                                titulo: slint::SharedString::from(perfil.nome.clone()),
                                resumo: slint::SharedString::from(txt(est, "PERFIL_APLICAR_RESUMO")),
                                campo: slint::SharedString::from(format!("perfil:{}", perfil.nome)),
                                modulo: slint::SharedString::default(),
                                valor: false,
                                habilitado: true,
                                texto_valor: slint::SharedString::from(txt(
                                    est,
                                    "PERFIL_APLICAR_BOTAO",
                                )),
                            });
                        }
                    }
                    slint::ModelRc::new(slint::VecModel::from(linhas_vec))
                },
            }
        })
        .collect();
    let dados = ui.global::<Dados>();
    dados.set_config_conteudo_altura(altura_total);
    dados.set_config_secoes(slint::ModelRc::new(slint::VecModel::from(secoes)));
}

/// Cicla uma escolha para o próximo valor, salvando na hora.
fn ciclar_escolha(ui: &MainWindow, est: &mut EstadoApp, campo: &str) {
    /// Próximo valor da lista, voltando ao primeiro no fim.
    fn proximo<'a>(atual: &str, opcoes: &[&'a str]) -> &'a str {
        let pos = opcoes.iter().position(|opcao| *opcao == atual).unwrap_or(usize::MAX);
        opcoes[(pos.wrapping_add(1)) % opcoes.len()]
    }
    match campo {
        "tema" => {
            est.config.tema =
                proximo(&est.config.tema.clone(), &["Sistema", "Claro", "Escuro"]).to_string();
            crate::callbacks_atualizacao::salvar_config(est);
            let contraste = gt_platform::janela::alto_contraste_ativo();
            let escuro = crate::tema::escuro_pela_configuracao(&est.config.tema);
            crate::tema::aplicar(ui, escuro, contraste);
            if let Some(alca) = crate::janela_app::alca_da_janela(ui) {
                let _ = gt_platform::janela::aplicar_modo_escuro_na_moldura(alca, escuro);
            }
        }
        "idioma" => {
            let atual = est.config.idioma.clone();
            let proximo_idioma =
                proximo(&atual, &["Sistema", "pt-BR", "en", "es", "zh-CN"]).to_string();
            crate::idioma_app::definir_idioma(ui, est, &proximo_idioma);
            return;
        }
        "velocidade" => {
            est.config.velocidade_atualizacao = proximo(
                &est.config.velocidade_atualizacao.clone(),
                &["Normal", "Rápida", "Lenta"],
            )
            .to_string();
            crate::callbacks_atualizacao::salvar_config(est);
        }
        "pagina_inicial" => {
            let nomes = [
                "Processos",
                "Desempenho",
                "Temperaturas",
                "Historico",
                "Inicializacao",
                "Usuarios",
                "Detalhes",
                "Servicos",
                "Configuracoes",
            ];
            let efetivas: Vec<&str> = nomes
                .iter()
                .copied()
                .filter(|nome| {
                    *nome == "Configuracoes"
                        || est
                            .modulos
                            .ligado(ModuloId::de_chave(&format!("Pagina{nome}")).unwrap())
                })
                .collect();
            if !efetivas.is_empty() {
                let atual = est.config.pagina_inicial.clone();
                est.config.pagina_inicial =
                    proximo(&atual, &efetivas.iter().copied().collect::<Vec<_>>()).to_string();
                crate::callbacks_atualizacao::salvar_config(est);
            }
        }
        "limite_alerta" => {
            let opcoes = [70, 75, 80, 85, 90, 95];
            let pos = opcoes
                .iter()
                .position(|opcao| *opcao == est.config.limite_alerta_temperatura_c)
                .unwrap_or(3);
            est.config.limite_alerta_temperatura_c = opcoes[(pos + 1) % opcoes.len()];
            est.paginas.alerta.rearmar();
            crate::callbacks_atualizacao::salvar_config(est);
        }
        _ => return,
    }
    crate::paginas::aplicar_config_dados(&ui.global::<Dados>(), &est.config);
}

/// Liga os callbacks da tela gerada de Configurações.
pub(crate) fn registrar(ui: &MainWindow, estado: &std::rc::Rc<std::cell::RefCell<EstadoApp>>) {
    let dados = ui.global::<Dados>();
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_config_modulo_mudou(move |chave, valor| {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let Some(id) = ModuloId::de_chave(chave.as_str()) else { return };
        let mut est = estado_cb.borrow_mut();
        crate::modulos_ui::aplicar(&ui, &mut est, id, valor);
        montar_modelo(&ui, &est);
    });
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_config_escolha_ciclo(move |campo| {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let mut est = estado_cb.borrow_mut();
        ciclar_escolha(&ui, &mut est, campo.as_str());
        montar_modelo(&ui, &est);
    });
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_config_acao_clicou(move |campo| {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let dados = ui.global::<Dados>();
        match campo.as_str() {
            "salvar-perfil" => {
                dados.set_perfil_nome_texto(slint::SharedString::default());
                dados.set_perfil_dialogo_visivel(true);
                return;
            }
            "perfil-padrao" | "restaurar-modulos" => {
                let mut est = estado_cb.borrow_mut();
                est.config.restaurar_modulos_padrao();
                crate::callbacks_atualizacao::salvar_config(&mut est);
                crate::modulos_ui::recarregar(&ui, &mut est);
                montar_modelo(&ui, &est);
                return;
            }
            _ if campo.as_str().starts_with("perfil:") => {
                let nome = campo.as_str()[7..].to_string();
                let mut est = estado_cb.borrow_mut();
                if est.config.aplicar_perfil_modulos(&nome) {
                    crate::callbacks_atualizacao::salvar_config(&mut est);
                    crate::modulos_ui::recarregar(&ui, &mut est);
                }
                montar_modelo(&ui, &est);
                return;
            }
            _ => {}
        }
        let permitido = {
            let est = estado_cb.borrow();
            match campo.as_str() {
                "verificar" => est.modulos.ligado(ModuloId::VerificarAtualizacao),
                "notas" => est.modulos.ligado(ModuloId::NotasDeAtualizacao),
                "baixar" => est.modulos.ligado(ModuloId::BaixarEInstalarAtualizacao),
                "substituir" => est.modulos.ligado(ModuloId::SubstituirGerenciadorTarefas),
                "abertura" => est.modulos.ligado(ModuloId::AberturaSemAdministrador),
                _ => false,
            }
        };
        if !permitido {
            return;
        }
        match campo.as_str() {
            "verificar" => dados.invoke_verificar_atualizacao(),
            "notas" => dados.invoke_abrir_notas_atualizacao(),
            "baixar" => dados.invoke_instalar_atualizacao(),
            "substituir" => dados.invoke_avancado_substituicao_alternar(),
            "abertura" => dados.invoke_avancado_abertura_alternar(),
            _ => {}
        }
        let est = estado_cb.borrow();
        montar_modelo(&ui, &est);
    });
    let ui_fraca = ui.as_weak();
    let estado_cb = std::rc::Rc::clone(estado);
    dados.on_perfil_salvar_confirmado(move || {
        let Some(ui) = ui_fraca.upgrade() else { return };
        let dados = ui.global::<Dados>();
        let nome = dados.get_perfil_nome_texto().to_string();
        let mut est = estado_cb.borrow_mut();
        match est.config.salvar_perfil_modulos(&nome) {
            Ok(()) => {
                crate::callbacks_atualizacao::salvar_config(&mut est);
                dados.set_perfil_dialogo_visivel(false);
                montar_modelo(&ui, &est);
            }
            Err(erro) => {
                use gt_core::perfis_modulos::ErroPerfilModulos;
                let chave = match erro {
                    ErroPerfilModulos::NomeInvalido => "PERFIL_ERRO_NOME",
                    ErroPerfilModulos::NomeRepetido => "PERFIL_ERRO_REPETIDO",
                    ErroPerfilModulos::LimiteExcedido => "PERFIL_ERRO_MAXIMO",
                    ErroPerfilModulos::ConjuntoIdentico => "PERFIL_ERRO_IDENTICO",
                };
                let titulo = txt(&est, "PERFIL_SALVAR_TITULO");
                let mensagem = txt(&est, chave);
                dados.set_perfil_dialogo_visivel(false);
                crate::dialogos::abrir_aviso(&ui, &mut est, &titulo, &mensagem);
            }
        }
    });
    let ui_fraca = ui.as_weak();
    dados.on_perfil_cancelar(move || {
        if let Some(ui) = ui_fraca.upgrade() {
            ui.global::<Dados>().set_perfil_dialogo_visivel(false);
        }
    });
}

