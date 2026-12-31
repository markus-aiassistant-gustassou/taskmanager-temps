//! Leitura da tabela SMBIOS exposta pelo firmware do computador.
//!
//! Os dados vem de `GetSystemFirmwareTable('RSMB')`: placas, modulos de
//! memoria e a contagem de slots, no lugar das consultas WMI do C#.

unsafe extern "system" {
    fn GetSystemFirmwareTable(
        provedor: u32,
        id: u32,
        buffer: *mut u8,
        tamanho: u32,
    ) -> u32;
}

const PROVEDOR_RAW_SMBIOS: u32 = 0x5253_4D42; // 'RSMB'

/// Estrutura SMBIOS com a parte formatada e a lista de textos.
#[derive(Debug, Clone)]
pub struct EstruturaSmbios {
    /// Tipo da estrutura (2 = placa mae, 16 = arranjo de memoria, 17 = modulo).
    pub tipo: u8,
    /// Parte formatada, sem os 4 bytes de cabecalho.
    pub formatada: Vec<u8>,
    /// Textos da estrutura, indexados a partir de 1 no formato SMBIOS.
    pub textos: Vec<String>,
}

impl EstruturaSmbios {
    /// Valor de um byte da parte formatada, ou zero quando fora do limite.
    pub fn u8_em(&self, deslocamento: usize) -> u8 {
        self.formatada.get(deslocamento).copied().unwrap_or(0)
    }

    /// Valor de um inteiro de 16 bits da parte formatada.
    pub fn u16_em(&self, deslocamento: usize) -> u16 {
        match (
            self.formatada.get(deslocamento).copied(),
            self.formatada.get(deslocamento + 1).copied(),
        ) {
            (Some(a), Some(b)) => u16::from_le_bytes([a, b]),
            _ => 0,
        }
    }

    /// Valor de um inteiro de 32 bits da parte formatada.
    pub fn u32_em(&self, deslocamento: usize) -> u32 {
        let mut bytes = [0u8; 4];
        for (i, byte) in bytes.iter_mut().enumerate() {
            match self.formatada.get(deslocamento + i) {
                Some(valor) => *byte = *valor,
                None => return 0,
            }
        }
        u32::from_le_bytes(bytes)
    }

    /// Texto pelo indice de string do SMBIOS, com zero ou fora da lista vazios.
    pub fn texto(&self, indice: u8) -> String {
        if indice == 0 {
            return String::new();
        }
        self.textos
            .get(indice as usize - 1)
            .map(|texto| texto.trim().to_string())
            .unwrap_or_default()
    }
}

/// Le a tabela SMBIOS crua do firmware; vazia quando o Windows nao a oferece.
pub fn ler_tabela_crua() -> Vec<u8> {
    // SAFETY: a primeira chamada so informa o tamanho necessario.
    let tamanho = unsafe { GetSystemFirmwareTable(PROVEDOR_RAW_SMBIOS, 0, std::ptr::null_mut(), 0) };
    if tamanho == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0u8; tamanho as usize];
    // SAFETY: o buffer tem o tamanho informado pela chamada anterior.
    let lidos = unsafe {
        GetSystemFirmwareTable(PROVEDOR_RAW_SMBIOS, 0, buffer.as_mut_ptr(), tamanho)
    };
    if lidos == 0 {
        return Vec::new();
    }
    buffer.truncate(lidos as usize);
    buffer
}

/// Interpreta todos os registros SMBIOS de uma tabela crua.
pub fn interpretar(dados: &[u8]) -> Vec<EstruturaSmbios> {
    let mut estruturas: Vec<EstruturaSmbios> = Vec::new();
    // Cabecalho RawSMBIOSData: 8 bytes; 0x04..0x08 e o tamanho da tabela.
    if dados.len() < 8 {
        return estruturas;
    }
    let tamanho_tabela = u32::from_le_bytes([dados[4], dados[5], dados[6], dados[7]]) as usize;
    let inicio = 8usize;
    if tamanho_tabela == 0 || inicio + tamanho_tabela > dados.len() {
        return estruturas;
    }
    let tabela = &dados[inicio..inicio + tamanho_tabela];
    let mut posicao = 0usize;
    while posicao + 4 <= tabela.len() {
        let tipo = tabela[posicao];
        let comprimento = tabela[posicao + 1] as usize;
        if comprimento < 4 || posicao + comprimento > tabela.len() {
            break;
        }
        let formatada = tabela[posicao + 4..posicao + comprimento].to_vec();
        let inicio_textos = posicao + comprimento;
        let mut fim_textos = inicio_textos;
        while fim_textos + 1 < tabela.len()
            && !(tabela[fim_textos] == 0 && tabela[fim_textos + 1] == 0)
        {
            fim_textos += 1;
        }
        let mut textos: Vec<String> = Vec::new();
        if inicio_textos < fim_textos {
            for trecho in tabela[inicio_textos..fim_textos].split(|b| *b == 0) {
                if !trecho.is_empty() {
                    textos.push(String::from_utf8_lossy(trecho).trim().to_string());
                }
            }
        }
        // O inicio do proximo registro e o zero duplo mais dois bytes.
        let proximo = (fim_textos + 2).min(tabela.len());
        if tipo != 127 {
            estruturas.push(EstruturaSmbios {
                tipo,
                formatada,
                textos,
            });
        }
        if proximo <= posicao {
            break;
        }
        posicao = proximo;
    }
    estruturas
}

