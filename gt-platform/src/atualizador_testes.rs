//! Testes do atualizador e do download.

use super::*;
use gt_core::atualizacao::{InfoAtualizacao, InstaladorDisponivel};
use gt_core::idioma::Idioma;
use sha2::{Digest, Sha256};
use std::ffi::c_void;
use std::io::Write;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use crate::registro::{para_wide, ChaveRegistro, RaizRegistro, RegSetValueExW, REG_SZ};

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegDeleteTreeW(chave: *mut c_void, subchave: *const u16) -> i32;
}

const DIGEST_RELEASE: &str =
    "sha256:0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF";

const JSON_RELEASE: &str = r#"{
  "tag_name": "v9.9.9",
  "html_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/tag/v9.9.9",
  "body": "Notas de teste.",
  "assets": [
    {
      "name": "taskmanager-temps-setup.exe",
      "browser_download_url": "https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases/download/v9.9.9/taskmanager-temps-setup.exe",
      "size": 12345,
      "digest": "sha256:0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF"
    }
  ]
}"#;

/// Sobe um servidor local que responde uma unica requisicao.
fn servidor(resposta: Vec<u8>) -> (String, JoinHandle<()>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").expect("porta local");
    let endereco = ouvinte.local_addr().expect("endereco local");
    let trabalho = std::thread::spawn(move || {
        if let Ok((mut fluxo, _)) = ouvinte.accept() {
            let mut buffer = [0u8; 4096];
            let _ = fluxo.read(&mut buffer);
            let _ = fluxo.write_all(&resposta);
            let _ = fluxo.flush();
        }
    });
    (format!("http://{endereco}"), trabalho)
}

/// Monta uma resposta HTTP 200 com corpo binario.
fn resposta_200(corpo: &[u8]) -> Vec<u8> {
    let mut resposta = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    )
    .into_bytes();
    resposta.extend_from_slice(corpo);
    resposta
}

/// Caminho temporario unico para o arquivo de teste.
fn destino_temporario(nome: &str) -> PathBuf {
    let marca = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("gt-atualiza-{nome}-{marca}.exe"))
}

/// Monta a informacao da release apontando para o servidor local.
fn info_para(url: &str, tamanho: i64, sha256: &str) -> InfoAtualizacao {
    InfoAtualizacao {
        tag: "v9.9.9".to_string(),
        versao: "9.9.9".to_string(),
        pagina_url: String::new(),
        notas: String::new(),
        instalador: Some(InstaladorDisponivel {
            nome: "taskmanager-temps-setup.exe".to_string(),
            url: url.to_string(),
            tamanho_bytes: tamanho,
            sha256: sha256.to_string(),
        }),
    }
}

// Verificar encontra versao maior no JSON devolvido pelo servidor local.
#[test]
fn verificar_encontra_versao_nova() {
    let (base, trabalho) = servidor(resposta_200(JSON_RELEASE.as_bytes()));
    let url = format!("{base}/releases/latest");
    let resultado = verificar_em(&url, "0.8.1").expect("verificacao");
    let _ = trabalho.join();
    assert!(resultado.tem_atualizacao);
    assert_eq!(resultado.versao_atual, "0.8.1");
    assert_eq!(resultado.info.as_ref().map(|i| i.versao.as_str()), Some("9.9.9"));
}

// Versao atual igual a publicada nao anuncia atualizacao.
#[test]
fn verificar_mesma_versao_nao_anuncia() {
    let (base, trabalho) = servidor(resposta_200(JSON_RELEASE.as_bytes()));
    let url = format!("{base}/releases/latest");
    let resultado = verificar_em(&url, "9.9.9").expect("verificacao");
    let _ = trabalho.join();
    assert!(!resultado.tem_atualizacao);
}

// Resposta HTTP de erro vira mensagem com o codigo.
#[test]
fn verificar_http_404() {
    let (base, trabalho) = servidor(
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    );
    let url = format!("{base}/releases/latest");
    let erro = verificar_em(&url, "0.8.1").expect_err("deveria falhar");
    let _ = trabalho.join();
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "Não foi possível verificar atualizações agora (HTTP 404). Tente novamente em alguns instantes."
    );
}

