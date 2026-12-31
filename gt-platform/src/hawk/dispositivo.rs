//! Abertura do dispositivo HAWK, inicializacao da sessao e portas IO.

use std::ffi::c_void;

use super::erro::{ErroHawk, ResultadoInicializacao};
use super::winapi::{
    CloseHandle, CreateFileW, DISPOSITIVO_HAWK, DeviceIoControl, FILE_SHARE_READ, FILE_SHARE_WRITE,
    GENERIC_READ, GENERIC_WRITE, Handle, IOCTL_ACESSO_HARDWARE, IOCTL_INICIALIZAR, IOCTL_VERSAO,
    OPEN_EXISTING, invalido, para_wide, ultimo_erro,
};

const ESPACO_PORTA_IO: u16 = 1;
const OPERACAO_LER: u8 = 0;
const OPERACAO_ESCREVER: u8 = 1;
const VERSAO_PACOTE: u32 = 1;
const VERSAO_RESULTADO_INICIALIZACAO: u32 = 1;
const ESTADO_INICIALIZADO: u32 = 2;

/// Pacote de acesso generico anexado ao driver (DriverHardwareAccessPacket).
#[repr(C)]
#[derive(Clone, Copy)]
struct PacoteAcesso {
    tamanho: u32,
    versao: u32,
    espaco: u16,
    operacao: u8,
    comprimento: u8,
    reservado: u32,
    endereco: u64,
    deslocamento: u32,
    reservado2: u32,
    valor: u64,
}

/// Versao do driver (DriverVersion).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct PacoteVersao {
    maior: u32,
    menor: u32,
    correcao: u32,
}

/// Handle aberto do dispositivo HAWK.
pub struct Hawk {
    pub(crate) handle: Handle,
}

impl Hawk {
    /// Abre o dispositivo do driver.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o servico nao esta em execucao ou o acesso e negado.
    pub fn abrir() -> Result<Self, ErroHawk> {
        let nome = para_wide(DISPOSITIVO_HAWK);
        // SAFETY: nome terminado em zero valido durante a chamada; demais
        // argumentos seguem o padrao de abertura de dispositivo do driver.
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
        if invalido(handle) {
            return Err(ErroHawk::SemDriver(ultimo_erro()));
        }
        Ok(Self { handle })
    }

