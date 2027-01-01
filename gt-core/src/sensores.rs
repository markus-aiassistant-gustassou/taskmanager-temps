//! Leituras de sensores e informacoes do sistema produzidas pela plataforma.

/// Grupo de um sensor na pagina Temperaturas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrupoSensor {
    /// Temperaturas e clocks do processador.
    Processador,
    /// Temperaturas, ventoinhas e tensoes da placa mae.
    PlacaMae,
    /// Temperaturas e clocks da placa de video.
    PlacaDeVideo,
    /// Temperaturas dos discos.
    Armazenamento,
    /// Ventoinhas.
    Ventoinha,
    /// Leituras fora dos grupos acima.
    Outro,
}

/// Uma leitura de sensor em um instante.
#[derive(Debug, Clone, PartialEq)]
pub struct LeituraSensor {
    /// Identificador estavel do sensor.
    pub id: String,
    /// Grupo da pagina Temperaturas.
    pub grupo: GrupoSensor,
    /// Nome exibido do sensor.
    pub nome: String,
    /// Hardware de origem, como o modelo da placa ou do disco.
    pub hardware: String,
    /// Sub-hardware quando existe, como um nucleo da CPU.
    pub sub_hardware: Option<String>,
    /// Valor atual.
    pub valor: f64,
    /// Unidade, como °C ou RPM.
    pub unidade: String,
    /// Menor valor observado desde o inicio.
    pub minimo: Option<f64>,
    /// Maior valor observado desde o inicio.
    pub maximo: Option<f64>,
    /// Instante da leitura em segundos desde a epoca Unix.
    pub ultima_leitura_unix: i64,
    /// Fonte da leitura, como PawnIO, NVML ou SMART.
    pub fonte: String,
    /// Verdadeiro quando o sensor esta disponivel.
    pub disponivel: bool,
    /// Observacao para a tela quando algo nao esta disponivel.
    pub observacao: String,
}

impl Default for LeituraSensor {
    /// Leitura vazia em graus Celsius, como o padrao da versao C#.
    fn default() -> Self {
        Self {
            id: String::new(),
            grupo: GrupoSensor::Outro,
            nome: String::new(),
            hardware: String::new(),
            sub_hardware: None,
            valor: 0.0,
            unidade: "°C".to_string(),
            minimo: None,
            maximo: None,
            ultima_leitura_unix: 0,
            fonte: "LibreHardwareMonitor".to_string(),
            disponivel: true,
            observacao: String::new(),
        }
    }
}

/// Conjunto completo de sensores em um instante.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SensoresLeitura {
    /// Sensores do processador.
    pub processador: Vec<LeituraSensor>,
    /// Sensores da placa mae.
    pub placa_mae: Vec<LeituraSensor>,
    /// Sensores da placa de video.
    pub placa_de_video: Vec<LeituraSensor>,
    /// Sensores de armazenamento.
    pub armazenamento: Vec<LeituraSensor>,
    /// Ventoinhas.
    pub ventoinhas: Vec<LeituraSensor>,
    /// Outros sensores.
    pub outros: Vec<LeituraSensor>,
    /// Verdadeiro quando o driver de sensores respondeu.
    pub driver_disponivel: bool,
    /// Verdadeiro quando o PID do driver esta valido.
    pub pid_valido: bool,
    /// Verdadeiro quando o PawnIO esta instalado.
    pub pawnio_instalado: bool,
    /// Versao do PawnIO quando detectada.
    pub versao_pawnio: String,
    /// Verdadeiro quando o PawnIO instalado nao abriu o dispositivo.
    pub pawnio_precisa_reparo: bool,
    /// Verdadeiro quando o processador nao tem leitura compativel.
    pub cpu_nao_suportada: bool,
    /// Mensagem pronta para a tela quando algo nao esta disponivel.
    pub mensagem: String,
    /// Temperatura do pacote da CPU.
    pub temperatura_cpu: f64,
    /// Verdadeiro quando a temperatura da CPU foi lida.
    pub cpu_tem_temperatura: bool,
    /// Temperatura do nucleo da GPU.
    pub temperatura_gpu: f64,
    /// Verdadeiro quando a temperatura da GPU foi lida.
    pub gpu_tem_temperatura: bool,
    /// Frequencia atual da CPU em GHz.
    pub frequencia_cpu_ghz: Option<f64>,
    /// Potencia do pacote da CPU em watts.
    pub potencia_cpu_w: Option<f64>,
    /// Potencia da GPU em watts.
    pub potencia_gpu_w: Option<f64>,
    /// Clock da GPU em MHz.
    pub clock_gpu_mhz: Option<f64>,
    /// Clock de memoria da GPU em MHz.
    pub clock_memoria_gpu_mhz: Option<f64>,
    /// Uso total da CPU do sistema em percentual, quando medido na leitura.
    pub cpu_percentual_sistema: Option<f64>,
    /// Instante da leitura em segundos desde a epoca Unix.
    pub ultima_atualizacao_unix: i64,
}