/// Le e interpreta a tabela SMBIOS do computador.
pub fn ler() -> Vec<EstruturaSmbios> {
    interpretar(&ler_tabela_crua())
}

/// Primeira estrutura de um tipo, quando existir.
pub fn primeira(estruturas: &[EstruturaSmbios], tipo: u8) -> Option<&EstruturaSmbios> {
    estruturas.iter().find(|e| e.tipo == tipo)
}

/// Todas as estruturas de um tipo, na ordem da tabela.
pub fn todas(estruturas: &[EstruturaSmbios], tipo: u8) -> Vec<&EstruturaSmbios> {
    estruturas.iter().filter(|e| e.tipo == tipo).collect()
}

/// Dados de modulos de memoria e slots obtidos do SMBIOS.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemoriaSmbios {
    /// Total de slots do arranjo.
    pub slots_totais: u32,
    /// Modulos presentes.
    pub slots_usados: u32,
    /// Maior velocidade configurada em MT/s.
    pub velocidade_mts: f64,
    /// Formato dos modulos: DIMM ou SODIMM.
    pub formato: String,
}

/// Extrai slots e modulos de memoria das estruturas SMBIOS.
pub fn memoria(estruturas: &[EstruturaSmbios]) -> MemoriaSmbios {
    let mut resultado = MemoriaSmbios::default();
    if let Some(arranjo) = primeira(estruturas, 16) {
        // Numero de dispositivos de memoria fica no deslocamento 0x0D da
        // estrutura, ou 0x09 da parte formatada sem o cabecalho de 4 bytes.
        resultado.slots_totais = arranjo.u16_em(0x09) as u32;
    }
    for modulo in todas(estruturas, 17) {
        // Deslocamentos da parte formatada: 0x0C da estrutura vira 0x08.
        let tamanho = modulo.u16_em(0x08);
        let presente = if tamanho == 0xFFFF {
            modulo.u32_em(0x18) > 0
        } else {
            tamanho != 0
        };
        if !presente {
            continue;
        }
        resultado.slots_usados += 1;
        let configurada = modulo.u16_em(0x1C);
        let velocidade = if configurada > 0 {
            configurada as f64
        } else {
            modulo.u16_em(0x11) as f64
        };
        if velocidade > resultado.velocidade_mts {
            resultado.velocidade_mts = velocidade;
        }
        // Formato bruto do SMBIOS: 09h = DIMM, 0Bh = Row of chips, 0Dh = SODIMM.
        match modulo.u8_em(0x0A) {
            0x09 => resultado.formato = "DIMM".to_string(),
            0x0B => resultado.formato = "Row of chips".to_string(),
            0x0D => resultado.formato = "SODIMM".to_string(),
            _ => {}
        }
    }
    resultado
}

/// Nome da placa mae: fabricante e produto separados por espaco.
pub fn placa_mae(estruturas: &[EstruturaSmbios]) -> String {
    let Some(placa) = primeira(estruturas, 2) else {
        return String::new();
    };
    // Indices de texto em 0x04 e 0x05 da estrutura, ou 0x00 e 0x01 formatada.
    let fabricante = placa.texto(placa.u8_em(0x00));
    let produto = placa.texto(placa.u8_em(0x01));
    format!("{fabricante} {produto}").trim().to_string()
}

/// Ventilador e temperatura do SMBIOS nao sao usados; funcao so para testes.
pub fn contagem(estruturas: &[EstruturaSmbios]) -> usize {
    estruturas.len()
}

#[cfg(test)]
mod test {
    use super::*;

