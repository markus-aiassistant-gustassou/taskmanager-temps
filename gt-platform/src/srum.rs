//! Acesso ao SRUM pela `srumapi.dll`, com leitura defensiva dos registros.

use std::ffi::{c_void, CString};
use std::sync::OnceLock;

use gt_core::historico_aplicativos::RegistroUsoSrum;
use gt_core::tempo;

use crate::hawk::winapi::para_wide;
use crate::srum_registros::converter;

pub use crate::srum_registros::{sid_para_texto, sid_valido};

/// Provedor de uso de rede do SRUM.
pub const PROVEDOR_REDE: u32 = 0;
/// Provedor de uso de recursos (CPU) do SRUM.
pub const PROVEDOR_RECURSOS: u32 = 1;
/// Provedor de notificacoes do SRUM.
pub const PROVEDOR_NOTIFICACOES: u32 = 2;
/// Escopo do usuario atual.
pub const ESCOPO_USUARIO_ATUAL: u32 = 1;
/// Escopo de todos os usuarios.
pub const ESCOPO_TODOS_USUARIOS: u32 = 2;
/// Mensagem quando o Windows nao oferece a leitura.
pub const MENSAGEM_INDISPONIVEL: &str =
    "Este Windows não oferece a leitura do histórico de aplicativos.";

/// Falha ao consultar o SRUM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroSrum {
    /// A `srumapi.dll` ou uma funcao esperada nao existe neste Windows.
    Indisponivel,
    /// A consulta ou a leitura dos registros falhou.
    Falha(String),
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SystemTimeSrum {
    ano: u16,
    mes: u16,
    dia_semana: u16,
    dia: u16,
    hora: u16,
    minuto: u16,
    segundo: u16,
    milissegundo: u16,
}

impl SystemTimeSrum {
    /// SystemTime a partir de segundos Unix UTC.
    fn de_unix(segundos: i64) -> Self {
        let d = tempo::unix_para_data_utc(segundos);
        Self {
            ano: d.ano,
            mes: d.mes as u16,
            dia_semana: d.dia_semana,
            dia: d.dia as u16,
            hora: d.hora as u16,
            minuto: d.minuto as u16,
            segundo: d.segundo as u16,
            milissegundo: 0,
        }
    }

    /// Segundos Unix UTC correspondentes, ou None se a data for invalida.
    pub(crate) fn para_unix(self) -> Option<i64> {
        let data = tempo::DataUtc {
            ano: self.ano,
            mes: self.mes as u8,
            dia: self.dia as u8,
            hora: self.hora as u8,
            minuto: self.minuto as u8,
            segundo: self.segundo as u8,
            dia_semana: self.dia_semana,
        };
        tempo::data_utc_para_unix(&data)
    }
}

#[repr(C)]
pub(crate) struct RegistroSrum {
    pub(crate) momento: SystemTimeSrum,
    pub(crate) tipo_identidade: u32,
    _reservado1: u32,
    pub(crate) nome: *const u16,
    pub(crate) tamanho_sid: u32,
    _reservado2: u32,
    pub(crate) sid: *const c_void,
    pub(crate) quantidade_campos: u16,
    _reservado3: [u8; 6],
    pub(crate) campos: *const CampoSrum,
}

#[repr(C)]
pub(crate) struct CampoSrum {
    pub(crate) id: u16,
    _reservado: u16,
    pub(crate) tipo: u32,
    pub(crate) valor: u64,
    _dados: *const c_void,
}

#[repr(C)]
pub(crate) struct ConjuntoRegistrosSrum {
    pub(crate) quantidade: u32,
    _reservado: u32,
    pub(crate) registros: *const RegistroSrum,
}

type FnQuery = unsafe extern "system" fn(
    u32,
    *const SystemTimeSrum,
    *const SystemTimeSrum,
    u32,
    *mut *mut ConjuntoRegistrosSrum,
) -> u32;
type FnFree = unsafe extern "system" fn(*mut ConjuntoRegistrosSrum);

const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;

/// API do SRUM carregada dinamicamente, para tolerar Windows sem a DLL.
struct SrumApi {
    modulo: *mut c_void,
    query: FnQuery,
    liberar: FnFree,
}

// SAFETY: os ponteiros apontam para funcoes da DLL carregada no processo e
// nunca sao alterados depois de criados.
unsafe impl Send for SrumApi {}
unsafe impl Sync for SrumApi {}

