//! Ordenação das listas das páginas pelo cabeçalho clicado.

use std::collections::HashMap;

use gt_core::historico_aplicativos::ItemHistoricoAplicativo;
use gt_core::idioma::Idioma;
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::ProcessoLeitura;

use crate::textos;

/// Coluna e direção escolhidas numa página.
#[derive(Debug, Clone, PartialEq)]
pub struct OrdenacaoPagina {
    /// Nome da coluna ativa, como cpu ou memoria.
    pub coluna: String,
    /// Verdadeiro quando a ordem é da maior para a menor.
    pub decrescente: bool,
}

impl OrdenacaoPagina {
    /// Ordem inicial de uma página, igual ao comportamento sem clique no cabeçalho.
    pub fn padrao(coluna: &str, decrescente: bool) -> Self {
        Self {
            coluna: coluna.to_string(),
            decrescente,
        }
    }

    /// Alterna para a coluna clicada, invertendo a direção quando ela já é a ativa.
    pub fn alternar(&mut self, coluna: &str, padrao_decrescente: bool) {
        let (nova_coluna, nova_decrescente) =
            proxima_ordem(&self.coluna, self.decrescente, coluna, padrao_decrescente);
        self.coluna = nova_coluna;
        self.decrescente = nova_decrescente;
    }
}

/// Próxima coluna e direção ao clicar num cabeçalho.
pub fn proxima_ordem(
    atual: &str,
    atual_decrescente: bool,
    clicada: &str,
    padrao_decrescente: bool,
) -> (String, bool) {
    if atual == clicada {
        (clicada.to_string(), !atual_decrescente)
    } else {
        (clicada.to_string(), padrao_decrescente)
    }
}

/// Uso somado de uma sessão de usuário, para ordenar a página Usuários.
#[derive(Debug, Clone, Copy, Default)]
pub struct AgregadoUso {
    /// Quantidade de processos da sessão.
    pub quantidade: i32,
    /// Soma do percentual de CPU dos processos da sessão.
    pub cpu: f64,
    /// Soma da memória dos processos da sessão.
    pub memoria: i64,
    /// Soma do disco dos processos da sessão.
    pub disco: f64,
    /// Soma da rede dos processos da sessão.
    pub rede: f64,
}

// Nome de comparação de um processo, amigável com reserva para o executável.
fn nome_processo(item: &ProcessoLeitura) -> String {
    if item.nome_amigavel.is_empty() {
        item.nome_executavel.to_lowercase()
    } else {
        item.nome_amigavel.to_lowercase()
    }
}

// Aplica a direção escolhida à comparação principal da coluna.
fn aplicar_direcao(principal: std::cmp::Ordering, decrescente: bool) -> std::cmp::Ordering {
    if decrescente {
        principal.reverse()
    } else {
        principal
    }
}

/// Ordena os processos exibidos pela coluna escolhida.
pub fn ordenar_processos(
    itens: &mut [&ProcessoLeitura],
    ordem: &OrdenacaoPagina,
    idioma: Idioma,
) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "status" => textos::status_processo(idioma, &a.status)
                .cmp(&textos::status_processo(idioma, &b.status)),
            "cpu" => a.cpu_percentual.total_cmp(&b.cpu_percentual),
            "memoria" => a.memoria_bytes.cmp(&b.memoria_bytes),
            "disco" => a.disco_bytes_por_segundo.total_cmp(&b.disco_bytes_por_segundo),
            "rede" => a.rede_bytes_por_segundo.total_cmp(&b.rede_bytes_por_segundo),
            "gpu_memoria" => a.gpu_memoria_bytes.cmp(&b.gpu_memoria_bytes),
            "gpu_motor" => a.gpu_motor_percentual.total_cmp(&b.gpu_motor_percentual),
            _ => nome_processo(a).cmp(&nome_processo(b)),
        };
        aplicar_direcao(principal, ordem.decrescente).then_with(|| nome_processo(a).cmp(&nome_processo(b)))
    });
}

/// Ordena os detalhes exibidos pela coluna escolhida.
pub fn ordenar_detalhes(itens: &mut [&ProcessoLeitura], ordem: &OrdenacaoPagina, idioma: Idioma) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "pid" => a.pid.cmp(&b.pid),
            "status" => textos::status_processo(idioma, &a.status)
                .cmp(&textos::status_processo(idioma, &b.status)),
            "usuario" => textos::usuario(idioma, &a.usuario).cmp(&textos::usuario(idioma, &b.usuario)),
            "cpu" => a.cpu_percentual.total_cmp(&b.cpu_percentual),
            "memoria" => a.memoria_privada_bytes.cmp(&b.memoria_privada_bytes),
            "arquitetura" => a.arquitetura.cmp(&b.arquitetura),
            "descricao" => a.descricao.to_lowercase().cmp(&b.descricao.to_lowercase()),
            _ => a.nome_executavel.to_lowercase().cmp(&b.nome_executavel.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.nome_executavel.to_lowercase().cmp(&b.nome_executavel.to_lowercase()))
    });
}

