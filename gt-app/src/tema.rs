//! Paletas Claro, Escuro e Alto Contraste aplicadas ao tema global do Slint.

use slint::{Color, ComponentHandle};

use crate::{MainWindow, Tema};

/// Cores de uma paleta, em RGB 0x00RRGGBB.
#[derive(Clone, Copy)]
struct Paleta {
    janela: u32,
    painel: u32,
    conteudo: u32,
    cartao: u32,
    texto_primario: u32,
    texto_selecionado: u32,
    texto_secundario: u32,
    cabecalho_texto: u32,
    borda: u32,
    busca_fundo: u32,
    busca_borda: u32,
    hover: u32,
    selecionado: u32,
    destaque: u32,
    grafico_fundo: u32,
    linha_grade: u32,
    grafico_cpu: u32,
    grafico_memoria: u32,
    grafico_disco: u32,
    grafico_rede_envio: u32,
    grafico_rede_recepcao: u32,
    grafico_gpu: u32,
    grafico_gpu_compartilhada: u32,
    grafico_neutro: u32,
    calor_alto: u32,
    temperatura_baixa: u32,
    temperatura_media: u32,
    temperatura_alta: u32,
    aviso_fundo: u32,
    aviso_borda: u32,
    aviso_texto: u32,
    atualizacao_fundo: u32,
    atualizacao_borda: u32,
    atualizacao_texto: u32,
    desabilitado: u32,
    cartao_borda: u32,
    controle_fundo: u32,
    controle_borda: u32,
    controle_hover: u32,
    controle_pressionado: u32,
    controle_selecionado: u32,
    destaque_texto: u32,
    barra_rolagem: u32,
    primario_hover: u32,
    primario_pressionado: u32,
}

const CLARO: Paleta = Paleta {
    janela: 0xF3F3F3,
    painel: 0xF3F3F3,
    conteudo: 0xFFFFFF,
    cartao: 0xF9F9F9,
    texto_primario: 0x1B1B1B,
    texto_selecionado: 0x1B1B1B,
    texto_secundario: 0x5C5C5C,
    cabecalho_texto: 0x616161,
    borda: 0xE4E4E4,
    busca_fundo: 0xFFFFFF,
    busca_borda: 0xD2D2D2,
    hover: 0xECECEC,
    selecionado: 0xE6E6E6,
    destaque: 0x0067C0,
    grafico_fundo: 0xFFFFFF,
    linha_grade: 0xEDEDED,
    grafico_cpu: 0x0067C0,
    grafico_memoria: 0x7A3EB1,
    grafico_disco: 0x0F7B0F,
    grafico_rede_envio: 0x007380,
    grafico_rede_recepcao: 0x9A4D00,
    grafico_gpu: 0xA22D8A,
    grafico_gpu_compartilhada: 0x5B6472,
    grafico_neutro: 0x6B6B6B,
    calor_alto: 0x5FB3EE,
    temperatura_baixa: 0x1F4E79,
    temperatura_media: 0x8A4B00,
    temperatura_alta: 0xB3261E,
    aviso_fundo: 0xFEF3C7,
    aviso_borda: 0xC9A227,
    aviso_texto: 0x713F12,
    atualizacao_fundo: 0xE6F2FB,
    atualizacao_borda: 0xB8D9F0,
    atualizacao_texto: 0x0D3B66,
    desabilitado: 0x9A9A9A,
    cartao_borda: 0xDEDEDE,
    controle_fundo: 0xFFFFFF,
    controle_borda: 0x8A8A8A,
    controle_hover: 0xF0F0F0,
    controle_pressionado: 0xE4E4E4,
    controle_selecionado: 0xE6E6E6,
    destaque_texto: 0xFFFFFF,
    barra_rolagem: 0x8A8A8A,
    primario_hover: 0x005A9E,
    primario_pressionado: 0x004E87,
};

const ESCURO: Paleta = Paleta {
    janela: 0x202020,
    painel: 0x202020,
    conteudo: 0x191919,
    cartao: 0x202020,
    texto_primario: 0xFFFFFF,
    texto_selecionado: 0xFFFFFF,
    texto_secundario: 0xA6A6A6,
    cabecalho_texto: 0x9E9E9E,
    borda: 0x2C2C2C,
    busca_fundo: 0x262626,
    busca_borda: 0x3D3D3D,
    hover: 0x2D2D2D,
    selecionado: 0x2E2E2E,
    destaque: 0x4CC2FF,
    grafico_fundo: 0x111111,
    linha_grade: 0x2A2A2A,
    grafico_cpu: 0x4CC2FF,
    grafico_memoria: 0xC9A0F0,
    grafico_disco: 0x6CCB5F,
    grafico_rede_envio: 0x50D5E0,
    grafico_rede_recepcao: 0xF2B36B,
    grafico_gpu: 0xF08BE8,
    grafico_gpu_compartilhada: 0xA7B3C2,
    grafico_neutro: 0xA6A6A6,
    calor_alto: 0x0B5CAD,
    temperatura_baixa: 0xC8E1FF,
    temperatura_media: 0xF0AA3C,
    temperatura_alta: 0xE8645A,
    aviso_fundo: 0x332B1A,
    aviso_borda: 0x7A5A1F,
    aviso_texto: 0xF0D49A,
    atualizacao_fundo: 0x122A3A,
    atualizacao_borda: 0x245573,
    atualizacao_texto: 0xD7EEFF,
    desabilitado: 0x6E6E6E,
    cartao_borda: 0x3A3A3A,
    controle_fundo: 0x2B2B2B,
    controle_borda: 0x757575,
    controle_hover: 0x353535,
    controle_pressionado: 0x3F3F3F,
    controle_selecionado: 0x3A3A3A,
    destaque_texto: 0x000000,
    barra_rolagem: 0x6E6E6E,
    primario_hover: 0x66CDFF,
    primario_pressionado: 0x33B5F8,
};