unsafe extern "system" {
    fn LoadLibraryExW(nome: *const u16, arquivo: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(modulo: *mut c_void, nome: *const u8) -> *mut c_void;
    fn FreeLibrary(modulo: *mut c_void) -> i32;
    fn GetModuleFileNameW(modulo: *mut c_void, nome: *mut u16, tamanho: u32) -> u32;
    fn GetSystemDirectoryW(buffer: *mut u16, tamanho: u32) -> u32;
}

/// Normaliza uma pasta para comparacao sem caixa, sem barra final e sem prefixo verbatim.
fn normalizar_pasta(texto: &str) -> String {
    let sem_prefixo = texto.strip_prefix(r"\\?\").unwrap_or(texto);
    sem_prefixo
        .trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_lowercase()
}

/// Verdadeiro quando o caminho do modulo fica diretamente dentro da pasta informada.
fn modulo_na_pasta(caminho_modulo: &str, pasta_sistema: &str) -> bool {
    let modulo = caminho_modulo
        .strip_prefix(r"\\?\")
        .unwrap_or(caminho_modulo)
        .replace('/', "\\");
    let Some((pai, arquivo)) = modulo.rsplit_once('\\') else {
        return false;
    };
    !arquivo.is_empty() && normalizar_pasta(pai) == normalizar_pasta(pasta_sistema)
}

/// Caminho completo do modulo carregado, quando o Windows informa.
fn caminho_do_modulo(modulo: *mut c_void) -> Option<String> {
    let mut buffer = vec![0u16; 1024];
    loop {
        // SAFETY: o buffer tem espaco para o nome do modulo carregado.
        let escrito = unsafe { GetModuleFileNameW(modulo, buffer.as_mut_ptr(), buffer.len() as u32) };
        if escrito == 0 {
            return None;
        }
        let escrito = escrito as usize;
        if escrito < buffer.len() {
            return Some(String::from_utf16_lossy(&buffer[..escrito]));
        }
        if buffer.len() >= 32768 {
            return None;
        }
        buffer = vec![0u16; buffer.len() * 2];
    }
}

/// Pasta System32 informada pelo Windows, sem barra final.
fn pasta_sistema() -> Option<String> {
    let mut buffer = vec![0u16; 260];
    loop {
        // SAFETY: o buffer tem espaco para o caminho do diretorio de sistema.
        let escrito = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
        if escrito == 0 {
            return None;
        }
        let escrito = escrito as usize;
        if escrito < buffer.len() {
            return Some(String::from_utf16_lossy(&buffer[..escrito]));
        }
        buffer = vec![0u16; escrito + 1];
    }
}

/// Confere que o modulo carregado fica dentro da pasta System32 do Windows.
fn modulo_na_system32(modulo: *mut c_void) -> bool {
    let Some(caminho) = caminho_do_modulo(modulo) else {
        return false;
    };
    let Some(pasta) = pasta_sistema() else {
        return false;
    };
    modulo_na_pasta(&caminho, &pasta)
}

/// Carrega a srumapi.dll uma unica vez por processo.
fn carregar_api() -> Option<&'static SrumApi> {
    static API: OnceLock<Option<SrumApi>> = OnceLock::new();
    API.get_or_init(|| {
        let nome = para_wide("srumapi.dll");
        // SAFETY: o nome termina em zero e a busca fica restrita ao System32.
        let modulo = unsafe {
            LoadLibraryExW(
                nome.as_ptr(),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if modulo.is_null() {
            return None;
        }
        if !modulo_na_system32(modulo) {
            // SAFETY: modulo carregado acima e descartado por nao estar no System32.
            unsafe {
                FreeLibrary(modulo);
            }
            return None;
        }
        let nome_query = CString::new("SruQueryStats").ok()?;
        let nome_free = CString::new("SruFreeRecordSet").ok()?;
        // SAFETY: o modulo esta carregado e os nomes terminam em zero.
        let query = unsafe { GetProcAddress(modulo, nome_query.as_ptr() as *const u8) };
        let liberar = unsafe { GetProcAddress(modulo, nome_free.as_ptr() as *const u8) };
        if query.is_null() || liberar.is_null() {
            // SAFETY: modulo carregado acima e nao sera usado.
            unsafe {
                FreeLibrary(modulo);
            }
            return None;
        }
        Some(SrumApi {
            modulo,
            query: unsafe { std::mem::transmute::<*mut c_void, FnQuery>(query) },
            liberar: unsafe { std::mem::transmute::<*mut c_void, FnFree>(liberar) },
        })
    })
    .as_ref()
}

impl Drop for SrumApi {
    /// Descarrega a DLL ao fim da vida da API estatica.
    fn drop(&mut self) {
        if !self.modulo.is_null() {
            // SAFETY: modulo carregado por LoadLibraryExW nesta estrutura.
            unsafe {
                FreeLibrary(self.modulo);
            }
        }
    }
}

/// Confere os tamanhos das estruturas no x64, como o teste do C#.
pub fn tamanhos_corretos() -> bool {
    std::mem::size_of::<RegistroSrum>() == 0x40
        && std::mem::size_of::<CampoSrum>() == 0x18
        && std::mem::size_of::<ConjuntoRegistrosSrum>() == 16
        && std::mem::size_of::<SystemTimeSrum>() == 16
}

/// Mensagem de erro do Windows para um codigo.
pub(crate) fn mensagem_erro(codigo: u32) -> String {
    std::io::Error::from_raw_os_error(codigo as i32).to_string()
}

/// Libera o conjunto de registros devolvido pela API.
struct ConjuntoGuard {
    api: &'static SrumApi,
    ponteiro: *mut ConjuntoRegistrosSrum,
}

impl Drop for ConjuntoGuard {
    /// Chama SruFreeRecordSet uma unica vez.
    fn drop(&mut self) {
        // SAFETY: ponteiro devolvido por SruQueryStats e ainda nao liberado.
        unsafe {
            (self.api.liberar)(self.ponteiro);
        }
    }
}

/// Consulta um provedor do SRUM e devolve os registros ja reduzidos.
pub fn consultar(
    provedor: u32,
    inicio_unix: i64,
    fim_unix: i64,
    escopo: u32,
) -> Result<Vec<RegistroUsoSrum>, ErroSrum> {
    let Some(api) = carregar_api() else {
        return Err(ErroSrum::Indisponivel);
    };
    let inicio = SystemTimeSrum::de_unix(inicio_unix);
    let fim = SystemTimeSrum::de_unix(fim_unix);
    let mut conjunto: *mut ConjuntoRegistrosSrum = std::ptr::null_mut();
    // SAFETY: as datas sao locais e o ponteiro de saida recebe o conjunto.
    let erro = unsafe { (api.query)(provedor, &inicio, &fim, escopo, &mut conjunto) };
    if erro != 0 {
        return Err(ErroSrum::Falha(mensagem_erro(erro)));
    }
    if conjunto.is_null() {
        return Ok(Vec::new());
    }
    let _guarda = ConjuntoGuard {
        api,
        ponteiro: conjunto,
    };
    // SAFETY: o ponteiro foi devolvido pela API e fica vivo ate o guarda soltar.
    let bruto = unsafe { &*conjunto };
    converter(provedor, bruto).map_err(ErroSrum::Falha)
}

#[cfg(test)]
mod test {
    use super::*;

    // Tamanhos das estruturas batem com o layout do x64.
    #[test]
    fn tamanhos_das_estruturas() {
        assert!(tamanhos_corretos(), "tamanhos inesperados");
    }

    // Validacao de SID igual aos casos do teste C#.
    #[test]
    fn valida_sid() {
        let valido = [1u8, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
        let truncado = [1u8, 1, 0, 0, 0];
        let revisao2 = [2u8, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
        let contagem_errada = [1u8, 2, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
        assert!(sid_valido(&valido));
        assert!(!sid_valido(&truncado));
        assert!(!sid_valido(&revisao2));
        assert!(!sid_valido(&contagem_errada));
        assert_eq!(sid_para_texto(&valido).as_deref(), Some("S-1-5-18"));
    }

    // Conversao de data UTC ida e volta pelo SystemTime do SRUM.
    #[test]
    fn system_time_ida_e_volta() {
        let t = SystemTimeSrum::de_unix(1_795_380_000);
        let volta = t.para_unix().expect("data valida");
        assert_eq!(volta, 1_795_380_000);
    }

    // DLL em pasta temporaria e recusada pelo caminho, sem carregar a biblioteca.
    #[test]
    fn dll_em_pasta_temporaria_e_recusada() {
        let pasta = std::env::temp_dir().join(format!("gt-srum-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&pasta);
        let dll = pasta.join("srumapi.dll");
        let _ = std::fs::write(&dll, b"nao e uma dll");
        let caminho = dll.to_string_lossy();
        let sistema = r"C:\Windows\System32";
        assert!(!modulo_na_pasta(&caminho, sistema));
        assert!(!modulo_na_pasta(r"C:\Temp\Windows\System32\srumapi.dll", sistema));
        assert!(modulo_na_pasta(r"C:\Windows\System32\srumapi.dll", r"c:\windows\system32\"));
        assert!(modulo_na_pasta(r"\\?\C:\Windows\System32\srumapi.dll", sistema));
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