// Nome de comparação de um aplicativo do histórico.
fn nome_historico(item: &ItemHistoricoAplicativo) -> String {
    if item.nome_exibicao.is_empty() {
        item.nome.to_lowercase()
    } else {
        item.nome_exibicao.to_lowercase()
    }
}

/// Ordena o histórico exibido pela coluna escolhida.
pub fn ordenar_historico(itens: &mut [&ItemHistoricoAplicativo], ordem: &OrdenacaoPagina) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "cpu" => a.cpu_segundos.total_cmp(&b.cpu_segundos),
            "rede" => a.bytes_rede().cmp(&b.bytes_rede()),
            "notificacoes" => a.bytes_notificacoes.cmp(&b.bytes_notificacoes),
            _ => nome_historico(a).cmp(&nome_historico(b)),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| nome_historico(a).cmp(&nome_historico(b)))
    });
}

/// Ordena a inicialização exibida pela coluna escolhida.
pub fn ordenar_inicializacao(
    itens: &mut [&ItemInicializacao],
    ordem: &OrdenacaoPagina,
    idioma: Idioma,
) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "fornecedor" => a.fornecedor.to_lowercase().cmp(&b.fornecedor.to_lowercase()),
            "status" => textos::habilitado(idioma, &a.status).cmp(&textos::habilitado(idioma, &b.status)),
            "impacto" => textos::impacto_inicio(idioma, &a.impacto)
                .cmp(&textos::impacto_inicio(idioma, &b.impacto)),
            _ => a.nome.to_lowercase().cmp(&b.nome.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()))
    });
}

/// Ordena os serviços exibidos pela coluna escolhida.
pub fn ordenar_servicos(itens: &mut [&ItemServico], ordem: &OrdenacaoPagina, idioma: Idioma) {
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "pid" => a.pid.cmp(&b.pid),
            "descricao" => a.descricao.to_lowercase().cmp(&b.descricao.to_lowercase()),
            "status" => textos::status_servico(idioma, &a.status)
                .cmp(&textos::status_servico(idioma, &b.status)),
            "tipo_inicio" => textos::tipo_inicio(idioma, &a.tipo_inicio)
                .cmp(&textos::tipo_inicio(idioma, &b.tipo_inicio)),
            "conta" => textos::conta(idioma, &a.conta).cmp(&textos::conta(idioma, &b.conta)),
            "grupo" => a.grupo.to_lowercase().cmp(&b.grupo.to_lowercase()),
            _ => a.nome.to_lowercase().cmp(&b.nome.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()))
    });
}

/// Ordena as sessões exibidas pelo uso agregado da sessão.
pub fn ordenar_usuarios(
    itens: &mut [&SessaoUsuario],
    agregados: &HashMap<i32, AgregadoUso>,
    ordem: &OrdenacaoPagina,
    idioma: Idioma,
) {
    if ordem.coluna.is_empty() {
        return;
    }
    let uso = |sessao: &SessaoUsuario| agregados.get(&sessao.sessao_id).copied().unwrap_or_default();
    itens.sort_by(|a, b| {
        let principal = match ordem.coluna.as_str() {
            "status" => textos::status_sessao(idioma, &a.status)
                .cmp(&textos::status_sessao(idioma, &b.status)),
            "cpu" => uso(a).cpu.total_cmp(&uso(b).cpu),
            "memoria" => uso(a).memoria.cmp(&uso(b).memoria),
            "disco" => uso(a).disco.total_cmp(&uso(b).disco),
            "rede" => uso(a).rede.total_cmp(&uso(b).rede),
            _ => a.usuario.to_lowercase().cmp(&b.usuario.to_lowercase()),
        };
        aplicar_direcao(principal, ordem.decrescente)
            .then_with(|| a.usuario.to_lowercase().cmp(&b.usuario.to_lowercase()))
    });
}

#[cfg(test)]
mod test {
    use super::*;
    use gt_core::historico_aplicativos::{ItemHistoricoAplicativo, TipoAplicativoHistorico};
    use gt_core::paginas::{ItemServico, SessaoUsuario};
    use gt_core::processo::ProcessoLeitura;
    use std::collections::HashMap;

    // Processo de teste com o campo escolhido preenchido.
    fn processo(nome: &str, pid: u32) -> ProcessoLeitura {
        let mut item = ProcessoLeitura::default();
        item.pid = pid;
        item.nome_amigavel = nome.to_string();
        item.nome_executavel = nome.to_string();
        item
    }