// Corpo que nao e JSON vira mensagem de conexao, como no C#.
#[test]
fn verificar_json_invalido() {
    let (base, trabalho) = servidor(resposta_200(b"nao e json"));
    let url = format!("{base}/releases/latest");
    let erro = verificar_em(&url, "0.8.1").expect_err("deveria falhar");
    let _ = trabalho.join();
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "Não foi possível verificar atualizações agora. Verifique sua conexão e tente novamente."
    );
}

const JSON_NOTAS: &str = r#"[
  {"tag_name": "v0.9.0", "body": "Notas antigas", "draft": false, "prerelease": false},
  {"tag_name": "v0.10.0", "body": "Notas novas", "draft": false, "prerelease": false}
]"#;

// A lista de notas vem da mais nova para a mais antiga.
#[test]
fn listar_notas_ordena_da_mais_nova() {
    let (base, trabalho) = servidor(resposta_200(JSON_NOTAS.as_bytes()));
    let url = format!("{base}/releases");
    let notas = listar_notas_em(&url).expect("notas");
    let _ = trabalho.join();
    let versoes: Vec<&str> = notas.iter().map(|nota| nota.versao.as_str()).collect();
    assert_eq!(versoes, vec!["0.10.0", "0.9.0"]);
    assert_eq!(notas[0].notas, "Notas novas");
}

// Erro HTTP ao carregar notas usa a mensagem propria com o codigo.
#[test]
fn listar_notas_http_404() {
    let (base, trabalho) = servidor(
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    );
    let url = format!("{base}/releases");
    let erro = listar_notas_em(&url).expect_err("deveria falhar");
    let _ = trabalho.join();
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "Não foi possível carregar as notas de atualização agora (HTTP 404). Tente novamente em alguns instantes."
    );
}

// Download confere hash, grava o conteudo e avisa o progresso ate 100.
#[test]
fn baixar_confere_hash_e_progresso() {
    let bytes = b"instalador de teste".to_vec();
    let hash = sha256_arquivo_de(&bytes);
    let (base, trabalho) = servidor(resposta_200(&bytes));
    let url = format!("{base}/setup.exe");
    let info = info_para(&url, bytes.len() as i64, &hash);
    let destino = destino_temporario("ok");
    let avisos = Arc::new(Mutex::new(Vec::<u32>::new()));
    let guarda = Arc::clone(&avisos);
    let avisar = move |p: u32| {
        guarda.lock().unwrap_or_else(|e| e.into_inner()).push(p);
    };
    let verificado = baixar_instalador(&info, Some(&destino), Some(&avisar)).expect("download");
    let _ = trabalho.join();
    assert_eq!(verificado.caminho, destino);
    assert_eq!(std::fs::read(&destino).expect("arquivo"), bytes);
    let valores = avisos.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(valores.last(), Some(&100), "{valores:?}");
    drop(verificado);
    let _ = std::fs::remove_file(&destino);
}

// Enquanto o instalador conferido esta aberto, outro nao pode escrever nem apagar.
#[test]
fn baixar_mantem_arquivo_travado() {
    let bytes = b"instalador de teste".to_vec();
    let hash = sha256_arquivo_de(&bytes);
    let (base, trabalho) = servidor(resposta_200(&bytes));
    let url = format!("{base}/setup.exe");
    let info = info_para(&url, bytes.len() as i64, &hash);
    let destino = destino_temporario("trava");
    let verificado = baixar_instalador(&info, Some(&destino), None).expect("download");
    let _ = trabalho.join();
    assert!(std::fs::OpenOptions::new().write(true).open(&destino).is_err());
    assert!(std::fs::remove_file(&destino).is_err());
    drop(verificado);
    assert!(std::fs::remove_file(&destino).is_ok());
}

// Sem destino informado, o arquivo baixado recebe nome aleatorio na pasta temporaria.
#[test]
fn baixar_sem_destino_usa_nome_aleatorio() {
    let bytes = b"instalador de teste".to_vec();
    let hash = sha256_arquivo_de(&bytes);
    let (base, trabalho) = servidor(resposta_200(&bytes));
    let url = format!("{base}/setup.exe");
    let info = info_para(&url, bytes.len() as i64, &hash);
    let verificado = baixar_instalador(&info, None, None).expect("download");
    let _ = trabalho.join();
    let caminho = verificado.caminho.clone();
    let nome = caminho
        .file_name()
        .and_then(|valor| valor.to_str())
        .unwrap_or("");
    assert!(nome.starts_with("taskmanager-temps-setup-"), "{nome}");
    assert!(nome.ends_with(".exe"), "{nome}");
    assert_ne!(nome, format!("taskmanager-temps-setup-{}.exe", info.versao));
    drop(verificado);
    let _ = std::fs::remove_file(&caminho);
}

