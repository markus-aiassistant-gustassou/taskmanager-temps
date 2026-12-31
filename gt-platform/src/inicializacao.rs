//! Leitura e alternancia dos aplicativos de inicializacao do Windows.

use std::collections::HashMap;
use std::path::Path;

use gt_core::paginas::ItemInicializacao;

use crate::arquivo_versao;
use crate::atalhos;
use crate::registro::{ChaveRegistro, RaizRegistro};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APROVADOS_RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const APROVADOS_RUN32: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";
const APROVADOS_PASTA: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";

unsafe extern "system" {
    fn ExpandEnvironmentStringsW(origem: *const u16, destino: *mut u16, tamanho: u32) -> u32;
}

/// Expande variaveis de ambiente como `%SystemRoot%` num caminho.
pub(crate) fn expandir_ambiente(texto: &str) -> String {
    if !texto.contains('%') {
        return texto.to_string();
    }
    let wide: Vec<u16> = texto.encode_utf16().chain(std::iter::once(0)).collect();
    let mut buffer = vec![0u16; 1024];
    // SAFETY: origem termina em zero e o buffer tem espaco para o texto.
    let tamanho = unsafe {
        ExpandEnvironmentStringsW(wide.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32)
    };
    if tamanho == 0 || tamanho as usize > buffer.len() {
        return texto.to_string();
    }
    let fim = buffer.iter().position(|u| *u == 0).unwrap_or(tamanho as usize - 1);
    String::from_utf16_lossy(&buffer[..fim])
}

/// Extrai o executavel de uma linha de comando, expandindo variaveis.
pub fn extrair_caminho(comando: &str) -> String {
    let texto = comando.trim();
    if let Some(resto) = texto.strip_prefix('"') {
        if let Some(fim) = resto.find('"') {
            return expandir_ambiente(&resto[..fim]);
        }
    }
    let bruto = match texto.find(' ') {
        Some(posicao) if posicao > 0 => &texto[..posicao],
        _ => texto,
    };
    expandir_ambiente(bruto)
}

/// Valores aprovados lidos das chaves StartupApproved (true = habilitado).
fn ler_aprovados() -> HashMap<String, bool> {
    let mut mapa: HashMap<String, bool> = HashMap::new();
    let chaves = [
        (RaizRegistro::Usuario, APROVADOS_RUN),
        (RaizRegistro::Usuario, APROVADOS_PASTA),
        (RaizRegistro::Maquina, APROVADOS_RUN),
        (RaizRegistro::Maquina, APROVADOS_RUN32),
        (RaizRegistro::Maquina, APROVADOS_PASTA),
    ];
    for (raiz, caminho) in chaves {
        let Some(chave) = ChaveRegistro::abrir_em(raiz, caminho) else {
            continue;
        };
        for nome in chave.valores_nomes() {
            if let Some(bytes) = chave.binario(&nome) {
                if !bytes.is_empty() {
                    mapa.insert(nome.to_lowercase(), (bytes[0] & 1) == 0);
                }
            }
        }
    }
    mapa
}

/// Verdadeiro quando o item esta habilitado segundo o mapa de aprovados.
fn habilitado(nome: &str, aprovados: &HashMap<String, bool>) -> bool {
    let chave = nome.to_lowercase();
    if let Some(valor) = aprovados.get(&chave) {
        return *valor;
    }
    if let Some(valor) = aprovados.get(&format!("{chave}.lnk")) {
        return *valor;
    }
    true
}

/// Le uma chave Run e acrescenta os itens encontrados.
fn ler_run(
    raiz: RaizRegistro,
    subchave: &str,
    origem: &str,
    aprovados: &HashMap<String, bool>,
    itens: &mut Vec<ItemInicializacao>,
) {
    let Some(chave) = ChaveRegistro::abrir_em(raiz, subchave) else {
        return;
    };
    for nome in chave.valores_nomes() {
        let comando = chave.texto(&nome).unwrap_or_default();
        if comando.is_empty() {
            continue;
        }
        let caminho = extrair_caminho(&comando);
        let fornecedor = arquivo_versao::obter_editor_arquivo(&caminho);
        let habilitado = habilitado(&nome, aprovados);
        itens.push(ItemInicializacao {
            nome: nome.clone(),
            fornecedor,
            status: if habilitado { "Habilitado" } else { "Desabilitado" }.to_string(),
            impacto: if habilitado { "Não medido(a)" } else { "Nenhum" }.to_string(),
            habilitado,
            origem: origem.to_string(),
            chave: format!("{origem}|Run|{nome}"),
            caminho,
            comando,
            eh_atalho: false,
        });
    }
}

