    use super::*;

    const JSON_RELEASE: &str = r#"{
      "tag_name": "v0.9.0",
      "html_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/tag/v0.9.0",
      "body": "Notas da versao de teste.",
      "assets": [
        {
          "name": "taskmanager-temps.exe",
          "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v0.9.0/taskmanager-temps.exe",
          "size": 999,
          "digest": "sha256:0000"
        },
        {
          "name": "taskmanager-temps-setup.exe",
          "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v0.9.0/taskmanager-temps-setup.exe",
          "size": 12345,
          "digest": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        }
      ]
    }"#;

    // Normalizacao aceita espacos e o prefixo v, e rejeita texto invalido.
    #[test]
    fn normalizar_e_comparar_versoes() {
        assert_eq!(normalizar_versao(" v1.2.3 ").as_deref(), Some("1.2.3"));
        assert_eq!(normalizar_versao("lixo"), None);
        assert!(tem_atualizacao("0.7.0", "v0.8.0"));
        assert!(!tem_atualizacao("0.7.0", "0.7.0"));
        assert!(!tem_atualizacao("0.8.0", "0.7.0"));
        assert!(!tem_atualizacao("0.7.0", "lixo"));
    }

    // A release de teste resolve a versao e o asset do instalador.
    #[test]
    fn interpretar_release_encontra_setup() {
        let info = interpretar_release(JSON_RELEASE).expect("release valida");
        assert_eq!(info.versao, "0.9.0");
        let instalador = info.instalador.expect("instalador presente");
        assert_eq!(instalador.nome, "taskmanager-temps-setup.exe");
        assert_eq!(instalador.tamanho_bytes, 12345);
        assert_eq!(
            instalador.sha256,
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        );
    }

    // Sem o asset do instalador, a release continua valida sem instalador.
    #[test]
    fn interpretar_release_sem_setup() {
        let json = JSON_RELEASE.replace("taskmanager-temps-setup.exe", "outro.exe");
        let info = interpretar_release(&json).expect("release valida");
        assert!(info.instalador.is_none());
    }

    const JSON_RELEASES: &str = r#"[
      {"tag_name": "v0.9.5", "draft": false, "prerelease": false, "body": "Mais nova"},
      {"tag_name": "v0.11.0-rc.1", "draft": false, "prerelease": true, "body": "Pre-release"},
      {"tag_name": "v0.10.0", "draft": false, "prerelease": false, "body": "Versao dez"},
      {"tag_name": "v0.9.4", "draft": true, "prerelease": false, "body": "Rascunho"},
      {"tag_name": "invalida", "draft": false, "prerelease": false, "body": "Ignorar"},
      {"tag_name": "v0.9.0", "draft": false, "prerelease": false, "body": ""}
    ]"#;

    // A lista ignora rascunhos, pre-releases e tags invalidas, e ordena pela versao.
    #[test]
    fn interpretar_releases_ordena_da_mais_nova() {
        let notas = interpretar_releases(JSON_RELEASES).expect("lista valida");
        let versoes: Vec<&str> = notas.iter().map(|nota| nota.versao.as_str()).collect();
        assert_eq!(versoes, vec!["0.10.0", "0.9.5", "0.9.0"]);
        assert_eq!(notas[0].notas, "Versao dez");
        assert!(interpretar_releases("nao e lista").is_none());
    }

    // As notas viram texto legivel, com marcadores e sem marcacao Markdown.
    #[test]
    fn formatar_notas_limpa_marcacao() {
        let texto = "Correção de exemplos.\r\n\r\n- Item com `código` e **destaque**.\n- [Link](https://exemplo.test) no fim.\n### Título\n\n\nFim.\n";
        assert_eq!(
            formatar_notas(texto),
            "Correção de exemplos.\n\n• Item com código e destaque.\n• Link no fim.\nTítulo\n\nFim."
        );
    }

    // A secao de hashes e verificacao nao entra nas notas mostradas no app.
    #[test]
    fn formatar_notas_corta_secao_sha256() {
        let texto = "Resumo da versão.\n\n- Mudança visível.\n\nSHA-256:\n\n- `app.exe`: `abc`\n\nVerificação: suíte completa.\n";
        assert_eq!(
            formatar_notas(texto),
            "Resumo da versão.\n\n• Mudança visível."
        );
        assert_eq!(
            formatar_notas("Menciona SHA-256, mas continua.\n"),
            "Menciona SHA-256, mas continua."
        );
    }

    // O formato usado nas releases publicadas tambem sai das notas.
    #[test]
    fn formatar_notas_corta_secao_tecnica_das_releases() {
        let texto = "Resumo da versão.\n\n- Mudança visível.\n\nVerificação: 254 testes sem falhas no Windows.\n\nArquivos e SHA-256:\n- `taskmanager-temps.exe`: `29d363149b4e1f6bb38acbf6f3b4cfa631a337994be8c11a87ec7f07d6c54d54`\n";
        let saida = formatar_notas(texto);
        assert_eq!(saida, "Resumo da versão.\n\n• Mudança visível.");
        assert!(!saida.contains("Verificação:"));
        assert!(!saida.contains("SHA-256"));
    }

    // Digest valido aceita prefixo e caixa; invalido ou com Unicode nao oferece instalador.
    #[test]
    fn digest_sha256_invalido_nao_oferece_instalador() {
        let antigo = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let hex = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF";
        let valido = JSON_RELEASE.replace(antigo, &format!("SHA256:{hex}"));
        let info = interpretar_release(&valido).expect("release valida");
        assert!(info.instalador.expect("instalador").sha256.eq_ignore_ascii_case(hex));
        for digest in ["sha256:abc123", "", "123456ç"] {
            let json = JSON_RELEASE.replace(antigo, digest);
            let info = interpretar_release(&json).expect("release valida");
            assert!(info.instalador.is_none(), "{digest}");
        }
    }

    // Imagem dentro de link e imagem simples viram apenas o texto alternativo.
    #[test]
    fn formatar_notas_imagem_aninhada() {
        let texto = "- [![Build](badge.svg)](https://ci)\n- ![Logo](logo.svg) e [texto](https://x)\n- [**negrito**](https://y)\n";
        assert_eq!(formatar_notas(texto), "• Build\n• Logo e texto\n• negrito");
    }
