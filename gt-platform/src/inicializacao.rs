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

/// Raiz do registro no indice de aprovados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RaizAprovado {
    Usuario,
    Maquina,
}

/// Categoria da origem no indice de aprovados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CategoriaAprovado {
    Run,
    Run32,
    Pasta,
}

/// Identidade de um valor StartupApproved: mesma raiz, mesma categoria e mesmo nome.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ChaveAprovado {
    raiz: RaizAprovado,
    categoria: CategoriaAprovado,
    nome: String,
}

/// Nome do valor StartupApproved de um item: atalhos levam a extensao .lnk.
fn nome_valor_aprovado(categoria: CategoriaAprovado, nome: &str) -> String {
    match categoria {
        CategoriaAprovado::Pasta => format!("{nome}.lnk"),
        CategoriaAprovado::Run | CategoriaAprovado::Run32 => nome.to_string(),
    }
}

/// Chave normalizada (sem caixa) usada para consultar o mapa de aprovados.
fn chave_aprovado(
    raiz: RaizAprovado,
    categoria: CategoriaAprovado,
    nome: &str,
) -> ChaveAprovado {
    ChaveAprovado {
        raiz,
        categoria,
        nome: nome_valor_aprovado(categoria, nome).to_lowercase(),
    }
}

/// Raiz e categoria de aprovados correspondentes a origem e ao tipo do item.
fn origem_aprovado(item: &ItemInicializacao) -> (RaizAprovado, CategoriaAprovado) {
    let raiz = if item.origem == "Usuário" {
        RaizAprovado::Usuario
    } else {
        RaizAprovado::Maquina
    };
    let categoria = if item.eh_atalho {
        CategoriaAprovado::Pasta
    } else if item.origem.contains("32") {
        CategoriaAprovado::Run32
    } else {
        CategoriaAprovado::Run
    };
    (raiz, categoria)
}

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

/// Valores aprovados lidos das chaves StartupApproved (true = habilitado),
/// indexados por raiz, categoria e nome em minusculas.
fn ler_aprovados() -> HashMap<ChaveAprovado, bool> {
    let mut mapa: HashMap<ChaveAprovado, bool> = HashMap::new();
    let chaves = [
        (RaizRegistro::Usuario, RaizAprovado::Usuario, CategoriaAprovado::Run, APROVADOS_RUN),
        (RaizRegistro::Usuario, RaizAprovado::Usuario, CategoriaAprovado::Pasta, APROVADOS_PASTA),
        (RaizRegistro::Maquina, RaizAprovado::Maquina, CategoriaAprovado::Run, APROVADOS_RUN),
        (RaizRegistro::Maquina, RaizAprovado::Maquina, CategoriaAprovado::Run32, APROVADOS_RUN32),
        (RaizRegistro::Maquina, RaizAprovado::Maquina, CategoriaAprovado::Pasta, APROVADOS_PASTA),
    ];
    for (raiz_registro, raiz, categoria, caminho) in chaves {
        let Some(chave) = ChaveRegistro::abrir_em(raiz_registro, caminho) else {
            continue;
        };
        for nome in chave.valores_nomes() {
            if let Some(bytes) = chave.binario(&nome) {
                if !bytes.is_empty() {
                    let chave_mapa = ChaveAprovado {
                        raiz,
                        categoria,
                        nome: nome.to_lowercase(),
                    };
                    mapa.insert(chave_mapa, (bytes[0] & 1) == 0);
                }
            }
        }
    }
    mapa
}

/// Verdadeiro quando o item esta habilitado segundo a propria chave no mapa.
fn habilitado(chave: &ChaveAprovado, aprovados: &HashMap<ChaveAprovado, bool>) -> bool {
    aprovados.get(chave).copied().unwrap_or(true)
}