    /// Envia um codigo de controle com entrada e saida no mesmo buffer.
    pub(crate) fn controlar(
        &self,
        codigo: u32,
        buffer: *mut c_void,
        tamanho: u32,
    ) -> Result<u32, ErroHawk> {
        let mut retornado: u32 = 0;
        // SAFETY: o buffer vive durante a chamada, entrada e saida sao o
        // mesmo buffer com o tamanho real, como o cliente oficial faz.
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                codigo,
                buffer as *const c_void,
                tamanho,
                buffer,
                tamanho,
                &mut retornado,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(ErroHawk::FalhaIoctl {
                funcao: format!("ioctl 0x{codigo:08X}"),
                codigo: ultimo_erro(),
            });
        }
        Ok(retornado)
    }

    /// Envia um codigo de controle sem entrada, apenas com saida.
    pub(crate) fn controlar_saida(
        &self,
        codigo: u32,
        saida: *mut c_void,
        tamanho: u32,
    ) -> Result<u32, ErroHawk> {
        let mut retornado: u32 = 0;
        // SAFETY: saida vive durante a chamada com o tamanho informado;
        // entrada nula como o protocolo de consulta de tamanho espera.
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                codigo,
                std::ptr::null(),
                0,
                saida,
                tamanho,
                &mut retornado,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(ErroHawk::FalhaIoctl {
                funcao: format!("ioctl 0x{codigo:08X}"),
                codigo: ultimo_erro(),
            });
        }
        Ok(retornado)
    }

    /// Envia um codigo de controle sem entrada nem saida para medir o tamanho.
    pub(crate) fn controlar_nulo(&self, codigo: u32) -> Result<u32, ErroHawk> {
        let mut retornado: u32 = 0;
        // SAFETY: sem buffers; o driver apenas devolve o tamanho necessario.
        let ok = unsafe {
            DeviceIoControl(
                self.handle,
                codigo,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                0,
                &mut retornado,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            let erro = ultimo_erro();
            if erro == 234 {
                return Ok(retornado);
            }
            return Err(ErroHawk::FalhaIoctl {
                funcao: format!("ioctl 0x{codigo:08X}"),
                codigo: erro,
            });
        }
        Ok(retornado)
    }

    /// Inicializa a sessao atual no driver.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver recusa a sessao ou responde incompleto.
    pub fn inicializar(&self) -> Result<ResultadoInicializacao, ErroHawk> {
        let mut resultado = ResultadoInicializacao::default();
        let tamanho = std::mem::size_of::<ResultadoInicializacao>() as u32;
        let retornado = self.controlar(
            IOCTL_INICIALIZAR,
            (&mut resultado as *mut ResultadoInicializacao) as *mut c_void,
            tamanho,
        )?;
        if retornado < tamanho
            || resultado.tamanho != tamanho
            || resultado.versao != VERSAO_RESULTADO_INICIALIZACAO
        {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "inicializar".to_string(),
                requerido: tamanho,
                retornado,
            });
        }
        if resultado.estado != ESTADO_INICIALIZADO || resultado.status < 0 {
            return Err(ErroHawk::InicializacaoRecusada {
                estado: resultado.estado,
                status: resultado.status,
            });
        }
        Ok(resultado)
    }

    /// Le a versao do driver em execucao.
    ///
    /// # Errors
    ///
    /// Retorna erro quando a chamada falha ou a resposta vem incompleta.
    pub fn versao(&self) -> Result<(u32, u32, u32), ErroHawk> {
        let mut pacote = PacoteVersao::default();
        let tamanho = std::mem::size_of::<PacoteVersao>() as u32;
        let retornado = self.controlar(
            IOCTL_VERSAO,
            (&mut pacote as *mut PacoteVersao) as *mut c_void,
            tamanho,
        )?;
        if retornado < tamanho {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "versao".to_string(),
                requerido: tamanho,
                retornado,
            });
        }
        Ok((pacote.maior, pacote.menor, pacote.correcao))
    }

    /// Monta o pacote de acesso a uma porta IO.
    fn pacote(porta: u16, operacao: u8, valor: u64) -> PacoteAcesso {
        PacoteAcesso {
            tamanho: std::mem::size_of::<PacoteAcesso>() as u32,
            versao: VERSAO_PACOTE,
            espaco: ESPACO_PORTA_IO,
            operacao,
            comprimento: 1,
            reservado: 0,
            endereco: u64::from(porta),
            deslocamento: 0,
            reservado2: 0,
            valor,
        }
    }

    /// Le um byte de uma porta IO.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver recusa a porta ou responde incompleto.
    pub fn ler_porta(&self, porta: u16) -> Result<u8, ErroHawk> {
        let mut pacote = Self::pacote(porta, OPERACAO_LER, 0);
        let tamanho = std::mem::size_of::<PacoteAcesso>() as u32;
        let retornado = self.controlar(
            IOCTL_ACESSO_HARDWARE,
            (&mut pacote as *mut PacoteAcesso) as *mut c_void,
            tamanho,
        )?;
        if retornado < tamanho {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "ler porta".to_string(),
                requerido: tamanho,
                retornado,
            });
        }
        Ok(pacote.valor as u8)
    }

    /// Escreve um byte em uma porta IO.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver recusa a porta.
    pub fn escrever_porta(&self, porta: u16, valor: u8) -> Result<(), ErroHawk> {
        let mut pacote = Self::pacote(porta, OPERACAO_ESCREVER, u64::from(valor));
        let tamanho = std::mem::size_of::<PacoteAcesso>() as u32;
        self.controlar(
            IOCTL_ACESSO_HARDWARE,
            (&mut pacote as *mut PacoteAcesso) as *mut c_void,
            tamanho,
        )?;
        Ok(())
    }
}

impl Drop for Hawk {
    /// Fecha o handle do dispositivo uma unica vez.
    fn drop(&mut self) {
        if !invalido(self.handle) {
            // SAFETY: handle aberto por CreateFileW neste objeto e ainda
            // nao fechado; fechar uma unica vez ao final da vida.
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::hawk::winapi::{IOCTL_ACESSO_HARDWARE, IOCTL_INICIALIZAR, IOCTL_VERSAO};

    // Confere os tamanhos dos pacotes contra o protocolo do driver.
    #[test]
    fn tamanhos_de_pacote_batem_com_o_protocolo() {
        assert_eq!(std::mem::size_of::<PacoteAcesso>(), 40);
        assert_eq!(std::mem::size_of::<ResultadoInicializacao>(), 24);
        assert_eq!(std::mem::size_of::<PacoteVersao>(), 12);
    }

    // Confere os codigos de controle contra as constantes do DriverAPI.
    #[test]
    fn codigos_de_controle_batem_com_as_constantes() {
        assert_eq!(IOCTL_VERSAO, 0x8000_6004);
        assert_eq!(IOCTL_INICIALIZAR, 0x8000_E008);
        assert_eq!(IOCTL_ACESSO_HARDWARE, 0x8000_E00C);
    }
}
