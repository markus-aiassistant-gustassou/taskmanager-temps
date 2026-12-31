//! Declaracoes Win32 e constantes do protocolo do driver HAWK.

use std::ffi::c_void;

pub(crate) type Handle = *mut c_void;

pub(crate) const GENERIC_READ: u32 = 0x8000_0000;
pub(crate) const GENERIC_WRITE: u32 = 0x4000_0000;
pub(crate) const FILE_SHARE_READ: u32 = 0x0000_0001;
pub(crate) const FILE_SHARE_WRITE: u32 = 0x0000_0002;
pub(crate) const OPEN_EXISTING: u32 = 3;

pub(crate) const SC_MANAGER_CONNECT: u32 = 0x0001;
pub(crate) const SC_MANAGER_CREATE_SERVICE: u32 = 0x0002;
pub(crate) const SERVICE_QUERY_STATUS: u32 = 0x0004;
pub(crate) const SERVICE_START: u32 = 0x0010;
pub(crate) const SERVICE_KERNEL_DRIVER: u32 = 0x0000_0001;
pub(crate) const SERVICE_DEMAND_START: u32 = 3;
pub(crate) const SERVICE_ERROR_NORMAL: u32 = 1;
pub(crate) const ERRO_SERVICO_INEXISTENTE: i32 = 1060;
pub(crate) const ERRO_SERVICO_JA_INICIADO: i32 = 1056;

pub(crate) const DISPOSITIVO_HAWK: &str = r"\\?\GLOBALROOT\Device\HAWK";

/// Monta um codigo de controle IOCTL no formato CTL_CODE.
pub(crate) const fn codigo_controle(tipo: u32, funcao: u32, metodo: u32, acesso: u32) -> u32 {
    (tipo << 16) | (acesso << 14) | (funcao << 2) | metodo
}

const TIPO_DISPOSITIVO: u32 = 0x8000;
const BASE_NUCLEO: u32 = 0x800;
pub(crate) const IOCTL_VERSAO: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_NUCLEO + 0x01, 0, 1);
pub(crate) const IOCTL_INICIALIZAR: u32 =
    codigo_controle(TIPO_DISPOSITIVO, BASE_NUCLEO + 0x02, 0, 3);
pub(crate) const IOCTL_ACESSO_HARDWARE: u32 =
    codigo_controle(TIPO_DISPOSITIVO, BASE_NUCLEO + 0x03, 0, 3);

#[link(name = "advapi32")]
unsafe extern "system" {
    pub(crate) fn CreateFileW(
        nome: *const u16,
        acesso: u32,
        compartilhamento: u32,
        seguranca: *mut c_void,
        criacao: u32,
        flags: u32,
        modelo: *mut c_void,
    ) -> Handle;
    pub(crate) fn CloseHandle(handle: Handle) -> i32;
    pub(crate) fn DeviceIoControl(
        handle: Handle,
        codigo: u32,
        entrada: *const c_void,
        entrada_tamanho: u32,
        saida: *mut c_void,
        saida_tamanho: u32,
        retornado: *mut u32,
        sobreposto: *mut c_void,
    ) -> i32;
    pub(crate) fn GetLastError() -> u32;
    pub(crate) fn OpenSCManagerW(maquina: *const u16, banco: *const u16, acesso: u32) -> Handle;
    pub(crate) fn OpenServiceW(gerenciador: Handle, nome: *const u16, acesso: u32) -> Handle;
    pub(crate) fn CreateServiceW(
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
    pub(crate) fn StartServiceW(
        servico: Handle,
        quantidade_argumentos: u32,
        argumentos: *const *const u16,
    ) -> i32;
    pub(crate) fn CloseServiceHandle(handle: Handle) -> i32;
    pub(crate) fn CreateMutexW(
        seguranca: *mut c_void,
        inicial_dono: i32,
        nome: *const u16,
    ) -> Handle;
    pub(crate) fn WaitForSingleObject(handle: Handle, milissegundos: u32) -> u32;
    pub(crate) fn ReleaseMutex(handle: Handle) -> i32;
}

/// Le o ultimo erro do Windows na thread atual.
pub(crate) fn ultimo_erro() -> i32 {
    // SAFETY: GetLastError nao tem precondicoes e apenas le o ultimo erro da thread.
    unsafe { GetLastError() as i32 }
}

/// Converte um texto para UTF-16 terminado em zero.
pub(crate) fn para_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Diz se um handle esta nulo ou com o valor de erro.
pub(crate) fn invalido(handle: Handle) -> bool {
    handle.is_null() || handle as isize == -1
}

/// Fecha um handle de servico ainda valido, uma unica vez.
pub(crate) fn fechar_servico(handle: Handle) {
    if !invalido(handle) {
        // SAFETY: handle de servico aberto por OpenServiceW/CreateServiceW
        // ainda nao fechado; fecha uma unica vez.
        unsafe {
            CloseServiceHandle(handle);
        }
    }
}
