//! Configurações do usuário, gravadas em JSON.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

/// Contador de tentativas para nomes temporarios unicos no mesmo processo.
static CONTADOR_TEMPORARIO: AtomicU64 = AtomicU64::new(0);

/// Cria um arquivo temporario unico ao lado do destino, sem tocar no destino.
fn criar_temporario(caminho: &Path) -> std::io::Result<(std::fs::File, PathBuf)> {
    let pai = caminho
        .parent()
        .filter(|pasta| !pasta.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let nome = caminho
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned())
        .unwrap_or_else(|| "configuracoes.json".to_string());
    for _ in 0..1000 {
        let sequencia = CONTADOR_TEMPORARIO.fetch_add(1, Ordering::Relaxed);
        let temporario = pai.join(format!(".{nome}.{}.{sequencia}.tmp", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporario)
        {
            Ok(arquivo) => return Ok((arquivo, temporario)),
            Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(erro) => return Err(erro),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "nao foi possivel criar arquivo temporario unico",
    ))
}

/// Erros possíveis ao ler ou gravar a configuração.
#[derive(Debug, thiserror::Error)]
pub enum ErroConfiguracao {
    /// Falha ao ler ou escrever o arquivo.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Conteúdo do arquivo inválido.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Configurações persistidas pelo aplicativo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Configuracao {
    /// Tema: Sistema, Claro ou Escuro.
    #[serde(rename = "Tema")]
    pub tema: String,
    /// Idioma: Sistema, pt-BR, en, es ou zh-CN.
    #[serde(rename = "Idioma")]
    pub idioma: String,
    /// Página inicial em texto, como Processos.
    #[serde(rename = "PaginaInicial")]
    pub pagina_inicial: String,
    /// Velocidade de atualização: Normal, Rápida ou Lenta.
    #[serde(rename = "VelocidadeAtualizacao")]
    pub velocidade_atualizacao: String,
    /// Janela sempre visível.
    #[serde(rename = "SempreVisivel")]
    pub sempre_visivel: bool,
    /// Minimizar em uso.
    #[serde(rename = "MinimizarEmUso")]
    pub minimizar_em_uso: bool,
    /// Ocultar ao minimizar.
    #[serde(rename = "OcultarAoMinimizar")]
    pub ocultar_ao_minimizar: bool,
    /// Mostrar o nome completo da conta.
    #[serde(rename = "MostrarNomeCompletoDaConta")]
    pub mostrar_nome_completo_da_conta: bool,
    /// Mostrar histórico de todos os processos.
    #[serde(rename = "MostrarHistoricoDeTodosOsProcessos")]
    pub mostrar_historico_todos: bool,
    /// Perguntar antes do modo de eficiência.
    #[serde(rename = "PerguntarAntesDoModoDeEficiencia")]
    pub perguntar_antes_eficiencia: bool,
    /// Modo da lista de processos: Agrupado ou Detalhes.
    #[serde(rename = "ModoLista")]
    pub modo_lista: String,
    /// Seguir o processo selecionado a cada atualização.
    #[serde(rename = "SeguirSelecionado")]
    pub seguir_selecionado: bool,
    /// Últimas tarefas criadas pela página inicial.
    #[serde(rename = "UltimasTarefas")]
    pub ultimas_tarefas: Vec<String>,
}

impl Default for Configuracao {
    /// Padroes iguais aos da versao anterior.
    fn default() -> Self {
        Self {
            tema: "Sistema".to_string(),
            idioma: "Sistema".to_string(),
            pagina_inicial: "Processos".to_string(),
            velocidade_atualizacao: "Normal".to_string(),
            sempre_visivel: false,
            minimizar_em_uso: true,
            ocultar_ao_minimizar: false,
            mostrar_nome_completo_da_conta: false,
            mostrar_historico_todos: true,
            perguntar_antes_eficiencia: true,
            modo_lista: "Agrupado".to_string(),
            seguir_selecionado: false,
            ultimas_tarefas: Vec::new(),
        }
    }
}

impl Configuracao {
    /// Intervalo de atualização em milissegundos conforme a velocidade.
    pub fn intervalo_ms(&self) -> u64 {
        match self.velocidade_atualizacao.as_str() {
            "Rápida" => 500,
            "Lenta" => 2_000,
            _ => 1_000,
        }
    }

    /// Caminho padrão do arquivo de configuração.
    pub fn caminho_padrao() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("GerenciadorTemperaturas")
            .join("configuracoes.json")
    }

    /// Carrega a configuração do caminho padrão, ou os padrões quando o arquivo não existe.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o arquivo existe mas não pode ser lido ou não é JSON válido.
    pub fn carregar() -> Result<Self, ErroConfiguracao> {
        Self::carregar_de(&Self::caminho_padrao())
    }

    /// Carrega a configuração de um caminho informado.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o arquivo existe mas não pode ser lido ou não é JSON válido.
    pub fn carregar_de(caminho: &Path) -> Result<Self, ErroConfiguracao> {
        if !caminho.exists() {
            return Ok(Self::default());
        }
        let texto = std::fs::read_to_string(caminho)?;
        let texto = texto.strip_prefix('\u{feff}').unwrap_or(&texto);
        Ok(serde_json::from_str(texto)?)
    }

    /// Grava a configuração no caminho padrão.
    ///
    /// # Errors
    ///
    /// Retorna erro quando não consegue criar a pasta ou escrever o arquivo.
    pub fn salvar(&self) -> Result<(), ErroConfiguracao> {
        self.salvar_em(&Self::caminho_padrao())
    }

    /// Grava a configuração em um caminho informado.
    ///
    /// Escreve num arquivo temporario unico da mesma pasta, forca a gravacao em
    /// disco e renomeia sobre o destino, sem truncar o arquivo anterior.
    ///
    /// # Errors
    ///
    /// Retorna erro quando não consegue criar a pasta, escrever o temporario
    /// ou renomear sobre o destino.
    pub fn salvar_em(&self, caminho: &Path) -> Result<(), ErroConfiguracao> {
        if let Some(pai) = caminho.parent() {
            if !pai.as_os_str().is_empty() {
                std::fs::create_dir_all(pai)?;
            }
        }
        let texto = serde_json::to_string_pretty(self)?;
        let (mut arquivo, temporario) = criar_temporario(caminho)?;
        let escrita = arquivo
            .write_all(texto.as_bytes())
            .and_then(|()| arquivo.sync_all());
        drop(arquivo);
        let resultado = match escrita {
            Ok(()) => std::fs::rename(&temporario, caminho),
            Err(erro) => Err(erro),
        };
        if resultado.is_err() {
            let _ = std::fs::remove_file(&temporario);
        }
        resultado?;
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Conta arquivos temporarios com o prefixo informado na pasta.
    fn contar_temporarios(pasta: &Path, prefixo: &str) -> usize {
        std::fs::read_dir(pasta)
            .map(|entradas| {
                entradas
                    .flatten()
                    .filter(|entrada| entrada.file_name().to_string_lossy().starts_with(prefixo))
                    .count()
            })
            .unwrap_or(0)
    }

    // Padroes batem com a versao anterior e intervalo normal e 1000 ms.
    #[test]
    fn padroes_da_versao_anterior() {
        let cfg = Configuracao::default();
        assert_eq!(cfg.tema, "Sistema");
        assert_eq!(cfg.idioma, "Sistema");
        assert_eq!(cfg.pagina_inicial, "Processos");
        assert_eq!(cfg.intervalo_ms(), 1_000);
        assert_eq!(cfg.modo_lista, "Agrupado");
        assert!(!cfg.seguir_selecionado);
    }

    // Velocidade rapida da 500 ms e lenta da 2000 ms.
    #[test]
    fn velocidade_rapida_e_lenta() {
        let mut cfg = Configuracao {
            velocidade_atualizacao: "Rápida".to_string(),
            ..Default::default()
        };
        assert_eq!(cfg.intervalo_ms(), 500);
        cfg.velocidade_atualizacao = "Lenta".to_string();
        assert_eq!(cfg.intervalo_ms(), 2_000);
    }

    // Configuracao salva, trocada por renomeacao e relida sem sobras temporarias.
    #[test]
    fn ida_e_volta_em_temporario() {
        let mut caminho = std::env::temp_dir();
        caminho.push(format!("gt-config-teste-{}.json", std::process::id()));
        let cfg = Configuracao {
            tema: "Escuro".to_string(),
            idioma: "en".to_string(),
            ultimas_tarefas: vec!["notepad.exe".to_string()],
            ..Default::default()
        };
        cfg.salvar_em(&caminho).expect("salvar");
        let lida = Configuracao::carregar_de(&caminho).expect("carregar");
        assert_eq!(lida, cfg);
        let atualizada = Configuracao {
            tema: "Claro".to_string(),
            ..cfg.clone()
        };
        atualizada.salvar_em(&caminho).expect("salvar por cima");
        let relida = Configuracao::carregar_de(&caminho).expect("carregar por cima");
        let temporarios = contar_temporarios(&std::env::temp_dir(), ".gt-config-teste-");
        let _ = std::fs::remove_file(caminho);
        assert_eq!(relida.tema, "Claro");
        assert_eq!(relida.idioma, "en");
        assert_eq!(relida.ultimas_tarefas, vec!["notepad.exe"]);
        let texto = serde_json::to_string(&relida).expect("serializar");
        assert!(texto.contains("\"Tema\""));
        assert!(texto.contains("\"Idioma\""));
        assert!(texto.contains("\"UltimasTarefas\""));
        assert_eq!(temporarios, 0);
    }

    // Falha na troca preserva o arquivo anterior e remove o temporario.
    #[cfg(windows)]
    #[test]
    fn falha_ao_trocar_preserva_arquivo_anterior() {
        let mut caminho = std::env::temp_dir();
        caminho.push(format!("gt-config-falha-{}.json", std::process::id()));
        let anterior = "{\"Tema\":\"Claro\"}";
        std::fs::write(&caminho, anterior).expect("gravar anterior");
        let mut permissoes = std::fs::metadata(&caminho)
            .expect("metadados")
            .permissions();
        permissoes.set_readonly(true);
        std::fs::set_permissions(&caminho, permissoes).expect("somente leitura");
        let cfg = Configuracao {
            tema: "Escuro".to_string(),
            ..Default::default()
        };
        let resultado = cfg.salvar_em(&caminho);
        let lido = std::fs::read_to_string(&caminho).expect("ler anterior");
        let temporarios = contar_temporarios(&std::env::temp_dir(), ".gt-config-falha-");
        let mut permissoes = std::fs::metadata(&caminho)
            .expect("metadados")
            .permissions();
        permissoes.set_readonly(false);
        let _ = std::fs::set_permissions(&caminho, permissoes);
        let _ = std::fs::remove_file(&caminho);
        assert!(resultado.is_err());
        assert_eq!(lido, anterior);
        assert_eq!(temporarios, 0);
    }

    // O arquivo gravado pela versao C# pode comecar com BOM e ainda assim carrega.
    #[test]
    fn aceita_bom_utf8() {
        let mut caminho = std::env::temp_dir();
        caminho.push(format!("gt-config-bom-{}.json", std::process::id()));
        let json = "{\"Tema\":\"Claro\",\"PaginaInicial\":\"Temperaturas\"}";
        std::fs::write(&caminho, format!("\u{feff}{json}")).expect("gravar");
        let lida = Configuracao::carregar_de(&caminho).expect("carregar com BOM");
        let _ = std::fs::remove_file(caminho);
        assert_eq!(lida.tema, "Claro");
        assert_eq!(lida.pagina_inicial, "Temperaturas");
        assert_eq!(lida.idioma, "Sistema");
    }

    // Configuracao antiga sem Idioma carrega usando o padrao Sistema.
    #[test]
    fn sem_idioma_usa_sistema() {
        let mut caminho = std::env::temp_dir();
        caminho.push(format!("gt-config-idioma-{}.json", std::process::id()));
        std::fs::write(&caminho, "{\"Tema\":\"Escuro\"}").expect("gravar");
        let lida = Configuracao::carregar_de(&caminho).expect("carregar");
        let _ = std::fs::remove_file(caminho);
        assert_eq!(lida.idioma, "Sistema");
        assert_eq!(lida.tema, "Escuro");
    }
}
