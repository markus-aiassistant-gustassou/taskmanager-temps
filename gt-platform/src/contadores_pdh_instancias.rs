//! Enumeracao de instancias do PDH pelo nome, para o caminho reserva
//! usado quando a leitura em bloco nao devolve item algum.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::contadores_pdh_bloco::PDH_MORE_DATA;
use crate::hawk::winapi::para_wide;
use crate::registro::ChaveRegistro;

#[link(name = "pdh")]
unsafe extern "system" {
    fn PdhEnumObjectItemsW(
        fonte_dados: *const u16,
        maquina: *const u16,
        objeto: *const u16,
        contadores: *mut u16,
        tamanho_contadores: *mut u32,
        instancias: *mut u16,
        tamanho_instancias: *mut u32,
        nivel_detalhe: u32,
        flags: u32,
    ) -> u32;
}

/// Enumera as instancias de uma categoria com `PdhEnumObjectItemsW`.
pub(crate) fn enumerar_instancias(categoria: &str) -> Vec<String> {
    // O PDH enumera pelo nome localizado do objeto; o caminho dos
    // contadores usa o nome ingles por meio de PdhAddEnglishCounterW.
    let categoria_wide = para_wide(&nome_objeto_localizado(categoria));
    let mut tamanho_contadores: u32 = 0;
    let mut tamanho_instancias: u32 = 0;
    // SAFETY: buffer nulo com tamanho zero apenas consulta o tamanho necessario.
    let _ = unsafe {
        PdhEnumObjectItemsW(
            std::ptr::null(),
            std::ptr::null(),
            categoria_wide.as_ptr(),
            std::ptr::null_mut(),
            &mut tamanho_contadores,
            std::ptr::null_mut(),
            &mut tamanho_instancias,
            400,
            0,
        )
    };
    if tamanho_instancias == 0 {
        return Vec::new();
    }
    for _tentativa in 0..2 {
        let mut contadores = vec![0u16; (tamanho_contadores.max(1)) as usize];
        let mut instancias = vec![0u16; tamanho_instancias as usize];
        let mut tamanho_contadores_atual = contadores.len() as u32;
        let mut tamanho_instancias_atual = instancias.len() as u32;
        // SAFETY: os buffers tem os tamanhos declarados nos ponteiros.
        let retorno = unsafe {
            PdhEnumObjectItemsW(
                std::ptr::null(),
                std::ptr::null(),
                categoria_wide.as_ptr(),
                contadores.as_mut_ptr(),
                &mut tamanho_contadores_atual,
                instancias.as_mut_ptr(),
                &mut tamanho_instancias_atual,
                400,
                0,
            )
        };
        if retorno == PDH_MORE_DATA {
            tamanho_contadores = tamanho_contadores_atual;
            tamanho_instancias = tamanho_instancias_atual;
            continue;
        }
        if retorno != 0 {
            return Vec::new();
        }
        return dividir_multi_string(&instancias);
    }
    Vec::new()
}

/// Traduz o nome ingles de um objeto de desempenho para o nome localizado
/// do Windows, consultando as tabelas do Perflib uma unica vez.
fn nome_objeto_localizado(ingles: &str) -> String {
    static MAPA: OnceLock<HashMap<String, String>> = OnceLock::new();
    let mapa = MAPA.get_or_init(|| {
        let mut resultado: HashMap<String, String> = HashMap::new();
        let ingles_tabela = ChaveRegistro::abrir(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\009",
        )
        .and_then(|chave| chave.multi_string("Counter"))
        .unwrap_or_default();
        let local_tabela = ChaveRegistro::abrir(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib\CurrentLanguage",
        )
        .and_then(|chave| chave.multi_string("Counter"))
        .unwrap_or_default();
        let mut por_indice: HashMap<&str, &str> = HashMap::new();
        for par in local_tabela.chunks_exact(2) {
            por_indice.insert(par[0].as_str(), par[1].as_str());
        }
        for par in ingles_tabela.chunks_exact(2) {
            if let Some(localizado) = por_indice.get(par[0].as_str()) {
                resultado
                    .entry(par[1].to_lowercase())
                    .or_insert_with(|| (*localizado).to_string());
            }
        }
        resultado
    });
    mapa.get(&ingles.to_lowercase())
        .cloned()
        .unwrap_or_else(|| ingles.to_string())
}

/// Divide uma cadeia multipla terminada em zero duplo em textos.
fn dividir_multi_string(buffer: &[u16]) -> Vec<String> {
    let mut nomes: Vec<String> = Vec::new();
    let mut inicio = 0usize;
    for fim in 0..buffer.len() {
        if buffer[fim] == 0 {
            if fim > inicio {
                nomes.push(String::from_utf16_lossy(&buffer[inicio..fim]));
            } else if inicio > 0 {
                break;
            }
            inicio = fim + 1;
        }
    }
    nomes
}
