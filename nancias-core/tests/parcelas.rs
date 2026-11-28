use nancias_core::*;

// Porta de referencia-js/tests/parcelas.test.js.
// `n` e u32 em Rust, entao os casos JS de n negativo/fracionario viram o caso n == 0.

#[test]
fn dividir_parcelas_com_resto_distribui_1_centavo_nas_primeiras() {
    assert_eq!(
        dividir_parcelas(Centavos(10000), 3).unwrap(),
        vec![Centavos(3334), Centavos(3333), Centavos(3333)]
    );
    assert_eq!(
        dividir_parcelas(Centavos(100), 3).unwrap(),
        vec![Centavos(34), Centavos(33), Centavos(33)]
    );
}

#[test]
fn dividir_parcelas_sem_resto_divide_igual() {
    assert_eq!(
        dividir_parcelas(Centavos(900), 3).unwrap(),
        vec![Centavos(300), Centavos(300), Centavos(300)]
    );
    assert_eq!(
        dividir_parcelas(Centavos(10000), 1).unwrap(),
        vec![Centavos(10000)]
    );
}

#[test]
fn dividir_parcelas_sempre_soma_o_total() {
    for total in [1i64, 7, 999, 12345] {
        for n in [1u32, 2, 3, 7, 12] {
            let partes = dividir_parcelas(Centavos(total), n).unwrap();
            assert_eq!(partes.len() as u32, n);
            let soma: i64 = partes.iter().map(|c| c.0).sum();
            assert_eq!(soma, total);
        }
    }
}

#[test]
fn dividir_parcelas_rejeita_entradas_invalidas() {
    assert!(matches!(
        dividir_parcelas(Centavos(100), 0),
        Err(Erro::ParcelasInvalidas)
    ));
    assert!(matches!(
        dividir_parcelas(Centavos(-100), 2),
        Err(Erro::ValorInvalido)
    ));
    assert!(matches!(
        dividir_parcelas(Centavos(LIMITE_VALOR + 1), 2),
        Err(Erro::ValorInvalido)
    ));
}