    // Primeira escolha usa a direção padrão da coluna; repetir na mesma coluna alterna.
    #[test]
    fn proxima_ordem_estreia_e_alterna() {
        assert_eq!(
            proxima_ordem("memoria", true, "cpu", true),
            ("cpu".to_string(), true)
        );
        assert_eq!(
            proxima_ordem("cpu", true, "cpu", true),
            ("cpu".to_string(), false)
        );
        assert_eq!(
            proxima_ordem("cpu", true, "nome", false),
            ("nome".to_string(), false)
        );
    }

    // Processos ordenam por CPU descendente, com o nome desempatando.
    #[test]
    fn ordenar_processos_por_cpu() {
        let mut baixo = processo("baixo", 2);
        baixo.cpu_percentual = 1.0;
        let mut alto = processo("alto", 1);
        alto.cpu_percentual = 9.0;
        let mut itens: Vec<&ProcessoLeitura> = vec![&baixo, &alto];
        let ordem = OrdenacaoPagina {
            coluna: "cpu".to_string(),
            decrescente: true,
        };
        ordenar_processos(&mut itens, &ordem, gt_core::idioma::Idioma::Portugues);
        assert_eq!(itens[0].pid, 1);
        assert_eq!(itens[1].pid, 2);
    }

    // Serviços ordenam por PID quando o cabeçalho de PID é escolhido.
    #[test]
    fn ordenar_servicos_por_pid() {
        let mut maior = ItemServico::default();
        maior.nome = "svc-maior".to_string();
        maior.pid = 500;
        let mut menor = ItemServico::default();
        menor.nome = "svc-menor".to_string();
        menor.pid = 40;
        let mut itens: Vec<&ItemServico> = vec![&maior, &menor];
        let ordem = OrdenacaoPagina {
            coluna: "pid".to_string(),
            decrescente: false,
        };
        ordenar_servicos(&mut itens, &ordem, gt_core::idioma::Idioma::Portugues);
        assert_eq!(itens[0].pid, 40);
    }

    // Histórico ordena pela soma de rede enviada e recebida.
    #[test]
    fn ordenar_historico_por_rede() {
        let base = ItemHistoricoAplicativo {
            chave: String::new(),
            nome: String::new(),
            nome_exibicao: String::new(),
            tipo: TipoAplicativoHistorico::Pacote,
            caminho_imagem: String::new(),
            cpu_segundos: 0.0,
            bytes_enviados: 0,
            bytes_recebidos: 0,
            bytes_notificacoes: 0,
        };
        let mut pouco = base.clone();
        pouco.nome = "pouco".to_string();
        pouco.bytes_recebidos = 10;
        let mut muito = base;
        muito.nome = "muito".to_string();
        muito.bytes_enviados = 90;
        muito.bytes_recebidos = 90;
        let mut itens: Vec<&ItemHistoricoAplicativo> = vec![&pouco, &muito];
        let ordem = OrdenacaoPagina {
            coluna: "rede".to_string(),
            decrescente: true,
        };
        ordenar_historico(&mut itens, &ordem);
        assert_eq!(itens[0].nome, "muito");
    }

    // Usuários ordenam pelo uso agregado da sessão, não pela ordem da coleta.
    #[test]
    fn ordenar_usuarios_usa_agregado() {
        let leve = SessaoUsuario {
            usuario: "leve".to_string(),
            ..Default::default()
        };
        let pesada = SessaoUsuario {
            sessao_id: 7,
            usuario: "pesada".to_string(),
            ..Default::default()
        };
        let mut agregados: HashMap<i32, AgregadoUso> = HashMap::new();
        agregados.insert(
            7,
            AgregadoUso {
                quantidade: 3,
                cpu: 42.0,
                memoria: 0,
                disco: 0.0,
                rede: 0.0,
            },
        );
        let mut itens: Vec<&SessaoUsuario> = vec![&leve, &pesada];
        let ordem = OrdenacaoPagina {
            coluna: "cpu".to_string(),
            decrescente: true,
        };
        ordenar_usuarios(&mut itens, &agregados, &ordem, gt_core::idioma::Idioma::Portugues);
        assert_eq!(itens[0].usuario, "pesada");
    }

    // Sem clique no cabeçalho, usuários ficam na ordem da coleta, como antes.
    #[test]
    fn ordenar_usuarios_sem_coluna_mantem_ordem() {
        let zelia = SessaoUsuario {
            sessao_id: 1,
            usuario: "zelia".to_string(),
            ..Default::default()
        };
        let ana = SessaoUsuario {
            sessao_id: 2,
            usuario: "ana".to_string(),
            ..Default::default()
        };
        let agregados: HashMap<i32, AgregadoUso> = HashMap::new();
        let mut itens: Vec<&SessaoUsuario> = vec![&zelia, &ana];
        let ordem = OrdenacaoPagina::padrao("", false);
        ordenar_usuarios(&mut itens, &agregados, &ordem, gt_core::idioma::Idioma::Portugues);
        assert_eq!(itens[0].usuario, "zelia");
    }
}
