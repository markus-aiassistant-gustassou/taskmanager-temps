//! Conferencia de memoria, SID e conversao dos registros crus do SRUM.

use std::ffi::c_void;

use std::collections::HashMap;

use gt_core::historico_aplicativos::{RegistroUsoSrum, TipoAplicativoHistorico};

use crate::srum::{
    mensagem_erro, CampoSrum, ConjuntoRegistrosSrum, RegistroSrum, PROVEDOR_NOTIFICACOES,
    PROVEDOR_RECURSOS, PROVEDOR_REDE,
};

const MAXIMO_REGISTROS: usize = 16_000_000;
const MAXIMO_CAMPOS: usize = 256;
const MAXIMO_NOME: usize = 32768;
const ERRO_DADOS_INVALIDOS: i32 = 13;

/// Erro de dados invalidos, como o Win32Exception(13) do C#.
fn erro_dados_invalidos() -> String {
    mensagem_erro(ERRO_DADOS_INVALIDOS as u32)
}

#[repr(C)]
#[derive(Default)]
struct MemoriaBasica {
    base: usize,
    alocacao_base: usize,
    protecao_alocacao: u32,
    _particao: u16,
    _reservado1: u16,
    tamanho_regiao: usize,
    estado: u32,
    protecao: u32,
    tipo: u32,
    _reservado2: u32,
}

unsafe extern "system" {
    fn VirtualQuery(
        endereco: *const c_void,
        info: *mut MemoriaBasica,
        tamanho: usize,
    ) -> usize;
}

const MEM_COMMIT: u32 = 0x1000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_GUARD: u32 = 0x100;

/// Confere se um trecho de memoria esta comprometido e legivel.
struct MemoriaLegivel {
    regioes: Vec<(usize, usize)>,
}

impl MemoriaLegivel {
    /// Estado inicial: nenhuma regiao conhecida.
    fn new() -> Self {
        Self {
            regioes: Vec::new(),
        }
    }

    /// Verdadeiro quando todo o intervalo esta em paginas legiveis.
    fn cobre(&mut self, endereco: *const c_void, tamanho: usize) -> bool {
        if endereco.is_null() {
            return false;
        }
        let de_inicial = endereco as usize;
        let Some(ate) = de_inicial.checked_add(tamanho) else {
            return false;
        };
        let mut de = de_inicial;
        while de < ate {
            let mut achada = None;
            for (indice, &(ini, fim)) in self.regioes.iter().enumerate().rev() {
                if de >= ini && de < fim {
                    achada = Some((indice, fim));
                    break;
                }
            }
            let coberto_ate = if let Some((indice, fim)) = achada {
                let regiao = self.regioes.remove(indice);
                self.regioes.push(regiao);
                fim
            } else {
                let mut info = MemoriaBasica::default();
                let tamanho_info = std::mem::size_of::<MemoriaBasica>();
                // SAFETY: a estrutura local e preenchida pela API.
                let retorno = unsafe {
                    VirtualQuery(de as *const c_void, &mut info, tamanho_info)
                };
                if retorno == 0
                    || info.estado != MEM_COMMIT
                    || (info.protecao & (PAGE_NOACCESS | PAGE_GUARD)) != 0
                    || info.protecao == 0
                {
                    return false;
                }
                let ini = info.base;
                let fim = info.base.saturating_add(info.tamanho_regiao);
                if fim <= de {
                    return false;
                }
                if self.regioes.len() >= 64 {
                    self.regioes.remove(0);
                }
                self.regioes.push((ini, fim));
                fim
            };
            if coberto_ate <= de {
                return false;
            }
            de = coberto_ate;
        }
        true
    }

    /// Caracteres ate o zero final, ou -1 se ilegivel ou maior que o maximo.
    fn comprimento_texto(&mut self, texto: *const u16, maximo: usize) -> i32 {
        for i in 0..=maximo {
            let ponteiro = unsafe { texto.add(i) };
            if !self.cobre(ponteiro as *const c_void, std::mem::size_of::<u16>()) {
                return -1;
            }
            // SAFETY: o ponteiro foi conferido como legivel acima.
            if unsafe { *ponteiro } == 0 {
                return i as i32;
            }
        }
        -1
    }
}

/// Confere revisao 1 e contagem de subautoridades coerente com o tamanho.
pub fn sid_valido(bytes: &[u8]) -> bool {
    if bytes.len() < 8 || bytes.len() > 68 {
        return false;
    }
    if bytes[0] != 1 {
        return false;
    }
    let sub = bytes[1] as usize;
    sub <= 15 && bytes.len() == 8 + 4 * sub
}

/// Converte um SID binario valido para o texto `S-1-...`.
pub fn sid_para_texto(bytes: &[u8]) -> Option<String> {
    if !sid_valido(bytes) {
        return None;
    }
    let mut autoridade: u64 = 0;
    for byte in &bytes[2..8] {
        autoridade = (autoridade << 8) | *byte as u64;
    }
    let mut texto = format!("S-{}-{}", bytes[0], autoridade);
    let quantidade = bytes[1] as usize;
    for i in 0..quantidade {
        let base = 8 + i * 4;
        let valor = u32::from_le_bytes([
            bytes[base],
            bytes[base + 1],
            bytes[base + 2],
            bytes[base + 3],
        ]);
        texto.push('-');
        texto.push_str(&valor.to_string());
    }
    Some(texto)
}

