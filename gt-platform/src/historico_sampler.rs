//! Leitura do historico de aplicativos do SRUM nos ultimos 30 dias.

use std::collections::HashMap;
use std::ffi::c_void;
use std::time::{SystemTime, UNIX_EPOCH};

use gt_core::historico_agregador::{
    agregar, converter_com_mapa, eh_sid_incluido, periodo_inicio,
};
use gt_core::historico_aplicativos::{
    ErroHistorico, HistoricoAplicativosLeitura, RegistroUsoSrum,
};

use crate::arquivo_versao;
use crate::energia_cpu;
use crate::hawk::winapi::{para_wide, CloseHandle, Handle};
use crate::srum::{
    self, sid_para_texto, sid_valido, ErroSrum, ESCOPO_TODOS_USUARIOS, ESCOPO_USUARIO_ATUAL,
    MENSAGEM_INDISPONIVEL, PROVEDOR_NOTIFICACOES, PROVEDOR_RECURSOS, PROVEDOR_REDE,
};

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reservado: *mut c_void, modelo: u32) -> i32;
    fn CoUninitialize();
}

unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn OpenProcessToken(processo: Handle, acesso: u32, token: *mut Handle) -> i32;
    fn GetTokenInformation(
        token: Handle,
        classe: i32,
        buffer: *mut u8,
        tamanho: u32,
        retorno: *mut u32,
    ) -> i32;
    fn QueryDosDeviceW(nome: *const u16, buffer: *mut u16, tamanho: u32) -> u32;
    fn GetLogicalDrives() -> u32;
}

/// Mantem o COM inicializado enquanto as consultas ao SRUM rodam.
struct ComSrum {
    finalizar: bool,
}

impl ComSrum {
    /// Inicializa o COM multimodelo; so finaliza se esta chamada inicializou.
    fn iniciar() -> Self {
        // SAFETY: CoInitializeEx nao tem precondicoes.
        let retorno = unsafe { CoInitializeEx(std::ptr::null_mut(), 0) };
        Self {
            finalizar: retorno >= 0,
        }
    }
}

impl Drop for ComSrum {
    /// Finaliza o COM quando a inicializacao teve sucesso.
    fn drop(&mut self) {
        if self.finalizar {
            // SAFETY: balanceia a chamada bem-sucedida de CoInitializeEx.
            unsafe {
                CoUninitialize();
            }
        }
    }
}

/// SID do usuario atual como texto `S-1-...`, ou `None` quando indisponivel.
pub fn sid_usuario_atual() -> Option<String> {
    let mut token: Handle = std::ptr::null_mut();
    // SAFETY: GetCurrentProcess devolve o pseudo handle valido deste processo.
    let ok = unsafe { OpenProcessToken(GetCurrentProcess(), 0x0008, &mut token) };
    if ok == 0 || token.is_null() {
        return None;
    }
    let mut tamanho: u32 = 0;
    // SAFETY: buffer nulo mede o tamanho necessario do TokenUser.
    unsafe {
        GetTokenInformation(token, 1, std::ptr::null_mut(), 0, &mut tamanho);
    }
    let mut resultado: Option<String> = None;
    if tamanho > 0 {
        let mut buffer = vec![0u8; tamanho as usize];
        let mut retorno: u32 = 0;
        // SAFETY: o buffer tem o tamanho medido acima.
        let ok = unsafe {
            GetTokenInformation(
                token,
                1,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                &mut retorno,
            )
        };
        if ok != 0 {
            let mut bytes_ponteiro = [0u8; 8];
            bytes_ponteiro.copy_from_slice(&buffer[0..8]);
            let sid = u64::from_le_bytes(bytes_ponteiro) as usize;
            let base = buffer.as_ptr() as usize;
            if sid >= base && sid + 8 <= base + buffer.len() {
                let inicio = sid - base;
                let sub = buffer[inicio + 1] as usize;
                let comprimento = 8 + 4 * sub;
                if sub <= 15 && inicio + comprimento <= buffer.len() {
                    let bytes = &buffer[inicio..inicio + comprimento];
                    if sid_valido(bytes) {
                        resultado = sid_para_texto(bytes);
                    }
                }
            }
        }
    }
    // SAFETY: token aberto acima e fechado uma unica vez.
    unsafe {
        CloseHandle(token);
    }
    resultado
}

/// Mapa de caminhos de dispositivo (`\Device\HarddiskVolume3`) para letras.
fn mapa_dispositivos() -> HashMap<String, String> {
    let mut mapa: HashMap<String, String> = HashMap::new();
    // SAFETY: GetLogicalDrives nao tem precondicoes.
    let mascara = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if mascara & (1 << i) == 0 {
            continue;
        }
        let letra = format!("{}:", (b'A' + i as u8) as char);
        let nome = para_wide(&letra);
        let mut buffer = vec![0u16; 1024];
        // SAFETY: o buffer tem espaco para o caminho do dispositivo.
        let tamanho = unsafe { QueryDosDeviceW(nome.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32) };
        if tamanho == 0 {
            continue;
        }
        let limite = (tamanho as usize).min(buffer.len());
        let fim = buffer[..limite]
            .iter()
            .position(|u| *u == 0)
            .unwrap_or(limite);
        let dispositivo = String::from_utf16_lossy(&buffer[..fim]);
        if !dispositivo.is_empty() {
            mapa.entry(dispositivo).or_insert(letra);
        }
    }
    mapa
}

