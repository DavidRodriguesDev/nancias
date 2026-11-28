//! A tela inicial que a janela real (`app.rs`) desenha e as opcoes de janela,
//! testadas sem abrir janela nenhuma.

use eframe::egui::Vec2;
use nancias_app::navegacao::Sessao;
use nancias_app::{app, telas};
use nancias_core::{
    Cartao, Centavos, CompraCartao, Data, Entrada, Estado, GastoAVista, Mes, PagamentoFatura,
};

fn data(ano: i32, mes: u8, dia: u8) -> Data {
    Data::novo(ano, mes, dia).expect("data de exemplo valida")
}

fn hoje() -> Data {
    data(2026, 11, 28)
}

/// Estado com numeros variados: dois cartoes, entradas, gastos e uma fatura.
fn estado_exemplo() -> Estado {
    Estado {
        saldo_inicial: Centavos(800_000),
        cartoes: vec![
            Cartao {
                id: "nu".into(),
                nome: "Nubank".into(),
                limite: Centavos(500_000),
                dia_fechamento: 20,
                dia_vencimento: 28,
            },
            Cartao {
                id: "itau".into(),
                nome: "Itau".into(),
                limite: Centavos(300_000),
                dia_fechamento: 25,
                dia_vencimento: 5,
            },
        ],
        entradas: vec![Entrada {
            id: "e1".into(),
            data: data(2026, 11, 5),
            valor: Centavos(1_200_000),
            descricao: "salario".into(),
        }],
        gastos_a_vista: vec![GastoAVista {
            id: "g1".into(),
            data: data(2026, 11, 7),
            valor: Centavos(25_000),
            descricao: "mercado".into(),
        }],
        compras_cartao: vec![CompraCartao {
            id: "c1".into(),
            cartao_id: "nu".into(),
            data: data(2026, 11, 10),
            valor_total: Centavos(90_000),
            parcelas: 1,
            descricao: "mercado".into(),
        }],
        pagamentos_fatura: vec![PagamentoFatura {
            id: "p1".into(),
            cartao_id: "nu".into(),
            mes_fatura: Mes::novo(2026, 11).expect("mes de exemplo valido"),
            data: data(2026, 11, 28),
            valor: Centavos(30_000),
        }],
    }
}

#[test]
fn estado_e_hoje_de_exemplo_renderizam_o_quadro_da_janela() {
    // O mesmo chamado que `Aplicativo::novo` faz na abertura da janela.
    let linhas = telas::inicio(&estado_exemplo(), hoje());

    // O quadro do resumo vai da primeira borda ate a que fecha o quadro.
    let fim = linhas
        .iter()
        .position(|l| l.starts_with('└'))
        .expect("quadro fechado");
    let quadro = &linhas[..=fim];

    assert!(quadro[0].starts_with('┌'));
    assert!(quadro[0].ends_with('┐'));
    assert!(quadro.last().unwrap().starts_with('└'));
    assert!(quadro.last().unwrap().ends_with('┘'));

    let largura = quadro[0].chars().count();
    for linha in &quadro[1..quadro.len() - 1] {
        assert_eq!(linha.chars().count(), largura, "{linha:?}");
    }

    let texto = linhas.join("\n");
    for esperado in ["na conta", "faturas", "livre", "Nubank", "Itau", "R$ "] {
        assert!(texto.contains(esperado), "falta {esperado:?} em:\n{texto}");
    }
}

#[test]
fn a_sessao_abre_na_tela_inicial_com_o_prompt_por_ultimo() {
    let sessao = Sessao::novo(estado_exemplo(), hoje());
    let linhas = sessao.linhas();
    assert_eq!(linhas.last().unwrap(), telas::PROMPT);
    assert_eq!(
        linhas
            .iter()
            .filter(|l| l.as_str() == telas::PROMPT)
            .count(),
        1
    );
}

#[test]
fn opcoes_configuram_titulo_e_tamanhos_da_janela() {
    let viewport = app::opcoes().viewport;
    assert_eq!(viewport.title.as_deref(), Some("Nancias"));
    assert_eq!(viewport.inner_size, Some(Vec2::new(760.0, 520.0)));
    assert_eq!(viewport.min_inner_size, Some(Vec2::new(320.0, 240.0)));
}
