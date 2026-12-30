//! Sonda das paginas Inicializacao, Servicos e Usuarios.

use gt_platform::inicializacao;
use gt_platform::servicos;
use gt_platform::sessoes;

/// Roda a sonda das paginas do Windows e imprime as leituras.
pub fn sondar() {
    println!("===== INICIALIZACAO =====");
    let itens = inicializacao::ler_inicializacao();
    println!("total={}", itens.len());
    for item in itens.iter().take(10) {
        println!(
            "  {} | {} | {} | fornecedor={} | atalho={} | comando={}",
            item.nome, item.status, item.origem, item.fornecedor, item.eh_atalho, item.comando
        );
    }

    println!("===== SERVICOS =====");
    let servicos = servicos::ler_servicos();
    let com_tipo = servicos.iter().filter(|s| !s.tipo_inicio.is_empty()).count();
    let com_conta = servicos.iter().filter(|s| !s.conta.is_empty()).count();
    let com_grupo = servicos.iter().filter(|s| !s.grupo.is_empty()).count();
    let com_descricao = servicos.iter().filter(|s| !s.descricao.is_empty()).count();
    println!(
        "total={} comTipoInicio={com_tipo} comConta={com_conta} comGrupo={com_grupo} comDescricao={com_descricao}",
        servicos.len()
    );
    for servico in servicos.iter().filter(|s| !s.grupo.is_empty()).take(5) {
        println!(
            "  {} | exibicao={} | status={} | pid={} | tipo={} | conta={} | grupo={} | descricao={}",
            servico.nome,
            servico.nome_exibicao,
            servico.status,
            servico.pid,
            servico.tipo_inicio,
            servico.conta,
            servico.grupo,
            servico.descricao
        );
    }
    if let Some(servico) = servicos.iter().find(|s| s.nome.eq_ignore_ascii_case("AppIDSvc")) {
        println!(
            "AppIDSvc | tipo={} | conta={} | grupo={} | descricao={}",
            servico.tipo_inicio, servico.conta, servico.grupo, servico.descricao
        );
    }

    println!("===== USUARIOS =====");
    let sessoes = sessoes::ler_sessoes();
    for sessao in &sessoes {
        println!(
            "sessao={} usuario={} dominio={} estado={} atual={}",
            sessao.id,
            sessao.usuario,
            sessao.dominio,
            sessao.estado_codigo,
            sessao.atual
        );
    }
    let para_ui = sessoes::ler_sessoes_para_ui(false);
    for sessao in &para_ui {
        println!(
            "UI sessao={} usuario={} status={} atual={}",
            sessao.sessao_id, sessao.usuario, sessao.status, sessao.atual
        );
    }
    println!("paginas ok");
}
