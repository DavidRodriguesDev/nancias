use nancias_app::telas;
use nancias_core::{Cartao, Centavos, CompraCartao, Data, Estado};

fn hoje() -> Data {
    Data::novo(2026, 11, 15).unwrap()
}

fn estado_com_cartao() -> Estado {
    let cartao = Cartao {
        id: "nu".into(),
        nome: "Nubank".into(),
        limite: Centavos(500_000),
        dia_fechamento: 20,
        dia_vencimento: 28,
    };
    let compra = CompraCartao {
        id: "c1".into(),
        cartao_id: "nu".into(),
        data: Data::novo(2026, 11, 10).unwrap(),
        valor_total: Centavos(30_000),
        parcelas: 1,
        descricao: "mercado".into(),
    };
    Estado::novo(Centavos(1_000_000))
        .adicionar_cartao(cartao)
        .unwrap()
        .adicionar_compra_cartao(compra)
        .unwrap()
}

#[test]
fn quadro_tem_bordas_e_uma_linha_por_cartao() {
    let linhas = telas::inicio(&estado_com_cartao(), hoje());
    assert_eq!(linhas.len(), 3 + 1 + 2);

    assert!(linhas[0].starts_with('┌'));
    assert!(linhas[0].ends_with('┐'));
    assert!(linhas.last().unwrap().starts_with('└'));
    assert!(linhas.last().unwrap().ends_with('┘'));

    for linha in &linhas[1..linhas.len() - 1] {
        assert!(linha.starts_with('│'));
        assert!(linha.ends_with('│'));
    }
}

#[test]
fn todas_as_linhas_tem_a_mesma_largura() {
    let linhas = telas::inicio(&estado_com_cartao(), hoje());
    let larguras: Vec<usize> = linhas.iter().map(|l| l.chars().count()).collect();
    assert!(larguras.windows(2).all(|par| par[0] == par[1]), "{larguras:?}");
}

#[test]
fn mostra_na_conta_faturas_livre_e_cartao() {
    let linhas = telas::inicio(&estado_com_cartao(), hoje()).join("\n");
    assert!(linhas.contains("na conta"));
    assert!(linhas.contains("faturas"));
    assert!(linhas.contains("livre"));
    assert!(linhas.contains("Nubank"));
}

#[test]
fn valores_formatados_e_alinhados_a_direita() {
    let linhas = telas::inicio(&estado_com_cartao(), hoje());
    let corpo = &linhas[1..linhas.len() - 1];

    let mut rotulos = Vec::new();
    let mut valores = Vec::new();
    for linha in corpo {
        let interno = linha
            .strip_prefix("│ ")
            .and_then(|l| l.strip_suffix(" │"))
            .expect("linha do corpo com molduras");
        // O valor comeca no primeiro `R$`; o rotulo e o que vem antes dele.
        let corte = interno.find("R$").expect("linha com valor em BRL");
        rotulos.push(interno[..corte].trim_end().to_string());
        valores.push(interno[corte..].trim_start().to_string());
    }

    assert_eq!(rotulos, ["na conta", "faturas", "livre", "Nubank"]);
    assert_eq!(
        valores,
        ["R$ 10.000,00", "R$ 300,00", "R$ 9.700,00", "R$ 4.700,00"]
    );
}

#[test]
fn sem_cartoes_mostra_so_as_tres_linhas() {
    let estado = Estado::novo(Centavos(5_000));
    let linhas = telas::inicio(&estado, hoje());
    assert_eq!(linhas.len(), 3 + 2);
    let texto = linhas.join("\n");
    assert!(texto.contains("na conta"));
    assert!(!texto.contains("Nubank"));
}

#[test]
fn saldo_negativo_usa_o_formato_do_core() {
    let estado = Estado::novo(Centavos(-1));
    let linhas = telas::inicio(&estado, hoje()).join("\n");
    assert!(linhas.contains("-R$ 0,01"));
}
