//! Cliente minimo do driver HAWK (BlackSharp), para acesso generico a portas.
//!
//! O driver expoe o dispositivo `\\?\GLOBALROOT\Device\HAWK` e e carregado
//! como servico de kernel chamado HAWK. Depois da inicializacao da sessao,
//! leitura e escrita de porta IO usam um pacote unico (no DriverAPI:
//! `TryReadHardwareAccessValue` / `TryWriteHardwareAccessValue`) com os
//! codigos de controle derivados das constantes do projeto BlackSharp.Driver.
//! Este caminho evita o transporte de chip do driver: a sequencia SuperIO
//! e montada aqui, segurando o mesmo mutex global do barramento ISA.

use std::ffi::c_void;
use std::path::Path;

type Handle = *mut c_void;

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const OPEN_EXISTING: u32 = 3;

const SC_MANAGER_CONNECT: u32 = 0x0001;
const SC_MANAGER_CREATE_SERVICE: u32 = 0x0002;
const SERVICE_QUERY_STATUS: u32 = 0x0004;
const SERVICE_START: u32 = 0x0010;
const SERVICE_KERNEL_DRIVER: u32 = 0x0000_0001;
const SERVICE_DEMAND_START: u32 = 3;
const SERVICE_ERROR_NORMAL: u32 = 1;
const ERRO_SERVICO_INEXISTENTE: i32 = 1060;
const ERRO_SERVICO_JA_INICIADO: i32 = 1056;
const ESPERA_OBJETO: u32 = 0;
const ESPERA_ABANDONADA: u32 = 0x80;
const ESPERA_MS_MUTEX: u32 = 10_000;

const DISPOSITIVO_HAWK: &str = r"\\?\GLOBALROOT\Device\HAWK";
const NOME_MUTEX_ISA: &str = r"Global\Access_ISABUS.HTP.Method";

const fn codigo_controle(tipo: u32, funcao: u32, metodo: u32, acesso: u32) -> u32 {
    (tipo << 16) | (acesso << 14) | (funcao << 2) | metodo
}

const TIPO_DISPOSITIVO: u32 = 0x8000;
const BASE_NUCLEO: u32 = 0x800;
const IOCTL_VERSAO: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_NUCLEO + 0x01, 0, 1);
const IOCTL_INICIALIZAR: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_NUCLEO + 0x02, 0, 3);
const IOCTL_ACESSO_HARDWARE: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_NUCLEO + 0x03, 0, 3);

const ESPACO_PORTA_IO: u16 = 1;
const OPERACAO_LER: u8 = 0;
const OPERACAO_ESCREVER: u8 = 1;
const VERSAO_PACOTE: u32 = 1;
const VERSAO_RESULTADO_INICIALIZACAO: u32 = 1;
const ESTADO_INICIALIZADO: u32 = 2;

#[link(name = "advapi32")]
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
    fn GetLastError() -> u32;
    fn OpenSCManagerW(
        maquina: *const u16,
        banco: *const u16,
        acesso: u32,
    ) -> Handle;
    fn OpenServiceW(
        gerenciador: Handle,
        nome: *const u16,
        acesso: u32,
    ) -> Handle;
    fn CreateServiceW(
        gerenciador: Handle,
        nome: *const u16,
        nome_exibicao: *const u16,
        acesso: u32,
        tipo: u32,
        inicio: u32,
        erro: u32,
        binario: *const u16,
        ordem_carga: *const u16,
        etiqueta: *mut u32,
        dependencias: *const u16,
        conta: *const u16,
        senha: *const u16,
    ) -> Handle;
    fn StartServiceW(
        servico: Handle,
        quantidade_argumentos: u32,
        argumentos: *const *const u16,
    ) -> i32;
    fn CloseServiceHandle(handle: Handle) -> i32;
    fn CreateMutexW(
        seguranca: *mut c_void,
        inicial_dono: i32,
        nome: *const u16,
    ) -> Handle;
    fn WaitForSingleObject(handle: Handle, milissegundos: u32) -> u32;
    fn ReleaseMutex(handle: Handle) -> i32;
}

