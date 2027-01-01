//! Decisao de abertura do aplicativo e limpeza da integracao com o Windows.

use gt_core::configuracao::Configuracao;
use gt_core::idioma::Idioma;
use gt_platform::{abertura_sem_admin, diagnostico, elevacao, substituto_taskmgr};

/// O que fazer depois de decidir como o aplicativo foi iniciado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoAbertura {
    /// Mostrar a janela normalmente.
    AbrirJanela,
    /// A tarefa agendada ja foi pedida; encerrar o iniciador.
    IniciarTarefaEEnd,
    /// Pedir permissao ao Windows ou encerrar apos a tentativa.
    PedirPermissaoEEnd,
}

/// Decide a abertura a partir da elevacao, da preferencia, da pasta e da tarefa.
pub fn decidir(
    elevado: bool,
    preferencia: bool,
    disponivel: bool,
    tarefa_confere: bool,
) -> AcaoAbertura {
    if elevado {
        return AcaoAbertura::AbrirJanela;
    }
    if preferencia && disponivel && tarefa_confere {
        AcaoAbertura::IniciarTarefaEEnd
    } else {
        AcaoAbertura::PedirPermissaoEEnd
    }
}

/// Verdadeiro quando a janela foi aberta pela tarefa agendada.
fn veio_da_tarefa() -> bool {
    std::env::args()
        .skip(1)
        .any(|arg| arg == abertura_sem_admin::ARGUMENTO_TAREFA)
}

/// Atende o modo oculto chamado pelo desinstalador, sem abrir janela.
pub fn limpar_se_pedido() -> Option<i32> {
    if !std::env::args()
        .skip(1)
        .any(|arg| arg == "--limpar-integracao")
    {
        return None;
    }
    executar_limpeza();
    Some(0)
}

/// Remove a tarefa agendada e a substituicao do Gerenciador de Tarefas quando sao nossas.
fn executar_limpeza() {
    if abertura_sem_admin::tarefa_existe() {
        match abertura_sem_admin::remover_tarefa() {
            Ok(()) => diagnostico::registrar("Desinstalacao", "tarefa agendada removida"),
            Err(erro) => diagnostico::registrar(
                "Desinstalacao",
                &format!("nao foi possivel remover a tarefa agendada: {erro}"),
            ),
        }
    } else {
        diagnostico::registrar("Desinstalacao", "nenhuma tarefa agendada para remover");
    }
    match std::env::current_exe() {
        Ok(exe) => match substituto_taskmgr::desativar(&exe) {
            Ok(true) => diagnostico::registrar(
                "Desinstalacao",
                "substituicao do Gerenciador de Tarefas removida",
            ),
            Ok(false) => diagnostico::registrar(
                "Desinstalacao",
                "substituicao do Gerenciador de Tarefas nao era deste executavel",
            ),
            Err(erro) => diagnostico::registrar(
                "Desinstalacao",
                &format!("nao foi possivel remover a substituicao: {erro}"),
            ),
        },
        Err(erro) => diagnostico::registrar(
            "Desinstalacao",
            &format!("nao foi possivel descobrir o executavel: {erro}"),
        ),
    }
}

/// Prepara a abertura: tarefa agendada, criacao da tarefa ou pedido de permissao.
pub fn preparar(config: &Configuracao, idioma: Idioma) -> AcaoAbertura {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(erro) => {
            diagnostico::registrar(
                "Abertura",
                &format!("nao foi possivel descobrir o executavel: {erro}"),
            );
            return pedir_permissao(idioma);
        }
    };
    let elevado = elevacao::processo_elevado();
    let disponivel = abertura_sem_admin::disponivel(&exe);
    let tarefa_confere = disponivel && abertura_sem_admin::tarefa_ativa(&exe);
    match decidir(
        elevado,
        config.abrir_sem_pedir_admin,
        disponivel,
        tarefa_confere,
    ) {
        AcaoAbertura::AbrirJanela => {
            if elevado
                && config.abrir_sem_pedir_admin
                && disponivel
                && !veio_da_tarefa()
            {
                match abertura_sem_admin::criar_tarefa(&exe) {
                    Ok(()) => diagnostico::registrar(
                        "Abertura",
                        "tarefa agendada criada ou atualizada",
                    ),
                    Err(erro) => diagnostico::registrar(
                        "Abertura",
                        &format!("nao foi possivel criar a tarefa agendada: {erro}"),
                    ),
                }
            }
            AcaoAbertura::AbrirJanela
        }
        AcaoAbertura::IniciarTarefaEEnd => match abertura_sem_admin::iniciar_tarefa() {
            Ok(()) => {
                diagnostico::registrar("Abertura", "tarefa agendada iniciada");
                AcaoAbertura::IniciarTarefaEEnd
            }
            Err(erro) => {
                diagnostico::registrar(
                    "Abertura",
                    &format!("nao foi possivel iniciar a tarefa agendada: {erro}"),
                );
                pedir_permissao(idioma)
            }
        },
        AcaoAbertura::PedirPermissaoEEnd => pedir_permissao(idioma),
    }
}

/// Pede ao Windows para reabrir o aplicativo como administrador.
fn pedir_permissao(idioma: Idioma) -> AcaoAbertura {
    match elevacao::reabrir_elevado() {
        Ok(()) => AcaoAbertura::PedirPermissaoEEnd,
        Err(erro) => {
            elevacao::avisar_erro(&erro, idioma);
            AcaoAbertura::PedirPermissaoEEnd
        }
    }
}

#[cfg(test)]
mod test {
    use super::{decidir, AcaoAbertura};

    // Processo ja elevado abre a janela direto, mesmo com tarefa configurada.
    #[test]
    fn elevado_abre_janela() {
        assert_eq!(
            decidir(true, true, true, true),
            AcaoAbertura::AbrirJanela
        );
    }

    // Sem elevacao, com preferencia ligada e tarefa conferindo, a tarefa e iniciada.
    #[test]
    fn nao_elevado_usa_tarefa_quando_tudo_confere() {
        assert_eq!(
            decidir(false, true, true, true),
            AcaoAbertura::IniciarTarefaEEnd
        );
    }

    // Preferencia desligada, pasta portatil ou tarefa ausente pedem permissao.
    #[test]
    fn sem_tarefa_ou_desligado_pede_permissao() {
        assert_eq!(
            decidir(false, false, true, true),
            AcaoAbertura::PedirPermissaoEEnd
        );
        assert_eq!(
            decidir(false, true, false, true),
            AcaoAbertura::PedirPermissaoEEnd
        );
        assert_eq!(
            decidir(false, true, true, false),
            AcaoAbertura::PedirPermissaoEEnd
        );
    }
}
