//! Testes da ordenação das listas das páginas.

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

// Processo de teste da página Detalhes com nome, descrição e PID.
fn processo_detalhe(nome: &str, descricao: &str, pid: u32) -> ProcessoLeitura {
    let mut item = ProcessoLeitura::default();
    item.pid = pid;
    item.nome_executavel = nome.to_string();
    item.descricao = descricao.to_string();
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

// O nome dos Detalhes ordena pelo texto traduzido que aparece na tela.
#[test]
fn ordenar_detalhes_por_nome_usa_texto_traduzido() {
    let sistema = processo_detalhe("Interrupções do Sistema", "", 1);
    let bloco = processo_detalhe("notepad.exe", "", 2);
    let ordem = OrdenacaoPagina::padrao("nome", false);
    let mut itens: Vec<&ProcessoLeitura> = vec![&sistema, &bloco];
    ordenar_detalhes(&mut itens, &ordem, gt_core::idioma::Idioma::Portugues);
    assert_eq!(itens[0].pid, 1);
    ordenar_detalhes(&mut itens, &ordem, gt_core::idioma::Idioma::Ingles);
    assert_eq!(itens[0].pid, 2);
}

// A descrição dos Detalhes ordena pelo texto traduzido que aparece na tela.
#[test]
fn ordenar_detalhes_por_descricao_usa_texto_traduzido() {
    let especial = processo_detalhe(
        "a.exe",
        "Chamadas de procedimento deferidas e rotinas de serviço interrompidas",
        1,
    );
    let comum = processo_detalhe("b.exe", "Coisa qualquer", 2);
    let ordem = OrdenacaoPagina::padrao("descricao", false);
    let mut itens: Vec<&ProcessoLeitura> = vec![&especial, &comum];
    ordenar_detalhes(&mut itens, &ordem, gt_core::idioma::Idioma::Portugues);
    assert_eq!(itens[0].pid, 1);
    ordenar_detalhes(&mut itens, &ordem, gt_core::idioma::Idioma::Ingles);
    assert_eq!(itens[0].pid, 2);
}

// Empate na descrição desempata pelo nome traduzido, como a tela mostra.
#[test]
fn ordenar_detalhes_desempata_pelo_nome_traduzido() {
    let sistema = processo_detalhe("Interrupções do Sistema", "igual", 1);
    let bloco = processo_detalhe("notepad.exe", "igual", 2);
    let ordem = OrdenacaoPagina::padrao("descricao", false);
    let mut itens: Vec<&ProcessoLeitura> = vec![&sistema, &bloco];
    ordenar_detalhes(&mut itens, &ordem, gt_core::idioma::Idioma::Portugues);
    assert_eq!(itens[0].pid, 1);
    ordenar_detalhes(&mut itens, &ordem, gt_core::idioma::Idioma::Ingles);
    assert_eq!(itens[0].pid, 2);
}
