//! Identificacao do processador atual por CPUID.

use std::fmt;

use std::arch::x86_64::__cpuid;

/// Fabricante do processador reconhecido pela CPUID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FabricanteCpu {
    /// Processador Intel.
    Intel,
    /// Processador AMD.
    Amd,
    /// Outro fabricante nao tratado pelo aplicativo.
    Outro,
}

impl fmt::Display for FabricanteCpu {
    /// Mostra o fabricante em texto curto para diagnostico.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str(match self {
            FabricanteCpu::Intel => "Intel",
            FabricanteCpu::Amd => "AMD",
            FabricanteCpu::Outro => "outro",
        })
    }
}

/// Dados basicos do processador em uso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoCpu {
    /// Fabricante reconhecido.
    pub fabricante: FabricanteCpu,
    /// Familia efetiva, ja somada a parte estendida quando existe.
    pub familia: u32,
    /// Modelo efetivo, ja combinado com o modelo estendido quando existe.
    pub modelo: u32,
    /// Nome de marca devolvido pela CPUID, como o Ryzen 5 5600G.
    pub nome: String,
}

impl fmt::Display for InfoCpu {
    /// Mostra fabricante, familia e modelo para diagnostico.
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            saida,
            "{} familia 0x{:X} modelo 0x{:X}",
            self.fabricante, self.familia, self.modelo
        )
    }
}

/// Traduz os registradores da CPUID em fabricante, familia e modelo.
fn interpretar(ebx: u32, edx: u32, ecx: u32, leaf1_eax: u32) -> (FabricanteCpu, u32, u32) {
    let mut marca = [0u8; 12];
    marca[0..4].copy_from_slice(&ebx.to_le_bytes());
    marca[4..8].copy_from_slice(&edx.to_le_bytes());
    marca[8..12].copy_from_slice(&ecx.to_le_bytes());
    let fabricante = match &marca {
        b"GenuineIntel" => FabricanteCpu::Intel,
        b"AuthenticAMD" => FabricanteCpu::Amd,
        _ => FabricanteCpu::Outro,
    };
    let base_familia = (leaf1_eax >> 8) & 0xF;
    let ext_familia = (leaf1_eax >> 20) & 0xFF;
    let familia = if base_familia == 0xF {
        base_familia + ext_familia
    } else {
        base_familia
    };
    let base_modelo = (leaf1_eax >> 4) & 0xF;
    let ext_modelo = (leaf1_eax >> 16) & 0xF;
    let modelo = if base_familia == 0x6 || base_familia == 0xF {
        (ext_modelo << 4) | base_modelo
    } else {
        base_modelo
    };
    (fabricante, familia, modelo)
}

/// Le o nome de marca das folhas estendidas da CPUID, quando existem.
fn nome_marca() -> String {
    let maximo = __cpuid(0x8000_0000).eax;
    if maximo < 0x8000_0004 {
        return String::new();
    }
    let mut bytes = Vec::with_capacity(48);
    for folha in 0x8000_0002u32..=0x8000_0004 {
        let registro = __cpuid(folha);
        for parte in [registro.eax, registro.ebx, registro.ecx, registro.edx] {
            bytes.extend_from_slice(&parte.to_le_bytes());
        }
    }
    let texto = String::from_utf8_lossy(&bytes);
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Detecta fabricante, familia, modelo e nome do processador atual.
pub fn detectar() -> InfoCpu {
    let folha0 = __cpuid(0);
    let folha1 = __cpuid(1);
    let (fabricante, familia, modelo) =
        interpretar(folha0.ebx, folha0.edx, folha0.ecx, folha1.eax);
    InfoCpu {
        fabricante,
        familia,
        modelo,
        nome: nome_marca(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Monta o fabricante a partir dos registradores EBX, EDX e ECX da folha 0.
    fn registrar_fabricante(texto: &[u8; 12]) -> (u32, u32, u32) {
        let ebx = u32::from_le_bytes(texto[0..4].try_into().unwrap());
        let edx = u32::from_le_bytes(texto[4..8].try_into().unwrap());
        let ecx = u32::from_le_bytes(texto[8..12].try_into().unwrap());
        (ebx, edx, ecx)
    }

    // Fabricantes conhecidos sao reconhecidos e o resto fica como outro.
    #[test]
    fn fabricante_pelos_registradores() {
        let (ebx, edx, ecx) = registrar_fabricante(b"GenuineIntel");
        let (fabricante, _, _) = interpretar(ebx, edx, ecx, 0x000A_0653);
        assert_eq!(fabricante, FabricanteCpu::Intel);
        let (ebx, edx, ecx) = registrar_fabricante(b"AuthenticAMD");
        let (fabricante, _, _) = interpretar(ebx, edx, ecx, 0x00A5_0F00);
        assert_eq!(fabricante, FabricanteCpu::Amd);
        let (fabricante, _, _) = interpretar(0, 0, 0, 0);
        assert_eq!(fabricante, FabricanteCpu::Outro);
    }

    // Intel i5-10400F: familia 6 e modelo A5 com o modelo estendido.
    #[test]
    fn familia_e_modelo_intel() {
        let (_, familia, modelo) = interpretar(0, 0, 0, 0x000A_0653);
        assert_eq!(familia, 6);
        assert_eq!(modelo, 0xA5);
    }

    // Ryzen 5 5600G: familia 19 e modelo 50 com familia e modelo estendidos.
    #[test]
    fn familia_e_modelo_amd_ryzen() {
        let (_, familia, modelo) = interpretar(0, 0, 0, 0x00A5_0F00);
        assert_eq!(familia, 0x19);
        assert_eq!(modelo, 0x50);
    }

    // Familia diferente de 6 e F nao usa o modelo estendido.
    #[test]
    fn familia_antiga_nao_estende_modelo() {
        let (_, familia, modelo) = interpretar(0, 0, 0, 0x000F_0510);
        assert_eq!(familia, 5);
        assert_eq!(modelo, 1);
    }

    // Familia F soma a parte estendida e usa o modelo estendido.
    #[test]
    fn familia_estendida_e_somada() {
        let (_, familia, modelo) = interpretar(0, 0, 0, 0x00A2_0F00);
        assert_eq!(familia, 0x19);
        assert_eq!(modelo, 0x20);
    }

    // A deteccao real devolve um nome e um fabricante coerentes.
    #[test]
    fn deteccao_real_tem_fabricante_conhecido() {
        let info = detectar();
        assert_ne!(info.fabricante, FabricanteCpu::Outro);
        assert_ne!(info.familia, 0);
    }
}
