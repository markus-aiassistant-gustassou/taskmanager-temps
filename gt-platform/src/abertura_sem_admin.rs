//! Tarefa agendada que abre o aplicativo com permissao de administrador sem aviso.

use std::ffi::OsStr;
use std::fmt;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Nome da tarefa no Agendador de Tarefas do Windows.
pub const NOME_TAREFA: &str =
    "Gerenciador de Temperaturas - abertura sem pedido de administrador";
/// Argumento interno que marca a janela aberta pela tarefa agendada.
pub const ARGUMENTO_TAREFA: &str = "--iniciado-pela-tarefa";
/// Codigo para o CreateProcess nao abrir janela de console.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Falhas ao lidar com a tarefa agendada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroTarefa {
    /// A operacao exige processo elevado.
    SemPermissao,
    /// O executavel nao esta em pasta protegida de programas.
    CaminhoNaoProtegido,
    /// O SID do usuario atual nao pode ser lido.
    SemSid,
    /// O Windows recusou ou nao executou a acao.
    Falha(String),
}

impl fmt::Display for ErroTarefa {
    /// Escreve a explicacao em portugues para diagnosticos e interface.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemPermissao => {
                saida.write_str("sem permissao de administrador para alterar a tarefa agendada")
            }
            Self::CaminhoNaoProtegido => {
                saida.write_str("o aplicativo precisa estar em Arquivos de Programas")
            }
            Self::SemSid => saida.write_str("nao foi possivel descobrir o usuario atual"),
            Self::Falha(detalhe) => saida.write_str(detalhe),
        }
    }
}

impl std::error::Error for ErroTarefa {}

/// Normaliza um caminho para comparacao.
fn normalizar(caminho: &str) -> String {
    let mut texto = caminho.trim();
    if texto.len() >= 2 && texto.starts_with('"') && texto.ends_with('"') {
        texto = &texto[1..texto.len() - 1];
    }
    texto.trim().trim_end_matches('\\').to_lowercase()
}

/// Verdadeiro quando o executavel esta dentro de uma das pastas protegidas informadas.
pub fn caminho_protegido(exe: &Path, pastas: &[&str]) -> bool {
    let exe = normalizar(&exe.to_string_lossy());
    pastas.iter().any(|pasta| {
        let base = normalizar(pasta);
        if base.is_empty() {
            return false;
        }
        exe.strip_prefix(&base)
            .map(|resto| resto.starts_with('\\'))
            .unwrap_or(false)
    })
}

/// Verdadeiro quando o executavel esta em Program Files ou Program Files (x86).
pub fn disponivel(exe: &Path) -> bool {
    let mut pastas: Vec<String> = Vec::new();
    for nome in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Ok(pasta) = std::env::var(nome) {
            if !pasta.trim().is_empty() {
                pastas.push(pasta);
            }
        }
    }
    let referencias: Vec<&str> = pastas.iter().map(String::as_str).collect();
    caminho_protegido(exe, &referencias)
}

/// Escapa caracteres especiais para o XML da tarefa.
fn escapar_xml(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for caractere in texto.chars() {
        match caractere {
            '&' => saida.push_str("&amp;"),
            '<' => saida.push_str("&lt;"),
            '>' => saida.push_str("&gt;"),
            '"' => saida.push_str("&quot;"),
            '\'' => saida.push_str("&apos;"),
            outro => saida.push(outro),
        }
    }
    saida
}

/// Desfaz o escape XML de um valor.
fn desescapar_xml(texto: &str) -> String {
    texto
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Monta o XML de uma tarefa sem gatilhos, de execucao sob demanda e privilegio elevado.
fn gerar_xml_comando(
    comando: &Path,
    argumentos: &str,
    pasta: &Path,
    sid: &str,
) -> String {
    let comando = escapar_xml(&comando.to_string_lossy());
    let argumentos = escapar_xml(argumentos);
    let pasta = escapar_xml(&pasta.to_string_lossy());
    let sid = escapar_xml(sid);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Abre o Gerenciador de Tarefas com Temperaturas sem pedir permissao de administrador.</Description>
  </RegistrationInfo>
  <Triggers />
  <Principals>
    <Principal id="Author">
      <UserId>{sid}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{comando}</Command>
      <Arguments>{argumentos}</Arguments>
      <WorkingDirectory>{pasta}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#
    )
}

