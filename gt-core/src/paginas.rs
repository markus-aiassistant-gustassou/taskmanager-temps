//! Modelos e traducoes das paginas Inicializacao, Usuarios e Servicos.

/// Item da pagina Aplicativos de inicializacao.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemInicializacao {
    /// Nome exibido do item.
    pub nome: String,
    /// Fornecedor resolvido pelo editor do arquivo apontado.
    pub fornecedor: String,
    /// Habilitado ou Desabilitado.
    pub status: String,
    /// Impacto estimado; o app mantem o texto padrao.
    pub impacto: String,
    /// Verdadeiro quando o item esta habilitado.
    pub habilitado: bool,
    /// Origem: Usuario, Computador ou Computador (32 bits).
    pub origem: String,
    /// Chave unica usada para atualizar a lista.
    pub chave: String,
    /// Caminho do arquivo ou executavel.
    pub caminho: String,
    /// Linha de comando ou caminho do atalho.
    pub comando: String,
    /// Verdadeiro quando o item vem de um atalho .lnk.
    pub eh_atalho: bool,
}

impl Default for ItemInicializacao {
    /// Valores iniciais iguais aos da versao C#.
    fn default() -> Self {
        Self {
            nome: String::new(),
            fornecedor: String::new(),
            status: String::new(),
            impacto: "Não medido(a)".to_string(),
            habilitado: false,
            origem: String::new(),
            chave: String::new(),
            caminho: String::new(),
            comando: String::new(),
            eh_atalho: false,
        }
    }
}

/// Item da pagina Servicos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemServico {
    /// Nome interno do servico.
    pub nome: String,
    /// Descricao localizada do servico.
    pub descricao: String,
    /// PID hospedeiro, ou zero.
    pub pid: i32,
    /// Estado traduzido.
    pub status: String,
    /// Grupo do servico no registro.
    pub grupo: String,
    /// Tipo de inicio traduzido.
    pub tipo_inicio: String,
    /// Conta de execucao traduzida.
    pub conta: String,
    /// Verdadeiro quando esta em execucao.
    pub em_execucao: bool,
    /// Nome de exibicao.
    pub nome_exibicao: String,
    /// Verdadeiro quando a acao iniciar parece aplicavel.
    pub pode_iniciar: bool,
    /// Verdadeiro quando a acao parar parece aplicavel.
    pub pode_parar: bool,
    /// Verdadeiro quando a acao reiniciar parece aplicavel.
    pub pode_reiniciar: bool,
}

/// Uma sessao interativa do Windows lida pelas APIs WTS.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessaoWindows {
    /// Identificador da sessao.
    pub id: u32,
    /// Nome do usuario da sessao.
    pub usuario: String,
    /// Dominio da conta.
    pub dominio: String,
    /// Codigo WTS_CONNECTSTATE_CLASS.
    pub estado_codigo: u32,
    /// Verdadeiro quando e a sessao deste processo.
    pub atual: bool,
}

/// Linha da pagina Usuarios.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessaoUsuario {
    /// Usuario exibido, capitalizado ou completo conforme a configuracao.
    pub usuario: String,
    /// Nome cru da conta, sem capitalizacao nem traducao, para conferir a sessao.
    pub usuario_bruto: String,
    /// Dominio da conta.
    pub dominio: String,
    /// Estado traduzido.
    pub status: String,
    /// Codigo WTS de estado.
    pub estado_codigo: u32,
    /// Verdadeiro quando e a sessao atual.
    pub atual: bool,
    /// Uso de CPU agregado da sessao.
    pub cpu_percentual: f64,
    /// Memoria agregada da sessao em bytes.
    pub memoria_bytes: i64,
    /// Disco agregado em bytes por segundo.
    pub disco_bytes_por_segundo: f64,
    /// Rede agregada em bytes por segundo.
    pub rede_bytes_por_segundo: f64,
    /// Identificador da sessao.
    pub sessao_id: i32,
    /// Quantidade de processos da sessao.
    pub processos: i32,
}

/// Traduz o estado de um servico do Windows.
pub fn traduzir_estado_servico(estado: u32) -> &'static str {
    match estado {
        4 => "Em execução",
        1 => "Parado",
        7 => "Pausado",
        2 => "Iniciando",
        3 => "Parando",
        5 => "Continuando",
        6 => "Pausando",
        _ => "Desconhecido",
    }
}

