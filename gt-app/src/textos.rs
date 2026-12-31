//! Traducao de valores canonicos da plataforma para exibicao no idioma ativo.

use gt_core::idioma::{self, Idioma, dominio, erros, telas};
use gt_core::processo::ProcessoLeitura;

/// Traduz um valor conhecido; valor desconhecido passa direto.
fn mapear(idioma: Idioma, valor: &str, pares: &[(&str, &str)]) -> String {
    for (origem, chave) in pares {
        if valor == *origem {
            return idioma::texto(idioma, chave).to_string();
        }
    }
    valor.to_string()
}

/// Estado de um processo.
pub fn status_processo(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Em execução", dominio::DOM_STATUS_EM_EXECUCAO),
            ("Não respondendo", dominio::DOM_STATUS_NAO_RESPONDENDO),
        ],
    )
}

/// Prioridade de um processo ou rotulo do menu de contexto.
pub fn prioridade(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Baixa", dominio::DOM_PRIORIDADE_BAIXA),
            ("Abaixo do normal", dominio::DOM_PRIORIDADE_ABAIXO_NORMAL),
            ("Normal", dominio::DOM_PRIORIDADE_NORMAL),
            ("Acima do normal", dominio::DOM_PRIORIDADE_ACIMA_NORMAL),
            ("Alta", dominio::DOM_PRIORIDADE_ALTA),
            ("Tempo real", dominio::DOM_PRIORIDADE_TEMPO_REAL),
        ],
    )
}

/// Estado de um servico do Windows.
pub fn status_servico(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Em execução", dominio::DOM_STATUS_EM_EXECUCAO),
            ("Parado", dominio::DOM_STATUS_PARADO),
            ("Pausado", dominio::DOM_STATUS_PAUSADO),
            ("Iniciando", dominio::DOM_STATUS_INICIANDO),
            ("Parando", dominio::DOM_STATUS_PARANDO),
            ("Continuando", dominio::DOM_STATUS_CONTINUANDO),
            ("Pausando", dominio::DOM_STATUS_PAUSANDO),
            ("Desconhecido", dominio::DOM_STATUS_DESCONHECIDO),
        ],
    )
}

/// Tipo de inicio de um servico.
pub fn tipo_inicio(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Inicialização", dominio::DOM_TIPO_INICIO_INICIALIZACAO),
            ("Sistema", dominio::DOM_TIPO_INICIO_SISTEMA),
            ("Automático", dominio::DOM_TIPO_INICIO_AUTOMATICO),
            ("Automático (atraso)", dominio::DOM_TIPO_INICIO_AUTOMATICO_ATRASO),
            ("Manual", dominio::DOM_TIPO_INICIO_MANUAL),
            ("Desabilitado", dominio::DOM_TIPO_INICIO_DESABILITADO),
            ("Desconhecido", dominio::DOM_STATUS_DESCONHECIDO),
        ],
    )
}

/// Conta de execucao de um servico.
pub fn conta(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Sistema local", dominio::DOM_CONTA_SISTEMA_LOCAL),
            ("Serviço local", dominio::DOM_CONTA_SERVICO_LOCAL),
            ("Serviço de rede", dominio::DOM_CONTA_SERVICO_REDE),
        ],
    )
}

/// Estado de uma sessao do Windows.
pub fn status_sessao(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Em execução", dominio::DOM_STATUS_EM_EXECUCAO),
            ("Conectando", dominio::DOM_STATUS_CONECTANDO),
            ("Observada", dominio::DOM_STATUS_OBSERVADA),
            ("Desconectado", dominio::DOM_STATUS_DESCONECTADO),
            ("Ociosa", dominio::DOM_STATUS_OCIOSA),
            ("Ouvindo", dominio::DOM_STATUS_OUVINDO),
            ("Reiniciando", dominio::DOM_STATUS_REINICIANDO),
            ("Encerrando", dominio::DOM_STATUS_ENCERRANDO),
            ("Iniciando", dominio::DOM_STATUS_INICIANDO),
            ("Desconhecido", dominio::DOM_STATUS_DESCONHECIDO),
        ],
    )
}

/// Habilitado ou desabilitado, usado em inicializacao e virtualizacao.
pub fn habilitado(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Habilitado", dominio::DOM_STATUS_HABILITADO),
            ("Desabilitado", dominio::DOM_STATUS_DESABILITADO),
        ],
    )
}

/// Impacto na inicializacao.
pub fn impacto_inicio(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Não medido(a)", dominio::DOM_IMPACTO_NAO_MEDIDO),
            ("Nenhum", dominio::DOM_IMPACTO_NENHUM),
        ],
    )
}

