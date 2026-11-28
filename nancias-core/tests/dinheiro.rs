use nancias_core::*;

// Porta de referencia-js/tests/dinheiro.test.js.
// A API Rust so aceita Centavos(i64), entao os casos JS de "nao inteiro" nao
// existem; no lugar testamos o limite de valor (10^12 centavos).

#[test]
fn formatar_brl_positivos_com_ponto_de_milhar_e_virgula() {
    assert_eq!(formatar_brl(Centavos(123456)), "R$ 1.234,56");
    assert_eq!(formatar_brl(Centavos(100)), "R$ 1,00");
    assert_eq!(formatar_brl(Centavos(0)), "R$ 0,00");
    assert_eq!(formatar_brl(Centavos(123456789)), "R$ 1.234.567,89");
}

#[test]
fn formatar_brl_usa_espaco_comum_e_trata_negativos() {
    assert_eq!(formatar_brl(Centavos(-100)), "-R$ 1,00");
    assert_eq!(formatar_brl(Centavos(-123456)), "-R$ 1.234,56");
    assert!(!formatar_brl(Centavos(100)).contains('\u{00a0}'));
}

#[test]
fn ler_brl_aceita_os_formatos_do_spec() {
    assert_eq!(ler_brl("1.234,56").unwrap(), Centavos(123456));
    assert_eq!(ler_brl("1234,56").unwrap(), Centavos(123456));
    assert_eq!(ler_brl("12,5").unwrap(), Centavos(1250));
    assert_eq!(ler_brl("12").unwrap(), Centavos(1200));
    assert_eq!(ler_brl("R$ 12,00").unwrap(), Centavos(1200));
    assert_eq!(ler_brl("0").unwrap(), Centavos(0));
    assert_eq!(ler_brl("1.000").unwrap(), Centavos(100000));
}

#[test]
fn ler_brl_rejeita_entradas_invalidas() {
    assert!(matches!(ler_brl(""), Err(Erro::MoedaInvalida(_))));
    assert!(matches!(ler_brl("   "), Err(Erro::MoedaInvalida(_))));
    assert!(matches!(ler_brl("-1,00"), Err(Erro::MoedaInvalida(_))));
    assert!(matches!(ler_brl("abc"), Err(Erro::MoedaInvalida(_))));
    assert!(matches!(ler_brl("12,345"), Err(Erro::MoedaInvalida(_))));
    assert!(matches!(ler_brl("R$ "), Err(Erro::MoedaInvalida(_))));
}

#[test]
fn ler_brl_rejeita_valor_acima_do_limite() {
    // 10^12 centavos + 1 -> ValorInvalido.
    assert!(matches!(
        ler_brl("10.000.000.000,01"),
        Err(Erro::ValorInvalido)
    ));
}
