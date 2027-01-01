//! Testes da página Temperaturas.

use super::*;
use gt_core::idioma::Idioma;

// Monta um sensor com os campos que cada teste varia.
fn sensor(nome: &str, valor: f64, unidade: &str) -> LeituraSensor {
    let mut leitura = LeituraSensor::default();
    leitura.nome = nome.to_string();
    leitura.valor = valor;
    leitura.unidade = unidade.to_string();
    leitura
}

// Nivel segue a faixa de temperatura; RPM e neutro; sem leitura e -1.
#[test]
fn nivel_sensor_por_faixa_unidade_e_leitura() {
    assert_eq!(nivel_sensor(&sensor("Núcleo", 65.0, "°C")), 0);
    assert_eq!(nivel_sensor(&sensor("Núcleo", 75.0, "°C")), 1);
    assert_eq!(nivel_sensor(&sensor("Núcleo", 90.0, "°C")), 2);
    assert_eq!(nivel_sensor(&sensor("Ventoinha", 1200.0, "RPM")), 3);
    let mut sem_leitura = sensor("Núcleo", 56.0, "°C");
    sem_leitura.disponivel = false;
    assert_eq!(nivel_sensor(&sem_leitura), -1);
    assert_eq!(nivel_sensor(&sensor("Núcleo", f64::NAN, "°C")), -1);
}

// Sensor sem leitura vira travessao, nunca um zero falso.
#[test]
fn valor_sensor_sem_leitura_vira_travessao() {
    let mut sem_leitura = sensor("Núcleo", 56.0, "°C");
    sem_leitura.disponivel = false;
    assert_eq!(valor_sensor(&sem_leitura, Idioma::Portugues), "—");
    assert_eq!(
        valor_sensor(&sensor("Núcleo", f64::NAN, "°C"), Idioma::Portugues),
        "—"
    );
    assert_eq!(
        valor_sensor(&sensor("Núcleo", 56.0, "°C"), Idioma::Portugues),
        "56 °C"
    );
}

// Minimo ou maximo sozinho aparece; os dois juntos seguem o texto atual.
#[test]
fn minmax_sensor_parcial_mostra_so_o_lado_que_existe() {
    let mut so_minimo = sensor("Núcleo", 56.0, "°C");
    so_minimo.minimo = Some(40.0);
    assert_eq!(minmax_sensor(&so_minimo, Idioma::Portugues), "mín. 40,0");
    let mut so_maximo = sensor("Núcleo", 56.0, "°C");
    so_maximo.maximo = Some(88.0);
    assert_eq!(minmax_sensor(&so_maximo, Idioma::Portugues), "máx. 88,0");
    let mut os_dois = sensor("Núcleo", 56.0, "°C");
    os_dois.minimo = Some(40.0);
    os_dois.maximo = Some(88.0);
    assert_eq!(minmax_sensor(&os_dois, Idioma::Portugues), "mín. 40,0 · máx. 88,0");
    assert_eq!(
        minmax_sensor(&sensor("Núcleo", 56.0, "°C"), Idioma::Portugues),
        ""
    );
}

// Mais quente e o maior em °C com leitura, ignorando sensor sem leitura.
#[test]
fn mais_quente_escolhe_o_maior_e_ignora_sem_leitura() {
    let mut leitura = SensoresLeitura::default();
    let mut gpu = sensor("GPU", 99.0, "°C");
    gpu.grupo = GrupoSensor::PlacaDeVideo;
    gpu.disponivel = false;
    let mut pacote = sensor("Pacote", 82.0, "°C");
    pacote.grupo = GrupoSensor::Processador;
    let mut ssd = sensor("SSD", 45.0, "°C");
    ssd.grupo = GrupoSensor::Armazenamento;
    leitura.processador.push(pacote);
    leitura.placa_de_video.push(gpu);
    leitura.armazenamento.push(ssd);
    assert_eq!(
        mais_quente(&leitura),
        Some((GrupoSensor::Processador, "Pacote".to_string(), 82.0))
    );
    assert_eq!(mais_quente(&SensoresLeitura::default()), None);
}

// Celsius e RPM arredondam com meio para par, como a dica da bandeja.
#[test]
fn valor_sensor_arredonda_meio_par() {
    assert_eq!(valor_sensor(&sensor("Núcleo", 60.5, "°C"), Idioma::Portugues), "60 °C");
    assert_eq!(valor_sensor(&sensor("Núcleo", 61.5, "°C"), Idioma::Portugues), "62 °C");
    assert_eq!(valor_sensor(&sensor("Núcleo", 62.5, "°C"), Idioma::Portugues), "62 °C");
    assert_eq!(valor_sensor(&sensor("Núcleo", -0.5, "°C"), Idioma::Portugues), "0 °C");
    assert_eq!(valor_sensor(&sensor("Núcleo", -2.5, "°C"), Idioma::Portugues), "-2 °C");
    assert_eq!(
        valor_sensor(&sensor("Ventoinha", 1500.5, "RPM"), Idioma::Portugues),
        "1500 RPM"
    );
    assert_eq!(
        valor_sensor(&sensor("Ventoinha", 1501.5, "RPM"), Idioma::Portugues),
        "1502 RPM"
    );
}

// CPU incompativel mostra o aviso proprio, esconde o botao e nunca pede reinstalar.
#[test]
fn cpu_nao_suportada_mostra_aviso_e_esconde_instalar() {
    let mut leitura = SensoresLeitura::default();
    leitura.pawnio_instalado = true;
    leitura.versao_pawnio = "2.2.0.0".to_string();
    leitura.cpu_nao_suportada = true;
    let aviso = aviso_temperatura(Idioma::Portugues, &leitura);
    assert_eq!(
        aviso.aviso,
        idioma::texto(Idioma::Portugues, telas::TEMP_AVISO_CPU_NAO_SUPORTADA)
    );
    assert!(!aviso.mostrar_instalar);
    assert!(!aviso.reinstalar);
    let ingles = aviso_temperatura(Idioma::Ingles, &leitura);
    assert_eq!(
        ingles.aviso,
        idioma::texto(Idioma::Ingles, telas::TEMP_AVISO_CPU_NAO_SUPORTADA)
    );
}

// PawnIO ausente, desatualizado ou com dispositivo fechado mantem aviso e botao.
#[test]
fn avisos_de_pawnio_continuam_iguais() {
    let mut leitura = SensoresLeitura::default();
    let aviso = aviso_temperatura(Idioma::Portugues, &leitura);
    assert_eq!(
        aviso.aviso,
        idioma::texto(Idioma::Portugues, telas::TEMP_AVISO_SEM_PAWNIO)
    );
    assert!(aviso.mostrar_instalar);
    assert!(!aviso.reinstalar);

    leitura.pawnio_instalado = true;
    leitura.versao_pawnio = "1.9.0.0".to_string();
    let aviso = aviso_temperatura(Idioma::Portugues, &leitura);
    assert_eq!(
        aviso.aviso,
        idioma::texto(Idioma::Portugues, telas::TEMP_AVISO_DESATUALIZADO)
    );
    assert!(aviso.mostrar_instalar);

    leitura.versao_pawnio = "2.2.0.0".to_string();
    leitura.pawnio_precisa_reparo = true;
    let aviso = aviso_temperatura(Idioma::Portugues, &leitura);
    assert_eq!(
        aviso.aviso,
        idioma::texto(Idioma::Portugues, telas::TEMP_AVISO_REPARAR)
    );
    assert!(aviso.mostrar_instalar);
    assert!(aviso.reinstalar);
}
