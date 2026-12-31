//! Modelos da pagina Desempenho e classificacao de tipo de disco.

use crate::sensores::SensoresLeitura;

/// Leitura de um disco fisico na pagina Desempenho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscoLeitura {
    /// Chave estavel do cartao, como `disco:0 C:`.
    pub chave: String,
    /// Modelo do disco.
    pub modelo: String,
    /// Letras de unidade, como `C:`.
    pub letra: String,
    /// Tipo classificado, como SSD (NVMe), SSD, HDD ou Desconhecido.
    pub tipo: String,
    /// Interface ou barramento de origem.
    pub interface: String,
    /// Capacidade total em bytes.
    pub capacidade_bytes: i64,
    /// Verdadeiro quando e o disco do sistema.
    pub disco_do_sistema: bool,
    /// Verdadeiro quando hospeda o arquivo de paginacao.
    pub arquivo_de_pagina: bool,
    /// Percentual de atividade, de 0 a 100.
    pub atividade_percentual: f64,
    /// Leitura em bytes por segundo.
    pub leitura_bytes_por_segundo: f64,
    /// Escrita em bytes por segundo.
    pub escrita_bytes_por_segundo: f64,
    /// Tempo medio de resposta em milissegundos.
    pub tempo_resposta_ms: f64,
    /// Temperatura do disco em graus Celsius, quando lida.
    pub temperatura_c: f64,
    /// Verdadeiro quando a temperatura esta disponivel.
    pub tem_temperatura: bool,
}

/// Leitura de um adaptador de rede na pagina Desempenho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AdaptadorRedeLeitura {
    /// Identificador da instancia do contador.
    pub nome: String,
    /// Descricao do adaptador.
    pub descricao: String,
    /// Envio em bytes por segundo.
    pub envio_bytes_por_segundo: f64,
    /// Recebimento em bytes por segundo.
    pub recebimento_bytes_por_segundo: f64,
}

/// Leitura completa da pagina Desempenho em um instante.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DesempenhoLeitura {
    /// Numero de processos.
    pub processos: i64,
    /// Numero de threads.
    pub threads: i64,
    /// Numero de identificadores abertos.
    pub identificadores: i64,
    /// Uso total de processador em percentual.
    pub cpu_percentual: f64,
    /// Velocidade atual do processador em GHz.
    pub cpu_velocidade_ghz: f64,
    /// Percentual de memoria fisica em uso.
    pub memoria_percentual: f64,
    /// Memoria em uso em bytes.
    pub memoria_em_uso_bytes: i64,
    /// Memoria total em bytes.
    pub memoria_total_bytes: i64,
    /// Memoria disponivel em bytes.
    pub memoria_disponivel_bytes: i64,
    /// Memoria confirmada em bytes, quando `GetPerformanceInfo` respondeu.
    pub memoria_confirmada_bytes: Option<i64>,
    /// Memoria em cache em bytes.
    pub memoria_em_cache_bytes: i64,
    /// Reserva paginavel em bytes.
    pub memoria_reservada_paginavel: i64,
    /// Reserva nao paginavel em bytes.
    pub memoria_reservada_nao_paginavel: i64,
    /// Memoria compactada em bytes, quando houver leitura confiavel.
    pub memoria_compactada_bytes: Option<i64>,
    /// Uso total de GPU em percentual.
    pub gpu_percentual: f64,
    /// Motor 3D da GPU em percentual.
    pub gpu_motor_3d: f64,
    /// Motor de copia da GPU em percentual.
    pub gpu_motor_copy: f64,
    /// Motor de codificacao da GPU em percentual.
    pub gpu_motor_encode: f64,
    /// Motor de decodificacao da GPU em percentual.
    pub gpu_motor_decode: f64,
    /// Memoria dedicada da GPU em bytes.
    pub gpu_dedicada_bytes: i64,
    /// Memoria compartilhada da GPU em bytes.
    pub gpu_compartilhada_bytes: i64,
    /// Nome da GPU.
    pub gpu_nome: String,
    /// Memoria dedicada total da GPU em bytes.
    pub gpu_dedicada_total_bytes: i64,
    /// Temperatura da GPU em graus Celsius.
    pub gpu_temperatura: f64,
    /// Verdadeiro quando a temperatura da GPU esta disponivel.
    pub gpu_tem_temperatura: bool,
    /// Potencia da GPU em watts, quando lida pelo nvidia-smi.
    pub gpu_potencia_w: Option<f64>,
    /// Temperatura da CPU em graus Celsius.
    pub cpu_temperatura: f64,
    /// Verdadeiro quando a temperatura da CPU esta disponivel.
    pub cpu_tem_temperatura: bool,
    /// Discos fisicos lidos.
    pub discos: Vec<DiscoLeitura>,
    /// Adaptadores de rede lidos.
    pub redes: Vec<AdaptadorRedeLeitura>,
    /// Total de rede em bytes por segundo.
    pub rede_total_bytes_por_segundo: f64,
    /// Percentual total de disco, de 0 a 100.
    pub disco_total_percentual: f64,
}

