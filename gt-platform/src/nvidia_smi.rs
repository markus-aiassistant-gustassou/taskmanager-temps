//! Consulta unica ao nvidia-smi com cache compartilhado entre os amostradores.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::processo_externo;

/// Tempo em que a ultima consulta ao nvidia-smi continua valida.
pub(crate) const VALIDADE_NVIDIA: Duration = Duration::from_secs(5);

/// Consulta unica com os campos da pagina Desempenho e dos sensores.
pub(crate) const CONSULTA: &str =
    "--query-gpu=name,temperature.gpu,memory.used,memory.total,utilization.gpu,power.draw,clocks.gr,clocks.mem --format=csv,noheader,nounits";

/// Leitura completa do nvidia-smi; campo ausente ou [N/A] vira None.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct LeituraGpu {
    /// Nome da GPU.
    pub(crate) nome: Option<String>,
    /// Temperatura em graus Celsius.
    pub(crate) temperatura_c: Option<f64>,
    /// Memoria usada em MB.
    pub(crate) memoria_usada_mb: Option<f64>,
    /// Memoria total em MB.
    pub(crate) memoria_total_mb: Option<f64>,
    /// Utilizacao da GPU em percentual.
    pub(crate) utilizacao_percentual: Option<f64>,
    /// Potencia da GPU em watts.
    pub(crate) potencia_w: Option<f64>,
    /// Clock grafico em MHz.
    pub(crate) clock_gr_mhz: Option<f64>,
    /// Clock de memoria em MHz.
    pub(crate) clock_mem_mhz: Option<f64>,
}

/// Ultima consulta e o instante em que foi feita, inclusive quando falhou.
#[derive(Debug, Default)]
struct Cache {
    leitura: Option<LeituraGpu>,
    ultimo: Option<Instant>,
}

impl Cache {
    /// Reaproveita a consulta dentro do prazo; fora dele, consulta de novo.
    fn obter(
        &mut self,
        agora: Instant,
        consultar: impl FnOnce() -> Option<LeituraGpu>,
    ) -> Option<LeituraGpu> {
        if let Some(quando) = self.ultimo {
            if agora.saturating_duration_since(quando) < VALIDADE_NVIDIA {
                return self.leitura.clone();
            }
        }
        let lida = consultar();
        self.ultimo = Some(agora);
        self.leitura = lida.clone();
        lida
    }
}

/// Cache compartilhado pelos amostradores de desempenho e de sensores.
fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Cache::default()))
}

/// Texto do nvidia-smi que representa campo ausente.
fn ausente(texto: &str) -> bool {
    let t = texto.trim();
    t.is_empty() || t.eq_ignore_ascii_case("n/a") || (t.starts_with('[') && t.ends_with(']'))
}

/// Numero de um campo CSV; ausente vira None e texto invalido vira erro.
fn campo_numerico(texto: &str) -> Result<Option<f64>, ()> {
    if ausente(texto) {
        return Ok(None);
    }
    texto
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|valor| valor.is_finite())
        .map(Some)
        .ok_or(())
}

/// Nome de GPU; ausente vira None.
fn campo_nome(texto: &str) -> Option<String> {
    if ausente(texto) {
        None
    } else {
        Some(texto.trim().to_string())
    }
}

/// Campos da primeira linha nao vazia da saida do nvidia-smi.
fn campos(texto: &str, minimo: usize) -> Option<Vec<&str>> {
    let linha = texto.lines().map(str::trim).find(|linha| !linha.is_empty())?;
    let partes: Vec<&str> = linha.split(',').map(str::trim).collect();
    (partes.len() >= minimo).then_some(partes)
}

/// Interpreta a primeira linha da consulta unica.
pub(crate) fn interpretar_gpu(texto: &str) -> Option<LeituraGpu> {
    let partes = campos(texto, 8)?;
    Some(LeituraGpu {
        nome: campo_nome(partes[0]),
        temperatura_c: campo_numerico(partes[1]).ok()?,
        memoria_usada_mb: campo_numerico(partes[2]).ok()?,
        memoria_total_mb: campo_numerico(partes[3]).ok()?,
        utilizacao_percentual: campo_numerico(partes[4]).ok()?,
        potencia_w: campo_numerico(partes[5]).ok()?,
        clock_gr_mhz: campo_numerico(partes[6]).ok()?,
        clock_mem_mhz: campo_numerico(partes[7]).ok()?,
    })
}

/// Caminho do `nvidia-smi.exe` no sistema, quando instalado.
fn caminho_nvidia_smi() -> Option<PathBuf> {
    let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let sistema = PathBuf::from(&raiz).join("System32").join("nvidia-smi.exe");
    if sistema.exists() {
        return Some(sistema);
    }
    let programas = std::env::var_os("ProgramFiles").unwrap_or_else(|| "C:\\Program Files".into());
    let nvsmi = PathBuf::from(programas)
        .join("NVIDIA Corporation")
        .join("NVSMI")
        .join("nvidia-smi.exe");
    nvsmi.exists().then_some(nvsmi)
}

