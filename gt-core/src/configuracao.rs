//! Configurações do usuário, gravadas em JSON.

use std::collections::BTreeMap;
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
    /// Largura salva da janela, ou zero quando nunca foi salva.
    #[serde(rename = "JanelaLargura")]
    pub janela_largura: i32,
    /// Altura salva da janela, ou zero quando nunca foi salva.
    #[serde(rename = "JanelaAltura")]
    pub janela_altura: i32,
    /// Posição horizontal salva da janela.
    #[serde(rename = "JanelaX")]
    pub janela_x: i32,
    /// Posição vertical salva da janela.
    #[serde(rename = "JanelaY")]
    pub janela_y: i32,
    /// Barra lateral recolhida pelo usuário.
    #[serde(rename = "BarraRecolhida")]
    pub barra_recolhida: bool,
    /// Alertar na bandeja quando a temperatura passar do limite.
    #[serde(rename = "AlertarTemperatura")]
    pub alerta_temperatura_ligado: bool,
    /// Limite do alerta de temperatura em graus Celsius.
    #[serde(rename = "LimiteAlertaTemperaturaC")]
    pub limite_alerta_temperatura_c: i32,
    /// Iniciar junto com o Windows.
    #[serde(rename = "IniciarComWindows")]
    pub iniciar_com_windows: bool,
    /// Abrir sem pedir permissão de administrador, usando tarefa agendada.
    #[serde(rename = "AbrirSemPedirAdministrador")]
    pub abrir_sem_pedir_admin: bool,
    /// Larguras personalizadas das colunas, em pixels lógicos, por chave "pagina.coluna".
    #[serde(rename = "LargurasDasColunas")]
    pub larguras_colunas: BTreeMap<String, i32>,
    /// Valores crus dos módulos opt-out, por chave estável de ModuloId.
    /// Mapa vazio significa tudo no padrão de fábrica.
    #[serde(
        rename = "Modulos",
        deserialize_with = "crate::modulos::desserializar_mapa"
    )]
    pub modulos: BTreeMap<String, bool>,
    /// Perfis nomeados do conjunto cru de módulos.
    #[serde(rename = "PerfisModulos")]
    pub perfis_modulos: Vec<crate::perfis_modulos::PerfilModulos>,
}

/// Menor largura restaurável da janela salva.
pub const JANELA_LARGURA_MINIMA: i32 = 760;
/// Menor altura restaurável da janela salva.
pub const JANELA_ALTURA_MINIMA: i32 = 480;
/// Maior tamanho restaurável da janela salva.
pub const JANELA_TAMANHO_MAXIMO: i32 = 16_384;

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
            janela_largura: 0,
            janela_altura: 0,
            janela_x: 0,
            janela_y: 0,
            barra_recolhida: false,
            alerta_temperatura_ligado: false,
            limite_alerta_temperatura_c: 85,
            iniciar_com_windows: false,
            abrir_sem_pedir_admin: true,
            larguras_colunas: BTreeMap::new(),
            modulos: BTreeMap::new(),
            perfis_modulos: Vec::new(),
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

    /// Retangulo salvo da janela como (x, y, largura, altura), quando restauravel.
    pub fn retangulo_janela(&self) -> Option<(i32, i32, i32, i32)> {
        let largura_ok =
            (JANELA_LARGURA_MINIMA..=JANELA_TAMANHO_MAXIMO).contains(&self.janela_largura);
        let altura_ok = (JANELA_ALTURA_MINIMA..=JANELA_TAMANHO_MAXIMO).contains(&self.janela_altura);
        if largura_ok && altura_ok {
            Some((self.janela_x, self.janela_y, self.janela_largura, self.janela_altura))
        } else {
            None
        }
    }

    /// Retrato efetivo dos módulos a partir do mapa cru gravado.
    pub fn modulos_efetivos(&self) -> crate::modulos::ModulosEfetivos {
        crate::modulos::ModulosEfetivos::montar(&self.modulos)
    }

    /// Grava só a chave crua do módulo alterado.
    pub fn definir_modulo(&mut self, id: crate::modulos::ModuloId, ligado: bool) {
        self.modulos.insert(id.chave().to_string(), ligado);
    }

    /// Salva o conjunto cru atual como perfil nomeado.
    ///
    /// # Errors
    ///
    /// Retorna o motivo da recusa do salvamento.
    pub fn salvar_perfil_modulos(
        &mut self,
        nome: &str,
    ) -> Result<(), crate::perfis_modulos::ErroPerfilModulos> {
        self.perfis_modulos =
            crate::perfis_modulos::salvar_perfil(&self.perfis_modulos, nome, &self.modulos)?;
        Ok(())
    }

    /// Aplica o perfil nomeado gravando só as chaves presentes nele.
    pub fn aplicar_perfil_modulos(&mut self, nome: &str) -> bool {
        let Some(perfil) = self.perfis_modulos.iter().find(|p| p.nome == nome) else {
            return false;
        };
        crate::perfis_modulos::aplicar_perfil(&mut self.modulos, perfil);
        true
    }

    /// Apaga só o mapa cru de módulos, voltando ao padrão de fábrica.
    pub fn restaurar_modulos_padrao(&mut self) {
        self.modulos.clear();
    }

    /// Limite efetivo do alerta de temperatura, quando ligado e valido.
    pub fn limite_alerta_efetivo(&self) -> Option<i32> {
        if self.alerta_temperatura_ligado
            && (50..=100).contains(&self.limite_alerta_temperatura_c)
        {
            Some(self.limite_alerta_temperatura_c)
        } else {
            None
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
#[path = "configuracao_testes.rs"]
mod test;