/// Diz se uma temperatura pode ser exibida.
fn temperatura_valida(valor: f64) -> bool {
    valor.is_finite() && valor > 0.0
}

/// Temperatura da CPU para exibir, com o sensor tendo prioridade.
pub fn temperatura_cpu_exibida(
    sensores: Option<&SensoresLeitura>,
    desempenho: Option<&DesempenhoLeitura>,
) -> Option<f64> {
    let do_sensor = sensores
        .filter(|leitura| leitura.cpu_tem_temperatura)
        .map(|leitura| leitura.temperatura_cpu)
        .filter(|valor| temperatura_valida(*valor));
    do_sensor.or_else(|| {
        desempenho
            .filter(|leitura| leitura.cpu_tem_temperatura)
            .map(|leitura| leitura.cpu_temperatura)
            .filter(|valor| temperatura_valida(*valor))
    })
}

/// Temperatura da GPU para exibir, com o sensor tendo prioridade.
pub fn temperatura_gpu_exibida(
    sensores: Option<&SensoresLeitura>,
    desempenho: Option<&DesempenhoLeitura>,
) -> Option<f64> {
    let do_sensor = sensores
        .filter(|leitura| leitura.gpu_tem_temperatura)
        .map(|leitura| leitura.temperatura_gpu)
        .filter(|valor| temperatura_valida(*valor));
    do_sensor.or_else(|| {
        desempenho
            .filter(|leitura| leitura.gpu_tem_temperatura)
            .map(|leitura| leitura.gpu_temperatura)
            .filter(|valor| temperatura_valida(*valor))
    })
}

/// Nivel de cor da temperatura: 0 normal, 1 media, 2 alta.
pub fn nivel_temperatura(celsius: f64) -> i32 {
    if celsius >= 85.0 {
        2
    } else if celsius >= 70.0 {
        1
    } else {
        0
    }
}

/// Maior temperatura valida entre os discos lidos.
pub fn maior_temperatura_dos_discos(discos: &[DiscoLeitura]) -> Option<f64> {
    discos
        .iter()
        .filter(|disco| disco.tem_temperatura && temperatura_valida(disco.temperatura_c))
        .map(|disco| disco.temperatura_c)
        .fold(None, |maior: Option<f64>, valor| {
            Some(maior.map_or(valor, |atual| atual.max(valor)))
        })
}

