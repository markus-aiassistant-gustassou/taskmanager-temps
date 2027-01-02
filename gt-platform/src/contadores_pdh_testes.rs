use super::ContadoresPdh;

// Nome de instancia de GPU com PID e sem PID segue o C#.
#[test]
fn tenta_pid_da_instancia() {
    assert_eq!(
        ContadoresPdh::tentar_pid("pid_1234_luid_0_0x1_engtype_3D"),
        Some(1234)
    );
    assert_eq!(ContadoresPdh::tentar_pid("1234"), None);
    assert_eq!(ContadoresPdh::tentar_pid("pid__x"), None);
    assert_eq!(ContadoresPdh::tentar_pid(""), None);
}

/// Leitura em bloco com itens nao pede o caminho reserva.
#[test]
fn bloco_com_itens_nao_pede_reserva() {
    assert!(!super::bloco_vazio_pede_reserva(3));
}

/// Leitura em bloco vazia pede o caminho reserva por instancia.
#[test]
fn bloco_vazio_pede_reserva() {
    assert!(super::bloco_vazio_pede_reserva(0));
}

// A consulta em bloco abre, coleta e le contadores reais sem entrar em panico.
#[test]
    fn consulta_em_bloco_abre_e_coleta() {
        let mut pdh = ContadoresPdh::new();
        assert!(pdh.disponivel);
        pdh.registrar("Processor", "% Processor Time");
        pdh.registrar("GPU Engine", "Utilization Percentage");
    let _ = pdh.coletar();
    let _ = pdh.instancias("Processor");
    let _ = pdh.ler("Processor", "% Processor Time", "_Total");
        let _ = pdh.ler("GPU Engine", "Utilization Percentage", "inexistente");
    }

    // Contador sem instancias, como a memoria livre, responde com valor valido.
    #[test]
    fn contador_sem_instancia_le_memoria() {
        let mut pdh = ContadoresPdh::new();
        assert!(pdh.disponivel, "consulta PDH abriu");
        pdh.registrar_sem_instancia("Memory", "Free & Zero Page List Bytes");
        assert!(pdh.coletar());
        let _ = pdh.coletar();
        let livre = pdh.ler_sem_instancia("Memory", "Free & Zero Page List Bytes");
        assert!(
            livre.is_some_and(|valor| valor.is_finite() && valor >= 0.0),
            "memoria livre sem leitura valida: {livre:?}"
        );
        assert_eq!(pdh.ler_sem_instancia("Memory", "Contador Inexistente"), None);
    }

// Fechar com contador na reserva remove o contador antes de fechar a consulta.
#[test]
fn fechar_remove_contador_da_reserva_sem_erro() {
    let mut pdh = ContadoresPdh::new();
    assert!(pdh.disponivel, "consulta PDH abriu");
    let caminho = super::para_wide("\\Processor(_Total)\\% Processor Time");
    let mut handle: super::Handle = std::ptr::null_mut();
    // SAFETY: a consulta esta aberta e o caminho termina em zero.
    let retorno = unsafe {
        super::PdhAddEnglishCounterW(pdh.consulta, caminho.as_ptr(), 0, &mut handle)
    };
    assert_eq!(retorno, 0, "contador Processor registrado");
    assert!(!handle.is_null(), "handle do contador valido");
    pdh.reserva
        .insert("Processor|% Processor Time|_Total".to_string(), handle);
    assert_eq!(pdh.fechar(), 0, "fechar sem erro do PDH");
    assert!(pdh.consulta.is_null());
    assert!(pdh.reserva.is_empty());
    assert!(!pdh.disponivel);
}
