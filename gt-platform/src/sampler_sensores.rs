//! Amostrador unificado de sensores: CPU, placa mae, GPU e discos.

use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use gt_core::sensores::{GrupoSensor, LeituraSensor, SensoresLeitura};

use crate::cpu_sistema::CpuSistema;
use crate::pawnio::{detectar_pawnio, DeteccaoPawnIo};
use crate::gpu_nvapi::GpuNvapi;
use crate::placa_hawk::SensorPlacaHawk;
use crate::sensores_cpu::SensorCpu;
use crate::smbios;

const TTL_DETECCAO: std::time::Duration = std::time::Duration::from_secs(60);

/// Falhas obrigatorias e opcionais da leitura de sensores.
#[derive(Default)]
pub(crate) struct FalhasLeitura {
    obrigatorias: String,
    placa_mae: String,
    cpu_nao_suportada: bool,
}

impl FalhasLeitura {
    /// Acrescenta uma falha que deve aparecer para o usuario.
    pub(crate) fn acrescentar_obrigatoria(&mut self, texto: &str) {
        if !self.obrigatorias.is_empty() {
            self.obrigatorias.push_str("; ");
        }
        self.obrigatorias.push_str(texto);
    }

    /// Guarda a falha da placa mae apenas para o diagnostico.
    pub(crate) fn registrar_placa(&mut self, texto: &str) {
        if !self.placa_mae.is_empty() {
            self.placa_mae.push_str("; ");
        }
        self.placa_mae.push_str(texto);
    }

    /// Marca que o processador nao tem leitura de temperatura compativel.
    pub(crate) fn marcar_cpu_nao_suportada(&mut self) {
        self.cpu_nao_suportada = true;
    }

    /// Verdadeiro quando o processador nao tem leitura compativel.
    pub(crate) fn cpu_nao_suportada(&self) -> bool {
        self.cpu_nao_suportada
    }

    /// Texto publico, sem as falhas opcionais da placa mae.
    pub(crate) fn publica(&self, pawnio_instalado: bool) -> String {
        if !pawnio_instalado {
            "A leitura de processador e placa mãe precisa do driver PawnIO. Instale-o e abra o aplicativo como administrador.".to_string()
        } else if !self.obrigatorias.is_empty() {
            format!(
                "Não foi possível abrir a leitura de hardware: {}",
                self.obrigatorias.trim()
            )
        } else {
            String::new()
        }
    }

    /// Texto das falhas da placa mae para o log.
    pub(crate) fn placa(&self) -> &str {
        &self.placa_mae
    }
}

/// Amostrador persistente de todos os sensores.
pub struct SensorSampler {
    pub(crate) cpu: Option<SensorCpu>,
    pub(crate) cpu_tentado: bool,
    pub(crate) placa: Option<SensorPlacaHawk>,
    pub(crate) placa_tentada: bool,
    pub(crate) nvapi: Option<GpuNvapi>,
    pub(crate) nvapi_tentado: bool,
    pub(crate) cpu_sistema: CpuSistema,
    pub(crate) deteccao: Option<(Instant, DeteccaoPawnIo)>,
    pub(crate) minmax: HashMap<String, (f64, f64)>,
    pub(crate) falhas: FalhasLeitura,
    pub(crate) pawnio_precisa_reparo: bool,
    pub(crate) hardware_placa: Option<String>,
    pub(crate) nome_cpu: Option<String>,
}

