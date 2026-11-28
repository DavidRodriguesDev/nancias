//! Os fixtures e as opcoes que alimentam a janela real (`app.rs`), testados
//! sem abrir janela nenhuma.

use eframe::egui::Vec2;
use nancias_app::{app, estado_exemplo, hoje_exemplo, telas};

#[test]
fn estado_e_hoje_de_exemplo_renderizam_o_quadro_da_janela() {
    // O mesmo chamado que `Aplicativo::novo` faz na abertura da janela.
    let linhas = telas::inicio(&estado_exemplo(), hoje_exemplo());

    assert!(linhas[0].starts_with('┌'));
    assert!(linhas[0].ends_with('┐'));
    assert!(linhas.last().unwrap().starts_with('└'));
    assert!(linhas.last().unwrap().ends_with('┘'));

    let largura = linhas[0].chars().count();
    for linha in &linhas[1..linhas.len() - 1] {
        assert_eq!(linha.chars().count(), largura, "{linha:?}");
    }

    let texto = linhas.join("\n");
    for esperado in ["na conta", "faturas", "livre", "Nubank", "Itau", "R$ "] {
        assert!(texto.contains(esperado), "falta {esperado:?} em:\n{texto}");
    }
}

#[test]
fn opcoes_configuram_titulo_e_tamanhos_da_janela() {
    let viewport = app::opcoes().viewport;
    assert_eq!(viewport.title.as_deref(), Some("Nancias"));
    assert_eq!(viewport.inner_size, Some(Vec2::new(760.0, 520.0)));
    assert_eq!(viewport.min_inner_size, Some(Vec2::new(320.0, 240.0)));
}
