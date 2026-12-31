//! Cliente minimo do driver PawnIO.
//!
//! O driver expoe um dispositivo chamado `\\?\GLOBALROOT\Device\PawnIO`.
//! Carregar um modulo significa enviar o binario do modulo ao driver, e
//! executar uma funcao significa enviar o nome da funcao, entradas e o
//! espaco de saida esperado. Os codigos de controle seguem o cabecalho
//! `PawnIOLib.h` distribuido com o driver.

use std::ffi::c_void;

type Handle = *mut c_void;

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;
const IOCTL_CARREGAR: u32 = (41_394 << 16) | (0x821 << 2);
const IOCTL_EXECUTAR: u32 = (41_394 << 16) | (0x841 << 2);
const NOME_FUNCAO_BYTES: usize = 32;

unsafe extern "system" {
    fn CreateFileW(
        nome: *const u16,
        acesso: u32,
        compartilhamento: u32,
        seguranca: *mut c_void,
        criacao: u32,
        flags: u32,
        modelo: *mut c_void,
    ) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn DeviceIoControl(
        handle: Handle,
        codigo: u32,
        entrada: *const c_void,
        entrada_tamanho: u32,
        saida: *mut c_void,
        saida_tamanho: u32,
        retornado: *mut u32,
        sobreposto: *mut c_void,
    ) -> i32;
}

/// Erros de comunicacao com o driver PawnIO.
#[derive(Debug, thiserror::Error)]
pub enum ErroSensor {
    /// O dispositivo do driver nao abriu.
    #[error("nao foi possivel abrir o dispositivo PawnIO (erro {0})")]
    SemDriver(i32),
    /// O modulo nao carregou no driver.
    #[error("o modulo PawnIO nao carregou (erro {0})")]
    CarregamentoFalhou(i32),
    /// Uma chamada ao modulo falhou.
    #[error("a chamada {funcao} ao PawnIO falhou (erro {codigo})")]
    ExecucaoFalhou {
        /// Nome da funcao chamada.
        funcao: String,
        /// Codigo de erro do Windows.
        codigo: i32,
    },
}

/// Le o ultimo erro do Windows na thread atual.
fn ultimo_erro_windows() -> i32 {
    unsafe extern "system" {
        fn GetLastError() -> u32;
    }
    // SAFETY: GetLastError nao tem precondicoes e apenas le o ultimo erro da thread.
    unsafe { GetLastError() as i32 }
}

/// Converte um texto para UTF-16 terminado em zero.
fn para_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Um executor do PawnIO com um modulo carregado.
pub struct PawnIo {
    handle: Handle,
}

impl PawnIo {
    /// Abre o dispositivo do driver.
    ///
    /// # Errors
    ///
    /// Retorna `ErroSensor::SemDriver` quando o driver nao esta instalado ou nao responde.
    pub fn abrir() -> Result<Self, ErroSensor> {
        let nome = para_wide(r"\\?\GLOBALROOT\Device\PawnIO");
        // SAFETY: nome e uma cadeia terminada em zero valida durante toda a chamada;
        // os demais ponteiros sao nulos, como o proprio driver espera.
        let handle = unsafe {
            CreateFileW(
                nome.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if handle.is_null() || handle as isize == -1 {
            return Err(ErroSensor::SemDriver(ultimo_erro_windows()));
        }
        Ok(Self { handle })
    }

    /// Carrega um binario de modulo no executor.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver rejeita o modulo.
    pub fn carregar_modulo(&self, binario: &[u8]) -> Result<(), ErroSensor> {
        // SAFETY: o buffer do modulo vive durante a chamada e o tamanho
        // enviado corresponde exatamente a ele.
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                IOCTL_CARREGAR,
                binario.as_ptr() as *const c_void,
                binario.len() as u32,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(ErroSensor::CarregamentoFalhou(ultimo_erro_windows()));
        }
        Ok(())
    }

    /// Executa uma funcao do modulo carregado.
    ///
    /// # Errors
    ///
    /// Retorna erro quando a chamada nao completa.
    pub fn executar(
        &self,
        nome: &str,
        entrada: &[i64],
        saida_len: usize,
    ) -> Result<Vec<i64>, ErroSensor> {
        let mut buffer_entrada = vec![0u8; NOME_FUNCAO_BYTES + entrada.len() * 8];
        let nome_bytes = nome.as_bytes();
        let copia = nome_bytes.len().min(NOME_FUNCAO_BYTES - 1);
        buffer_entrada[..copia].copy_from_slice(&nome_bytes[..copia]);
        for (i, valor) in entrada.iter().enumerate() {
            let inicio = NOME_FUNCAO_BYTES + i * 8;
            buffer_entrada[inicio..inicio + 8].copy_from_slice(&valor.to_le_bytes());
        }
        let mut buffer_saida = vec![0u8; saida_len * 8];
        let mut retornado: u32 = 0;
        // SAFETY: ambos os buffers vivem durante a chamada, os tamanhos sao
        // os tamanhos reais dos buffers e retornado recebe a quantidade escrita.
        let ponteiro_saida = if buffer_saida.is_empty() {
            std::ptr::null_mut()
        } else {
            buffer_saida.as_mut_ptr() as *mut c_void
        };
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                IOCTL_EXECUTAR,
                buffer_entrada.as_ptr() as *const c_void,
                buffer_entrada.len() as u32,
                ponteiro_saida,
                buffer_saida.len() as u32,
                &mut retornado,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(ErroSensor::ExecucaoFalhou {
                funcao: nome.to_string(),
                codigo: ultimo_erro_windows(),
            });
        }
        let quantidade = (retornado as usize / 8).min(saida_len);
        let mut saida = Vec::with_capacity(quantidade);
        for i in 0..quantidade {
            let inicio = i * 8;
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&buffer_saida[inicio..inicio + 8]);
            saida.push(i64::from_le_bytes(bytes));
        }
        Ok(saida)
    }
}