/// Erros de comunicacao com o driver HAWK.
#[derive(Debug, thiserror::Error)]
pub enum ErroHawk {
    /// O dispositivo do driver nao abriu.
    #[error("nao foi possivel abrir o dispositivo HAWK (erro {0})")]
    SemDriver(i32),
    /// Uma chamada de controle ao driver falhou.
    #[error("a chamada {funcao} ao HAWK falhou (erro {codigo})")]
    FalhaIoctl {
        /// Nome da chamada feita.
        funcao: String,
        /// Codigo de erro do Windows.
        codigo: i32,
    },
    /// O driver respondeu com pacote menor ou versao diferente do esperado.
    #[error("resposta invalida de {funcao}: esperado {requerido} bytes, retornado {retornado}")]
    RespostaInvalida {
        /// Nome da chamada feita.
        funcao: String,
        /// Tamanho minimo esperado.
        requerido: u32,
        /// Bytes retornados pelo driver.
        retornado: u32,
    },
    /// A inicializacao da sessao foi recusada pelo driver.
    #[error("inicializacao HAWK recusada (estado {estado}, status {status})")]
    InicializacaoRecusada {
        /// Estado devolvido pelo driver.
        estado: u32,
        /// Status nativo devolvido pelo driver.
        status: i32,
    },
    /// Uma etapa do gerenciador de servicos falhou.
    #[error("servico HAWK: etapa {etapa} falhou (erro {codigo})")]
    ServicoFalhou {
        /// Etapa executada.
        etapa: String,
        /// Codigo de erro do Windows.
        codigo: i32,
    },
    /// O arquivo do driver nao existe no caminho esperado.
    #[error("arquivo do driver HAWK nao encontrado: {0}")]
    ArquivoAusente(String),
}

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

/// Resultado da inicializacao da sessao (DriverInitializationResult).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ResultadoInicializacao {
    /// Tamanho da estrutura devolvida.
    pub tamanho: u32,
    /// Versao da estrutura.
    pub versao: u32,
    /// Estado da inicializacao.
    pub estado: u32,
    /// Ultima etapa concluida ou com falha.
    pub etapa: u32,
    /// Status nativo.
    pub status: i32,
    /// Numero de tentativas completas.
    pub tentativa: u32,
}

/// Versao do driver (DriverVersion).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct PacoteVersao {
    maior: u32,
    menor: u32,
    correcao: u32,
}

fn ultimo_erro() -> i32 {
    // SAFETY: GetLastError nao tem precondicoes e apenas le o ultimo erro da thread.
    unsafe { GetLastError() as i32 }
}

fn para_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

fn invalido(handle: Handle) -> bool {
    handle.is_null() || handle as isize == -1
}

fn fechar_servico(handle: Handle) {
    if !invalido(handle) {
        // SAFETY: handle de servico aberto por OpenServiceW/CreateServiceW
        // ainda nao fechado; fecha uma unica vez.
        unsafe {
            CloseServiceHandle(handle);
        }
    }
}

/// Handle aberto do dispositivo HAWK.
pub struct Hawk {
    handle: Handle,
}

