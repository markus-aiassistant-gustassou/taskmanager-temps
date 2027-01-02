//! Testes da extracao de icones de executaveis.

use super::*;

// Caminho vazio ou inexistente nao produz imagem.
#[test]
fn arquivo_vazio_ou_inexistente() {
    assert!(icone_do_arquivo("").is_none());
    assert!(icone_do_arquivo(r"C:\PastaQueNaoExiste\programa.exe").is_none());
}

// O Explorer tem icone real com parte transparente e parte visivel.
#[test]
fn icone_real_do_explorer() {
    let imagem = icone_do_arquivo(r"C:\Windows\explorer.exe").expect("icone do explorer");
    let pixels = imagem.rgba.chunks_exact(4);
    let visiveis = pixels.clone().filter(|pixel| pixel[3] > 0).count();
    let transparentes = pixels.clone().filter(|pixel| pixel[3] == 0).count();
    eprintln!(
        "icone {}x{} rgba={} visiveis={} transparentes={}",
        imagem.largura,
        imagem.altura,
        imagem.rgba.len(),
        visiveis,
        transparentes
    );
    assert!(imagem.largura >= 16 && imagem.largura <= 256);
    assert_eq!(
        imagem.rgba.len(),
        (imagem.largura * imagem.altura * 4) as usize
    );
    assert!(visiveis > 0, "icone sem pixels visiveis");
    assert!(transparentes > 0, "esperava pixels transparentes");
}

// O cache devolve a mesma imagem na segunda leitura.
#[test]
fn cache_devolve_mesmo_icone() {
    let primeira = obter_icone(r"C:\Windows\explorer.exe");
    let segunda = obter_icone(r"C:\Windows\EXPLORER.EXE");
    assert!(primeira.is_some());
    assert_eq!(primeira, segunda);
}

// Executavel sem icone embutido recebe o icone generico do Windows.
#[test]
fn executavel_sem_icone_embutido_recebe_generico() {
    let imagem = icone_do_arquivo(r"C:\Windows\System32\svchost.exe")
        .expect("icone generico para executavel sem icone embutido");
    assert!(imagem.largura >= 16 && imagem.altura >= 16);
    assert!(
        imagem.rgba.chunks_exact(4).any(|pixel| pixel[3] > 0),
        "icone generico sem pixels visiveis"
    );
}

// Dois executaveis sem icone proprio recebem o mesmo generico.
#[test]
fn executaveis_sem_icone_embutido_usam_mesmo_generico() {
    let svchost = icone_do_arquivo(r"C:\Windows\System32\svchost.exe");
    let dwm = icone_do_arquivo(r"C:\Windows\System32\dwm.exe");
    assert!(svchost.is_some());
    assert_eq!(svchost, dwm);
}