/// Le uma chave Run e acrescenta os itens encontrados.
fn ler_run(
    raiz: RaizRegistro,
    categoria: CategoriaAprovado,
    subchave: &str,
    origem: &str,
    aprovados: &HashMap<ChaveAprovado, bool>,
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
        let raiz_aprovado = match raiz {
            RaizRegistro::Usuario => RaizAprovado::Usuario,
            RaizRegistro::Maquina => RaizAprovado::Maquina,
        };
        let habilitado = habilitado(&chave_aprovado(raiz_aprovado, categoria, &nome), aprovados);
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
    raiz: RaizAprovado,
    origem: &str,
    aprovados: &HashMap<ChaveAprovado, bool>,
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
        let habilitado =
            habilitado(&chave_aprovado(raiz, CategoriaAprovado::Pasta, &nome), aprovados);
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
    ler_run(RaizRegistro::Usuario, CategoriaAprovado::Run, RUN, "Usuário", &aprovados, &mut itens);
    ler_run(RaizRegistro::Maquina, CategoriaAprovado::Run, RUN, "Computador", &aprovados, &mut itens);
    ler_run(
        RaizRegistro::Maquina,
        CategoriaAprovado::Run32,
        RUN32,
        "Computador (32 bits)",
        &aprovados,
        &mut itens,
    );
    if let Some(pasta) = pasta_inicio(false) {
        ler_pasta_inicio(&pasta, RaizAprovado::Usuario, "Usuário", &aprovados, &mut itens);
    }
    if let Some(pasta) = pasta_inicio(true) {
        ler_pasta_inicio(&pasta, RaizAprovado::Maquina, "Computador", &aprovados, &mut itens);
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
    let (raiz_aprovado, categoria) = origem_aprovado(item);
    let raiz = match raiz_aprovado {
        RaizAprovado::Usuario => RaizRegistro::Usuario,
        RaizAprovado::Maquina => RaizRegistro::Maquina,
    };
    let subchave = match categoria {
        CategoriaAprovado::Pasta => APROVADOS_PASTA,
        CategoriaAprovado::Run32 => APROVADOS_RUN32,
        CategoriaAprovado::Run => APROVADOS_RUN,
    };
    let nome = nome_valor_aprovado(categoria, &item.nome);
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

    // Nomes homonimos em origens e categorias diferentes nao trocam de estado.
    #[test]
    fn aprovados_separam_raiz_categoria_e_nome() {
        let mut mapa: HashMap<ChaveAprovado, bool> = HashMap::new();
        for (raiz, categoria, nome, valor) in [
            (RaizAprovado::Usuario, CategoriaAprovado::Run, "app", false),
            (RaizAprovado::Maquina, CategoriaAprovado::Run, "app", true),
            (RaizAprovado::Maquina, CategoriaAprovado::Run32, "app", false),
            (RaizAprovado::Usuario, CategoriaAprovado::Pasta, "app.lnk", false),
            (RaizAprovado::Maquina, CategoriaAprovado::Pasta, "app.lnk", true),
        ] {
            mapa.insert(
                ChaveAprovado {
                    raiz,
                    categoria,
                    nome: nome.to_string(),
                },
                valor,
            );
        }
        assert!(!habilitado(&chave_aprovado(RaizAprovado::Usuario, CategoriaAprovado::Run, "APP"), &mapa));
        assert!(habilitado(&chave_aprovado(RaizAprovado::Maquina, CategoriaAprovado::Run, "app"), &mapa));
        assert!(!habilitado(&chave_aprovado(RaizAprovado::Maquina, CategoriaAprovado::Run32, "app"), &mapa));
        assert!(!habilitado(&chave_aprovado(RaizAprovado::Usuario, CategoriaAprovado::Pasta, "App"), &mapa));
        assert!(habilitado(&chave_aprovado(RaizAprovado::Maquina, CategoriaAprovado::Pasta, "app"), &mapa));
        // Atalho nao herda o estado do valor Run de mesmo nome, nem o contrario.
        assert!(habilitado(&chave_aprovado(RaizAprovado::Usuario, CategoriaAprovado::Run32, "app"), &mapa));
        assert!(habilitado(&chave_aprovado(RaizAprovado::Usuario, CategoriaAprovado::Run, "App.lnk"), &mapa));
        assert!(habilitado(&chave_aprovado(RaizAprovado::Usuario, CategoriaAprovado::Pasta, "outro"), &mapa));
    }

    // Origem e tipo do item definem a raiz e a categoria consultadas.
    #[test]
    fn origem_do_item_escolhe_raiz_e_categoria() {
        let base = ItemInicializacao {
            nome: "App".to_string(),
            ..Default::default()
        };
        let usuario = ItemInicializacao { origem: "Usuário".to_string(), ..base.clone() };
        assert_eq!(origem_aprovado(&usuario), (RaizAprovado::Usuario, CategoriaAprovado::Run));
        let computador = ItemInicializacao { origem: "Computador".to_string(), ..base.clone() };
        assert_eq!(origem_aprovado(&computador), (RaizAprovado::Maquina, CategoriaAprovado::Run));
        let trinta_e_dois = ItemInicializacao {
            origem: "Computador (32 bits)".to_string(),
            ..base.clone()
        };
        assert_eq!(origem_aprovado(&trinta_e_dois), (RaizAprovado::Maquina, CategoriaAprovado::Run32));
        let atalho = ItemInicializacao { eh_atalho: true, ..usuario };
        assert_eq!(origem_aprovado(&atalho), (RaizAprovado::Usuario, CategoriaAprovado::Pasta));
        assert_eq!(nome_valor_aprovado(CategoriaAprovado::Pasta, "App"), "App.lnk");
        assert_eq!(nome_valor_aprovado(CategoriaAprovado::Run, "App"), "App");
        assert_eq!(nome_valor_aprovado(CategoriaAprovado::Run32, "App"), "App");
    }
}
