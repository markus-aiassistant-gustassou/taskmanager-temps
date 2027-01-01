//! Escolha e despacho da leitura de CPU conforme o processador.

#[path = "sensores_cpu_amd.rs"]
mod sensores_cpu_amd;
#[path = "sensores_cpu_amd_calculos.rs"]
mod sensores_cpu_amd_calculos;
#[path = "sensores_cpu_intel.rs"]
mod sensores_cpu_intel;

use crate::cpu_info::{self, FabricanteCpu, InfoCpu};
use crate::diagnostico;
use crate::pawnio::{ErroSensor, PawnIo};

/// Um sensor de CPU pronto para a tela.
#[derive(Debug, Clone, PartialEq)]
pub struct SensorCpuValor {
    /// Identificador estavel do sensor.
    pub id: String,
    /// Nome exibido do sensor.
    pub nome: String,
    /// Valor atual.
    pub valor: f64,
    /// Unidade exibida, como °C.
    pub unidade: &'static str,
}

/// Leitura de um instante do processador.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeituraCpu {
    /// Sensores de temperatura prontos para exibir.
    pub sensores: Vec<SensorCpuValor>,
    /// Temperatura principal do processador, quando medida.
    pub temperatura_pacote: Option<f64>,
    /// Frequencia atual aproximada em GHz.
    pub frequencia_ghz: Option<f64>,
    /// Potencia do pacote em watts.
    pub potencia_pacote_w: Option<f64>,
    /// Tensao do nucleo em volts, quando medida.
    pub tensao_v: Option<f64>,
}

/// Falha ao abrir a leitura da CPU.
#[derive(Debug, thiserror::Error)]
pub enum ErroCpu {
    /// Falha de comunicacao com o driver PawnIO.
    #[error("{0}")]
    Driver(#[from] ErroSensor),
    /// O processador nao tem leitura compativel com os modulos embutidos.
    #[error("processador nao suportado ({0})")]
    NaoSuportado(InfoCpu),
}

/// Modulo oficial do PawnIO usado para cada arquitetura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModuloCpu {
    /// IntelMSR para processadores Intel.
    IntelMsr,
    /// AMDFamily17 para AMD Ryzen das familias 17h, 19h e 1Ah.
    AmdFamily17,
}

/// Escolhe o modulo conforme o fabricante e a familia do processador.
fn modulo_para(info: &InfoCpu) -> Option<ModuloCpu> {
    match info.fabricante {
        FabricanteCpu::Intel => Some(ModuloCpu::IntelMsr),
        FabricanteCpu::Amd if matches!(info.familia, 0x17 | 0x19 | 0x1A) => {
            Some(ModuloCpu::AmdFamily17)
        }
        _ => None,
    }
}

/// Converte erro 50 do carregamento em processador nao suportado.
fn erro_de_carga(erro: ErroSensor, info: &InfoCpu) -> ErroCpu {
    match erro {
        ErroSensor::CarregamentoFalhou(50) => ErroCpu::NaoSuportado(info.clone()),
        outro => ErroCpu::Driver(outro),
    }
}

/// Implementacao ativa da leitura da CPU.
enum ArquiteturaCpu {
    /// Processador Intel por MSR.
    Intel(sensores_cpu_intel::CpuIntel),
    /// Processador AMD Ryzen por SMN e MSR.
    Amd(sensores_cpu_amd::CpuAmd),
}

/// Leitor persistente de temperatura, frequencia e potencia da CPU.
pub struct SensorCpu {
    arquitetura: ArquiteturaCpu,
}

