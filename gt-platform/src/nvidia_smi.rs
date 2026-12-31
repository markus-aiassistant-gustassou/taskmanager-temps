//! Cache da chamada ao nvidia-smi para temperatura, clocks, potencia e uso da GPU.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::processo_externo;

/// Tempo maximo que uma leitura do nvidia-smi continua valida.
pub(crate) const VALIDADE_NVIDIA: Duration = Duration::from_secs(15);

/// Consulta completa usada na pagina Desempenho.
pub(crate) const CONSULTA_GPU: &str =
    "--query-gpu=name,temperature.gpu,memory.used,memory.total,utilization.gpu,power.draw --format=csv,noheader,nounits";

/// Consulta de temperatura, clocks e potencia usada nos sensores.
pub(crate) const CONSULTA_SENSORES: &str =
    "--query-gpu=temperature.gpu,clocks.gr,clocks.mem,power.draw --format=csv,noheader,nounits";

/// Campos da consulta completa da GPU; ausente ou [N/A] vira None.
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
}

/// Campos da consulta de sensores da GPU; ausente ou [N/A] vira None.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct LeituraSensoresGpu {
    /// Temperatura em graus Celsius.
    pub(crate) temperatura_c: Option<f64>,
    /// Clock grafico em MHz.
    pub(crate) clock_gr_mhz: Option<f64>,
    /// Clock de memoria em MHz.
    pub(crate) clock_mem_mhz: Option<f64>,
    /// Potencia da GPU em watts.
    pub(crate) potencia_w: Option<f64>,
}

/// Ultima leitura bem-sucedida e o instante em que foi obtida.
#[derive(Debug, Clone, Default)]
pub(crate) struct CacheSmi<T> {
    leitura: T,
    ultimo_sucesso: Option<Instant>,
}

/// Cache da consulta de sensores usada pelo amostrador de sensores.
pub(crate) type CacheNvidia = CacheSmi<LeituraSensoresGpu>;
/// Cache da consulta completa usada pela pagina Desempenho.
pub(crate) type CacheGpu = CacheSmi<LeituraGpu>;

impl<T: Default> CacheSmi<T> {
    /// Guarda a leitura recem-obtida e o instante do sucesso.
    pub(crate) fn registrar(&mut self, leitura: T, agora: Instant) {
        self.leitura = leitura;
        self.ultimo_sucesso = Some(agora);
    }

    /// Descarta os valores antigos quando a chamada falha ou expira.
    pub(crate) fn falhar(&mut self) {
        self.leitura = T::default();
        self.ultimo_sucesso = None;
    }

