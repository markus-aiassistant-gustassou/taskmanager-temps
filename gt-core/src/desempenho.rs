//! Modelos da pagina Desempenho e classificacao de tipo de disco.

use crate::sensores::SensoresLeitura;

/// Leitura de um disco fisico na pagina Desempenho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscoLeitura {
    /// Chave estavel do cartao, como `disco:0`, independente das letras de unidade.
    pub chave: String,
    /// Numero do disco fisico, como o 0 de `Disco 0 (C:)`.
    pub indice: u32,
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

/// Leitura de um motor da GPU na pagina Desempenho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotorGpuLeitura {
    /// Chave estavel do motor, como `3d`, `copy`, `encode`, `decode` ou o tipo bruto.
    pub chave: String,
    /// Nome do tipo como o Windows informou, usado quando nao ha traducao propria.
    pub nome: String,
    /// Uso do motor em percentual, de 0 a 100.
    pub percentual: f64,
}

/// Partes da memoria fisica que formam a barra de composicao.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposicaoMemoria {
    /// Memoria em uso ativa.
    pub em_uso_bytes: i64,
    /// Paginas modificadas, ainda nao gravadas.
    pub modificada_bytes: i64,
    /// Memoria em espera, disponivel para reuso.
    pub em_espera_bytes: i64,
    /// Memoria livre e zerada.
    pub livre_bytes: i64,
}

/// Monta a composicao da memoria a partir das leituras do Windows.
///
/// `disponivel` inclui memoria em espera e livre. A soma das quatro partes
/// fecha com `total`; qualquer leitura fora do intervalo devolve `None`.
pub fn composicao_memoria(
    total_bytes: i64,
    disponivel_bytes: i64,
    modificada_bytes: i64,
    livre_bytes: i64,
) -> Option<ComposicaoMemoria> {
    if total_bytes <= 0
        || disponivel_bytes < 0
        || modificada_bytes < 0
        || livre_bytes < 0
        || disponivel_bytes > total_bytes
        || livre_bytes > disponivel_bytes
        || modificada_bytes > total_bytes - disponivel_bytes
    {
        return None;
    }
    Some(ComposicaoMemoria {
        em_uso_bytes: total_bytes - disponivel_bytes - modificada_bytes,
        modificada_bytes,
        em_espera_bytes: disponivel_bytes - livre_bytes,
        livre_bytes,
    })
}

/// Composicao da memoria da leitura, quando os contadores auxiliares responderam.
pub fn composicao_da_leitura(leitura: &DesempenhoLeitura) -> Option<ComposicaoMemoria> {
    let modificada = leitura.memoria_modificada_bytes?;
    let livre = leitura.memoria_livre_bytes?;
    composicao_memoria(
        leitura.memoria_total_bytes,
        leitura.memoria_disponivel_bytes,
        modificada,
        livre,
    )
}

/// Memoria em uso exibida: a parte ativa quando ha composicao, senao a leitura direta.
pub fn memoria_usada_bytes(leitura: &DesempenhoLeitura) -> i64 {
    composicao_da_leitura(leitura)
        .map(|composicao| composicao.em_uso_bytes)
        .unwrap_or(leitura.memoria_em_uso_bytes)
}

/// Percentual de memoria em uso exibido no cartao e no grafico.
pub fn percentual_memoria(leitura: &DesempenhoLeitura) -> f64 {
    if leitura.memoria_total_bytes > 0 {
        memoria_usada_bytes(leitura) as f64 * 100.0 / leitura.memoria_total_bytes as f64
    } else {
        0.0
    }
}

/// Memoria em cache exibida: modificada mais em espera quando ha composicao.
pub fn memoria_em_cache_efetiva(leitura: &DesempenhoLeitura) -> i64 {
    composicao_da_leitura(leitura)
        .map(|composicao| composicao.modificada_bytes + composicao.em_espera_bytes)
        .unwrap_or(leitura.memoria_em_cache_bytes)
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
    /// Uso de cada processador logico em percentual, na ordem dos numeros.
    pub cpu_por_logico: Vec<f64>,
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
    /// Paginas modificadas em bytes, quando o contador do Windows responder.
    pub memoria_modificada_bytes: Option<i64>,
    /// Memoria livre e zerada em bytes, quando o contador do Windows responder.
    pub memoria_livre_bytes: Option<i64>,
    /// Uso total de GPU em percentual.
    pub gpu_percentual: f64,
    /// Uso de cada motor da GPU, sem somar motores diferentes.
    pub gpu_motores: Vec<MotorGpuLeitura>,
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
#[path = "desempenho_testes.rs"]
mod test;