/// Estado da assinatura digital de um arquivo.
pub fn assinatura(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("Não disponível", dominio::DOM_ASSINATURA_NAO_DISPONIVEL),
            ("Sem assinatura", dominio::DOM_ASSINATURA_SEM),
            ("Válida", dominio::DOM_ASSINATURA_VALIDA),
            ("Inválida ou não verificada", dominio::DOM_ASSINATURA_INVALIDA),
        ],
    )
}

/// Tipo do disco; SSD, HDD e NVMe sao siglas e ficam iguais.
pub fn tipo_disco(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[("Desconhecido", dominio::DOM_STATUS_DESCONHECIDO)],
    )
}

/// Conta de usuario de um processo.
pub fn usuario(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[
            ("SISTEMA", dominio::DOM_USUARIO_SISTEMA),
            ("SERVIÇO LOCAL", dominio::DOM_USUARIO_SERVICO_LOCAL),
            ("SERVIÇO DE REDE", dominio::DOM_USUARIO_SERVICO_REDE),
        ],
    )
}

/// Grupo de um processo; o prefixo de host de servico recebe traducao propria.
pub fn grupo(idioma: Idioma, valor: &str) -> String {
    if valor == "Host de Serviço" {
        return idioma::texto(idioma, dominio::DOM_HOST_SERVICO).to_string();
    }
    if let Some(servico) = valor.strip_prefix("Host de Serviço: ") {
        return idioma::formatar(idioma, dominio::DOM_HOST_SERVICO_COM, &[servico]);
    }
    valor.to_string()
}

/// Nome especial de processo gerado pelo proprio aplicativo.
pub fn nome_especial(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[("Interrupções do Sistema", dominio::DOM_PROC_INTERRUPCOES_SISTEMA)],
    )
}

/// Descricao especial de processo gerada pelo proprio aplicativo.
pub fn descricao_especial(idioma: Idioma, valor: &str) -> String {
    mapear(
        idioma,
        valor,
        &[(
            "Chamadas de procedimento deferidas e rotinas de serviço interrompidas",
            dominio::DOM_PROC_INTERRUPCOES_DESC,
        )],
    )
}

/// Traduz um detalhe de erro do driver PawnIO quando reconhecido.
fn detalhe_sensor(idioma: Idioma, texto: &str) -> String {
    let sem_driver = "nao foi possivel abrir o dispositivo PawnIO (erro ";
    if let Some(resto) = texto.strip_prefix(sem_driver) {
        if let Some(codigo) = resto.strip_suffix(')') {
            return idioma::formatar(idioma, dominio::DOM_ERRO_SENSOR_SEM_DRIVER, &[codigo]);
        }
    }
    let carregamento = "o modulo PawnIO nao carregou (erro ";
    if let Some(resto) = texto.strip_prefix(carregamento) {
        if let Some(codigo) = resto.strip_suffix(')') {
            return idioma::formatar(idioma, dominio::DOM_ERRO_SENSOR_CARREGAMENTO, &[codigo]);
        }
    }
    if let Some(resto) = texto.strip_prefix("a chamada ") {
        if let Some((funcao, codigo)) = resto.split_once(" ao PawnIO falhou (erro ") {
            if let Some(codigo) = codigo.strip_suffix(')') {
                return idioma::formatar(
                    idioma,
                    dominio::DOM_ERRO_SENSOR_EXECUCAO,
                    &[funcao, codigo],
                );
            }
        }
    }
    texto.to_string()
}

/// Traduz a mensagem de falha do amostrador de sensores.
pub fn mensagem_sensor(idioma: Idioma, mensagem: &str) -> String {
    if mensagem.is_empty() {
        return String::new();
    }
    let prefixo = "Não foi possível abrir a leitura de hardware: ";
    if let Some(detalhes) = mensagem.strip_prefix(prefixo) {
        let partes: Vec<String> = detalhes
            .split("; ")
            .map(|parte| match parte.strip_prefix("CPU: ") {
                Some(erro) => format!("CPU: {}", detalhe_sensor(idioma, erro)),
                None => detalhe_sensor(idioma, parte),
            })
            .collect();
        let detalhes = partes.join("; ");
        return idioma::formatar(idioma, erros::ERRO_SENSOR_HARDWARE, &[&detalhes]);
    }
    if mensagem.starts_with("A leitura de processador e placa mãe precisa do driver PawnIO") {
        return idioma::texto(idioma, telas::TEMP_AVISO_SEM_PAWNIO).to_string();
    }
    mensagem.to_string()
}