impl Drop for PawnIo {
    /// Fecha o handle do PawnIO uma unica vez.
    fn drop(&mut self) {
        if !self.handle.is_null() && self.handle as isize != -1 {
            // SAFETY: o handle foi aberto por CreateFileW neste objeto e
            // ainda nao foi fechado; fechar uma unica vez ao final da vida.
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

/// Situacao do driver PawnIO na maquina.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeteccaoPawnIo {
    /// Verdadeiro quando o servico do driver esta instalado.
    pub instalado: bool,
    /// Versao do arquivo do driver, como `2.2.0.0`.
    pub versao: String,
    /// Verdadeiro quando o servico do driver esta em execucao.
    pub servico_em_execucao: bool,
}

/// Converte `\SystemRoot\...` no caminho completo do arquivo do driver.
fn caminho_do_driver(image_path: &str) -> String {
    let limpo = image_path.trim().trim_matches('"');
    if let Some(resto) = limpo.strip_prefix(r"\SystemRoot\") {
        let raiz = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        return format!("{raiz}\\{resto}");
    }
    limpo.to_string()
}

/// Detecta instalacao, versao e execucao do driver PawnIO.
pub fn detectar_pawnio() -> DeteccaoPawnIo {
    let chave = crate::registro::ChaveRegistro::abrir(r"SYSTEM\CurrentControlSet\Services\PawnIO");
    let Some(chave) = chave else {
        return DeteccaoPawnIo::default();
    };
    let image_path = chave.texto("ImagePath").unwrap_or_default();
    let instalado = !image_path.trim().is_empty();
    let versao = if instalado {
        let caminho = caminho_do_driver(&image_path);
        crate::arquivo_versao::obter_versao_arquivo(&caminho)
    } else {
        String::new()
    };
    DeteccaoPawnIo {
        instalado,
        versao,
        servico_em_execucao: crate::servicos::servico_em_execucao("PawnIO"),
    }
}

/// Verdadeiro quando o PawnIO esta ausente ou abaixo da versao 2.0.
pub fn precisa_instalar_pawnio(instalado: bool, versao: &str) -> bool {
    if !instalado {
        return true;
    }
    let partes: Vec<u32> = versao
        .trim()
        .split('.')
        .map(|p| p.parse::<u32>().ok())
        .collect::<Option<Vec<u32>>>()
        .unwrap_or_default();
    if partes.is_empty() {
        return false;
    }
    let mut numeros = [0u32; 4];
    for (i, valor) in partes.iter().take(4).enumerate() {
        numeros[i] = *valor;
    }
    numeros < [2, 0, 0, 0]
}

/// Verdadeiro quando o PawnIO esta instalado mas nao abriu o dispositivo.
pub fn precisa_reparar_pawnio(instalado: bool, falhou_abertura: bool) -> bool {
    instalado && falhou_abertura
}

/// Verdadeiro quando a falha indica que o dispositivo do PawnIO nao abriu.
pub fn erro_indica_reparo(erro: &ErroSensor) -> bool {
    matches!(erro, ErroSensor::SemDriver(_))
}

#[cfg(test)]
mod test {
    use super::*;

    // Regras do C# para precisar instalar o PawnIO.
    #[test]
    fn regra_de_instalacao() {
        assert!(precisa_instalar_pawnio(false, ""));
        assert!(precisa_instalar_pawnio(true, "1.9.0.0"));
        assert!(!precisa_instalar_pawnio(true, "2.2.0.0"));
        assert!(!precisa_instalar_pawnio(true, "texto-invalido"));
    }

    // Instalado e sem abrir o dispositivo pede reparo; ausente nao.
    #[test]
    fn regra_de_reparo() {
        assert!(precisa_reparar_pawnio(true, true));
        assert!(!precisa_reparar_pawnio(true, false));
        assert!(!precisa_reparar_pawnio(false, true));
        assert!(!precisa_reparar_pawnio(false, false));
    }

    // So a falha ao abrir o dispositivo pede reinstalacao do driver.
    #[test]
    fn erro_de_abertura_indica_reparo() {
        assert!(erro_indica_reparo(&ErroSensor::SemDriver(5)));
        assert!(!erro_indica_reparo(&ErroSensor::CarregamentoFalhou(5)));
        assert!(!erro_indica_reparo(&ErroSensor::ExecucaoFalhou {
            funcao: "ioctl_read_msr".to_string(),
            codigo: 5,
        }));
    }

    // Na maquina de referencia o driver esta instalado e com versao 2.x.
    #[test]
    fn deteccao_real() {
        let deteccao = detectar_pawnio();
        eprintln!("PawnIO={deteccao:?}");
        assert!(deteccao.instalado, "PawnIO nao detectado");
        assert!(deteccao.versao.starts_with("2."), "versao={}", deteccao.versao);
    }
}
