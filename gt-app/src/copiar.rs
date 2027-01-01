//! Textos copiados para a área de transferência a partir do item selecionado.

use gt_core::formatacao;
use gt_core::historico_aplicativos::ItemHistoricoAplicativo;
use gt_core::idioma::{self, base, telas, Idioma};
use gt_core::paginas::{ItemInicializacao, ItemServico, SessaoUsuario};
use gt_core::processo::ProcessoLeitura;

use crate::modelos_comum::texto;
use crate::textos;
use crate::Dados;

// Acrescenta uma linha rotulo e valor quando o valor não está vazio.
fn acrescentar(linhas: &mut Vec<String>, rotulo: &str, valor: &str) {
    if !valor.trim().is_empty() {
        linhas.push(format!("{rotulo}: {valor}"));
    }
}

/// Texto copiado de um processo, com nome, PID, caminho quando há e usuário.
pub fn texto_processo(item: &ProcessoLeitura, idioma: Idioma) -> String {
    let nome = if item.nome_amigavel.is_empty() {
        item.nome_executavel.as_str()
    } else {
        item.nome_amigavel.as_str()
    };
    let mut linhas = Vec::new();
    acrescentar(&mut linhas, &idioma::texto(idioma, base::COLUNA_NOME), nome);
    acrescentar(&mut linhas, "PID", &item.pid.to_string());
    acrescentar(&mut linhas, &idioma::texto(idioma, telas::INFO_CAMINHO), &item.caminho);
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_USUARIO),
        &textos::usuario(idioma, &item.usuario),
    );
    linhas.join("\n")
}

/// Texto copiado de um aplicativo do histórico.
pub fn texto_historico(item: &ItemHistoricoAplicativo, idioma: Idioma) -> String {
    let nome = if item.nome_exibicao.is_empty() {
        item.nome.as_str()
    } else {
        item.nome_exibicao.as_str()
    };
    let mut linhas = Vec::new();
    acrescentar(&mut linhas, &idioma::texto(idioma, base::COLUNA_NOME), nome);
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_TEMPO_CPU),
        &formatacao::tempo_cpu(item.cpu_segundos),
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_REDE),
        &formatacao::uso_mb(item.bytes_rede(), idioma),
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_NOTIFICACOES),
        &formatacao::uso_mb(item.bytes_notificacoes, idioma),
    );
    linhas.join("\n")
}

/// Texto copiado de um aplicativo de inicialização.
pub fn texto_inicializacao(item: &ItemInicializacao, idioma: Idioma) -> String {
    let mut linhas = Vec::new();
    acrescentar(&mut linhas, &idioma::texto(idioma, base::COLUNA_NOME), &item.nome);
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_FORNECEDOR),
        &item.fornecedor,
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_STATUS),
        &textos::habilitado(idioma, &item.status),
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_IMPACTO_INICIALIZACAO),
        &textos::impacto_inicio(idioma, &item.impacto),
    );
    linhas.join("\n")
}

/// Texto copiado de um serviço do Windows.
pub fn texto_servico(item: &ItemServico, idioma: Idioma) -> String {
    let nome = if item.nome_exibicao.is_empty() {
        item.nome.as_str()
    } else {
        item.nome_exibicao.as_str()
    };
    let mut linhas = Vec::new();
    acrescentar(&mut linhas, &idioma::texto(idioma, base::COLUNA_NOME), nome);
    if item.pid > 0 {
        acrescentar(&mut linhas, "PID", &item.pid.to_string());
    }
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_DESCRICAO),
        &item.descricao,
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_STATUS),
        &textos::status_servico(idioma, &item.status),
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_TIPO_INICIO),
        &textos::tipo_inicio(idioma, &item.tipo_inicio),
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_CONTA),
        &textos::conta(idioma, &item.conta),
    );
    acrescentar(&mut linhas, &idioma::texto(idioma, base::COLUNA_GRUPO), &item.grupo);
    linhas.join("\n")
}

/// Texto copiado de uma sessão de usuário.
pub fn texto_usuario(sessao: &SessaoUsuario, idioma: Idioma) -> String {
    let mut linhas = Vec::new();
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_USUARIO),
        &sessao.usuario,
    );
    acrescentar(
        &mut linhas,
        &idioma::texto(idioma, base::COLUNA_STATUS),
        &textos::status_sessao(idioma, &sessao.status),
    );
    linhas.join("\n")
}

/// Grava na linha de estado da página o resultado da cópia pedida.
pub fn definir_estado_copia(dados: &Dados, pagina: usize, idioma: Idioma, copiou: bool) {
    let chave = if copiou {
        telas::ESTADO_COPIADO
    } else {
        telas::ESTADO_COPIAR_FALHOU
    };
    let mensagem = texto(idioma::texto(idioma, chave));
    match pagina {
        0 => dados.set_processos_estado(mensagem),
        3 => dados.set_historico_estado(mensagem),
        4 => dados.set_inicializacao_estado(mensagem),
        5 => dados.set_usuarios_estado(mensagem),
        6 => dados.set_detalhes_estado(mensagem),
        7 => dados.set_servicos_estado(mensagem),
        _ => {}
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use gt_core::idioma::Idioma;
    use gt_core::processo::ProcessoLeitura;

    // Processo de teste com nome, PID, caminho e usuário preenchidos.
    fn processo_teste() -> ProcessoLeitura {
        let mut item = ProcessoLeitura::default();
        item.pid = 4242;
        item.nome_amigavel = "Bloco de notas".to_string();
        item.nome_executavel = "notepad.exe".to_string();
        item.caminho = "C:\\Windows\\notepad.exe".to_string();
        item.usuario = "usuario.teste".to_string();
        item
    }

    // Texto copiado do processo traz nome, PID, caminho e usuário.
    #[test]
    fn texto_processo_contem_dados_principais() {
        let texto = texto_processo(&processo_teste(), Idioma::Portugues);
        assert!(texto.contains("Bloco de notas"), "{texto}");
        assert!(texto.contains("4242"), "{texto}");
        assert!(texto.contains("C:\\Windows\\notepad.exe"), "{texto}");
        assert!(texto.contains("usuario.teste"), "{texto}");
    }

    // Processo sem caminho copiado omite a linha do caminho.
    #[test]
    fn texto_processo_omite_caminho_vazio() {
        let mut item = processo_teste();
        item.caminho = String::new();
        let texto = texto_processo(&item, Idioma::Portugues);
        assert!(!texto.contains("Caminho:"), "{texto}");
        assert!(texto.contains("4242"), "{texto}");
    }
}
