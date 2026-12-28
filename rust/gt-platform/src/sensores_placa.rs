//! Temperaturas e ventoinhas do chip ITE IT8688E.

use crate::pawnio::{ErroSensor, PawnIo};

const MODULO_LPC_IO: &[u8] = include_bytes!("../assets/LpcIO.bin");

const REGISTRO_TEMPERATURA_BASE: u8 = 0x29;
const REGISTRO_MODO_TACOMETRO_16: u8 = 0x0C;
const TACOMETROS: [(u8, u8); 6] = [
    (0x0D, 0x18),
    (0x0E, 0x19),
    (0x0F, 0x1A),
    (0x80, 0x81),
    (0x82, 0x83),
    (0x4C, 0x4D),
];

/// Leitura de um instante do chip da placa mae.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeituraPlaca {
    /// Identificacao lida dos registradores, quando disponivel.
    pub chip: String,
    /// Endereco base encontrado no dispositivo logico.
    pub endereco: u16,
    /// Temperaturas dos canais, quando respondem.
    pub temperaturas: Vec<Option<f64>>,
    /// Velocidade das ventoinhas em rotações por minuto.
    pub ventoinhas_rpm: Vec<Option<f64>>,
}

/// Leitor persistente do chip SuperIO via modulo LpcIO do PawnIO.
pub struct SensorPlaca {
    pawn: PawnIo,
    base: u16,
    chip: String,
}

impl SensorPlaca {
    /// Abre o executor, localiza o dispositivo ambiental e guarda o endereco base.
    ///
    /// # Errors
    ///
    /// Retorna erro quando o driver esta ausente ou o chip nao responde.
    pub fn abrir() -> Result<Self, ErroSensor> {
        let pawn = PawnIo::abrir()?;
        pawn.carregar_modulo(MODULO_LPC_IO)?;
        pawn.executar("ioctl_select_slot", &[0], 0)?;
        // Descarte intencional: a busca de barras e opcional neste caminho;
        // o endereco base e localizado pelos registradores logo abaixo.
        let _ = pawn.executar("ioctl_find_bars", &[], 0);

        // Entrada no modo de configuracao legado da ITE: quatro escritas
        // na porta de indice, selecao do dispositivo ambiental (numero
        // logico 4) e leitura do endereco base.
        escrever_porta(&pawn, 0x2E, 0x87)?;
        escrever_porta(&pawn, 0x2E, 0x01)?;
        escrever_porta(&pawn, 0x2E, 0x55)?;
        escrever_porta(&pawn, 0x2E, 0x55)?;
        pawn.executar("ioctl_superio_outb", &[0x07, 0x04], 0)?;
        let alto = ler_superio(&pawn, 0x60)?;
        let baixo = ler_superio(&pawn, 0x61)?;
        // Ativa o dispositivo ambiental antes de sair do modo de configuracao.
        pawn.executar("ioctl_superio_outb", &[0x30, 0x01], 0)?;
        let venda = ler_superio(&pawn, 0x58).unwrap_or(0);
        let revisao = ler_superio(&pawn, 0x21).unwrap_or(0);
        escrever_porta(&pawn, 0x2E, 0x02)?;
        escrever_porta(&pawn, 0x2F, 0x02)?;

        let base = ((alto as u16) << 8) | baixo as u16;
        if base == 0 || base == 0xFFFF {
            return Err(ErroSensor::ExecucaoFalhou {
                funcao: format!(
                    "localizar IT8688E base {alto:02X}{baixo:02X} fornecedor {venda:02X} revisao {revisao:02X}"
                ),
                codigo: -1,
            });
        }
        Ok(Self {
            pawn,
            base,
            chip: format!(
                "reg60={alto:02X} reg61={baixo:02X} fornecedor {venda:02X} revisao {revisao:02X}"
            ),
        })
    }