/// Executa o nvidia-smi com a consulta e devolve a saida, ou None em falha.
fn consultar(argumentos: &str) -> Option<String> {
    let caminho = caminho_nvidia_smi()?;
    processo_externo::executar(&caminho.to_string_lossy(), argumentos, 1500)
}

/// Executa a consulta unica no nvidia-smi e interpreta a linha.
fn consultar_leitura() -> Option<LeituraGpu> {
    interpretar_gpu(&consultar(CONSULTA)?)
}

/// Leitura do nvidia-smi, reaproveitando a consulta feita ha menos de 5 s.
pub(crate) fn ler() -> Option<LeituraGpu> {
    let mut guarda = match cache().lock() {
        Ok(guarda) => guarda,
        Err(envenenado) => envenenado.into_inner(),
    };
    guarda.obter(Instant::now(), consultar_leitura)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::cell::Cell;

    // Linha valida da consulta unica le todos os campos na ordem.
    #[test]
    fn linha_valida_le_todos_os_campos() {
        let leitura = interpretar_gpu(
            "NVIDIA GeForce RTX 3060, 47, 1234, 12288, 35, 110.45, 1800.5, 7000\n",
        )
        .expect("linha valida");
        assert_eq!(leitura.nome.as_deref(), Some("NVIDIA GeForce RTX 3060"));
        assert_eq!(leitura.temperatura_c, Some(47.0));
        assert_eq!(leitura.memoria_usada_mb, Some(1234.0));
        assert_eq!(leitura.memoria_total_mb, Some(12288.0));
        assert_eq!(leitura.utilizacao_percentual, Some(35.0));
        assert_eq!(leitura.potencia_w, Some(110.45));
        assert_eq!(leitura.clock_gr_mhz, Some(1800.5));
        assert_eq!(leitura.clock_mem_mhz, Some(7000.0));
    }

    // Campos [N/A] viram None e mensagem de erro nao vira leitura.
    #[test]
    fn campos_na_ou_mensagem_de_erro_nao_viram_numero() {
        let parcial = interpretar_gpu(
            "NVIDIA GeForce RTX 3060, [N/A], 1234, 12288, N/A, [Not Supported], 1800, [N/A]",
        )
        .expect("linha com N/A ainda e valida");
        assert_eq!(parcial.temperatura_c, None);
        assert_eq!(parcial.memoria_usada_mb, Some(1234.0));
        assert_eq!(parcial.memoria_total_mb, Some(12288.0));
        assert_eq!(parcial.utilizacao_percentual, None);
        assert_eq!(parcial.potencia_w, None);
        assert_eq!(parcial.clock_gr_mhz, Some(1800.0));
        assert_eq!(parcial.clock_mem_mhz, None);
        assert_eq!(
            interpretar_gpu("NVIDIA-SMI has failed, driver not running"),
            None
        );
        assert_eq!(interpretar_gpu(""), None);
    }

    // Consulta feita ha menos de 5 s e reaproveitada sem chamar de novo.
    #[test]
    fn cache_reaproveita_consulta_por_cinco_segundos() {
        let t0 = Instant::now();
        let mut cache = Cache::default();
        let chamadas = Cell::new(0);
        let primeira = cache.obter(t0, || {
            chamadas.set(chamadas.get() + 1);
            Some(LeituraGpu {
                temperatura_c: Some(47.0),
                ..Default::default()
            })
        });
        assert_eq!(primeira.as_ref().and_then(|l| l.temperatura_c), Some(47.0));
        let dentro = cache.obter(t0 + Duration::from_secs(4), || {
            chamadas.set(chamadas.get() + 1);
            None
        });
        assert_eq!(dentro.as_ref().and_then(|l| l.temperatura_c), Some(47.0));
        assert_eq!(chamadas.get(), 1);
        let depois = cache.obter(t0 + VALIDADE_NVIDIA, || {
            chamadas.set(chamadas.get() + 1);
            Some(LeituraGpu {
                temperatura_c: Some(50.0),
                ..Default::default()
            })
        });
        assert_eq!(depois.as_ref().and_then(|l| l.temperatura_c), Some(50.0));
        assert_eq!(chamadas.get(), 2);
    }

    // Falha tambem fica em cache e nao repete a consulta dentro de 5 s.
    #[test]
    fn falha_fica_em_cache_por_cinco_segundos() {
        let t0 = Instant::now();
        let mut cache = Cache::default();
        let chamadas = Cell::new(0);
        assert!(cache
            .obter(t0, || {
                chamadas.set(chamadas.get() + 1);
                None
            })
            .is_none());
        assert!(cache
            .obter(t0 + Duration::from_secs(4), || {
                chamadas.set(chamadas.get() + 1);
                Some(LeituraGpu::default())
            })
            .is_none());
        assert_eq!(chamadas.get(), 1);
        let depois = cache.obter(t0 + VALIDADE_NVIDIA, || {
            chamadas.set(chamadas.get() + 1);
            Some(LeituraGpu {
                temperatura_c: Some(45.0),
                ..Default::default()
            })
        });
        assert_eq!(depois.as_ref().and_then(|l| l.temperatura_c), Some(45.0));
        assert_eq!(chamadas.get(), 2);
    }
}
