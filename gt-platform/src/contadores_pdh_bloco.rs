//! Leitura em bloco dos contadores PDH: todas as instancias de uma vez.

use std::ffi::c_void;

pub(crate) const FORMATO_DOUBLE: u32 = 0x0000_0200;
pub(crate) const PDH_MORE_DATA: u32 = 0x8000_07D2;

#[repr(C)]
pub(crate) struct ValorFormatado {
    pub(crate) status: u32,
    pub(crate) _reservado: u32,
    pub(crate) valor: f64,
}

#[repr(C)]
struct ItemValor {
    nome: *mut u16,
    valor: ValorFormatado,
}

#[link(name = "pdh")]
unsafe extern "system" {
    fn PdhGetFormattedCounterArrayW(
        contador: *mut c_void,
        formato: u32,
        tamanho_buffer: *mut u32,
        itens: *mut u32,
        buffer: *mut c_void,
    ) -> u32;
}

/// Copia um nome de instancia terminado em zero vindo do buffer do PDH.
///
/// # Safety
///
/// `ponteiro` precisa apontar para uma cadeia UTF-16 terminada em zero viva
/// durante a leitura.
unsafe fn ler_nome(ponteiro: *const u16) -> String {
    let mut unidades: Vec<u16> = Vec::new();
    for posicao in 0..1024 {
        // SAFETY: o chamador garante que a cadeia existe na memoria.
        let unidade = unsafe { *ponteiro.add(posicao) };
        if unidade == 0 {
            break;
        }
        unidades.push(unidade);
    }
    String::from_utf16_lossy(&unidades)
}

/// Le todas as instancias de um contador em uma chamada ao PDH.
pub(crate) fn ler_em_bloco(handle: *mut c_void) -> Vec<(String, f64)> {
    let mut resultado: Vec<(String, f64)> = Vec::new();
    let mut tamanho: u32 = 0;
    let mut quantidade: u32 = 0;
    // SAFETY: buffer nulo mede o tamanho necessario e a quantidade de itens.
    let retorno = unsafe {
        PdhGetFormattedCounterArrayW(
            handle,
            FORMATO_DOUBLE,
            &mut tamanho,
            &mut quantidade,
            std::ptr::null_mut(),
        )
    };
    if tamanho == 0 || quantidade == 0 || (retorno != 0 && retorno != PDH_MORE_DATA) {
        return resultado;
    }
    for _tentativa in 0..2 {
        let palavras = (tamanho as usize).div_ceil(8);
        let mut buffer: Vec<u64> = vec![0; palavras];
        let mut tamanho_real = tamanho;
        let mut quantidade_real = quantidade;
        // SAFETY: o buffer tem espaco para o tamanho medido acima e fica
        // vivo durante a leitura dos itens.
        let retorno = unsafe {
            PdhGetFormattedCounterArrayW(
                handle,
                FORMATO_DOUBLE,
                &mut tamanho_real,
                &mut quantidade_real,
                buffer.as_mut_ptr().cast::<c_void>(),
            )
        };
        if retorno == PDH_MORE_DATA {
            tamanho = tamanho_real;
            quantidade = quantidade_real.max(quantidade);
            continue;
        }
        if retorno != 0 {
            return resultado;
        }
        let bytes_disponiveis = buffer.len().saturating_mul(8);
        let bytes_itens = (quantidade_real as usize)
            .saturating_mul(std::mem::size_of::<ItemValor>());
        if bytes_itens > bytes_disponiveis {
            return resultado;
        }
        let base = buffer.as_ptr().cast::<ItemValor>();
        for indice in 0..quantidade_real as usize {
            // SAFETY: o indice cabe no buffer conferido acima.
            let item = unsafe { &*base.add(indice) };
            if item.nome.is_null() {
                continue;
            }
            // SAFETY: o nome aponta para dentro do buffer da chamada do PDH,
            // ainda vivo enquanto o buffer nao e liberado.
            let nome = unsafe { ler_nome(item.nome) };
            if !nome.is_empty() {
                let valor = if item.valor.status == 0 && item.valor.valor.is_finite() {
                    item.valor.valor
                } else {
                    0.0
                };
                resultado.push((nome, valor));
            }
        }
        return resultado;
    }
    resultado
}