// Hash errado apaga o arquivo e usa a mensagem do C#.
#[test]
fn baixar_hash_errado_apaga() {
    let bytes = b"instalador de teste".to_vec();
    let (base, trabalho) = servidor(resposta_200(&bytes));
    let url = format!("{base}/setup.exe");
    let info = info_para(&url, bytes.len() as i64, &"0".repeat(64));
    let destino = destino_temporario("hash");
    let erro = baixar_instalador(&info, Some(&destino), None).expect_err("deveria falhar");
    let _ = trabalho.join();
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "O arquivo baixado não confere com o publicado no GitHub. Nada foi instalado."
    );
    assert!(!destino.exists());
}

// Tamanho diferente do publicado apaga o arquivo e avisa que esta incompleto.
#[test]
fn baixar_tamanho_errado_apaga() {
    let bytes = b"instalador de teste".to_vec();
    let hash = sha256_arquivo_de(&bytes);
    let (base, trabalho) = servidor(resposta_200(&bytes));
    let url = format!("{base}/setup.exe");
    let info = info_para(&url, bytes.len() as i64 + 1, &hash);
    let destino = destino_temporario("tamanho");
    let erro = baixar_instalador(&info, Some(&destino), None).expect_err("deveria falhar");
    let _ = trabalho.join();
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "O arquivo baixado está incompleto. Nada foi instalado; tente baixar de novo."
    );
    assert!(!destino.exists());
}

// Erro HTTP no download usa a mensagem com codigo.
#[test]
fn baixar_http_erro() {
    let (base, trabalho) = servidor(
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    );
    let url = format!("{base}/setup.exe");
    let info = info_para(&url, 10, &"0".repeat(64));
    let destino = destino_temporario("http");
    let erro = baixar_instalador(&info, Some(&destino), None).expect_err("deveria falhar");
    let _ = trabalho.join();
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "Não foi possível baixar a atualização (HTTP 404). Tente novamente em alguns instantes."
    );
    assert!(!destino.exists());
}

// Release sem instalador recusa o download antes da rede.
#[test]
fn baixar_sem_instalador() {
    let mut info = info_para("http://127.0.0.1:1/x.exe", 0, "");
    info.instalador = None;
    let erro = baixar_instalador(&info, None, None).expect_err("deveria falhar");
    assert_eq!(
        erro.mensagem(Idioma::Portugues),
        "A versão nova não trouxe o instalador esperado."
    );
    let invalido = info_para("http://127.0.0.1:1/setup.exe", 10, "abc123");
    let erro = baixar_instalador(&invalido, None, None).expect_err("deveria falhar");
    assert_eq!(erro, ErroAtualizacao::BaixarSemInstalador);
}