/// Segundos Unix atuais.
fn agora_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Nome curto da CPU, sem marcas e sem a frequencia anexada.
pub fn nome_cpu_curto(nome: &str) -> String {
    let mut texto = nome.replace("(R)", "").replace("(TM)", "").replace("(tm)", "");
    if let Some(posicao) = texto.find(" CPU @") {
        texto.truncate(posicao);
    }
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Nome curto da placa mae: fabricante resumido e produto.
fn nome_placa_curto() -> String {
    let estruturas = smbios::ler();
    let Some(placa) = smbios::primeira(&estruturas, 2) else {
        return String::new();
    };
    let fabricante = placa.texto(placa.u8_em(0));
    let produto = placa.texto(placa.u8_em(1));
    let minusculo = fabricante.to_lowercase();
    let curto = if minusculo.contains("gigabyte") {
        "Gigabyte"
    } else if minusculo.contains("asustek") || minusculo.contains("asus") {
        "ASUS"
    } else if minusculo.contains("micro-star") || minusculo.contains("msi") {
        "MSI"
    } else {
        fabricante.split_whitespace().next().unwrap_or("")
    };
    format!("{curto} {produto}").trim().to_string()
}

impl SensorSampler {
    /// Amostrador novo, sem abrir drivers ate a primeira leitura.
    pub fn new() -> Self {
        Self {
            cpu: None,
            cpu_tentado: false,
            placa: None,
            placa_tentada: false,
            nvapi: None,
            nvapi_tentado: false,
            cpu_sistema: CpuSistema::new(),
            deteccao: None,
            minmax: HashMap::new(),
            falhas: FalhasLeitura::default(),
            pawnio_precisa_reparo: false,
            hardware_placa: None,
            nome_cpu: None,
        }
    }

    /// Fecha sensores e reserva de driver; a proxima leitura reabre tudo.
    pub fn recarregar(&mut self) {
        self.cpu = None;
        self.cpu_tentado = false;
        self.placa = None;
        self.placa_tentada = false;
        self.nvapi = None;
        self.nvapi_tentado = false;
        self.deteccao = None;
        self.falhas = FalhasLeitura::default();
        self.pawnio_precisa_reparo = false;
    }

    /// Deteccao do PawnIO em cache de 60 segundos.
    fn deteccao_pawnio(&mut self) -> DeteccaoPawnIo {
        if let Some((quando, deteccao)) = &self.deteccao {
            if quando.elapsed() < TTL_DETECCAO {
                return deteccao.clone();
            }
        }
        let deteccao = detectar_pawnio();
        self.deteccao = Some((Instant::now(), deteccao.clone()));
        deteccao
    }

    /// Monta uma leitura de sensor atualizando minimos e maximos.
    pub(crate) fn criar_sensor(
        &mut self,
        id: &str,
        grupo: GrupoSensor,
        nome: &str,
        hardware: &str,
        valor: f64,
        unidade: &str,
        fonte: &str,
    ) -> LeituraSensor {
        let par = self
            .minmax
            .entry(id.to_string())
            .or_insert((valor, valor));
        if valor < par.0 {
            par.0 = valor;
        }
        if valor > par.1 {
            par.1 = valor;
        }
        LeituraSensor {
            id: id.to_string(),
            grupo,
            nome: nome.to_string(),
            hardware: hardware.to_string(),
            sub_hardware: None,
            valor,
            unidade: unidade.to_string(),
            minimo: Some(par.0),
            maximo: Some(par.1),
            ultima_leitura_unix: agora_unix(),
            fonte: fonte.to_string(),
            disponivel: true,
            observacao: String::new(),
        }
    }

    /// Nome curto da CPU lido uma vez do registro.
    pub(crate) fn cpu_curta(&mut self) -> String {
        if let Some(nome) = &self.nome_cpu {
            return nome.clone();
        }
        let bruto = crate::registro::ler_texto(
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
        )
        .unwrap_or_default();
        let curto = nome_cpu_curto(&bruto);
        self.nome_cpu = Some(curto.clone());
        curto
    }

    /// Nome do hardware da placa mae para os sensores SuperIO.
    pub(crate) fn hardware_placa(&mut self) -> String {
        if let Some(nome) = &self.hardware_placa {
            return nome.clone();
        }
        let placa = nome_placa_curto();
        let hardware = if placa.is_empty() {
            "ITE IT8688E".to_string()
        } else {
            format!("{placa} · ITE IT8688E")
        };
        self.hardware_placa = Some(hardware.clone());
        hardware
    }

    /// Leitura restrita (CPU e GPU) ou completa com os grupos ligados.
    pub fn ler(&mut self, modo: gt_core::politica::ModoSensores) -> SensoresLeitura {
        let mut leitura = SensoresLeitura {
            ultima_atualizacao_unix: agora_unix(),
            ..Default::default()
        };
        let deteccao = self.deteccao_pawnio();
        leitura.pawnio_instalado = deteccao.instalado;
        leitura.versao_pawnio = deteccao.versao.clone();
        leitura.pid_valido = deteccao.servico_em_execucao;
        leitura.cpu_percentual_sistema = self.cpu_sistema.medir();

        let grupos = modo.grupos();
        self.ler_cpu(&mut leitura);
        if grupos.placa || grupos.ventoinhas {
            self.ler_placa(&mut leitura, grupos.placa, grupos.ventoinhas);
        }
        if modo.restrito() || grupos.video {
            self.ler_gpu(&mut leitura);
        }
        if !modo.restrito() && grupos.discos {
            self.ler_discos(&mut leitura);
        }

        leitura.driver_disponivel = self.cpu.is_some() || self.placa.is_some();
        leitura.pawnio_precisa_reparo = self.pawnio_precisa_reparo;
        leitura.cpu_nao_suportada = self.falhas.cpu_nao_suportada();
        leitura.mensagem = self.falhas.publica(deteccao.instalado);
        leitura
    }
}

impl Default for SensorSampler {
    /// Amostrador novo, como `new`.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // Nome curto da CPU tira marcas e frequencia.
    #[test]
    fn nome_cpu() {
        assert_eq!(
            nome_cpu_curto("Intel(R) Core(TM) i5-10400F CPU @ 2.90GHz"),
            "Intel Core i5-10400F"
        );
    }

    // Falha opcional da placa mae nao aparece na mensagem publica.
    #[test]
    fn falha_da_placa_nao_vira_mensagem_publica() {
        let mut falhas = FalhasLeitura::default();
        falhas.acrescentar_obrigatoria("CPU: sem driver");
        falhas.registrar_placa("Placa mãe: arquivo ausente");
        let mensagem = falhas.publica(true);
        assert_eq!(
            mensagem,
            "Não foi possível abrir a leitura de hardware: CPU: sem driver"
        );
        assert!(!mensagem.contains("Placa mãe"));
        let mut so_placa = FalhasLeitura::default();
        so_placa.registrar_placa("Placa mãe: arquivo ausente");
        assert_eq!(so_placa.publica(true), "");
        assert_eq!(so_placa.placa(), "Placa mãe: arquivo ausente");
    }

    // PawnIO ausente continua sendo a mensagem publica principal.
    #[test]
    fn pawnio_ausente_continua_na_mensagem_publica() {
        let mut falhas = FalhasLeitura::default();
        falhas.acrescentar_obrigatoria("CPU: sem driver");
        let mensagem = falhas.publica(false);
        assert!(mensagem.contains("precisa do driver PawnIO"));
    }

    // Processador sem leitura compativel nao vira falha obrigatoria nem reparo.
    #[test]
    fn cpu_nao_suportada_nao_vira_erro_obrigatorio() {
        let mut falhas = FalhasLeitura::default();
        assert!(!falhas.cpu_nao_suportada());
        falhas.marcar_cpu_nao_suportada();
        assert!(falhas.cpu_nao_suportada());
        assert_eq!(falhas.publica(true), "");
        assert_eq!(falhas.placa(), "");
    }

    /// Leitura completa com todos os grupos, para os testes reais.
    fn completa_tudo() -> gt_core::politica::ModoSensores {
        gt_core::politica::ModoSensores::Completo(gt_core::politica::GruposSensores {
            placa: true,
            video: true,
            discos: true,
            ventoinhas: true,
        })
    }

    // O aviso de reparo continua presente nas leituras seguintes.
    #[test]
    fn reparo_pawnio_persiste_na_leitura() {
        let mut sampler = SensorSampler::new();
        sampler.pawnio_precisa_reparo = true;
        let leitura = sampler.ler(gt_core::politica::ModoSensores::Restrito);
        assert!(leitura.pawnio_precisa_reparo);
        sampler.recarregar();
        assert!(!sampler.pawnio_precisa_reparo);
    }

    // Leitura real completa e leitura restrita deixam grupos de fora.
    #[test]
    fn leitura_real_completa_e_restrita() {
        let mut sampler = SensorSampler::new();
        let completa = sampler.ler(completa_tudo());
        eprintln!(
            "driver={} pawnio={} versao={} msg={:?} cpu={} gpu={} proc={} placa={} gpuSens={} disco={} vent={}",
            completa.driver_disponivel,
            completa.pawnio_instalado,
            completa.versao_pawnio,
            completa.mensagem,
            completa.cpu_tem_temperatura,
            completa.gpu_tem_temperatura,
            completa.processador.len(),
            completa.placa_mae.len(),
            completa.placa_de_video.len(),
            completa.armazenamento.len(),
            completa.ventoinhas.len()
        );
        assert!(completa.pawnio_instalado, "PawnIO nao detectado");
        assert!(completa.driver_disponivel, "driver indisponivel");
        assert!(completa.cpu_tem_temperatura, "sem temperatura de CPU");
        assert!(completa.gpu_tem_temperatura, "sem temperatura de GPU");
        assert!(!completa.processador.is_empty());
        assert!(!completa.placa_mae.is_empty());
        assert!(!completa.placa_de_video.is_empty());
        assert!(!completa.armazenamento.is_empty());
        assert!(!completa.ventoinhas.is_empty());

        let restrita = sampler.ler(gt_core::politica::ModoSensores::Restrito);
        assert!(restrita.placa_mae.is_empty());
        assert!(restrita.armazenamento.is_empty());
        assert!(restrita.ventoinhas.is_empty());
        assert!(restrita.cpu_tem_temperatura);
        assert!(restrita.gpu_tem_temperatura);
    }
}
