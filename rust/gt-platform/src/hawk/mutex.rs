//! Mutex global do barramento ISA compartilhado com os demais clientes.

use super::dispositivo::Hawk;
use super::erro::ErroHawk;
use super::winapi::{
    CloseHandle, CreateMutexW, ReleaseMutex, WaitForSingleObject, invalido, para_wide, ultimo_erro,
};

const NOME_MUTEX_ISA: &str = r"Global\Access_ISABUS.HTP.Method";
const ESPERA_OBJETO: u32 = 0;
const ESPERA_ABANDONADA: u32 = 0x80;
const ESPERA_MS_MUTEX: u32 = 10_000;

impl Hawk {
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

/// Guarda do mutex do barramento ISA; solta a trava ao sair de escopo.
pub struct GuardaMutex {
    handle: super::winapi::Handle,
}

impl Drop for GuardaMutex {
    /// Solta o mutex e fecha o handle uma unica vez.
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
