//! Operacoes de chip de placa mae no driver HAWK.
//!
//! O driver nega escrita generica na porta de configuracao SuperIO, mas
//! expoe caminhos proprios: leitura de registrador de configuracao com o
//! dispositivo logico ja selecionado, registro de transporte do chip e
//! leitura de registrador em tempo de execucao pelo handle devolvido.

use crate::hawk::{ErroHawk, Hawk};

/// Monta um codigo de controle IOCTL no formato CTL_CODE.
const fn codigo_controle(tipo: u32, funcao: u32, metodo: u32, acesso: u32) -> u32 {
    (tipo << 16) | (acesso << 14) | (funcao << 2) | metodo
}

const TIPO_DISPOSITIVO: u32 = 0x8000;
const BASE_CHIP_PLACA: u32 = 0x880;
const IOCTL_DETECTAR_CHIPS: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_CHIP_PLACA, 0, 1);
const IOCTL_IDENTIFICAR_CHIPS: u32 =
    codigo_controle(TIPO_DISPOSITIVO, BASE_CHIP_PLACA + 0x01, 0, 1);
const IOCTL_CONFIG_LER: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_CHIP_PLACA + 0x03, 0, 1);
const IOCTL_TRANSPORTE: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_CHIP_PLACA + 0x05, 0, 1);
const IOCTL_REGISTRADOR: u32 = codigo_controle(TIPO_DISPOSITIVO, BASE_CHIP_PLACA + 0x02, 0, 3);

const VERSAO_PACOTE: u32 = 1;
const FLAG_USAR_DISPOSITIVO_LOGICO: u16 = 0x0001;
const ESPACO_RUNTIME: u8 = 0;
const OPERACAO_LER: u8 = 0;

/// Pacote de leitura de registrador de configuracao (20 bytes no protocolo).
#[repr(C)]
#[derive(Clone, Copy)]
struct PacoteConfigLeitura {
    tamanho: u32,
    versao: u32,
    porta_indice: u16,
    modo: u16,
    flags: u16,
    dispositivo_logico: u8,
    registrador: u8,
    valor: u8,
    reservado0: u8,
    reservado1: u16,
}

/// Descricao de um chip de placa mae (MainboardChipInfo).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct InfoChip {
    /// Tamanho da estrutura.
    pub tamanho: u32,
    /// Versao da estrutura.
    pub versao: u32,
    /// Fabricante (1 nacional, 2 SMSC, 3 Nuvoton/Winbond, 4 ITE, 5 Fintek...).
    pub fornecedor: u16,
    /// Tipo de acesso (2 SuperIO indexado, 3 SuperIO com banco...).
    pub acesso: u16,
    /// Identificacao crua do chip.
    pub id_cru: u32,
    /// Revisao crua do chip.
    pub revisao_cru: u32,
    /// Sinalizadores (1 porta de configuracao, 2 IO em execucao...).
    pub flags: u32,
    /// Porta de indice em modo de configuracao.
    pub porta_config_indice: u16,
    /// Porta de dados em modo de configuracao.
    pub porta_config_dados: u16,
    /// Porta de indice em tempo de execucao.
    pub porta_runtime_indice: u16,
    /// Porta de dados em tempo de execucao.
    pub porta_runtime_dados: u16,
    /// Porta de banco em tempo de execucao.
    pub porta_banco_runtime: u16,
    /// Endereco base do dispositivo ambiental.
    pub base: u16,
    /// Numero do dispositivo logico ambiental.
    pub dispositivo_logico: u8,
    /// Numero logico corrente devolvido pelo driver.
    pub dispositivo_logico_atual: u8,
    /// Registrador de selecao de banco.
    pub registrador_banco: u8,
    /// Registrador de endereco em tempo de execucao.
    pub registrador_endereco_runtime: u8,
    /// Handle atribuido pelo driver, quando conhecido.
    pub handle: u32,
}

/// Pacote de registro de transporte do chip (60 bytes no protocolo).
#[repr(C)]
#[derive(Clone, Copy)]
struct PacoteTransporte {
    tamanho: u32,
    versao: u32,
    indice_chip: u32,
    reservado: u32,
    chip: InfoChip,
}