/// Ciclos por segundo do contador de CPU, como o C# calcula.
pub fn ciclos_por_segundo() -> f64 {
    if let Some(mhz) = energia_cpu::frequencia_maxima_mhz() {
        return mhz as f64 * 1e6;
    }
    if let Some(mhz) = energia_cpu::frequencia_registro_mhz() {
        return mhz as f64 * 1e6;
    }
    1e9
}

/// Converte o erro do SRUM no tipo de erro do historico.
fn converter_erro_srum(erro: ErroSrum) -> ErroHistorico {
    match erro {
        ErroSrum::Indisponivel => ErroHistorico::Indisponivel(MENSAGEM_INDISPONIVEL.to_string()),
        ErroSrum::Falha(mensagem) => ErroHistorico::Falha(mensagem),
    }
}

/// Le um escopo do SRUM acrescentando os tres provedores.
fn ler_escopo(
    inicio_unix: i64,
    fim_unix: i64,
    escopo: u32,
    destino: &mut Vec<RegistroUsoSrum>,
) -> Result<(), ErroHistorico> {
    let recursos = srum::consultar(PROVEDOR_RECURSOS, inicio_unix, fim_unix, escopo)
        .map_err(converter_erro_srum)?;
    let rede = srum::consultar(PROVEDOR_REDE, inicio_unix, fim_unix, escopo)
        .map_err(converter_erro_srum)?;
    let notificacoes = srum::consultar(PROVEDOR_NOTIFICACOES, inicio_unix, fim_unix, escopo);
    destino.extend(recursos);
    destino.extend(rede);
    if let Ok(itens) = notificacoes {
        destino.extend(itens);
    }
    Ok(())
}

/// Le os ultimos 30 dias do SRUM e agrega por aplicativo.
pub fn ler(agora_unix: Option<i64>) -> Result<HistoricoAplicativosLeitura, ErroHistorico> {
    let agora = agora_unix.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    });
    let inicio = periodo_inicio(agora);
    let _com = ComSrum::iniciar();
    let mut registros: Vec<RegistroUsoSrum> = Vec::new();
    let t_leitura = std::time::Instant::now();
    let todos_usuarios;
    match ler_escopo(inicio, agora, ESCOPO_TODOS_USUARIOS, &mut registros) {
        Ok(()) => todos_usuarios = true,
        Err(_) => {
            registros.clear();
            match ler_escopo(inicio, agora, ESCOPO_USUARIO_ATUAL, &mut registros) {
                Ok(()) => todos_usuarios = false,
                Err(erro) => return Err(erro),
            }
        }
    }
    let sid_atual = sid_usuario_atual();
    let mapa = mapa_dispositivos();
    let ciclos = ciclos_por_segundo();
    let leitura_ms = t_leitura.elapsed().as_millis();
    let t_agregar = std::time::Instant::now();
    let itens = agregar(
        &registros,
        ciclos,
        |sid| eh_sid_incluido(sid, sid_atual.as_deref()),
        |caminho| converter_com_mapa(caminho, &mapa),
        arquivo_versao::obter_descricao_arquivo,
    );
    if std::env::var_os("GT_DEBUG_ETAPAS").is_some() {
        eprintln!(
            "[historico] registros={} leitura_ms={} agregacao_ms={} itens={}",
            registros.len(),
            leitura_ms,
            t_agregar.elapsed().as_millis(),
            itens.len()
        );
    }
    Ok(HistoricoAplicativosLeitura {
        desde_unix: inicio,
        inclui_contas_sistema: todos_usuarios,
        itens,
    })
}

#[cfg(test)]
mod test {
    use super::*;

    // Ciclos por segundo e SID atual respondem no Windows real.
    #[test]
    fn ciclos_e_sid() {
        assert!(ciclos_por_segundo() > 1e8);
        let sid = sid_usuario_atual().expect("SID atual");
        assert!(sid.starts_with("S-1-"), "{sid}");
    }

    // Leitura real do SRUM devolve itens com nomes e caminhos.
    #[test]
    fn le_historico_real() {
        let leitura = ler(None).expect("historico disponivel");
        assert!(leitura.desde_unix > 0);
        assert!(!leitura.itens.is_empty(), "historico vazio");
        assert!(leitura.itens.iter().any(|i| !i.nome.is_empty()));
    }

    // Recurso ausente e falha de consulta viram tipos diferentes do historico.
    #[test]
    fn erro_do_srum_vira_tipo_do_historico() {
        assert!(matches!(
            converter_erro_srum(ErroSrum::Indisponivel),
            ErroHistorico::Indisponivel(_)
        ));
        assert!(matches!(
            converter_erro_srum(ErroSrum::Falha("Acesso negado".to_string())),
            ErroHistorico::Falha(_)
        ));
    }
}