    /// Le temperaturas e tacometros ainda em modo de configuracao, para diagnostico.
    ///
    /// As falhas de escrita sao ignoradas de proposito neste caminho de
    /// diagnostico; cada leitura que falha volta como 0xEE.
    pub fn ler_modo_config(&self) -> Vec<i64> {
        let mut valores = Vec::new();
        let _ = escrever_porta(&self.pawn, 0x2E, 0x87);
        let _ = escrever_porta(&self.pawn, 0x2E, 0x01);
        let _ = escrever_porta(&self.pawn, 0x2E, 0x55);
        let _ = escrever_porta(&self.pawn, 0x2E, 0x55);
        let _ = self.pawn.executar("ioctl_superio_outb", &[0x07, 0x04], 0);
        let _ = self.pawn.executar("ioctl_superio_outb", &[0x30, 0x01], 0);
        for registrador in 0x29u8..=0x2Eu8 {
            valores.push(ler_superio(&self.pawn, registrador).unwrap_or(0xEE) as i64);
        }
        for registrador in [0x0Cu8, 0x0D, 0x0E, 0x0F, 0x18, 0x19, 0x1A] {
            valores.push(ler_superio(&self.pawn, registrador).unwrap_or(0xEE) as i64);
        }
        let _ = escrever_porta(&self.pawn, 0x2E, 0x02);
        let _ = escrever_porta(&self.pawn, 0x2F, 0x02);
        valores
    }

    /// Le um registrador cru do endereco base, para diagnostico.
    pub fn ler_registrador_cru(&self, registrador: u8) -> Option<u8> {
        self.ler_registrador(registrador)
    }

    /// Le um registrador pela porta de indice do slot, para diagnostico.
    pub fn ler_registrador_indice(&self, registrador: u8) -> Option<u8> {
        ler_superio(&self.pawn, registrador).ok()
    }

    /// Le uma porta crua, para diagnostico.
    pub fn ler_porta_cru(&self, porta: u16) -> Option<u8> {
        ler_porta(&self.pawn, porta)
    }

    /// Executa uma chamada crua do modulo, para diagnostico.
    pub fn chamar_cru(
        &self,
        nome: &str,
        entrada: &[i64],
        saida: usize,
    ) -> Result<Vec<i64>, ErroSensor> {
        self.pawn.executar(nome, entrada, saida)
    }

    /// Le registrador do ambiente pelas portas base mais 5 e 6.
    fn ler_registrador(&self, registrador: u8) -> Option<u8> {
        // No IT8688E a porta de indice fica no endereco base + 5 e a de
        // dados no base + 6, como o LibreHardwareMonitor faz.
        escrever_porta(&self.pawn, self.base + 5, registrador).ok()?;
        ler_porta(&self.pawn, self.base + 6)
    }

    /// Le o instante atual de temperaturas e ventoinhas.
    pub fn ler(&self) -> LeituraPlaca {
        let mut temperaturas = Vec::with_capacity(6);
        for i in 0..6u8 {
            let bruto = self
                .ler_registrador(REGISTRO_TEMPERATURA_BASE + i)
                .map(|v| v as i8);
            temperaturas.push(bruto.filter(|v| *v > 0 && *v < 127).map(|v| v as f64));
        }

        let modos = self
            .ler_registrador(REGISTRO_MODO_TACOMETRO_16)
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
            let baixo = self.ler_registrador(*baixo_reg).unwrap_or(0) as u32;
            let alto = self.ler_registrador(*alto_reg).unwrap_or(0) as u32;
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

/// Escreve um byte em uma porta IO pelo modulo PawnIO.
fn escrever_porta(pawn: &PawnIo, porta: u16, valor: u8) -> Result<(), ErroSensor> {
    pawn.executar("ioctl_pio_outb", &[porta as i64, valor as i64], 0)
        .map(|_| ())
}

/// Le um byte de uma porta IO pelo modulo PawnIO.
fn ler_porta(pawn: &PawnIo, porta: u16) -> Option<u8> {
    let saida = pawn.executar("ioctl_pio_inb", &[porta as i64], 1).ok()?;
    saida.first().map(|v| *v as u8)
}

/// Le um registrador SuperIO em modo de configuracao.
fn ler_superio(pawn: &PawnIo, registrador: u8) -> Result<u8, ErroSensor> {
    let saida = pawn.executar("ioctl_superio_inb", &[registrador as i64], 1)?;
    Ok(saida.first().copied().unwrap_or(0) as u8)
}

#[cfg(test)]
mod test {
    use super::*;

    // Modulo LpcIO embutido nao esta vazio.
    #[test]
    fn modulo_embutido_nao_esta_vazio() {
        assert!(MODULO_LPC_IO.len() > 1000);
    }
}