/// Monta a paleta de alto contraste com as cores atuais do Windows.
fn alto_contraste() -> Paleta {
    let sistema = gt_platform::janela::cores_do_sistema();
    Paleta {
        janela: sistema.janela,
        painel: sistema.janela,
        conteudo: sistema.janela,
        cartao: sistema.janela,
        texto_primario: sistema.texto,
        texto_selecionado: sistema.destaque_texto,
        texto_secundario: sistema.texto_cinza,
        cabecalho_texto: sistema.texto_cinza,
        borda: sistema.moldura,
        busca_fundo: sistema.janela,
        busca_borda: sistema.moldura,
        hover: sistema.destaque,
        selecionado: sistema.destaque,
        destaque: sistema.destaque,
        grafico_fundo: sistema.janela,
        linha_grade: sistema.moldura,
        grafico_cpu: sistema.destaque,
        grafico_memoria: sistema.texto,
        grafico_disco: sistema.destaque,
        grafico_rede_envio: sistema.destaque,
        grafico_rede_recepcao: sistema.texto_cinza,
        grafico_gpu: sistema.destaque,
        grafico_gpu_compartilhada: sistema.texto_cinza,
        grafico_neutro: sistema.texto_cinza,
        calor_alto: sistema.destaque,
        temperatura_baixa: sistema.texto,
        temperatura_media: sistema.texto,
        temperatura_alta: sistema.texto,
        aviso_fundo: sistema.janela,
        aviso_borda: sistema.moldura,
        aviso_texto: sistema.texto,
        atualizacao_fundo: sistema.janela,
        atualizacao_borda: sistema.moldura,
        atualizacao_texto: sistema.texto,
        desabilitado: sistema.texto_cinza,
        cartao_borda: sistema.moldura,
        controle_fundo: sistema.janela,
        controle_borda: sistema.moldura,
        controle_hover: sistema.destaque,
        controle_pressionado: sistema.destaque,
        controle_selecionado: sistema.destaque,
        destaque_texto: sistema.destaque_texto,
        barra_rolagem: sistema.texto_cinza,
        primario_hover: sistema.destaque,
        primario_pressionado: sistema.destaque,
    }
}