/// Traduz o tipo de inicio de um servico a partir de Start e DelayedAutostart.
pub fn traduzir_tipo_inicio(inicio: i32, atraso: i32) -> String {
    match inicio {
        0 => "Inicialização".to_string(),
        1 => "Sistema".to_string(),
        2 => {
            if atraso == 1 {
                "Automático (atraso)".to_string()
            } else {
                "Automático".to_string()
            }
        }
        3 => "Manual".to_string(),
        4 => "Desabilitado".to_string(),
        _ => "Desconhecido".to_string(),
    }
}

/// Traduz a conta de execucao de um servico.
pub fn traduzir_conta(conta: Option<&str>) -> String {
    let Some(conta) = conta else {
        return String::new();
    };
    let limpa = conta.trim();
    if limpa.is_empty() {
        return String::new();
    }
    if limpa.eq_ignore_ascii_case("LocalSystem") {
        return "Sistema local".to_string();
    }
    if limpa.eq_ignore_ascii_case(r"NT AUTHORITY\LocalService") {
        return "Serviço local".to_string();
    }
    if limpa.eq_ignore_ascii_case(r"NT AUTHORITY\NetworkService") {
        return "Serviço de rede".to_string();
    }
    if limpa.starts_with(r".\") {
        return limpa[2..].to_string();
    }
    limpa.to_string()
}

/// Traduz o estado de uma sessao WTS.
pub fn traduzir_estado_sessao(codigo: u32) -> &'static str {
    match codigo {
        0 => "Em execução",
        1 | 2 => "Conectando",
        3 => "Observada",
        4 => "Desconectado",
        5 => "Ociosa",
        6 => "Ouvindo",
        7 => "Reiniciando",
        8 => "Encerrando",
        9 => "Iniciando",
        _ => "Desconhecido",
    }
}

/// Deixa a primeira letra maiuscula e o resto como veio.
pub fn capitalizar_primeira(texto: &str) -> String {
    let mut chars = texto.chars();
    match chars.next() {
        None => String::new(),
        Some(primeiro) => {
            let mut saida = primeiro.to_uppercase().collect::<String>();
            saida.push_str(chars.as_str());
            saida
        }
    }
}

/// Usuario exibido na pagina Usuarios, curto ou completo conforme a configuracao.
pub fn nome_usuario_sessao(dominio: &str, usuario: &str, nome_completo: bool) -> String {
    if nome_completo {
        return crate::calculos::nome_conta_exibicao(dominio, usuario, true);
    }
    capitalizar_primeira(usuario)
}

#[cfg(test)]
mod test {
    use super::*;

    // Traducoes de tipo de inicio seguem o C#.
    #[test]
    fn tipo_inicio() {
        assert_eq!(traduzir_tipo_inicio(2, 0), "Automático");
        assert!(traduzir_tipo_inicio(2, 1).contains("atraso"));
        assert_eq!(traduzir_tipo_inicio(3, 0), "Manual");
        assert_eq!(traduzir_tipo_inicio(4, 0), "Desabilitado");
        assert_eq!(traduzir_tipo_inicio(1, 0), "Sistema");
        assert_eq!(traduzir_tipo_inicio(0, 0), "Inicialização");
        assert_eq!(traduzir_tipo_inicio(99, 0), "Desconhecido");
    }

    // Traducoes de conta de servico seguem o C#.
    #[test]
    fn contas() {
        assert_eq!(traduzir_conta(Some("LocalSystem")), "Sistema local");
        assert_eq!(
            traduzir_conta(Some(r"NT AUTHORITY\LocalService")),
            "Serviço local"
        );
        assert_eq!(
            traduzir_conta(Some(r"NT AUTHORITY\NetworkService")),
            "Serviço de rede"
        );
        assert_eq!(traduzir_conta(Some(r".\ContaX")), "ContaX");
        assert_eq!(traduzir_conta(Some("  ")), "");
        assert_eq!(traduzir_conta(None), "");
    }

    // Estados de sessao e de servico seguem o C#.
    #[test]
    fn estados() {
        assert_eq!(traduzir_estado_sessao(0), "Em execução");
        assert_eq!(traduzir_estado_sessao(4), "Desconectado");
        assert_eq!(traduzir_estado_servico(4), "Em execução");
        assert_eq!(traduzir_estado_servico(1), "Parado");
    }

    // Nome de usuario curto capitaliza a primeira letra.
    #[test]
    fn usuario_exibido() {
        assert_eq!(capitalizar_primeira("pessoa"), "Pessoa");
        assert_eq!(capitalizar_primeira(""), "");
        assert_eq!(nome_usuario_sessao("", "pessoa", false), "Pessoa");
        assert_eq!(nome_usuario_sessao("DESKTOP-X", "pessoa", true), r"DESKTOP-X\pessoa");
    }
}