/// Pacote de leitura de registrador do chip (24 bytes no protocolo).
#[repr(C)]
#[derive(Clone, Copy)]
struct PacoteRegistro {
    tamanho: u32,
    versao: u32,
    indice_chip: u32,
    espaco: u8,
    operacao: u8,
    flags: u16,
    banco: u8,
    registrador: u8,
    reservado: u16,
    valor: u32,
}

impl Hawk {
    /// Le um registrador de configuracao SuperIO pelo caminho interno do driver.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver recusa a leitura ou responde incompleto.
    pub fn ler_configuracao(
        &self,
        porta_indice: u16,
        modo: u16,
        registrador: u8,
        dispositivo_logico: Option<u8>,
    ) -> Result<u8, ErroHawk> {
        let mut pacote = PacoteConfigLeitura {
            tamanho: std::mem::size_of::<PacoteConfigLeitura>() as u32,
            versao: VERSAO_PACOTE,
            porta_indice,
            modo,
            flags: if dispositivo_logico.is_some() {
                FLAG_USAR_DISPOSITIVO_LOGICO
            } else {
                0
            },
            dispositivo_logico: dispositivo_logico.unwrap_or(0),
            registrador,
            valor: 0,
            reservado0: 0,
            reservado1: 0,
        };
        let tamanho = std::mem::size_of::<PacoteConfigLeitura>() as u32;
        let retornado = self.controlar(
            IOCTL_CONFIG_LER,
            (&mut pacote as *mut PacoteConfigLeitura) as *mut std::ffi::c_void,
            tamanho,
        )?;
        if retornado < tamanho {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "ler configuracao".to_string(),
                requerido: tamanho,
                retornado,
            });
        }
        Ok(pacote.valor)
    }

    /// Pede a deteccao de chips de placa mae feita pelo driver.
    ///
    /// # Errors
    ///
    /// Retorna erro quando a chamada falha ou a resposta vem incompleta.
    pub fn detectar_chips(&self) -> Result<u32, ErroHawk> {
        let mut valor: u32 = 0;
        let retornado = self.controlar(
            IOCTL_DETECTAR_CHIPS,
            (&mut valor as *mut u32) as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        )?;
        if retornado < std::mem::size_of::<u32>() as u32 {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "detectar chips".to_string(),
                requerido: std::mem::size_of::<u32>() as u32,
                retornado,
            });
        }
        Ok(valor)
    }

    /// Recupera a lista de chips identificados pelo driver.
    ///
    /// # Errors
    ///
    /// Retorna erro quando a consulta de tamanho ou a leitura falha.
    pub fn identificar_chips(&self) -> Result<Vec<InfoChip>, ErroHawk> {
        let tamanho_info = std::mem::size_of::<InfoChip>() as u32;
        for _ in 0..4 {
            let requerido = self.controlar_nulo(IOCTL_IDENTIFICAR_CHIPS)?;
            if requerido == 0 {
                return Ok(Vec::new());
            }
            if requerido % tamanho_info != 0 {
                return Err(ErroHawk::RespostaInvalida {
                    funcao: "identificar chips".to_string(),
                    requerido: tamanho_info,
                    retornado: requerido,
                });
            }
            let mut buffer = vec![0u8; requerido as usize];
            let retornado = match self.controlar_saida(
                IOCTL_IDENTIFICAR_CHIPS,
                buffer.as_mut_ptr() as *mut std::ffi::c_void,
                requerido,
            ) {
                Ok(retornado) => retornado,
                // A lista pode crescer entre a consulta e a leitura; repetir.
                Err(ErroHawk::FalhaIoctl { codigo: 234, .. })
                | Err(ErroHawk::FalhaIoctl { codigo: 122, .. }) => continue,
                Err(erro) => return Err(erro),
            };
            if retornado == 0 {
                return Ok(Vec::new());
            }
            if retornado > requerido || retornado % tamanho_info != 0 {
                return Err(ErroHawk::RespostaInvalida {
                    funcao: "identificar chips".to_string(),
                    requerido,
                    retornado,
                });
            }
            let quantidade = (retornado / tamanho_info) as usize;
            let mut chips = Vec::with_capacity(quantidade);
            for i in 0..quantidade {
                // SAFETY: o buffer tem `retornado` bytes validados acima e
                // cada pedaco tem exatamente o tamanho de InfoChip.
                let chip = unsafe {
                    std::ptr::read_unaligned(
                        buffer.as_ptr().add(i * std::mem::size_of::<InfoChip>()) as *const InfoChip,
                    )
                };
                chips.push(chip);
            }
            return Ok(chips);
        }
        Err(ErroHawk::RespostaInvalida {
            funcao: "identificar chips".to_string(),
            requerido: tamanho_info,
            retornado: 0,
        })
    }

    /// Registra o transporte de um chip e recebe o handle das leituras seguintes.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver rejeita a descricao ou responde incompleto.
    pub fn registrar_transporte(&self, chip: &InfoChip) -> Result<u32, ErroHawk> {
        Ok(self.registrar_transporte_info(chip)?.0)
    }

    /// Registra o transporte e devolve o handle e a descricao normalizada pelo driver.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver rejeita a descricao ou responde incompleto.
    pub fn registrar_transporte_info(&self, chip: &InfoChip) -> Result<(u32, InfoChip), ErroHawk> {
        let mut pacote = PacoteTransporte {
            tamanho: std::mem::size_of::<PacoteTransporte>() as u32,
            versao: VERSAO_PACOTE,
            indice_chip: 0,
            reservado: 0,
            chip: *chip,
        };
        let tamanho = std::mem::size_of::<PacoteTransporte>() as u32;
        let retornado = self.controlar(
            IOCTL_TRANSPORTE,
            (&mut pacote as *mut PacoteTransporte) as *mut std::ffi::c_void,
            tamanho,
        )?;
        if retornado < tamanho {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "registrar transporte".to_string(),
                requerido: tamanho,
                retornado,
            });
        }
        Ok((pacote.indice_chip, pacote.chip))
    }

    /// Le um registrador em tempo de execucao de um chip registrado.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver recusa a leitura ou responde incompleto.
    pub fn ler_registrador_chip(&self, handle: u32, registrador: u8) -> Result<u8, ErroHawk> {
        let mut pacote = PacoteRegistro {
            tamanho: std::mem::size_of::<PacoteRegistro>() as u32,
            versao: VERSAO_PACOTE,
            indice_chip: handle,
            espaco: ESPACO_RUNTIME,
            operacao: OPERACAO_LER,
            flags: 0,
            banco: 0,
            registrador,
            reservado: 0,
            valor: 0,
        };
        let tamanho = std::mem::size_of::<PacoteRegistro>() as u32;
        let retornado = self.controlar(
            IOCTL_REGISTRADOR,
            (&mut pacote as *mut PacoteRegistro) as *mut std::ffi::c_void,
            tamanho,
        )?;
        if retornado < tamanho {
            return Err(ErroHawk::RespostaInvalida {
                funcao: "ler registrador do chip".to_string(),
                requerido: tamanho,
                retornado,
            });
        }
        Ok(pacote.valor as u8)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Tamanhos dos pacotes de chip batem com o protocolo.
    #[test]
    fn tamanhos_batem_com_o_protocolo() {
        assert_eq!(std::mem::size_of::<PacoteConfigLeitura>(), 20);
        assert_eq!(std::mem::size_of::<InfoChip>(), 44);
        assert_eq!(std::mem::size_of::<PacoteTransporte>(), 60);
        assert_eq!(std::mem::size_of::<PacoteRegistro>(), 24);
    }

    // Codigos de controle de chip batem com as constantes do DriverAPI.
    #[test]
    fn codigos_batem_com_as_constantes() {
        assert_eq!(IOCTL_DETECTAR_CHIPS, 0x8000_6200);
        assert_eq!(IOCTL_IDENTIFICAR_CHIPS, 0x8000_6204);
        assert_eq!(IOCTL_CONFIG_LER, 0x8000_620C);
        assert_eq!(IOCTL_TRANSPORTE, 0x8000_6214);
        assert_eq!(IOCTL_REGISTRADOR, 0x8000_E208);
    }
}