impl SensorCpu {
    /// Detecta o processador, carrega o modulo oficial e abre a leitura.
    ///
    /// # Errors
    ///
    /// Retorna `ErroCpu::NaoSuportado` quando o processador nao tem modulo
    /// compativel e `ErroCpu::Driver` quando o PawnIO falha.
    pub fn abrir() -> Result<Self, ErroCpu> {
        let info = cpu_info::detectar();
        let Some(modulo) = modulo_para(&info) else {
            return Err(ErroCpu::NaoSuportado(info));
        };
        let pawn = PawnIo::abrir().map_err(ErroCpu::Driver)?;
        let arquitetura = match modulo {
            ModuloCpu::IntelMsr => {
                carregar_modulo(&pawn, sensores_cpu_intel::MODULO, &info)?;
                diagnostico::registrar("CPU", &format!("Modulo IntelMSR carregado para {info}."));
                ArquiteturaCpu::Intel(sensores_cpu_intel::CpuIntel::novo(pawn))
            }
            ModuloCpu::AmdFamily17 => {
                carregar_modulo(&pawn, sensores_cpu_amd::MODULO, &info)?;
                diagnostico::registrar(
                    "CPU",
                    &format!("Modulo AMDFamily17 carregado para {info}."),
                );
                ArquiteturaCpu::Amd(sensores_cpu_amd::CpuAmd::novo(pawn, info.clone()))
            }
        };
        Ok(Self { arquitetura })
    }

    /// Nome da fonte usado nos sensores do processador.
    pub fn fonte(&self) -> &'static str {
        match self.arquitetura {
            ArquiteturaCpu::Intel(_) => "PawnIO MSR",
            ArquiteturaCpu::Amd(_) => "PawnIO SMN",
        }
    }

    /// Le o instante atual do processador.
    pub fn ler(&mut self) -> LeituraCpu {
        match &mut self.arquitetura {
            ArquiteturaCpu::Intel(cpu) => cpu.ler(),
            ArquiteturaCpu::Amd(cpu) => cpu.ler(),
        }
    }
}

/// Carrega o modulo no PawnIO traduzindo o erro de compatibilidade.
fn carregar_modulo(pawn: &PawnIo, modulo: &[u8], info: &InfoCpu) -> Result<(), ErroCpu> {
    pawn.carregar_modulo(modulo)
        .map_err(|erro| erro_de_carga(erro, info))
}

#[cfg(test)]
mod test {
    use super::*;

    // Monta a identificacao de processador usada nos testes.
    fn info(fabricante: FabricanteCpu, familia: u32, modelo: u32) -> InfoCpu {
        InfoCpu {
            fabricante,
            familia,
            modelo,
            nome: "Processador de teste".to_string(),
        }
    }

    // Intel usa o modulo Intel e AMD Ryzen das familias 17h, 19h e 1Ah usa o AMD.
    #[test]
    fn escolhe_modulo_por_processador() {
        assert_eq!(
            modulo_para(&info(FabricanteCpu::Intel, 6, 0xA5)),
            Some(ModuloCpu::IntelMsr)
        );
        for familia in [0x17, 0x19, 0x1A] {
            assert_eq!(
                modulo_para(&info(FabricanteCpu::Amd, familia, 0x50)),
                Some(ModuloCpu::AmdFamily17)
            );
        }
        assert_eq!(modulo_para(&info(FabricanteCpu::Amd, 0x15, 0x02)), None);
        assert_eq!(modulo_para(&info(FabricanteCpu::Amd, 0x16, 0x01)), None);
        assert_eq!(modulo_para(&info(FabricanteCpu::Outro, 6, 0)), None);
    }

    // Erro 50 no carregamento significa processador nao suportado pelo modulo.
    #[test]
    fn erro_50_de_carga_vira_processador_nao_suportado() {
        let dados = info(FabricanteCpu::Intel, 6, 0xA5);
        let erro = erro_de_carga(ErroSensor::CarregamentoFalhou(50), &dados);
        assert!(matches!(erro, ErroCpu::NaoSuportado(_)));
        let outro = erro_de_carga(ErroSensor::CarregamentoFalhou(5), &dados);
        assert!(matches!(outro, ErroCpu::Driver(ErroSensor::CarregamentoFalhou(5))));
    }
}
