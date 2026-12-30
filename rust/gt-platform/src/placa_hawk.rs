//! Temperaturas e ventoinhas do chip ITE IT8688E pelo driver HAWK.
//!
//! A configuracao SuperIO e lida pelo caminho interno do driver e os
//! registradores de execucao vem pelo transporte registrado do chip,
//! porque a escrita generica de porta e negada pelo driver nesta placa.

use std::path::Path;

use crate::hawk::{ErroHawk, Hawk, ResultadoInicializacao};
use crate::hawk_chip::InfoChip;
use crate::sensores_placa::LeituraPlaca;

const PORTA_INDICE_CONFIG: u16 = 0x2E;
const PORTA_DADOS_CONFIG: u16 = 0x2F;
const MODO_ITE_LEGADO: u16 = 1;
const ID_IT8688E: u16 = 0x8688;
const REGISTRO_ID_ALTO: u8 = 0x20;
const REGISTRO_ID_BAIXO: u8 = 0x21;
const REGISTRO_REVISAO: u8 = 0x22;
const REGISTRO_BASE_ALTO: u8 = 0x60;
const REGISTRO_BASE_BAIXO: u8 = 0x61;
const REGISTRO_TEMPERATURA_BASE: u8 = 0x29;
const REGISTRO_MODO_TACOMETRO_16: u8 = 0x0C;
const FORNECEDOR_ITE: u16 = 4;
const ACESSO_SUPERIO_INDEXADO: u16 = 2;
const FLAGS_PORTAS_ESPERADAS: u32 = 0x0000_0003;
const DISPOSITIVO_AMBIENTAL: u8 = 4;
const TACOMETROS: [(u8, u8); 6] = [
    (0x0D, 0x18),
    (0x0E, 0x19),
    (0x0F, 0x1A),
    (0x80, 0x81),
    (0x82, 0x83),
    (0x4C, 0x4D),
];

/// Leitor persistente do chip SuperIO via driver HAWK.
pub struct SensorPlacaHawk {
    hawk: Hawk,
    base: u16,
    chip: String,
    inicializacao: ResultadoInicializacao,
    handle_chip: u32,
}

impl SensorPlacaHawk {
    /// Sobe o servico, abre o dispositivo, inicializa a sessao e registra o chip.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o servico ou o chip nao respondem como esperado.
    pub fn abrir(caminho_sys: &Path) -> Result<Self, ErroHawk> {
        Hawk::garantir_servico(caminho_sys)?;
        let hawk = Hawk::abrir()?;
        let inicializacao = hawk.inicializar()?;
        let _guarda = Hawk::travar_isa_bus()?;

        let id_alto =
            hawk.ler_configuracao(PORTA_INDICE_CONFIG, MODO_ITE_LEGADO, REGISTRO_ID_ALTO, None)?;
        let id_baixo = hawk.ler_configuracao(
            PORTA_INDICE_CONFIG,
            MODO_ITE_LEGADO,
            REGISTRO_ID_BAIXO,
            None,
        )?;
        let id = ((u16::from(id_alto)) << 8) | u16::from(id_baixo);
        let revisao =
            hawk.ler_configuracao(PORTA_INDICE_CONFIG, MODO_ITE_LEGADO, REGISTRO_REVISAO, None)?;
        let base_alto = hawk.ler_configuracao(
            PORTA_INDICE_CONFIG,
            MODO_ITE_LEGADO,
            REGISTRO_BASE_ALTO,
            Some(DISPOSITIVO_AMBIENTAL),
        )?;
        let base_baixo = hawk.ler_configuracao(
            PORTA_INDICE_CONFIG,
            MODO_ITE_LEGADO,
            REGISTRO_BASE_BAIXO,
            Some(DISPOSITIVO_AMBIENTAL),
        )?;
        let base = ((u16::from(base_alto)) << 8) | u16::from(base_baixo);
        if id != ID_IT8688E || base < 0x100 || (base & 0xF007) != 0 {
            return Err(ErroHawk::FalhaIoctl {
                funcao: format!(
                    "localizar IT8688E id={id:04X} base {base_alto:02X}{base_baixo:02X} revisao {revisao:02X}"
                ),
                codigo: -1,
            });
        }

        let info = InfoChip {
            tamanho: std::mem::size_of::<InfoChip>() as u32,
            versao: 1,
            fornecedor: FORNECEDOR_ITE,
            acesso: ACESSO_SUPERIO_INDEXADO,
            id_cru: ((u32::from(id)) << 16) | ((u32::from(revisao)) << 8),
            revisao_cru: u32::from(revisao),
            flags: FLAGS_PORTAS_ESPERADAS,
            porta_config_indice: PORTA_INDICE_CONFIG,
            porta_config_dados: PORTA_DADOS_CONFIG,
            porta_runtime_indice: base + 5,
            porta_runtime_dados: base + 6,
            porta_banco_runtime: 0,
            base,
            dispositivo_logico: DISPOSITIVO_AMBIENTAL,
            dispositivo_logico_atual: 0,
            registrador_banco: 0,
            registrador_endereco_runtime: REGISTRO_BASE_ALTO,
            handle: 0,
        };
        let handle_chip = hawk.registrar_transporte(&info)?;

        Ok(Self {
            hawk,
            base,
            chip: format!(
                "id={id:04X} revisao={revisao:02X} reg60={base_alto:02X} reg61={base_baixo:02X} handle={handle_chip}"
            ),
            inicializacao,
            handle_chip,
        })
    }

