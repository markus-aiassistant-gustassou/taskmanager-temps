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
    /// Cache L1 formatado.
    pub cache_l1: String,
    /// Cache L2 formatado.
    pub cache_l2: String,
    /// Cache L3 formatado.
    pub cache_l3: String,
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
    /// Memoria reservada ao hardware em bytes.
    pub memoria_reservada_hardware: i64,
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
}
