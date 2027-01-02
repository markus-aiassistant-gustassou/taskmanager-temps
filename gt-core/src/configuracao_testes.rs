use crate::configuracao::*;
use std::collections::BTreeMap;
use std::path::Path;


// Conta arquivos temporarios com o prefixo informado na pasta.
fn contar_temporarios(pasta: &Path, prefixo: &str) -> usize {
    std::fs::read_dir(pasta)
        .map(|entradas| {
            entradas
                .flatten()
                .filter(|entrada| entrada.file_name().to_string_lossy().starts_with(prefixo))
                .count()
        })
        .unwrap_or(0)
}

// Padroes batem com a versao anterior e intervalo normal e 1000 ms.
#[test]
fn padroes_da_versao_anterior() {
    let cfg = Configuracao::default();
    assert_eq!(cfg.tema, "Sistema");
    assert_eq!(cfg.idioma, "Sistema");
    assert_eq!(cfg.pagina_inicial, "Processos");
    assert_eq!(cfg.intervalo_ms(), 1_000);
    assert_eq!(cfg.modo_lista, "Agrupado");
    assert!(!cfg.seguir_selecionado);
    assert!(cfg.abrir_sem_pedir_admin);
}

// Velocidade rapida da 500 ms e lenta da 2000 ms.
#[test]
fn velocidade_rapida_e_lenta() {
    let mut cfg = Configuracao {
        velocidade_atualizacao: "Rápida".to_string(),
        ..Default::default()
    };
    assert_eq!(cfg.intervalo_ms(), 500);
    cfg.velocidade_atualizacao = "Lenta".to_string();
    assert_eq!(cfg.intervalo_ms(), 2_000);
}

// Configuracao salva, trocada por renomeacao e relida sem sobras temporarias.
#[test]
fn ida_e_volta_em_temporario() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-teste-{}.json", std::process::id()));
    let cfg = Configuracao {
        tema: "Escuro".to_string(),
        idioma: "en".to_string(),
        ultimas_tarefas: vec!["notepad.exe".to_string()],
        ..Default::default()
    };
    cfg.salvar_em(&caminho).expect("salvar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar");
    assert_eq!(lida, cfg);
    let atualizada = Configuracao {
        tema: "Claro".to_string(),
        ..cfg.clone()
    };
    atualizada.salvar_em(&caminho).expect("salvar por cima");
    let relida = Configuracao::carregar_de(&caminho).expect("carregar por cima");
    let temporarios = contar_temporarios(&std::env::temp_dir(), ".gt-config-teste-");
    let _ = std::fs::remove_file(caminho);
    assert_eq!(relida.tema, "Claro");
    assert_eq!(relida.idioma, "en");
    assert_eq!(relida.ultimas_tarefas, vec!["notepad.exe"]);
    let texto = serde_json::to_string(&relida).expect("serializar");
    assert!(texto.contains("\"Tema\""));
    assert!(texto.contains("\"Idioma\""));
    assert!(texto.contains("\"UltimasTarefas\""));
    assert_eq!(temporarios, 0);
}

// Falha na troca preserva o arquivo anterior e remove o temporario.
#[cfg(windows)]
#[test]
fn falha_ao_trocar_preserva_arquivo_anterior() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-falha-{}.json", std::process::id()));
    let anterior = "{\"Tema\":\"Claro\"}";
    std::fs::write(&caminho, anterior).expect("gravar anterior");
    let mut permissoes = std::fs::metadata(&caminho)
        .expect("metadados")
        .permissions();
    permissoes.set_readonly(true);
    std::fs::set_permissions(&caminho, permissoes).expect("somente leitura");
    let cfg = Configuracao {
        tema: "Escuro".to_string(),
        ..Default::default()
    };
    let resultado = cfg.salvar_em(&caminho);
    let lido = std::fs::read_to_string(&caminho).expect("ler anterior");
    let temporarios = contar_temporarios(&std::env::temp_dir(), ".gt-config-falha-");
    let mut permissoes = std::fs::metadata(&caminho)
        .expect("metadados")
        .permissions();
    permissoes.set_readonly(false);
    let _ = std::fs::set_permissions(&caminho, permissoes);
    let _ = std::fs::remove_file(&caminho);
    assert!(resultado.is_err());
    assert_eq!(lido, anterior);
    assert_eq!(temporarios, 0);
}

// O arquivo gravado pela versao C# pode comecar com BOM e ainda assim carrega.
#[test]
fn aceita_bom_utf8() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-bom-{}.json", std::process::id()));
    let json = "{\"Tema\":\"Claro\",\"PaginaInicial\":\"Temperaturas\"}";
    std::fs::write(&caminho, format!("\u{feff}{json}")).expect("gravar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar com BOM");
    let _ = std::fs::remove_file(caminho);
    assert_eq!(lida.tema, "Claro");
    assert_eq!(lida.pagina_inicial, "Temperaturas");
    assert_eq!(lida.idioma, "Sistema");
}

// Configuracao antiga sem Idioma carrega usando o padrao Sistema.
#[test]
fn sem_idioma_usa_sistema() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-idioma-{}.json", std::process::id()));
    std::fs::write(&caminho, "{\"Tema\":\"Escuro\"}").expect("gravar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar");
    let _ = std::fs::remove_file(caminho);
    assert_eq!(lida.idioma, "Sistema");
    assert_eq!(lida.tema, "Escuro");
}

// Janela comeca sem retangulo salvo e com a barra lateral normal.
#[test]
fn padroes_da_janela_sem_retangulo() {
    let cfg = Configuracao::default();
    assert_eq!(cfg.janela_largura, 0);
    assert_eq!(cfg.janela_altura, 0);
    assert!(!cfg.barra_recolhida);
    assert_eq!(cfg.retangulo_janela(), None);
}

