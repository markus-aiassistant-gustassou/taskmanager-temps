//! Sonda do atualizador: versao, instalacao e ultima release do GitHub.

use gt_platform::atualizador;

/// Consulta a ultima release e imprime o resultado no formato do C#.
pub fn sondar() -> bool {
    let versao = std::env::args()
        .nth(2)
        .or_else(|| std::env::var("GT_VERSAO_ATUAL").ok())
        .filter(|valor| !valor.trim().is_empty())
        .unwrap_or_else(atualizador::versao_atual);
    let (instalado, pasta) = atualizador::esta_instalado();
    println!(
        "versaoAtual={} instalado={} pasta={}",
        versao,
        instalado,
        pasta.unwrap_or_default()
    );
    match atualizador::verificar(&versao) {
        Ok(resultado) => {
            let info = resultado.info.as_ref();
            let instalador = info.and_then(|item| item.instalador.as_ref());
            println!(
                "temAtualizacao={} tag={} versaoNova={} asset={} tamanho={} sha256={}",
                resultado.tem_atualizacao,
                info.map(|item| item.tag.as_str()).unwrap_or(""),
                info.map(|item| item.versao.as_str()).unwrap_or(""),
                instalador.map(|item| item.nome.as_str()).unwrap_or(""),
                instalador.map(|item| item.tamanho_bytes).unwrap_or(0),
                instalador.map(|item| item.sha256.as_str()).unwrap_or("")
            );
            println!("atualizacao ok");
            true
        }
        Err(erro) => {
            println!("ATUALIZACAO_ERRO {}", erro.mensagem());
            false
        }
    }
}