    /// Handle do transporte registrado para este chip.
    pub fn handle_chip(&self) -> u32 {
        self.handle_chip
    }

    /// Resultado devolvido pela inicializacao da sessao.
    pub fn inicializacao(&self) -> &ResultadoInicializacao {
        &self.inicializacao
    }

    /// Acesso ao cliente do driver, para diagnostico.
    pub fn hawk(&self) -> &Hawk {
        &self.hawk
    }

    /// Le um registrador cru do endereco base, para diagnostico.
    pub fn ler_registrador_cru(&self, registrador: u8) -> Option<u8> {
        self.hawk
            .ler_registrador_chip(self.handle_chip, registrador)
            .ok()
    }

    /// Le o instante atual de temperaturas e ventoinhas.
    pub fn ler(&self) -> LeituraPlaca {
        let vazio = LeituraPlaca {
            chip: self.chip.clone(),
            endereco: self.base,
            temperaturas: vec![None; 6],
            ventoinhas_rpm: vec![None; TACOMETROS.len()],
        };
        let _guarda = match Hawk::travar_isa_bus() {
            Ok(guarda) => guarda,
            Err(_) => return vazio,
        };

        let mut temperaturas = Vec::with_capacity(6);
        for i in 0..6u8 {
            let bruto = self
                .hawk
                .ler_registrador_chip(self.handle_chip, REGISTRO_TEMPERATURA_BASE + i)
                .ok()
                .map(|v| v as i8);
            temperaturas.push(bruto.filter(|v| *v > 0 && *v < 127).map(|v| v as f64));
        }

        let modos = self
            .hawk
            .ler_registrador_chip(self.handle_chip, REGISTRO_MODO_TACOMETRO_16)
            .unwrap_or(0xFF);
        let mut ventoinhas = Vec::with_capacity(TACOMETROS.len());
        for (indice, (baixo_reg, alto_reg)) in TACOMETROS.iter().enumerate() {
            let desativada = match indice {
                3 => modos & (1 << 4) == 0,
                4 => modos & (1 << 5) == 0,
                5 => modos & (1 << 2) == 0,
                _ => false,
            };
            if desativada {
                ventoinhas.push(None);
                continue;
            }
            let baixo = u32::from(
                self.hawk
                    .ler_registrador_chip(self.handle_chip, *baixo_reg)
                    .unwrap_or(0),
            );
            let alto = u32::from(
                self.hawk
                    .ler_registrador_chip(self.handle_chip, *alto_reg)
                    .unwrap_or(0),
            );
            let valor = baixo | (alto << 8);
            let rpm = if valor == 0 || valor == 0xFFFF {
                Some(0.0)
            } else if valor > 0x3F {
                Some(1_350_000.0 / (valor as f64 * 2.0))
            } else {
                None
            };
            ventoinhas.push(rpm);
        }

        LeituraPlaca {
            chip: self.chip.clone(),
            endereco: self.base,
            temperaturas,
            ventoinhas_rpm: ventoinhas,
        }
    }
}