/// Tipo do disco a partir da midia, do barramento e do modelo.
pub fn tipo_disco_de(media_type: &str, bus_type: &str, modelo: &str) -> String {
    let media = media_type.trim();
    let bus = bus_type.trim();
    let modelo = modelo.trim();
    if bus.to_lowercase().contains("nvme") || modelo.to_lowercase().contains("nvme") {
        return "SSD (NVMe)".to_string();
    }
    if media.to_lowercase().contains("ssd") || media.to_lowercase().contains("scm") {
        return "SSD".to_string();
    }
    if media.to_lowercase().contains("hdd") {
        return "HDD".to_string();
    }
    "Desconhecido".to_string()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sensores::SensoresLeitura;

    // Classificacao de disco segue as regras do C#.
    #[test]
    fn tipo_disco() {
        assert_eq!(tipo_disco_de("SSD", "NVMe", "qualquer"), "SSD (NVMe)");
        assert_eq!(tipo_disco_de("HDD", "SATA", "x"), "HDD");
        assert_eq!(tipo_disco_de("SSD", "SATA", "x"), "SSD");
        assert_eq!(tipo_disco_de("", "", "x"), "Desconhecido");
        assert_eq!(tipo_disco_de("", "SCSI", "Samsung 980 NVMe"), "SSD (NVMe)");
    }

    // Leitura padrao comeca zerada e sem listas.
    #[test]
    fn leitura_padrao() {
        let leitura = super::DesempenhoLeitura::default();
        assert!(leitura.discos.is_empty());
        assert!(leitura.redes.is_empty());
        assert!(!leitura.gpu_tem_temperatura);
        assert_eq!(leitura.memoria_confirmada_bytes, None);
        assert_eq!(leitura.memoria_compactada_bytes, None);
        assert_eq!(leitura.gpu_potencia_w, None);
    }

    // Temperatura da CPU usa o sensor e cai na leitura de desempenho.
    #[test]
    fn temperatura_cpu_usa_sensor_e_depois_reserva() {
        let mut sensores = SensoresLeitura::default();
        let mut desempenho = DesempenhoLeitura::default();
        assert_eq!(temperatura_cpu_exibida(None, None), None);
        assert_eq!(temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)), None);
        sensores.cpu_tem_temperatura = true;
        sensores.temperatura_cpu = 56.0;
        desempenho.cpu_tem_temperatura = true;
        desempenho.cpu_temperatura = 50.0;
        assert_eq!(
            temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
            Some(56.0)
        );
        sensores.cpu_tem_temperatura = false;
        assert_eq!(
            temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
            Some(50.0)
        );
        desempenho.cpu_tem_temperatura = false;
        assert_eq!(temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)), None);
    }

    // Temperatura da GPU usa o sensor e cai na leitura de desempenho.
    #[test]
    fn temperatura_gpu_usa_sensor_e_depois_reserva() {
        let mut sensores = SensoresLeitura::default();
        let mut desempenho = DesempenhoLeitura::default();
        sensores.gpu_tem_temperatura = true;
        sensores.temperatura_gpu = 42.0;
        desempenho.gpu_tem_temperatura = true;
        desempenho.gpu_temperatura = 45.0;
        assert_eq!(
            temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)),
            Some(42.0)
        );
        sensores.gpu_tem_temperatura = false;
        assert_eq!(
            temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)),
            Some(45.0)
        );
        desempenho.gpu_tem_temperatura = false;
        assert_eq!(temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)), None);
    }

    // Valor zero, negativo ou nao finito e tratado como leitura ausente.
    #[test]
    fn temperatura_ignora_valor_invalido() {
        let mut sensores = SensoresLeitura::default();
        let mut desempenho = DesempenhoLeitura::default();
        sensores.cpu_tem_temperatura = true;
        sensores.temperatura_cpu = f64::NAN;
        desempenho.cpu_tem_temperatura = true;
        desempenho.cpu_temperatura = 0.0;
        assert_eq!(
            temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
            None
        );
        desempenho.cpu_temperatura = -5.0;
        assert_eq!(
            temperatura_cpu_exibida(Some(&sensores), Some(&desempenho)),
            None
        );
        sensores.gpu_tem_temperatura = true;
        sensores.temperatura_gpu = 42.0;
        assert_eq!(
            temperatura_gpu_exibida(Some(&sensores), Some(&desempenho)),
            Some(42.0)
        );
    }

    // Niveis de cor seguem os limiares da versao C#.
    #[test]
    fn nivel_temperatura_por_faixa() {
        assert_eq!(nivel_temperatura(69.9), 0);
        assert_eq!(nivel_temperatura(70.0), 1);
        assert_eq!(nivel_temperatura(84.9), 1);
        assert_eq!(nivel_temperatura(85.0), 2);
    }

    // Maior temperatura de disco ignora discos sem leitura valida.
    #[test]
    fn maior_temperatura_dos_discos_considera_so_validos() {
        let discos = vec![
            DiscoLeitura {
                temperatura_c: 36.0,
                tem_temperatura: true,
                ..Default::default()
            },
            DiscoLeitura {
                temperatura_c: 99.0,
                tem_temperatura: false,
                ..Default::default()
            },
            DiscoLeitura {
                temperatura_c: 41.0,
                tem_temperatura: true,
                ..Default::default()
            },
        ];
        assert_eq!(maior_temperatura_dos_discos(&discos), Some(41.0));
        assert_eq!(maior_temperatura_dos_discos(&[]), None);
        let invalido = vec![DiscoLeitura {
            temperatura_c: f64::NAN,
            tem_temperatura: true,
            ..Default::default()
        }];
        assert_eq!(maior_temperatura_dos_discos(&invalido), None);
    }
}