/// Extrai o caminho do executavel de uma tarefa exportada em XML.
fn extrair_comando(xml: &str) -> Option<String> {
    let inicio = xml.find("<Command>")? + "<Command>".len();
    let fim = xml[inicio..].find("</Command>")? + inicio;
    Some(desescapar_xml(xml[inicio..fim].trim()))
}

/// Verdadeiro quando a tarefa exportada aponta para o executavel informado.
pub fn tarefa_confere_xml(xml: &str, exe: &Path) -> bool {
    extrair_comando(xml)
        .map(|comando| normalizar(&comando) == normalizar(&exe.to_string_lossy()))
        .unwrap_or(false)
}

/// Decodifica a saida do schtasks, que pode vir em UTF-8 ou UTF-16.
fn decodificar(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let unidades: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|par| u16::from_le_bytes([par[0], par[1]]))
            .collect();
        return String::from_utf16_lossy(&unidades);
    }
    if bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0 {
        let unidades: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|par| u16::from_le_bytes([par[0], par[1]]))
            .collect();
        return String::from_utf16_lossy(&unidades);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Executa o schtasks sem janela e devolve o codigo e a saida.
fn schtasks(argumentos: &[String]) -> Result<(i32, String), ErroTarefa> {
    let saida = Command::new("schtasks.exe")
        .args(argumentos.iter().map(OsStr::new))
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|erro| {
            ErroTarefa::Falha(format!(
                "nao foi possivel executar o agendador de tarefas: {erro}"
            ))
        })?;
    let mut texto = decodificar(&saida.stdout);
    let erro = decodificar(&saida.stderr);
    if !erro.trim().is_empty() {
        if !texto.trim().is_empty() {
            texto.push('\n');
        }
        texto.push_str(&erro);
    }
    Ok((
        saida.status.code().unwrap_or(-1),
        texto.trim().to_string(),
    ))
}

/// Limita o texto de erro guardado e exibido.
fn limitar(texto: &str) -> String {
    texto.chars().take(300).collect()
}

/// Devolve o XML exportado de uma tarefa, ou None quando ela nao existe.
fn consultar_xml_com(nome: &str) -> Option<String> {
    let argumentos = vec![
        "/Query".to_string(),
        "/TN".to_string(),
        nome.to_string(),
        "/XML".to_string(),
    ];
    match schtasks(&argumentos) {
        Ok((0, texto)) => Some(texto),
        _ => None,
    }
}

/// Verdadeiro quando a tarefa agendada do aplicativo existe.
pub fn tarefa_existe() -> bool {
    consultar_xml_com(NOME_TAREFA).is_some()
}

/// Verdadeiro quando a tarefa existe e aponta para o executavel informado.
pub fn tarefa_ativa(exe: &Path) -> bool {
    consultar_xml_com(NOME_TAREFA)
        .map(|xml| tarefa_confere_xml(&xml, exe))
        .unwrap_or(false)
}

/// Cria um caminho temporario unico para o XML da tarefa.
fn caminho_temporario_xml() -> Result<PathBuf, ErroTarefa> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for tentativa in 0..32u32 {
        let caminho = std::env::temp_dir().join(format!(
            "gt-tarefa-{}-{}-{}.xml",
            std::process::id(),
            nanos,
            tentativa
        ));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&caminho)
        {
            Ok(_) => return Ok(caminho),
            Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(erro) => {
                return Err(ErroTarefa::Falha(format!(
                    "nao foi possivel criar o XML da tarefa: {erro}"
                )))
            }
        }
    }
    Err(ErroTarefa::Falha(
        "nao foi possivel criar o XML da tarefa".to_string(),
    ))
}

