//! Cliente minimo do driver HAWK (BlackSharp), para acesso generico a portas.
//!
//! O driver expoe o dispositivo `\\?\GLOBALROOT\Device\HAWK` e e carregado
//! como servico de kernel chamado HAWK. Depois da inicializacao da sessao,
//! leitura e escrita de porta IO usam um pacote unico (no DriverAPI:
//! `TryReadHardwareAccessValue` / `TryWriteHardwareAccessValue`) com os
//! codigos de controle derivados das constantes do projeto BlackSharp.Driver.
//! A leitura de registradores SuperIO em tempo de execucao passa pelo
//! transporte de chip descrito em `hawk_chip`, segurando o mesmo mutex
//! global do barramento ISA compartilhado com os demais clientes.

mod dispositivo;
mod erro;
mod mutex;
mod servico;
pub(crate) mod winapi;

pub use dispositivo::Hawk;
pub use erro::{ErroHawk, ResultadoInicializacao};
pub use mutex::GuardaMutex;
