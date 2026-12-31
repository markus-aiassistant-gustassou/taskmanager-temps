//! Verificacao de elevacao e reabertura do aplicativo como administrador.

use std::fmt;

use gt_core::idioma::{self, base, erros, Idioma};

use crate::acoes_shell;
use crate::hawk::winapi::{Handle, para_wide};

const TOKEN_QUERY: u32 = 0x0008;
const TOKEN_ELEVATION: i32 = 20;

/// Resultado da estrutura TokenElevation.
#[repr(C)]
struct TokenElevation {
    elevado: u32,
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(processo: Handle, acesso: u32, token: *mut Handle) -> i32;
    fn GetTokenInformation(
        token: Handle,
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        janela: *mut std::ffi::c_void,
        operacao: *const u16,
        arquivo: *const u16,
        parametros: *const u16,
        pasta: *const u16,
        mostrar: i32,
    ) -> isize;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(
        janela: *mut std::ffi::c_void,
        texto: *const u16,
        titulo: *const u16,
        tipo: u32,
    ) -> i32;
}

/// Falhas ao reabrir o aplicativo elevado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroElevacao {
    /// O caminho do executavel atual nao pode ser lido.
    Caminho(String),
    /// O usuario cancelou o pedido de elevacao do Windows.
    Cancelada,
    /// O Windows recusou a abertura elevada.
    Recusada(i32),
}

impl fmt::Display for ErroElevacao {
    /// Escreve a explicacao em portugues para diagnosticos.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(&self.mensagem(Idioma::Portugues))
    }
}

impl ErroElevacao {
    /// Texto para a interface no idioma pedido.
    pub fn mensagem(&self, idioma: Idioma) -> String {
        match self {
            Self::Caminho(erro) => {
                idioma::formatar(idioma, erros::ERRO_ELEVACAO_CAMINHO, &[erro])
            }
            Self::Cancelada => idioma::texto(idioma, erros::ERRO_ELEVACAO_CANCELADA).to_string(),
            Self::Recusada(codigo) => idioma::formatar(
                idioma,
                erros::ERRO_ELEVACAO_RECUSADA,
                &[&codigo.to_string()],
            ),
        }
    }
}

impl std::error::Error for ErroElevacao {}

/// Verdadeiro quando o token do processo atual esta elevado.
pub fn processo_elevado() -> bool {
    let mut token: Handle = std::ptr::null_mut();
    // SAFETY: GetCurrentProcess devolve um pseudo handle valido e token e preenchido pela chamada.
    let abriu = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if abriu == 0 || token.is_null() {
        return false;
    }
    let mut elevacao = TokenElevation { elevado: 0 };
    let mut retornado: u32 = 0;
    // SAFETY: o token foi aberto com consulta e o buffer tem o tamanho da estrutura.
    let consultou = unsafe {
        GetTokenInformation(
            token,
            TOKEN_ELEVATION,
            &mut elevacao as *mut TokenElevation as *mut u8,
            std::mem::size_of::<TokenElevation>() as u32,
            &mut retornado,
        )
    };
    // SAFETY: o token veio de OpenProcessToken e e fechado uma unica vez.
    unsafe {
        CloseHandle(token);
    }
    consultou != 0 && elevacao.elevado != 0
}

/// Reabre o executavel atual com o verbo runas, preservando pasta e argumentos.
///
/// # Errors
///
/// Retorna erro quando o caminho atual nao pode ser lido, quando o usuario
/// cancela o pedido de elevacao ou quando o Windows recusa a abertura.
pub fn reabrir_elevado() -> Result<(), ErroElevacao> {
    let executavel =
        std::env::current_exe().map_err(|erro| ErroElevacao::Caminho(erro.to_string()))?;
    let argumentos: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|valor| acoes_shell::quotar_se_precisar(&valor.to_string_lossy()))
        .collect();
    let parametros = argumentos.join(" ");
    let pasta = std::env::current_dir()
        .ok()
        .map(|caminho| caminho.to_string_lossy().into_owned());
    let parametros = if parametros.is_empty() {
        None
    } else {
        Some(parametros.as_str())
    };
    let operacao = para_wide("runas");
    let arquivo = para_wide(&executavel.to_string_lossy());
    let parametros = parametros.map(para_wide);
    let pasta = pasta.as_deref().map(para_wide);
    // SAFETY: todas as cadeias vivem ate o fim da chamada e sao terminadas em zero.
    let resultado = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operacao.as_ptr(),
            arquivo.as_ptr(),
            parametros
                .as_ref()
                .map(|valor| valor.as_ptr())
                .unwrap_or(std::ptr::null()),
            pasta
                .as_ref()
                .map(|valor| valor.as_ptr())
                .unwrap_or(std::ptr::null()),
            1,
        )
    };
    if resultado > 32 {
        return Ok(());
    }
    if resultado == 5 {
        Err(ErroElevacao::Cancelada)
    } else {
        Err(ErroElevacao::Recusada(resultado as i32))
    }
}

/// Mostra uma caixa de mensagem nativa quando nao e possivel reabrir elevado.
pub fn avisar_erro(erro: &ErroElevacao, idioma: Idioma) {
    let texto = idioma::formatar(
        idioma,
        erros::ERRO_ELEVACAO_ADMIN,
        &[&erro.mensagem(idioma)],
    );
    let titulo = para_wide(idioma::texto(idioma, base::BASE_APP_MARCA));
    let mensagem = para_wide(&texto);
    // SAFETY: as duas cadeias vivem durante a chamada e sao terminadas em zero.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            mensagem.as_ptr(),
            titulo.as_ptr(),
            0x0000_0010,
        );
    }
}

#[cfg(test)]
mod test {
    use super::ErroElevacao;
    use gt_core::idioma::Idioma;

    // Erro de cancelamento explica que a elevacao nao foi concluida.
    #[test]
    fn cancelamento_tem_mensagem() {
        assert!(ErroElevacao::Cancelada.to_string().contains("cancelada"));
        assert!(ErroElevacao::Recusada(5).to_string().contains("erro 5"));
        assert!(
            ErroElevacao::Cancelada
                .mensagem(Idioma::Ingles)
                .contains("canceled")
        );
        assert!(ErroElevacao::Recusada(5).mensagem(Idioma::Chines).contains('5'));
    }
}
