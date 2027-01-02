//! Registro local de falhas em diagnostico.log, sem enviar nada para fora.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const TAMANHO_MAXIMO: u64 = 1_000_000;
static CADEADO: Mutex<()> = Mutex::new(());
/// Portão do módulo DiagnosticoLog: ajustado na abertura e na mudança de
/// configuração pelo aplicativo; desligado, nenhuma escrita acontece.
static ATIVO: AtomicBool = AtomicBool::new(true);

/// Liga ou desliga a escrita do diagnóstico neste processo.
pub fn definir_ativo(ativo: bool) {
    ATIVO.store(ativo, Ordering::Relaxed);
}

/// Verdadeiro quando a escrita do diagnóstico está ligada.
pub fn ativo() -> bool {
    ATIVO.load(Ordering::Relaxed)
}

#[repr(C)]
struct HoraLocal {
    ano: u16,
    mes: u16,
    dia_semana: u16,
    dia: u16,
    hora: u16,
    minuto: u16,
    segundo: u16,
    milissegundo: u16,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(hora: *mut HoraLocal);
}

/// Data e hora local no formato do C#, como `2026-12-30 20:15:03`.
fn agora_formatado() -> String {
    let mut hora = HoraLocal {
        ano: 0,
        mes: 0,
        dia_semana: 0,
        dia: 0,
        hora: 0,
        minuto: 0,
        segundo: 0,
        milissegundo: 0,
    };
    // SAFETY: a funcao preenche a estrutura local durante a chamada.
    unsafe {
        GetLocalTime(&mut hora);
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        hora.ano, hora.mes, hora.dia, hora.hora, hora.minuto, hora.segundo
    )
}

/// Caminho padrao do log dentro da pasta de configuracoes do aplicativo.
pub fn caminho_padrao() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("GerenciadorTemperaturas").join("diagnostico.log")
}

/// Rotaciona o log quando passou do limite e acrescenta uma linha.
fn registrar_em(caminho: &Path, contexto: &str, mensagem: &str) {
    if !ativo() {
        return;
    }
    let _trava = CADEADO.lock().unwrap_or_else(|erro| erro.into_inner());
    let resultado = (|| -> std::io::Result<()> {
        if let Some(pasta) = caminho.parent() {
            if !pasta.as_os_str().is_empty() {
                fs::create_dir_all(pasta)?;
            }
        }
        let grande = fs::metadata(caminho)
            .map(|metadados| metadados.len() > TAMANHO_MAXIMO)
            .unwrap_or(false);
        if grande {
            let antigo = PathBuf::from(format!("{}.antigo", caminho.display()));
            let _ = fs::remove_file(&antigo);
            let _ = fs::rename(caminho, &antigo);
        }
        let linha = format!(
            "{} [{}] {}\r\n",
            agora_formatado(),
            contexto,
            mensagem
        );
        let mut arquivo = OpenOptions::new().create(true).append(true).open(caminho)?;
        arquivo.write_all(linha.as_bytes())
    })();
    let _ = resultado;
}

/// Registra uma falha; nunca lanca excecao nem derruba o aplicativo.
pub fn registrar(contexto: &str, mensagem: &str) {
    registrar_em(&caminho_padrao(), contexto, mensagem);
}

#[cfg(test)]
mod test {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Pasta temporaria unica para cada teste.
    fn pasta_temporaria(nome: &str) -> PathBuf {
        let marca = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("gt-diag-{nome}-{marca}"))
    }

    // Registrar cria pasta e arquivo com data, contexto e mensagem.
    #[test]
    fn registra_linha_com_contexto() {
        let pasta = pasta_temporaria("linha");
        let caminho = pasta.join("diagnostico.log");
        registrar_em(&caminho, "Atualizacao.Verificar", "falha de teste");
        let texto = fs::read_to_string(&caminho).expect("log criado");
        assert!(texto.contains("[Atualizacao.Verificar] falha de teste"), "{texto}");
        assert!(texto.len() > 30, "{texto}");
        let _ = fs::remove_dir_all(&pasta);
    }

    // Arquivo acima do limite vira .antigo e o novo comeca pequeno.
    #[test]
    fn rotaciona_log_grande() {
        let pasta = pasta_temporaria("rotacao");
        fs::create_dir_all(&pasta).expect("pasta temporaria");
        let caminho = pasta.join("diagnostico.log");
        let grande = vec![b'x'; TAMANHO_MAXIMO as usize + 1];
        fs::write(&caminho, &grande).expect("log grande");
        registrar_em(&caminho, "Teste", "depois da rotacao");
        let antigo = pasta.join("diagnostico.log.antigo");
        assert_eq!(fs::metadata(&antigo).map(|m| m.len()).unwrap_or(0), grande.len() as u64);
        let texto = fs::read_to_string(&caminho).expect("log novo");
        assert!(texto.contains("depois da rotacao"), "{texto}");
        assert!(texto.len() < 200, "{texto}");
        let _ = fs::remove_dir_all(&pasta);
    }

    // Com o portão desligado, registrar nao escreve nada.
    #[test]
    fn desligado_nao_escreve() {
        let pasta = pasta_temporaria("desligado");
        let caminho = pasta.join("diagnostico.log");
        definir_ativo(false);
        registrar_em(&caminho, "Teste", "nao deve gravar");
        definir_ativo(true);
        assert!(!caminho.exists(), "log nao deveria existir");
        let _ = fs::remove_dir_all(&pasta);
    }
}