/// Busca em processo considerando tambem o texto exibido ja traduzido.
pub fn processo_corresponde_busca(
    item: &ProcessoLeitura,
    busca: &str,
    idioma: Idioma,
) -> bool {
    if item.corresponde_busca(busca) {
        return true;
    }
    let alvo = busca.trim().to_lowercase();
    if alvo.is_empty() {
        return true;
    }
    [
        status_processo(idioma, &item.status),
        usuario(idioma, &item.usuario),
        grupo(idioma, &item.grupo),
        prioridade(idioma, &item.prioridade),
        nome_especial(idioma, &item.nome_executavel),
        descricao_especial(idioma, &item.descricao),
    ]
    .iter()
    .any(|valor| valor.to_lowercase().contains(&alvo))
}

#[cfg(test)]
mod test {
    use super::*;

    // Estado e prioridade conhecidos recebem traducao; outro valor passa direto.
    #[test]
    fn mapeia_status_e_prioridade() {
        assert_eq!(status_processo(Idioma::Ingles, "Em execução"), "Running");
        assert_eq!(
            status_processo(Idioma::Espanhol, "Não respondendo"),
            "No responde"
        );
        assert_eq!(status_processo(Idioma::Chines, "Outro"), "Outro");
        assert_eq!(prioridade(Idioma::Ingles, "Tempo real"), "Realtime");
        assert_eq!(prioridade(Idioma::Portugues, "Normal"), "Normal");
    }

    // Servico, inicio, conta e sessao seguem o mesmo mapa.
    #[test]
    fn mapeia_servico_inicio_conta_e_sessao() {
        assert_eq!(status_servico(Idioma::Ingles, "Parado"), "Stopped");
        assert_eq!(
            tipo_inicio(Idioma::Espanhol, "Automático (atraso)"),
            "Automático (inicio retrasado)"
        );
        assert_eq!(conta(Idioma::Ingles, "Sistema local"), "Local System");
        assert_eq!(status_sessao(Idioma::Chines, "Ociosa"), "空闲");
        assert_eq!(habilitado(Idioma::Ingles, "Desabilitado"), "Disabled");
        assert_eq!(impacto_inicio(Idioma::Espanhol, "Nenhum"), "Ninguno");
        assert_eq!(assinatura(Idioma::Ingles, "Válida"), "Valid");
        assert_eq!(tipo_disco(Idioma::Ingles, "Desconhecido"), "Unknown");
        assert_eq!(tipo_disco(Idioma::Ingles, "SSD (NVMe)"), "SSD (NVMe)");
    }

    // Usuario, grupo e nomes especiais do proprio app.
    #[test]
    fn mapeia_usuario_grupo_e_especiais() {
        assert_eq!(usuario(Idioma::Ingles, "SISTEMA"), "SYSTEM");
        assert_eq!(
            grupo(Idioma::Espanhol, "Host de Serviço: Spooler"),
            "Host de servicio: Spooler"
        );
        assert_eq!(grupo(Idioma::Ingles, "Outro grupo"), "Outro grupo");
        assert_eq!(
            nome_especial(Idioma::Ingles, "Interrupções do Sistema"),
            "System interrupts"
        );
        assert_eq!(
            descricao_especial(Idioma::Chines, "Outra descricao"),
            "Outra descricao"
        );
    }

    // Falha de hardware traduz o texto principal e o erro conhecido do PawnIO.
    #[test]
    fn mensagem_de_sensor() {
        let original = "Não foi possível abrir a leitura de hardware: CPU: nao foi possivel abrir o dispositivo PawnIO (erro 5)";
        assert_eq!(
            mensagem_sensor(Idioma::Ingles, original),
            "Could not open the hardware readings: CPU: could not open the PawnIO device (error 5)"
        );
        assert_eq!(
            mensagem_sensor(Idioma::Portugues, original),
            "Não foi possível abrir a leitura de hardware: CPU: não foi possível abrir o dispositivo PawnIO (erro 5)"
        );
        assert_eq!(mensagem_sensor(Idioma::Ingles, ""), "");
        assert_eq!(
            mensagem_sensor(Idioma::Ingles, "texto desconhecido"),
            "texto desconhecido"
        );
    }

    // A busca encontra pelo texto traduzido, como Running em ingles.
    #[test]
    fn busca_usa_texto_traduzido() {
        let item = ProcessoLeitura {
            pid: 10,
            usuario: "SISTEMA".to_string(),
            status: "Em execução".to_string(),
            grupo: "Host de Serviço: Spooler".to_string(),
            ..Default::default()
        };
        assert!(processo_corresponde_busca(&item, "Running", Idioma::Ingles));
        assert!(processo_corresponde_busca(&item, "Spooler", Idioma::Ingles));
        assert!(processo_corresponde_busca(&item, "system", Idioma::Ingles));
        assert!(!processo_corresponde_busca(&item, "parado", Idioma::Ingles));
    }
}
