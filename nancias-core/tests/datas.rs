use nancias_core::*;

// Porta de referencia-js/tests/datas.test.js + casos extras do SPEC Rust.

fn d(texto: &str) -> Data {
    texto.parse().unwrap()
}

fn m(texto: &str) -> Mes {
    texto.parse().unwrap()
}

fn cartao(dia_fechamento: u8, dia_vencimento: u8) -> Cartao {
    Cartao {
        id: "c1".into(),
        nome: "Cartao A".into(),
        limite: Centavos(500000),
        dia_fechamento,
        dia_vencimento,
    }
}

#[test]
fn ultimo_dia_do_mes_considera_bissexto() {
    assert_eq!(m("2024-02").ultimo_dia(), 29);
    assert_eq!(m("2025-02").ultimo_dia(), 28);
    assert_eq!(m("2026-02").ultimo_dia(), 28);
    assert_eq!(m("2024-04").ultimo_dia(), 30);
    assert_eq!(m("2024-01").ultimo_dia(), 31);
    assert_eq!(m("2000-02").ultimo_dia(), 29);
    assert_eq!(m("1900-02").ultimo_dia(), 28);
}

#[test]
fn somar_meses_vira_o_ano_inclusive_negativo() {
    assert_eq!(m("2026-01").somar(-1), m("2025-12"));
    assert_eq!(m("2026-12").somar(1), m("2027-01"));
    assert_eq!(m("2026-06").somar(12), m("2027-06"));
    assert_eq!(m("2026-03").somar(-15), m("2024-12"));
}

// `somar` devolve `Mes` direto (sem Result); extremos nao podem entrar em
// overflow nem gerar ano fora de 0000..=9999.
#[test]
fn somar_meses_extremos_saturam_sem_panic() {
    assert_eq!(m("2026-01").somar(i32::MAX), m("9999-12"));
    assert_eq!(m("2026-01").somar(i32::MIN), m("0000-01"));
    assert_eq!(m("9999-12").somar(1), m("9999-12"));
}

#[test]
fn data_vencimento_no_ano_limite_nao_entra_em_panic() {
    let c = cartao(20, 10);
    assert_eq!(data_vencimento(m("9999-12"), &c), d("9999-12-10"));
}

#[test]
fn data_fechamento_limita_ao_ultimo_dia_do_mes() {
    let c = cartao(31, 10);
    assert_eq!(data_fechamento(m("2026-02"), &c), d("2026-02-28"));
    assert_eq!(data_fechamento(m("2024-02"), &c), d("2024-02-29"));
    assert_eq!(data_fechamento(m("2026-01"), &c), d("2026-01-31"));
}

#[test]
fn data_vencimento_mesmo_mes_se_dia_vencimento_maior() {
    let c = cartao(5, 20);
    assert_eq!(data_vencimento(m("2026-03"), &c), d("2026-03-20"));
}

#[test]
fn data_vencimento_mes_seguinte_se_dia_vencimento_menor_ou_igual() {
    let c = cartao(20, 10);
    assert_eq!(data_vencimento(m("2026-01"), &c), d("2026-02-10"));
    assert_eq!(data_vencimento(m("2026-12"), &c), d("2027-01-10"));
}

#[test]
fn data_vencimento_limita_o_dia_ao_ultimo_do_mes() {
    let c = cartao(1, 31);
    assert_eq!(data_vencimento(m("2026-04"), &c), d("2026-04-30"));
}

#[test]
fn mes_da_fatura_compra_no_dia_do_fechamento_fica_no_mes() {
    let c = cartao(10, 20);
    assert_eq!(mes_da_fatura(d("2026-03-10"), &c), m("2026-03"));
    assert_eq!(mes_da_fatura(d("2026-03-11"), &c), m("2026-04"));
    assert_eq!(mes_da_fatura(d("2026-03-09"), &c), m("2026-03"));
}

#[test]
fn mes_da_fatura_com_fechamento_31_em_fevereiro() {
    let c = cartao(31, 10);
    assert_eq!(mes_da_fatura(d("2026-02-28"), &c), m("2026-02"));
    assert_eq!(mes_da_fatura(d("2026-03-01"), &c), m("2026-03"));
    assert_eq!(mes_da_fatura(d("2024-02-29"), &c), m("2024-02"));
}

#[test]
fn mes_fatura_aberta_equivale_a_mes_da_fatura_de_hoje() {
    let c = cartao(10, 20);
    assert_eq!(mes_fatura_aberta(&c, d("2026-06-08")), m("2026-06"));
    assert_eq!(mes_fatura_aberta(&c, d("2026-06-12")), m("2026-07"));
}

// Cartao com campos publicos pode vir de JSON com dia invalido; as funcoes de
// data nao podem entrar em panic, apenas limitar o dia ao mes.
#[test]
fn dias_invalidos_no_cartao_nao_entram_em_panic() {
    let c = cartao(0, 0);
    assert_eq!(data_fechamento(m("2026-03"), &c), d("2026-03-01"));
    assert_eq!(data_vencimento(m("2026-03"), &c), d("2026-04-01"));
    assert_eq!(mes_da_fatura(d("2026-03-01"), &c), m("2026-04"));
}

#[test]
fn data_novo_rejeita_datas_e_meses_invalidos() {
    assert!(matches!(
        Data::novo(2026, 2, 30),
        Err(Erro::DataInvalida(_))
    ));
    assert!(matches!(
        Data::novo(2026, 13, 1),
        Err(Erro::DataInvalida(_))
    ));
    assert!(matches!(Data::novo(2026, 1, 0), Err(Erro::DataInvalida(_))));
    assert!(matches!(Mes::novo(2026, 13), Err(Erro::MesInvalido(_))));
    // 2024-02-29 e bissexto valido.
    assert!(Data::novo(2024, 2, 29).is_ok());
}

#[test]
fn from_str_rejeita_formatos_invalidos() {
    assert!(matches!(
        "2026-02-30".parse::<Data>(),
        Err(Erro::DataInvalida(_))
    ));
    assert!(matches!(
        "2026-13-01".parse::<Data>(),
        Err(Erro::DataInvalida(_))
    ));
    assert!(matches!(
        "2026-1-1".parse::<Data>(),
        Err(Erro::DataInvalida(_))
    ));
    assert!(matches!(
        "2026-13".parse::<Mes>(),
        Err(Erro::MesInvalido(_))
    ));
    assert!(matches!("2026-1".parse::<Mes>(), Err(Erro::MesInvalido(_))));
    assert!("2024-02-29".parse::<Data>().is_ok());
}

#[test]
fn ano_fora_de_quatro_digitos_e_invalido() {
    assert!(matches!(
        Data::novo(10000, 1, 1),
        Err(Erro::DataInvalida(_))
    ));
    assert!(matches!(Data::novo(-1, 1, 1), Err(Erro::DataInvalida(_))));
    assert!(matches!(Mes::novo(10000, 1), Err(Erro::MesInvalido(_))));
    assert!(matches!(Mes::novo(-1, 1), Err(Erro::MesInvalido(_))));
}

#[test]
fn display_e_round_trip_de_data_e_mes() {
    assert_eq!(d("2026-03-05").to_string(), "2026-03-05");
    assert_eq!(m("2026-03").to_string(), "2026-03");
    assert_eq!(d("2026-03-05").ano(), 2026);
    assert_eq!(d("2026-03-05").mes_do_ano(), 3);
    assert_eq!(d("2026-03-05").dia(), 5);
    assert_eq!(d("2026-03-05").mes(), m("2026-03"));
}