    // Monta uma tabela SMBIOS sintetica no formato RawSMBIOSData.
    fn tabela_sintetica() -> Vec<u8> {
        let mut tabela: Vec<u8> = Vec::new();
        // Estrutura tipo 2 (placa mae): cabecalho + 7 bytes formatados.
        let mut placa = vec![2u8, 4 + 7, 0x34, 0x12];
        placa.extend_from_slice(&[1, 2, 0, 0, 0, 0, 0]);
        placa.extend_from_slice(b"Fabricante\0Placa Teste\0\0");
        tabela.extend_from_slice(&placa);
        // Estrutura tipo 16 (arranjo de memoria): 4 slots no deslocamento 0x0D.
        let mut arranjo = vec![16u8, 4 + 11, 0, 0];
        arranjo.resize(4 + 11, 0);
        arranjo[4 + 9] = 4;
        arranjo[4 + 10] = 0;
        tabela.extend_from_slice(&arranjo);
        tabela.extend_from_slice(&[0, 0]);
        // Estrutura tipo 17 (modulo de memoria): DIMM, 2666 MT/s, presente.
        let mut modulo = vec![17u8, 4 + 0x23, 0, 0];
        modulo.resize(4 + 0x23, 0);
        // Deslocamentos sao os da estrutura inteira, ja com o cabecalho.
        modulo[0x0C] = 0x00;
        modulo[0x0D] = 0x20;
        modulo[0x0E] = 0x09;
        modulo[0x20] = 0x6A;
        modulo[0x21] = 0x0A;
        tabela.extend_from_slice(&modulo);
        tabela.extend_from_slice(&[0, 0]);
        // Estrutura vazia tipo 17 (slot livre).
        tabela.extend_from_slice(&[17u8, 4 + 0x23, 0, 0]);
        tabela.resize(tabela.len() + 0x23, 0);
        tabela.extend_from_slice(&[0, 0]);
        // Estrutura fim de tabela.
        tabela.extend_from_slice(&[127u8, 4, 0, 0]);
        tabela.extend_from_slice(&[0, 0]);
        let mut bruto = Vec::new();
        bruto.extend_from_slice(&[0, 2, 8, 0]);
        bruto.extend_from_slice(&(tabela.len() as u32).to_le_bytes());
        bruto.extend_from_slice(&tabela);
        bruto
    }

    // Parser le placa, slots, velocidade e formato da tabela sintetica.
    #[test]
    fn interpreta_tabela_sintetica() {
        let estruturas = interpretar(&tabela_sintetica());
        assert!(contagem(&estruturas) >= 4);
        assert_eq!(placa_mae(&estruturas), "Fabricante Placa Teste");
        let memoria = memoria(&estruturas);
        assert_eq!(memoria.slots_totais, 4);
        assert_eq!(memoria.slots_usados, 1);
        assert_eq!(memoria.velocidade_mts, 2666.0);
        assert_eq!(memoria.formato, "DIMM");
    }

    // Monta uma tabela crua com um unico modulo de memoria do formato informado.
    fn tabela_com_modulo(formato: u8) -> Vec<u8> {
        let mut tabela: Vec<u8> = Vec::new();
        let mut modulo = vec![17u8, 4 + 0x23, 0, 0];
        modulo.resize(4 + 0x23, 0);
        modulo[0x0D] = 0x20;
        modulo[0x0E] = formato;
        tabela.extend_from_slice(&modulo);
        tabela.extend_from_slice(&[0, 0]);
        tabela.extend_from_slice(&[127u8, 4, 0, 0, 0, 0]);
        let mut bruto = vec![0, 2, 8, 0];
        bruto.extend_from_slice(&(tabela.len() as u32).to_le_bytes());
        bruto.extend_from_slice(&tabela);
        bruto
    }

    // O codigo 0x0D do SMBIOS e SODIMM; 0x0B e Row of chips, nunca SODIMM.
    #[test]
    fn formato_sodimm_usa_codigo_correto() {
        let sodimm = memoria(&interpretar(&tabela_com_modulo(0x0D)));
        assert_eq!(sodimm.formato, "SODIMM");
        assert_eq!(sodimm.slots_usados, 1);
        let fileira = memoria(&interpretar(&tabela_com_modulo(0x0B)));
        assert_ne!(fileira.formato, "SODIMM");
        assert_eq!(fileira.formato, "Row of chips");
    }

    // A tabela real do computador de referencia traz placa e memoria.
    #[test]
    fn tabela_real_tem_placa_e_memoria() {
        let estruturas = ler();
        assert!(!estruturas.is_empty(), "SMBIOS indisponivel");
        let placa = placa_mae(&estruturas);
        assert!(!placa.is_empty(), "placa mae vazia");
        let memoria = memoria(&estruturas);
        assert!(memoria.slots_totais > 0, "sem slots totais");
    }
}
