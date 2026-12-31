//! Testes da rolagem que segue o processo selecionado.

use super::rolagem_para_manter_visivel;

// Item ja visivel nao muda a rolagem.
#[test]
fn item_visivel_nao_muda_rolagem() {
    assert_eq!(rolagem_para_manter_visivel(5, 100.0, 300.0), 100.0);
}

// Item acima do topo visivel encosta no topo.
#[test]
fn item_acima_sobe_ate_o_topo() {
    assert_eq!(rolagem_para_manter_visivel(2, 200.0, 300.0), 56.0);
}

// Item abaixo da base visivel desce apenas o necessario.
#[test]
fn item_abaixo_desce_o_necessario() {
    // Topo do item 15 = 420; base = 448; base visivel = 100 + 300 = 400.
    assert_eq!(rolagem_para_manter_visivel(15, 100.0, 300.0), 148.0);
}

// Lista curta nao produz rolagem negativa.
#[test]
fn rolagem_nunca_fica_negativa() {
    assert_eq!(rolagem_para_manter_visivel(0, -20.0, 200.0), 0.0);
}
