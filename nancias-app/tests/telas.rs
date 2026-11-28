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
    assert!(
        larguras.windows(2).all(|par| par[0] == par[1]),
        "{larguras:?}"
    );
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
    // Coluna (0-based, contada em caracteres) onde cada valor termina.
    let mut fim_dos_valores = Vec::new();
    for linha in corpo {
        let interno = linha
            .strip_prefix("│ ")
            .and_then(|l| l.strip_suffix(" │"))
            .expect("linha do corpo com molduras");
        // O valor comeca no primeiro `R$`, incluindo um `-` de sinal logo antes.
        let corte = interno.find("R$").expect("linha com valor em BRL");
        let inicio = if interno[..corte].ends_with('-') {
            corte - 1
        } else {
            corte
        };
        let valor = interno[inicio..].trim_start();
        rotulos.push(interno[..inicio].trim_end().to_string());
        valores.push(valor.to_string());
        fim_dos_valores.push(interno[..inicio].chars().count() + valor.chars().count());
    }

    assert_eq!(rotulos, ["na conta", "faturas", "livre", "Nubank"]);
    assert_eq!(
        valores,
        ["R$ 10.000,00", "R$ 300,00", "R$ 9.700,00", "R$ 4.700,00"]
    );
    // Alinhados a direita: todo valor termina na mesma coluna, apesar dos
    // tamanhos diferentes ("R$ 300,00" e mais curto que "R$ 10.000,00").
    assert!(
        fim_dos_valores.windows(2).all(|par| par[0] == par[1]),
        "{fim_dos_valores:?}"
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

/// Conteudo de uma linha do corpo (molduras `│ ` de um lado e ` │` do outro).
fn interno_da(linha: &str) -> Option<&str> {
    linha.strip_prefix("│ ")?.strip_suffix(" │")
}

/// Pares (rotulo, valor) das linhas do corpo, na mesma ordem do quadro.
fn pares_de_linhas(linhas: &[String]) -> Vec<(&str, &str)> {
    let corpo = &linhas[1..linhas.len() - 1];
    corpo
        .iter()
        .map(|linha| {
            let interno = interno_da(linha).expect("linha do corpo com molduras");
            let corte = interno.find("R$").expect("linha com valor em BRL");
            (interno[..corte].trim_end(), interno[corte..].trim_start())
        })
        .collect()
}

#[test]
fn dois_cartoes_ganham_uma_linha_cada_na_ordem_do_estado() {
    let nu = Cartao {
        id: "nu".into(),
        nome: "Nubank".into(),
        limite: Centavos(500_000),
        dia_fechamento: 20,
        dia_vencimento: 28,
    };
    let itau = Cartao {
        id: "itau".into(),
        nome: "Itau".into(),
        limite: Centavos(300_000),
        dia_fechamento: 25,
        dia_vencimento: 5,
    };
    let estado = Estado::novo(Centavos(100_000))
        .adicionar_cartao(nu)
        .unwrap()
        .adicionar_cartao(itau)
        .unwrap();

    let linhas = telas::inicio(&estado, hoje());
    assert_eq!(linhas.len(), 3 + 2 + 2);

    let rotulos: Vec<&str> = pares_de_linhas(&linhas)
        .iter()
        .map(|(rotulo, _)| *rotulo)
        .collect();
    assert_eq!(rotulos, ["na conta", "faturas", "livre", "Nubank", "Itau"]);

    let valores: Vec<&str> = pares_de_linhas(&linhas)
        .iter()
        .map(|(_, valor)| *valor)
        .collect();
    assert_eq!(
        valores,
        [
            "R$ 1.000,00",
            "R$ 0,00",
            "R$ 1.000,00",
            "R$ 5.000,00",
            "R$ 3.000,00"
        ]
    );
}

#[test]
fn valores_de_larguras_diferentes_terminam_na_mesma_coluna() {
    let linhas = telas::inicio(&estado_com_cartao(), hoje());

    // Largura do rotulo = 8 ("na conta"); largura do valor = 12 ("R$ 10.000,00").
    assert_eq!(
        linhas[1..linhas.len() - 1],
        [
            "│ na conta  R$ 10.000,00 │",
            "│ faturas      R$ 300,00 │",
            "│ livre      R$ 9.700,00 │",
            "│ Nubank     R$ 4.700,00 │",
        ][..]
    );
}

#[test]
fn valor_grande_ultrapassa_o_minimo_e_a_moldura_acompanha() {
    // R$ 1.234.567,89 ocupa 15 colunas, alem da largura minima (10).
    let estado = Estado::novo(Centavos(123_456_789));
    let linhas = telas::inicio(&estado, hoje());

    let interno = 8 + 15 + 4; // maior rotulo + maior valor + espacamentos
    let borda = "─".repeat(interno);
    assert_eq!(linhas[0], format!("┌{borda}┐"), "{:?}", linhas[0]);
    assert_eq!(
        linhas.last().map(String::as_str),
        Some(&*format!("└{borda}┘"))
    );

    let largura_da_borda = linhas[0].chars().count();
    for linha in &linhas[1..linhas.len() - 1] {
        assert_eq!(linha.chars().count(), largura_da_borda, "{linha:?}");
    }
    // O maior valor fica sem espaco a esquerda, encostado na moldura direita.
    assert!(linhas[1].ends_with("R$ 1.234.567,89 │"), "{:?}", linhas[1]);
}

#[test]
fn quadro_minimo_com_rotulos_e_valores_curto() {
    // R$ 50,00 (8 colunas) fica abaixo da largura minima de valor (10).
    let estado = Estado::novo(Centavos(5_000));
    let linhas = telas::inicio(&estado, hoje());

    let interno = 8 + 10 + 4; // minimos: maior rotulo (8) + maior valor (10)
    let borda = "─".repeat(interno);
    assert_eq!(linhas[0], format!("┌{borda}┐"), "{:?}", linhas[0]);
    assert_eq!(
        linhas[1..linhas.len() - 1],
        [
            "│ na conta    R$ 50,00 │",
            "│ faturas      R$ 0,00 │",
            "│ livre       R$ 50,00 │",
        ][..]
    );
    assert_eq!(
        linhas.last().map(String::as_str),
        Some(&*format!("└{borda}┘"))
    );
}

#[test]
fn rotulo_largo_estica_a_coluna_e_a_moldura_acompanha() {
    // "Cartao Roxo" tem 11 colunas, acima do minimo de rotulo (8).
    let cartao = Cartao {
        id: "roxo".into(),
        nome: "Cartao Roxo".into(),
        limite: Centavos(200_000),
        dia_fechamento: 10,
        dia_vencimento: 17,
    };
    let estado = Estado::novo(Centavos(100_000))
        .adicionar_cartao(cartao)
        .unwrap();
    let linhas = telas::inicio(&estado, hoje());

    // Rotulo = 11 ("Cartao Roxo"), valor = 11 ("R$ 2.000,00").
    let interno = 11 + 11 + 4;
    let borda = "─".repeat(interno);
    let largura_da_borda = interno + 2;

    assert_eq!(linhas[0], format!("┌{borda}┐"), "{:?}", linhas[0]);
    for linha in &linhas[1..linhas.len() - 1] {
        assert_eq!(linha.chars().count(), largura_da_borda, "{linha:?}");
    }
    assert_eq!(linhas[4], "│ Cartao Roxo  R$ 2.000,00 │");
}