// Comparacao de pastas ignora caixa e barra final.
#[test]
fn compara_pastas_do_instalador() {
    assert!(mesma_pasta(r"C:\Program Files\Gerenciador de Temperaturas\", r"c:\program files\gerenciador de temperaturas"));
    assert!(!mesma_pasta(r"C:\Program Files\Gerenciador de Temperaturas", r"C:\Users\OutroUsuario"));
}

// Release com digest invalido deixa de oferecer instalador verificavel.
#[test]
fn verificar_digest_invalido_vira_sem_instalador() {
    let json = JSON_RELEASE.replace(DIGEST_RELEASE, "sha256:abc123");
    let (base, trabalho) = servidor(resposta_200(json.as_bytes()));
    let erro = verificar_em(&format!("{base}/releases/latest"), "0.8.1").expect_err("falha");
    let _ = trabalho.join();
    assert_eq!(erro, ErroAtualizacao::SemInstalador("9.9.9".to_string()));
}

// Caminho inexistente ou vazio nao inicia instalador.
#[test]
fn iniciar_instalador_inexistente() {
    let dummy = destino_temporario("iniciar");
    let arquivo = std::fs::File::create(&dummy).expect("arquivo temporario");
    let caminho = PathBuf::from(r"C:\PastaQueNaoExiste\setup.exe");
    let inexistente = InstaladorVerificado { caminho, arquivo: std::fs::File::open(&dummy).expect("abertura") };
    assert!(!iniciar_instalador(&inexistente, ModoInstalacao::TodosUsuarios));
    let vazio = InstaladorVerificado { caminho: PathBuf::new(), arquivo };
    assert!(!iniciar_instalador(&vazio, ModoInstalacao::PorUsuario));
    drop((inexistente, vazio));
    let _ = std::fs::remove_file(&dummy);
}

// Escolhe o registro cuja pasta corresponde ao executavel e preserva o modo por usuario.
#[test]
fn escolhe_registro_conforme_pasta_do_executavel() {
    let comum = InstalacaoRegistrada { pasta: r"C:\Program Files\Gerenciador".to_string(), por_usuario: false };
    let usuario = InstalacaoRegistrada { pasta: r"C:\Users\Exemplo\AppData\Local\Programs\Gerenciador".to_string(), por_usuario: true };
    let registros = [comum, usuario];
    let escolhido =
        escolher_instalacao(&registros, r"C:\Users\Exemplo\AppData\Local\Programs\Gerenciador")
            .expect("escolhido");
    assert!(escolhido.por_usuario);
    assert_eq!(escolhido.modo(), ModoInstalacao::PorUsuario);
    let outro = escolher_instalacao(&registros, r"C:\Program Files\Gerenciador").expect("registro");
    assert!(!outro.por_usuario);
    assert_eq!(outro.modo(), ModoInstalacao::TodosUsuarios);
    let primeiro = escolher_instalacao(&registros, r"C:\Outro").expect("primeiro");
    assert_eq!(primeiro.pasta, r"C:\Program Files\Gerenciador");
}

/// Guarda uma chave temporaria de HKCU para apagar a arvore ao sair do teste.
struct ChaveTemporaria {
    caminho: String,
}

impl Drop for ChaveTemporaria {
    /// Apaga a arvore temporaria de HKCU ao fim do teste.
    fn drop(&mut self) {
        let wide = para_wide(&self.caminho);
        // SAFETY: o caminho local termina em zero e pertence a chave criada pelo teste.
        unsafe {
            RegDeleteTreeW(0x8000_0001usize as *mut c_void, wide.as_ptr());
        }
    }
}

/// Grava um valor REG_SZ na chave aberta, para o teste de HKCU.
fn definir_texto(chave: &ChaveRegistro, nome: &str, valor: &str) {
    let nome_wide = para_wide(nome);
    let valor_wide = para_wide(valor);
    // SAFETY: nome e valor locais terminam em zero e a chave esta aberta.
    let retorno = unsafe {
        RegSetValueExW(chave.handle, nome_wide.as_ptr(), 0, REG_SZ, valor_wide.as_ptr() as *const u8, (valor_wide.len() * 2) as u32)
    };
    assert_eq!(retorno, 0, "falha ao gravar valor de teste");
}

// Leitura de uma chave temporaria em HKCU devolve pasta e modo por usuario.
#[test]
fn detecta_instalacao_por_usuario_em_hkcu_temporaria() {
    let marca = crate::atualizador_download::sufixo_aleatorio().expect("sufixo aleatorio");
    let raiz = format!(r"Software\GerenciadorTemperaturasTeste-{marca}");
    let _guarda = ChaveTemporaria { caminho: raiz.clone() };
    let caminho = format!(r"{raiz}\{}_is1", gt_core::atualizacao::APP_ID_INSTALADOR);
    let chave = ChaveRegistro::criar_em(RaizRegistro::Usuario, &caminho).expect("chave temporaria");
    definir_texto(&chave, "InstallLocation", r"C:\Pasta do Usuario\Gerenciador");
    drop(chave);
    let registro = pasta_da_chave(RaizRegistro::Usuario, &caminho, true).expect("leitura HKCU");
    assert_eq!(registro.pasta, r"C:\Pasta do Usuario\Gerenciador");
    assert!(registro.por_usuario);
}

// SHA-256 de bytes conhecidos, em maiusculas.
fn sha256_arquivo_de(bytes: &[u8]) -> String {
    let resumo = Sha256::digest(bytes);
    let mut texto = String::with_capacity(64);
    for byte in resumo {
        texto.push_str(&format!("{byte:02X}"));
    }
    texto
}