/// Grava o XML em UTF-16LE com BOM, formato lido pelo schtasks.
fn gravar_xml(caminho: &Path, xml: &str) -> Result<(), ErroTarefa> {
    let mut bytes = vec![0xFFu8, 0xFEu8];
    for unidade in xml.encode_utf16() {
        bytes.extend_from_slice(&unidade.to_le_bytes());
    }
    let mut arquivo = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(caminho)
        .map_err(|erro| ErroTarefa::Falha(format!("nao foi possivel gravar o XML: {erro}")))?;
    arquivo
        .write_all(&bytes)
        .map_err(|erro| ErroTarefa::Falha(format!("nao foi possivel gravar o XML: {erro}")))
}

/// Registra uma tarefa com o XML informado, substituindo outra de mesmo nome.
fn registrar_tarefa_com_xml(nome: &str, xml: &str) -> Result<(), ErroTarefa> {
    let caminho = caminho_temporario_xml()?;
    let resultado = gravar_xml(&caminho, xml).and_then(|()| {
        let argumentos = vec![
            "/Create".to_string(),
            "/TN".to_string(),
            nome.to_string(),
            "/XML".to_string(),
            caminho.to_string_lossy().into_owned(),
            "/F".to_string(),
        ];
        match schtasks(&argumentos)? {
            (0, _) => Ok(()),
            (codigo, texto) => Err(ErroTarefa::Falha(format!(
                "o Windows recusou a tarefa agendada (codigo {codigo}): {}",
                limitar(&texto)
            ))),
        }
    });
    let _ = std::fs::remove_file(&caminho);
    resultado
}

/// Cria ou atualiza a tarefa agendada que abre o executavel informado.
pub fn criar_tarefa(exe: &Path) -> Result<(), ErroTarefa> {
    if !disponivel(exe) {
        return Err(ErroTarefa::CaminhoNaoProtegido);
    }
    if !crate::elevacao::processo_elevado() {
        return Err(ErroTarefa::SemPermissao);
    }
    let sid = crate::historico_sampler::sid_usuario_atual().ok_or(ErroTarefa::SemSid)?;
    let pasta = exe.parent().unwrap_or_else(|| Path::new(""));
    let xml = gerar_xml_comando(exe, ARGUMENTO_TAREFA, pasta, &sid);
    registrar_tarefa_com_xml(NOME_TAREFA, &xml)
}

/// Pede ao Windows para executar a tarefa agendada do aplicativo.
pub fn iniciar_tarefa_com(nome: &str) -> Result<(), ErroTarefa> {
    let argumentos = vec!["/Run".to_string(), "/TN".to_string(), nome.to_string()];
    match schtasks(&argumentos)? {
        (0, _) => Ok(()),
        (codigo, texto) => Err(ErroTarefa::Falha(format!(
            "o Windows nao iniciou a tarefa agendada (codigo {codigo}): {}",
            limitar(&texto)
        ))),
    }
}

/// Pede ao Windows para executar a tarefa agendada do aplicativo.
pub fn iniciar_tarefa() -> Result<(), ErroTarefa> {
    iniciar_tarefa_com(NOME_TAREFA)
}

/// Apaga a tarefa agendada, quando existe.
pub fn remover_tarefa_com(nome: &str) -> Result<(), ErroTarefa> {
    if consultar_xml_com(nome).is_none() {
        return Ok(());
    }
    let argumentos = vec![
        "/Delete".to_string(),
        "/TN".to_string(),
        nome.to_string(),
        "/F".to_string(),
    ];
    match schtasks(&argumentos)? {
        (0, _) => Ok(()),
        (codigo, texto) => Err(ErroTarefa::Falha(format!(
            "o Windows nao apagou a tarefa agendada (codigo {codigo}): {}",
            limitar(&texto)
        ))),
    }
}

/// Apaga a tarefa agendada do aplicativo, quando existe.
pub fn remover_tarefa() -> Result<(), ErroTarefa> {
    remover_tarefa_com(NOME_TAREFA)
}

#[cfg(test)]
#[path = "abertura_sem_admin_testes.rs"]
mod test;