/// Le o SID de um registro com as conferencias de memoria do C#.
fn ler_sid(
    registro: &RegistroSrum,
    memoria: &mut MemoriaLegivel,
    cache: &mut HashMap<(usize, [u8; 68]), Option<String>>,
) -> Option<String> {
    let tamanho = registro.tamanho_sid as usize;
    if registro.sid.is_null() || tamanho == 0 || tamanho > 68 {
        return None;
    }
    if !memoria.cobre(registro.sid, tamanho) {
        return None;
    }
    // SAFETY: o intervalo foi conferido como legivel acima.
    let bytes = unsafe { std::slice::from_raw_parts(registro.sid as *const u8, tamanho) };
    let mut chave = [0u8; 68];
    chave[..tamanho].copy_from_slice(bytes);
    let chave = (tamanho, chave);
    if let Some(valor) = cache.get(&chave) {
        return valor.clone();
    }
    let valor = sid_para_texto(bytes);
    cache.insert(chave, valor.clone());
    valor
}

/// Converte os registros crus do conjunto em usos prontos para agregacao.
pub(crate) fn converter(
    provedor: u32,
    conjunto: &ConjuntoRegistrosSrum,
) -> Result<Vec<RegistroUsoSrum>, String> {
    let quantidade = conjunto.quantidade as usize;
    let mut memoria = MemoriaLegivel::new();
    let tamanho_registro = std::mem::size_of::<RegistroSrum>();
    if quantidade > MAXIMO_REGISTROS
        || (quantidade > 0
            && !memoria.cobre(
                conjunto.registros as *const c_void,
                quantidade.saturating_mul(tamanho_registro),
            ))
    {
        return Err(erro_dados_invalidos());
    }
    let mut destino: Vec<RegistroUsoSrum> = Vec::with_capacity(quantidade);
    let mut cache_sid: HashMap<(usize, [u8; 68]), Option<String>> = HashMap::new();
    for i in 0..quantidade {
        // SAFETY: o vetor inteiro foi conferido como legivel acima.
        let registro = unsafe { &*conjunto.registros.add(i) };
        if registro.tipo_identidade > 2 {
            continue;
        }
        if registro.nome.is_null() || registro.quantidade_campos as usize > MAXIMO_CAMPOS {
            continue;
        }
        if registro.quantidade_campos > 0 && registro.campos.is_null() {
            return Err(erro_dados_invalidos());
        }
        let tamanho_nome = memoria.comprimento_texto(registro.nome, MAXIMO_NOME);
        if tamanho_nome < 0 {
            return Err(erro_dados_invalidos());
        }
        let tamanho_campos = (registro.quantidade_campos as usize)
            .saturating_mul(std::mem::size_of::<CampoSrum>());
        if registro.quantidade_campos > 0
            && !memoria.cobre(registro.campos as *const c_void, tamanho_campos)
        {
            return Err(erro_dados_invalidos());
        }
        // SAFETY: o texto foi conferido e tem `tamanho_nome` unidades validas.
        let nome = unsafe {
            let unidades = std::slice::from_raw_parts(registro.nome, tamanho_nome as usize);
            String::from_utf16_lossy(unidades)
        };
        if nome.is_empty() {
            continue;
        }
        let Some(momento_unix) = registro.momento.para_unix() else {
            continue;
        };
        let (mut ciclos, mut enviados, mut recebidos, mut notificacoes) = (0u64, 0u64, 0u64, 0u64);
        let mut viu = [false; 2];
        for f in 0..registro.quantidade_campos as usize {
            // SAFETY: os campos foram conferidos como legiveis acima.
            let campo = unsafe { &*registro.campos.add(f) };
            let id = campo.id as u32;
            let valor = match campo.tipo {
                1 => campo.valor,
                0 => campo.valor & 0xFFFF_FFFF,
                _ => 0,
            };
            if provedor == PROVEDOR_RECURSOS {
                if id == 0 && !viu[0] {
                    ciclos = ciclos.saturating_add(valor);
                    viu[0] = true;
                } else if id == 1 && !viu[1] {
                    ciclos = ciclos.saturating_add(valor);
                    viu[1] = true;
                }
            } else if provedor == PROVEDOR_REDE {
                if id == 3 && !viu[0] {
                    enviados = valor;
                    viu[0] = true;
                } else if id == 4 && !viu[1] {
                    recebidos = valor;
                    viu[1] = true;
                }
            } else if provedor == PROVEDOR_NOTIFICACOES && id == 1 && !viu[0] {
                notificacoes = valor;
                viu[0] = true;
            }
        }
        let tipo = match registro.tipo_identidade {
            0 => TipoAplicativoHistorico::Programa,
            1 => TipoAplicativoHistorico::Servico,
            _ => TipoAplicativoHistorico::Pacote,
        };
        let item = RegistroUsoSrum {
            momento_unix,
            tipo,
            nome_app: nome,
            sid: ler_sid(registro, &mut memoria, &mut cache_sid),
            ciclos,
            bytes_enviados: enviados,
            bytes_recebidos: recebidos,
            bytes_notificacoes: notificacoes,
        };
        destino.push(item);
    }
    Ok(destino)
}
