//! Testes do cache e do carregamento de icones de processos.

use super::*;

// Monta uma imagem RGBA sintetica com o preenchimento informado.
fn icone_sintetico(largura: u32, altura: u32) -> ImagemIcone {
    let mut rgba = Vec::new();
    for indice in 0..(largura as usize * altura as usize) {
        let tom = (indice % 200) as u8;
        rgba.extend_from_slice(&[tom, 100, 200, 255]);
    }
    ImagemIcone {
        largura,
        altura,
        rgba,
    }
}

// A imagem RGBA valida vira uma imagem do Slint com o mesmo tamanho.
#[test]
fn imagem_valida_vira_imagem_do_slint() {
    let imagem = imagem_do_icone(icone_sintetico(2, 2)).expect("imagem valida");
    assert_eq!(imagem.size().width, 2);
    assert_eq!(imagem.size().height, 2);
}

// Tamanho zero ou quantidade de bytes diferente de largura x altura x 4 e recusado.
#[test]
fn imagem_invalida_e_recusada() {
    assert!(imagem_do_icone(icone_sintetico(0, 2)).is_none());
    let mut quebrada = icone_sintetico(2, 2);
    quebrada.rgba.pop();
    assert!(imagem_do_icone(quebrada).is_none());
}

// Caminho vazio ou so espacos nao vira pedido nem entrada no cache.
#[test]
fn caminho_vazio_nao_pede_icone() {
    let mut icones = IconesProcessos::novo();
    let imagem = icones.icone("   ");
    assert_eq!(imagem.size().width, 0);
    assert!(icones.fila.is_empty());
    assert!(icones.pendentes.is_empty());
    assert!(icones.cache.is_empty());
}

// O mesmo executavel em maiusculas diferentes e enfileirado uma unica vez.
#[test]
fn caminho_repetido_e_pedido_uma_vez() {
    let mut icones = IconesProcessos::novo();
    let _ = icones.icone(r"C:\Windows\explorer.exe");
    let _ = icones.icone(r"c:\windows\EXPLORER.EXE");
    assert_eq!(icones.fila.len(), 1);
    assert_eq!(icones.pendentes.len(), 1);
}

// Um icone carregado aparece na proxima consulta e sai da lista de pendentes.
#[test]
fn icone_carregado_fica_no_cache() {
    let mut icones = IconesProcessos::novo();
    let _ = icones.icone(r"C:\Programas\app.exe");
    let chave_app = "c:\\programas\\app.exe".to_string();
    let mudou = icones.registrar_resultado(chave_app.clone(), Some(icone_sintetico(2, 2)));
    assert!(mudou);
    assert!(!icones.pendentes.contains(&chave_app));
    let imagem = icones.icone(r"c:\programas\APP.EXE");
    assert_eq!(imagem.size().width, 2);
    assert_eq!(imagem.size().height, 2);
    assert!(icones.fila.is_empty());
}

// Uma falha fica guardada e o mesmo caminho nao e pedido de novo.
#[test]
fn falha_fica_guardada_no_cache() {
    let mut icones = IconesProcessos::novo();
    let _ = icones.icone(r"C:\Sumiu\app.exe");
    assert_eq!(icones.fila.len(), 1);
    let chave_app = "c:\\sumiu\\app.exe".to_string();
    assert!(!icones.registrar_resultado(chave_app.clone(), None));
    let imagem = icones.icone(r"c:\sumiu\APP.EXE");
    assert_eq!(imagem.size().width, 0);
    assert!(icones.fila.is_empty());
    assert!(icones.cache.contains_key(&chave_app));
}

// Resultado com imagem invalida tambem conta como falha e nao atualiza a tela.
#[test]
fn imagem_invalida_conta_como_falha() {
    let mut icones = IconesProcessos::novo();
    let _ = icones.icone(r"C:\Quebrado\app.exe");
    let chave_app = "c:\\quebrado\\app.exe".to_string();
    let invalido = ImagemIcone {
        largura: 2,
        altura: 2,
        rgba: vec![0; 3],
    };
    assert!(!icones.registrar_resultado(chave_app.clone(), Some(invalido)));
    assert!(matches!(icones.cache.get(&chave_app), Some(None)));
}