/// Informacoes estaticas do computador usadas na pagina Desempenho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InfoSistema {
    /// Nome do processador.
    pub nome_cpu: String,
    /// Nome da placa de video.
    pub nome_gpu: String,
    /// Nome da placa mae.
    pub placa_mae: String,
    /// Nucleos fisicos.
    pub nucleos_fisicos: u32,
    /// Processadores logicos.
    pub processadores_logicos: u32,
    /// Velocidade base em GHz.
    pub velocidade_base_ghz: f64,
    /// Velocidade atual em GHz.
    pub velocidade_atual_ghz: f64,
    /// Cache L1 em KB.
    pub cache_l1_kb: f64,
    /// Cache L2 em KB.
    pub cache_l2_kb: f64,
    /// Cache L3 em KB.
    pub cache_l3_kb: f64,
    /// Estado da virtualizacao.
    pub virtualizacao: String,
    /// Memoria fisica total em bytes.
    pub memoria_total_bytes: i64,
    /// Memoria disponivel em bytes.
    pub memoria_disponivel_bytes: i64,
    /// Memoria confirmada em bytes.
    pub memoria_confirmada_bytes: i64,
    /// Memoria em cache em bytes.
    pub memoria_em_cache_bytes: i64,
    /// Reserva paginavel em bytes.
    pub memoria_reservada_paginavel: i64,
    /// Reserva nao paginavel em bytes.
    pub memoria_reservada_nao_paginavel: i64,
    /// Velocidade da memoria em MT/s.
    pub memoria_velocidade_mts: f64,
    /// Slots de memoria usados.
    pub memoria_slots_usados: u32,
    /// Slots de memoria no total.
    pub memoria_slots_totais: u32,
    /// Formato dos modulos de memoria.
    pub memoria_formato: String,
    /// Memoria reservada ao hardware em bytes, quando calculada.
    pub memoria_reservada_hardware: Option<i64>,
    /// Versao do driver da GPU.
    pub gpu_driver_versao: String,
    /// Data do driver da GPU.
    pub gpu_driver_data: String,
    /// Versao do DirectX relatada para a GPU.
    pub gpu_directx: String,
    /// Local fisico de memoria relatado para a GPU.
    pub gpu_local_fisico: String,
    /// Memoria de GPU reservada ao hardware em bytes.
    pub gpu_memoria_reservada_hardware: i64,
    /// Memoria dedicada total da GPU em bytes.
    pub gpu_memoria_dedicada_total: i64,
    /// Memoria compartilhada total da GPU em bytes.
    pub gpu_memoria_compartilhada_total: i64,
    /// Versao do Windows.
    pub windows_versao: String,
    /// Inicio do sistema em segundos desde a epoca Unix.
    pub inicio_sistema_unix: i64,
}

/// Reserva paginavel em bytes: o `KernelPaged` do Windows ja e essa reserva.
pub fn reserva_paginavel_bytes(kernel_paginavel_bytes: i64) -> i64 {
    kernel_paginavel_bytes.max(0)
}

/// Reserva de hardware: instalada em KB menos a utilizavel em bytes, com piso zero.
pub fn reserva_hardware_bytes(instalada_kb: i64, utilizavel_bytes: i64) -> i64 {
    let instalada = instalada_kb.max(0).saturating_mul(1024);
    instalada.saturating_sub(utilizavel_bytes.max(0)).max(0)
}

/// Reserva de hardware quando as duas leituras existem e sao positivas.
pub fn reserva_hardware_disponivel(
    instalada_kb: Option<i64>,
    utilizavel_bytes: Option<i64>,
) -> Option<i64> {
    let instalada = instalada_kb.filter(|kb| *kb > 0)?;
    let utilizavel = utilizavel_bytes.filter(|bytes| *bytes > 0)?;
    Some(reserva_hardware_bytes(instalada, utilizavel))
}

#[cfg(test)]
mod test {
    use super::*;

    // Padrao da leitura de sensor mantem unidade em graus e fonte conhecida.
    #[test]
    fn padrao_de_leitura_sensor() {
        let leitura = LeituraSensor::default();
        assert_eq!(leitura.unidade, "°C");
        assert_eq!(leitura.fonte, "LibreHardwareMonitor");
        assert!(leitura.disponivel);
    }

    // Leitura completa comeca sem sensores e sem temperatura conhecida.
    #[test]
    fn padrao_de_sensores_leitura() {
        let leitura = SensoresLeitura::default();
        assert!(leitura.processador.is_empty());
        assert!(!leitura.cpu_tem_temperatura);
        assert!(!leitura.gpu_tem_temperatura);
        assert!(leitura.mensagem.is_empty());
    }

    // A reserva de hardware so existe quando instalada e utilizavel respondem.
    #[test]
    fn reserva_de_hardware_indisponivel_vira_none() {
        assert_eq!(reserva_hardware_disponivel(None, Some(1_000)), None);
        assert_eq!(reserva_hardware_disponivel(Some(1_000), None), None);
        assert_eq!(reserva_hardware_disponivel(Some(0), Some(1_000)), None);
        assert_eq!(reserva_hardware_disponivel(Some(1_000), Some(0)), None);
        assert_eq!(
            reserva_hardware_disponivel(Some(1_000), Some(512)),
            Some(1_024_000 - 512)
        );
    }

    // Reserva de hardware desconta a memoria utilizavel com piso zero.
    #[test]
    fn reserva_de_hardware_desconta_utilizavel_com_piso_zero() {
        assert_eq!(
            reserva_hardware_bytes(16_384_000, 16_000_000_000),
            777_216_000
        );
        assert_eq!(reserva_hardware_bytes(16_384_000, 16_777_216_000), 0);
        assert_eq!(reserva_hardware_bytes(16_384_000, 17_000_000_000), 0);
        assert_eq!(reserva_hardware_bytes(-5, 100), 0);
    }

    // KernelPaged ja e a reserva paginavel, sem subtrair a parte nao paginavel.
    #[test]
    fn reserva_paginavel_nao_subtrai_nao_paginavel() {
        assert_eq!(reserva_paginavel_bytes(4096), 4096);
        assert_eq!(reserva_paginavel_bytes(-1), 0);
    }

    // Informacoes do sistema comecam sem reserva de hardware conhecida.
    #[test]
    fn info_sistema_padrao_sem_reserva_de_hardware() {
        let info = InfoSistema::default();
        assert_eq!(info.memoria_reservada_hardware, None);
    }
}