/// Converte RGB 0x00RRGGBB em cor do Slint.
fn cor(rgb: u32) -> Color {
    Color::from_rgb_u8(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
}

/// Aplica a paleta escolhida nas cores globais da interface.
pub fn aplicar(ui: &MainWindow, escuro: bool, contraste: bool) {
    let paleta = if contraste {
        alto_contraste()
    } else if escuro {
        ESCURO
    } else {
        CLARO
    };
    let tema = ui.global::<Tema>();
    tema.set_janela(cor(paleta.janela));
    tema.set_painel(cor(paleta.painel));
    tema.set_conteudo(cor(paleta.conteudo));
    tema.set_cartao(cor(paleta.cartao));
    tema.set_texto_primario(cor(paleta.texto_primario));
    tema.set_texto_selecionado(cor(paleta.texto_selecionado));
    tema.set_texto_secundario(cor(paleta.texto_secundario));
    tema.set_cabecalho_texto(cor(paleta.cabecalho_texto));
    tema.set_borda(cor(paleta.borda));
    tema.set_busca_fundo(cor(paleta.busca_fundo));
    tema.set_busca_borda(cor(paleta.busca_borda));
    tema.set_hover(cor(paleta.hover));
    tema.set_selecionado(cor(paleta.selecionado));
    tema.set_destaque(cor(paleta.destaque));
    tema.set_grafico_fundo(cor(paleta.grafico_fundo));
    tema.set_linha_grade(cor(paleta.linha_grade));
    tema.set_grafico_cpu(cor(paleta.grafico_cpu));
    tema.set_grafico_memoria(cor(paleta.grafico_memoria));
    tema.set_grafico_disco(cor(paleta.grafico_disco));
    tema.set_grafico_rede_envio(cor(paleta.grafico_rede_envio));
    tema.set_grafico_rede_recepcao(cor(paleta.grafico_rede_recepcao));
    tema.set_grafico_gpu(cor(paleta.grafico_gpu));
    tema.set_grafico_gpu_compartilhada(cor(paleta.grafico_gpu_compartilhada));
    tema.set_grafico_neutro(cor(paleta.grafico_neutro));
    tema.set_calor_alto(cor(paleta.calor_alto));
    tema.set_temperatura_baixa(cor(paleta.temperatura_baixa));
    tema.set_temperatura_media(cor(paleta.temperatura_media));
    tema.set_temperatura_alta(cor(paleta.temperatura_alta));
    tema.set_aviso_fundo(cor(paleta.aviso_fundo));
    tema.set_aviso_borda(cor(paleta.aviso_borda));
    tema.set_aviso_texto(cor(paleta.aviso_texto));
    tema.set_atualizacao_fundo(cor(paleta.atualizacao_fundo));
    tema.set_atualizacao_borda(cor(paleta.atualizacao_borda));
    tema.set_atualizacao_texto(cor(paleta.atualizacao_texto));
    tema.set_desabilitado(cor(paleta.desabilitado));
    tema.set_cartao_borda(cor(paleta.cartao_borda));
    tema.set_controle_fundo(cor(paleta.controle_fundo));
    tema.set_controle_borda(cor(paleta.controle_borda));
    tema.set_controle_hover(cor(paleta.controle_hover));
    tema.set_controle_pressionado(cor(paleta.controle_pressionado));
    tema.set_controle_selecionado(cor(paleta.controle_selecionado));
    tema.set_destaque_texto(cor(paleta.destaque_texto));
    tema.set_barra_rolagem(cor(paleta.barra_rolagem));
    tema.set_primario_hover(cor(paleta.primario_hover));
    tema.set_primario_pressionado(cor(paleta.primario_pressionado));
    tema.set_escuro(escuro);
    tema.set_alto_contraste(contraste);
}

/// Diz se o tema efetivo deve ser escuro, conforme configuracao e sistema.
pub fn escuro_pela_configuracao(tema: &str) -> bool {
    match tema {
        "Escuro" => true,
        "Claro" => false,
        _ => gt_platform::janela::tema_do_sistema_escuro(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    /// Luminancia relativa de uma cor RGB.
    fn luminancia(rgb: u32) -> f64 {
        let canal = |deslocamento: u32| {
            let valor = ((rgb >> deslocamento) & 0xFF) as f64 / 255.0;
            if valor <= 0.039_28 {
                valor / 12.92
            } else {
                ((valor + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * canal(16) + 0.7152 * canal(8) + 0.0722 * canal(0)
    }

    /// Razao de contraste entre duas cores.
    fn contraste(a: u32, b: u32) -> f64 {
        let maior = luminancia(a).max(luminancia(b));
        let menor = luminancia(a).min(luminancia(b));
        (maior + 0.05) / (menor + 0.05)
    }

    // Temperaturas mantem contraste de leitura nos temas claro e escuro.
    #[test]
    fn temperaturas_tem_contraste_no_claro_e_no_escuro() {
        for paleta in [CLARO, ESCURO] {
            for cor_temperatura in [
                paleta.temperatura_baixa,
                paleta.temperatura_media,
                paleta.temperatura_alta,
            ] {
                let razao = contraste(cor_temperatura, paleta.cartao);
                assert!(
                    razao >= 4.5,
                    "contraste {razao:.2} abaixo de 4.5 para {cor_temperatura:#08x}"
                );
            }
            let razao_aviso = contraste(paleta.aviso_texto, paleta.aviso_fundo);
            assert!(
                razao_aviso >= 4.5,
                "contraste do aviso {razao_aviso:.2} abaixo de 4.5"
            );
            let razao_atualizacao =
                contraste(paleta.atualizacao_texto, paleta.atualizacao_fundo);
            assert!(
                razao_atualizacao >= 4.5,
                "contraste da atualizacao {razao_atualizacao:.2} abaixo de 4.5"
            );
        }
    }

    // Texto sobre selecao e hover mantem contraste de leitura nos dois temas.
    #[test]
    fn texto_selecionado_tem_contraste() {
        for paleta in [CLARO, ESCURO] {
            for fundo in [paleta.selecionado, paleta.hover] {
                let razao = contraste(paleta.texto_selecionado, fundo);
                assert!(
                    razao >= 4.5,
                    "contraste {razao:.2} abaixo de 4.5 para {fundo:#08x}"
                );
            }
        }
    }

    // As cores dos graficos se distinguem do fundo do grafico e do cartao.
    #[test]
    fn cores_dos_graficos_tem_contraste_nos_dois_temas() {
        for paleta in [CLARO, ESCURO] {
            for cor_grafico in [
                paleta.grafico_cpu,
                paleta.grafico_memoria,
                paleta.grafico_disco,
                paleta.grafico_rede_envio,
                paleta.grafico_rede_recepcao,
                paleta.grafico_gpu,
                paleta.grafico_gpu_compartilhada,
                paleta.grafico_neutro,
            ] {
                for fundo in [paleta.grafico_fundo, paleta.cartao] {
                    let razao = contraste(cor_grafico, fundo);
                    assert!(
                        razao >= 3.0,
                        "contraste {razao:.2} abaixo de 3.0 para {cor_grafico:#08x} sobre {fundo:#08x}"
                    );
                }
            }
        }
    }
}