/// Le os atalhos `.lnk` de uma pasta de inicializacao.
fn ler_pasta_inicio(
    pasta: &Path,
    origem: &str,
    aprovados: &HashMap<String, bool>,
    itens: &mut Vec<ItemInicializacao>,
) {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let eh_lnk = caminho
            .extension()
            .is_some_and(|ext| ext.to_string_lossy().eq_ignore_ascii_case("lnk"));
        if !eh_lnk {
            continue;
        }
        let nome = caminho
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let habilitado = habilitado(&nome, aprovados);
        let caminho_texto = caminho.to_string_lossy().into_owned();
        let destino = atalhos::obter_destino_atalho(&caminho_texto);
        let fornecedor = destino
            .as_deref()
            .map(arquivo_versao::obter_editor_arquivo)
            .unwrap_or_default();
        itens.push(ItemInicializacao {
            nome: nome.clone(),
            fornecedor,
            status: if habilitado { "Habilitado" } else { "Desabilitado" }.to_string(),
            impacto: if habilitado { "Não medido(a)" } else { "Nenhum" }.to_string(),
            habilitado,
            origem: origem.to_string(),
            chave: format!("{origem}|Pasta|{nome}"),
            caminho: caminho_texto.clone(),
            comando: caminho_texto,
            eh_atalho: true,
        });
    }
}

/// Pasta de inicializacao do usuario ou de todos os usuarios.
fn pasta_inicio(comum: bool) -> Option<std::path::PathBuf> {
    let variavel = if comum { "PROGRAMDATA" } else { "APPDATA" };
    let base = std::env::var_os(variavel)?;
    Some(
        std::path::PathBuf::from(base)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup"),
    )
}

/// Le todos os aplicativos de inicializacao, ordenados por nome.
pub fn ler_inicializacao() -> Vec<ItemInicializacao> {
    let aprovados = ler_aprovados();
    let mut itens: Vec<ItemInicializacao> = Vec::new();
    ler_run(RaizRegistro::Usuario, RUN, "Usuário", &aprovados, &mut itens);
    ler_run(RaizRegistro::Maquina, RUN, "Computador", &aprovados, &mut itens);
    ler_run(RaizRegistro::Maquina, RUN32, "Computador (32 bits)", &aprovados, &mut itens);
    if let Some(pasta) = pasta_inicio(false) {
        ler_pasta_inicio(&pasta, "Usuário", &aprovados, &mut itens);
    }
    if let Some(pasta) = pasta_inicio(true) {
        ler_pasta_inicio(&pasta, "Computador", &aprovados, &mut itens);
    }
    itens.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    itens
}

/// Bytes gravados em StartupApproved para inverter a decisao atual.
pub fn valor_aprovado(habilitado_atualmente: bool) -> [u8; 12] {
    let mut valor = [0u8; 12];
    valor[0] = if habilitado_atualmente { 3 } else { 2 };
    valor
}

/// Habilita ou desabilita um item de inicializacao pela chave StartupApproved.
pub fn alternar_inicializacao(item: &ItemInicializacao) -> bool {
    let raiz = if item.origem == "Usuário" {
        RaizRegistro::Usuario
    } else {
        RaizRegistro::Maquina
    };
    let (subchave, nome) = if item.eh_atalho {
        (APROVADOS_PASTA, format!("{}.lnk", item.nome))
    } else if item.origem.contains("32") {
        (APROVADOS_RUN32, item.nome.clone())
    } else {
        (APROVADOS_RUN, item.nome.clone())
    };
    let Some(chave) = ChaveRegistro::criar_em(raiz, subchave) else {
        return false;
    };
    let valor = valor_aprovado(item.habilitado);
    chave.definir_binario(&nome, &valor)
}

#[cfg(test)]
mod test {
    use super::*;

    // Caminho com aspas e sem aspas e extraido como no C#.
    #[test]
    fn extrai_caminho() {
        assert_eq!(extrair_caminho(r#""C:\Apps\app.exe" /min"#), r"C:\Apps\app.exe");
        assert_eq!(extrair_caminho(r"C:\Apps\app.exe /min"), r"C:\Apps\app.exe");
        assert_eq!(extrair_caminho("app.exe"), "app.exe");
        assert!(extrair_caminho("%SystemRoot%\\System32\\cmd.exe").to_lowercase().contains("windows"));
    }

    // Bytes de aprovacao: 3 para desabilitar e 2 para habilitar.
    #[test]
    fn bytes_aprovados() {
        assert_eq!(valor_aprovado(true)[0], 3);
        assert_eq!(valor_aprovado(false)[0], 2);
        assert_eq!(valor_aprovado(true)[1..], [0u8; 11]);
    }

    // A leitura real devolve itens coerentes e ordenados.
    #[test]
    fn le_inicializacao_real() {
        let itens = ler_inicializacao();
        for item in &itens {
            assert!(!item.nome.is_empty());
            assert!(item.status == "Habilitado" || item.status == "Desabilitado");
            assert!(!item.chave.is_empty());
        }
        let nomes: Vec<String> = itens.iter().map(|i| i.nome.to_lowercase()).collect();
        let mut ordenados = nomes.clone();
        ordenados.sort();
        assert_eq!(nomes, ordenados);
    }
}