    /// Leitura ainda valida no instante informado; expirada vira None.
    pub(crate) fn vigente(&self, agora: Instant) -> Option<&T> {
        let quando = self.ultimo_sucesso?;
        (agora.saturating_duration_since(quando) <= VALIDADE_NVIDIA).then_some(&self.leitura)
    }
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

/// Interpreta a primeira linha da consulta completa da pagina Desempenho.
pub(crate) fn interpretar_gpu(texto: &str) -> Option<LeituraGpu> {
    let partes = campos(texto, 6)?;
    Some(LeituraGpu {
        nome: campo_nome(partes[0]),
        temperatura_c: campo_numerico(partes[1]).ok()?,
        memoria_usada_mb: campo_numerico(partes[2]).ok()?,
        memoria_total_mb: campo_numerico(partes[3]).ok()?,
        utilizacao_percentual: campo_numerico(partes[4]).ok()?,
        potencia_w: campo_numerico(partes[5]).ok()?,
    })
}

/// Interpreta a primeira linha da consulta de temperatura, clocks e potencia.
pub(crate) fn interpretar_sensores(texto: &str) -> Option<LeituraSensoresGpu> {
    let partes = campos(texto, 4)?;
    Some(LeituraSensoresGpu {
        temperatura_c: campo_numerico(partes[0]).ok()?,
        clock_gr_mhz: campo_numerico(partes[1]).ok()?,
        clock_mem_mhz: campo_numerico(partes[2]).ok()?,
        potencia_w: campo_numerico(partes[3]).ok()?,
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

/// Consulta completa da pagina Desempenho, ja interpretada.
pub(crate) fn executar_gpu() -> Option<LeituraGpu> {
    interpretar_gpu(&consultar(CONSULTA_GPU)?)
}

/// Consulta de sensores, ja interpretada.
pub(crate) fn executar_sensores() -> Option<LeituraSensoresGpu> {
    interpretar_sensores(&consultar(CONSULTA_SENSORES)?)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::time::{Duration, Instant};

    // Linha valida da consulta completa le os campos na ordem da consulta.
    #[test]
    fn linha_valida_da_gpu_tem_campos_na_ordem() {
        let leitura = interpretar_gpu(
            "NVIDIA GeForce RTX 3060, 47, 1234, 12288, 35, 110.45\n",
        )
        .expect("linha valida");
        assert_eq!(leitura.nome.as_deref(), Some("NVIDIA GeForce RTX 3060"));
        assert_eq!(leitura.temperatura_c, Some(47.0));
        assert_eq!(leitura.memoria_usada_mb, Some(1234.0));
        assert_eq!(leitura.memoria_total_mb, Some(12288.0));
        assert_eq!(leitura.utilizacao_percentual, Some(35.0));
        assert_eq!(leitura.potencia_w, Some(110.45));
    }

    // Campos [N/A] viram None e mensagem de erro nao vira leitura.
    #[test]
    fn campos_na_ou_mensagem_de_erro_nao_viram_numero() {
        let parcial = interpretar_gpu(
            "NVIDIA GeForce RTX 3060, [N/A], 1234, 12288, N/A, [Not Supported]",
        )
        .expect("linha com N/A ainda e valida");
        assert_eq!(parcial.temperatura_c, None);
        assert_eq!(parcial.memoria_usada_mb, Some(1234.0));
        assert_eq!(parcial.memoria_total_mb, Some(12288.0));
        assert_eq!(parcial.utilizacao_percentual, None);
        assert_eq!(parcial.potencia_w, None);
        assert_eq!(
            interpretar_gpu("NVIDIA-SMI has failed, driver not running"),
            None
        );
        assert_eq!(interpretar_gpu(""), None);
    }

    // Consulta de sensores le temperatura, clocks e potencia e aceita N/A.
    #[test]
    fn sensores_leem_temperatura_clocks_e_potencia() {
        let leitura = interpretar_sensores("45, 1800.5, 7000, 120.5").expect("linha valida");
        assert_eq!(leitura.temperatura_c, Some(45.0));
        assert_eq!(leitura.clock_gr_mhz, Some(1800.5));
        assert_eq!(leitura.clock_mem_mhz, Some(7000.0));
        assert_eq!(leitura.potencia_w, Some(120.5));
        let ausente = interpretar_sensores("[N/A], 1800, [N/A], N/A").expect("campos ausentes");
        assert_eq!(ausente.temperatura_c, None);
        assert_eq!(ausente.clock_gr_mhz, Some(1800.0));
        assert_eq!(ausente.clock_mem_mhz, None);
        assert_eq!(ausente.potencia_w, None);
        assert_eq!(interpretar_sensores("erro"), None);
    }

    // Cache descarta temperatura, memoria, clocks e potencia antigos em falha ou N/A.
    #[test]
    fn cache_descarta_valores_antigos_em_falha_ou_campo_ausente() {
        let t0 = Instant::now();
        let mut cache = CacheGpu::default();
        let inicial =
            interpretar_gpu("NVIDIA GeForce RTX 3060, 47, 1234, 12288, 35, 110.45").unwrap();
        cache.registrar(inicial.clone(), t0);
        assert_eq!(cache.vigente(t0).and_then(|l| l.temperatura_c), Some(47.0));
        let parcial =
            interpretar_gpu("NVIDIA GeForce RTX 3060, [N/A], 1234, 12288, N/A, N/A").unwrap();
        cache.registrar(parcial, t0 + Duration::from_secs(5));
        let atual = cache.vigente(t0 + Duration::from_secs(5)).unwrap();
        assert_eq!(atual.temperatura_c, None);
        assert_eq!(atual.potencia_w, None);
        assert_eq!(atual.utilizacao_percentual, None);
        assert_eq!(atual.memoria_usada_mb, Some(1234.0));
        cache.falhar();
        assert!(cache.vigente(t0 + Duration::from_secs(5)).is_none());
        cache.registrar(inicial, t0);
        assert!(cache.vigente(t0).is_some());
        assert!(
            cache
                .vigente(t0 + VALIDADE_NVIDIA + Duration::from_secs(1))
                .is_none()
        );
    }

    // Cache dos sensores tambem zera clocks e potencia quando o campo vem N/A.
    #[test]
    fn cache_de_sensores_tambem_zera_clocks_na_falha() {
        let t0 = Instant::now();
        let mut cache = CacheNvidia::default();
        cache.registrar(interpretar_sensores("45, 1800, 7000, 120.5").unwrap(), t0);
        assert_eq!(
            cache.vigente(t0).and_then(|l| l.clock_mem_mhz),
            Some(7000.0)
        );
        cache.registrar(
            interpretar_sensores("[N/A], 1800, [N/A], [N/A]").unwrap(),
            t0 + Duration::from_secs(5),
        );
        let atual = cache.vigente(t0 + Duration::from_secs(5)).unwrap();
        assert_eq!(atual.temperatura_c, None);
        assert_eq!(atual.clock_mem_mhz, None);
        assert_eq!(atual.potencia_w, None);
        cache.falhar();
        assert!(cache.vigente(t0 + Duration::from_secs(5)).is_none());
    }
}