// Retangulo so e restauravel com tamanho maior ou igual ao minimo novo.
#[test]
fn retangulo_janela_exige_tamanho_minimo() {
    let retangulo = Configuracao {
        janela_largura: 760,
        janela_altura: 480,
        janela_x: 120,
        janela_y: 40,
        ..Default::default()
    };
    assert_eq!(retangulo.retangulo_janela(), Some((120, 40, 760, 480)));
    let estreita = Configuracao {
        janela_largura: 700,
        ..retangulo.clone()
    };
    assert_eq!(estreita.retangulo_janela(), None);
    let baixa = Configuracao {
        janela_altura: 400,
        ..retangulo
    };
    assert_eq!(baixa.retangulo_janela(), None);
}

// Retangulo salvo volta na releitura com os nomes gravados.
#[test]
fn retangulo_da_janela_ida_e_volta() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-janela-{}.json", std::process::id()));
    let cfg = Configuracao {
        janela_largura: 1280,
        janela_altura: 800,
        janela_x: 300,
        janela_y: 90,
        barra_recolhida: true,
        ..Default::default()
    };
    cfg.salvar_em(&caminho).expect("salvar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar");
    let _ = std::fs::remove_file(caminho);
    assert_eq!(lida.retangulo_janela(), Some((300, 90, 1280, 800)));
    assert!(lida.barra_recolhida);
    let texto = serde_json::to_string(&lida).expect("serializar");
    assert!(texto.contains("\"JanelaLargura\""));
    assert!(texto.contains("\"BarraRecolhida\""));
}

// O limite efetivo do alerta exige interruptor ligado e faixa valida.
#[test]
fn limite_alerta_efetivo() {
    let mut cfg = Configuracao {
        alerta_temperatura_ligado: true,
        limite_alerta_temperatura_c: 85,
        ..Default::default()
    };
    assert_eq!(cfg.limite_alerta_efetivo(), Some(85));
    cfg.alerta_temperatura_ligado = false;
    assert_eq!(cfg.limite_alerta_efetivo(), None);
    cfg.alerta_temperatura_ligado = true;
    cfg.limite_alerta_temperatura_c = 40;
    assert_eq!(cfg.limite_alerta_efetivo(), None);
    cfg.limite_alerta_temperatura_c = 120;
    assert_eq!(cfg.limite_alerta_efetivo(), None);
    assert!(!Configuracao::default().iniciar_com_windows);
}

// Configuracao sem a chave de larguras continua valendo, com o mapa vazio.
#[test]
fn configuracao_sem_larguras_usa_mapa_vazio() {
    let lida: Configuracao =
        serde_json::from_str("{\"Tema\":\"Claro\"}").expect("carregar sem larguras");
    assert_eq!(lida.tema, "Claro");
    assert!(lida.larguras_colunas.is_empty());
    assert!(Configuracao::default().larguras_colunas.is_empty());
}

// Configuracao antiga sem a opcao de abertura abre sem pedir administrador por padrao.
#[test]
fn configuracao_sem_abertura_sem_admin_usa_verdadeiro() {
    let lida: Configuracao =
        serde_json::from_str("{\"Tema\":\"Claro\"}").expect("carregar sem a chave");
    assert!(lida.abrir_sem_pedir_admin);
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-abertura-{}.json", std::process::id()));
    let cfg = Configuracao {
        abrir_sem_pedir_admin: false,
        ..Default::default()
    };
    cfg.salvar_em(&caminho).expect("salvar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar");
    let _ = std::fs::remove_file(&caminho);
    assert!(!lida.abrir_sem_pedir_admin);
    let texto = serde_json::to_string(&cfg).expect("serializar");
    assert!(texto.contains("\"AbrirSemPedirAdministrador\""));
}

// As larguras personalizadas das colunas sobrevivem a gravacao e leitura.
#[test]
fn larguras_de_colunas_ida_e_volta() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-colunas-{}.json", std::process::id()));
    let larguras = BTreeMap::from([
        ("processos.nome".to_string(), 420),
        ("processos.cpu".to_string(), 95),
    ]);
    let cfg = Configuracao {
        larguras_colunas: larguras.clone(),
        ..Default::default()
    };
    cfg.salvar_em(&caminho).expect("salvar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar");
    let _ = std::fs::remove_file(&caminho);
    assert_eq!(lida.larguras_colunas, larguras);
    let texto = serde_json::to_string(&lida).expect("serializar");
    assert!(texto.contains("\"LargurasDasColunas\""));
    assert!(texto.contains("\"processos.nome\""));
}

// A versao com banner fechado e guardada e arquivo antigo carrega vazio.
#[test]
fn atualizacao_dispensada_ida_e_volta() {
    let antiga: Configuracao =
        serde_json::from_str("{\"Tema\":\"Claro\"}").expect("carregar sem a chave");
    assert_eq!(antiga.atualizacao_dispensada, "");
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("gt-config-dispensada-{}.json", std::process::id()));
    let cfg = Configuracao {
        atualizacao_dispensada: "0.21.4".to_string(),
        ..Default::default()
    };
    cfg.salvar_em(&caminho).expect("salvar");
    let lida = Configuracao::carregar_de(&caminho).expect("carregar");
    let _ = std::fs::remove_file(&caminho);
    assert_eq!(lida.atualizacao_dispensada, "0.21.4");
    let texto = serde_json::to_string(&lida).expect("serializar");
    assert!(texto.contains("\"AtualizacaoDispensada\""));
}