impl Hawk {
    /// Garante o servico HAWK criado e iniciado a partir do arquivo dado.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o arquivo nao existe ou o gerenciador de servicos
    /// recusa criar ou iniciar o servico.
    pub fn garantir_servico(caminho_sys: &Path) -> Result<(), ErroHawk> {
        if !caminho_sys.exists() {
            return Err(ErroHawk::ArquivoAusente(
                caminho_sys.to_string_lossy().into_owned(),
            ));
        }
        let nome = para_wide("HAWK");
        let binario = para_wide(&caminho_sys.to_string_lossy());
        // SAFETY: ponteiros nulos significam maquina local e banco padrao;
        // os textos vivem ate o fim das chamadas.
        let gerenciador = unsafe {
            OpenSCManagerW(
                std::ptr::null(),
                std::ptr::null(),
                SC_MANAGER_CONNECT | SC_MANAGER_CREATE_SERVICE,
            )
        };
        if invalido(gerenciador) {
            return Err(ErroHawk::ServicoFalhou {
                etapa: "abrir gerenciador de servicos".to_string(),
                codigo: ultimo_erro(),
            });
        }
        // SAFETY: gerenciador valido ate o fechamento abaixo; nome terminado em zero.
        let mut servico = unsafe {
            OpenServiceW(
                gerenciador,
                nome.as_ptr(),
                SERVICE_QUERY_STATUS | SERVICE_START,
            )
        };
        if invalido(servico) {
            if ultimo_erro() != ERRO_SERVICO_INEXISTENTE {
                let codigo = ultimo_erro();
                fechar_servico(gerenciador);
                return Err(ErroHawk::ServicoFalhou {
                    etapa: "abrir servico HAWK".to_string(),
                    codigo,
                });
            }
            // SAFETY: mesmo gerenciador valido; textos terminados em zero e
            // ponteiros nulos para os campos opcionais do CreateServiceW.
            servico = unsafe {
                CreateServiceW(
                    gerenciador,
                    nome.as_ptr(),
                    nome.as_ptr(),
                    SERVICE_START | SERVICE_QUERY_STATUS,
                    SERVICE_KERNEL_DRIVER,
                    SERVICE_DEMAND_START,
                    SERVICE_ERROR_NORMAL,
                    binario.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                )
            };
            if invalido(servico) {
                let codigo = ultimo_erro();
                fechar_servico(gerenciador);
                return Err(ErroHawk::ServicoFalhou {
                    etapa: "criar servico HAWK".to_string(),
                    codigo,
                });
            }
        }
        // SAFETY: servico valido; sem argumentos (quantidade zero e ponteiro nulo).
        let iniciou = unsafe { StartServiceW(servico, 0, std::ptr::null()) };
        let codigo = if iniciou == 0 { ultimo_erro() } else { 0 };
        fechar_servico(servico);
        fechar_servico(gerenciador);
        if iniciou == 0 && codigo != ERRO_SERVICO_JA_INICIADO {
            return Err(ErroHawk::ServicoFalhou {
                etapa: "iniciar servico HAWK".to_string(),
                codigo,
            });
        }
        Ok(())
    }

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

    pub(crate) fn controlar(&self, codigo: u32, buffer: *mut c_void, tamanho: u32) -> Result<u32, ErroHawk> {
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

    /// Trava o barramento ISA no mutex global compartilhado com os demais clientes.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o mutex nao pode ser criado ou travado a tempo.
    pub fn travar_isa_bus() -> Result<GuardaMutex, ErroHawk> {
        let nome = para_wide(NOME_MUTEX_ISA);
        // SAFETY: seguranca nula usa o padrao; nome terminado em zero valido.
        let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, nome.as_ptr()) };
        if invalido(handle) {
            return Err(ErroHawk::ServicoFalhou {
                etapa: "criar mutex do barramento ISA".to_string(),
                codigo: ultimo_erro(),
            });
        }
        // SAFETY: handle de mutex recem-criado, ainda nao fechado.
        let espera = unsafe { WaitForSingleObject(handle, ESPERA_MS_MUTEX) };
        if espera != ESPERA_OBJETO && espera != ESPERA_ABANDONADA {
            // SAFETY: handle recem-criado que nao foi entregue; fechar aqui.
            unsafe {
                CloseHandle(handle);
            }
            return Err(ErroHawk::ServicoFalhou {
                etapa: format!("travar mutex do barramento ISA (espera {espera})"),
                codigo: ultimo_erro(),
            });
        }
        Ok(GuardaMutex { handle })
    }
}

impl Drop for Hawk {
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

/// Guarda do mutex do barramento ISA; solta a trava ao sair de escopo.
pub struct GuardaMutex {
    handle: Handle,
}

impl Drop for GuardaMutex {
    fn drop(&mut self) {
        if !invalido(self.handle) {
            // SAFETY: handle criado e travado por travar_isa_bus neste objeto;
            // solta a trava e fecha uma unica vez.
            unsafe {
                ReleaseMutex(self.handle);
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn tamanhos_de_pacote_batem_com_o_protocolo() {
        assert_eq!(std::mem::size_of::<PacoteAcesso>(), 40);
        assert_eq!(std::mem::size_of::<ResultadoInicializacao>(), 24);
        assert_eq!(std::mem::size_of::<PacoteVersao>(), 12);
    }

    #[test]
    fn codigos_de_controle_batem_com_as_constantes() {
        assert_eq!(IOCTL_VERSAO, 0x8000_6004);
        assert_eq!(IOCTL_INICIALIZAR, 0x8000_E008);
        assert_eq!(IOCTL_ACESSO_HARDWARE, 0x8000_E00C);
    }
}
