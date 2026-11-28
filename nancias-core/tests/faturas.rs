use nancias_core::*;

// Porta de referencia-js/tests/faturas.test.js.

fn d(texto: &str) -> Data {
    texto.parse().unwrap()
}

fn m(texto: &str) -> Mes {
    texto.parse().unwrap()
}

fn cartao() -> Cartao {
    Cartao {
        id: "c1".into(),
        nome: "Cartao A".into(),
        limite: Centavos(500000),
        dia_fechamento: 10,
        dia_vencimento: 20,
    }
}

fn cartao_fech(dia_fechamento: u8) -> Cartao {
    Cartao {
        dia_fechamento,
        ..cartao()
    }
}

fn add_cartao(estado: &Estado, c: Cartao) -> Estado {
    estado.adicionar_cartao(c).unwrap()
}

fn entrada(id: &str, data: &str, valor: i64, desc: &str) -> Entrada {
    Entrada {
        id: id.into(),
        data: d(data),
        valor: Centavos(valor),
        descricao: desc.into(),
    }
}

fn gasto(id: &str, data: &str, valor: i64, desc: &str) -> GastoAVista {
    GastoAVista {
        id: id.into(),
        data: d(data),
        valor: Centavos(valor),
        descricao: desc.into(),
    }
}

fn compra(
    id: &str,
    cartao_id: &str,
    data: &str,
    total: i64,
    parcelas: u32,
    desc: &str,
) -> CompraCartao {
    CompraCartao {
        id: id.into(),
        cartao_id: cartao_id.into(),
        data: d(data),
        valor_total: Centavos(total),
        parcelas,
        descricao: desc.into(),
    }
}

#[test]
fn parcelas_atravessam_a_virada_do_ano() {
    let mut estado = Estado::novo(Centavos(0));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-11-15", 40000, 4, "Compra"))
        .unwrap();

    assert_eq!(
        estado.total_da_fatura("c1", m("2026-12")).unwrap(),
        Centavos(10000)
    );
    assert_eq!(
        estado.total_da_fatura("c1", m("2027-01")).unwrap(),
        Centavos(10000)
    );
    assert_eq!(
        estado.total_da_fatura("c1", m("2027-02")).unwrap(),
        Centavos(10000)
    );
    // nova 15 > fechamento 10 => primeira fatura e dezembro
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-11")).unwrap(),
        Centavos(0)
    );
}

#[test]
fn itens_da_fatura_traz_dados_e_ordena_por_data_e_id() {
    let mut estado = Estado::novo(Centavos(0));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("b", "c1", "2026-03-01", 1000, 1, "Segunda"))
        .unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("a", "c1", "2026-03-01", 2000, 1, "Primeira"))
        .unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("c", "c1", "2026-02-05", 500, 1, "Antiga"))
        .unwrap();

    let itens = estado.itens_da_fatura("c1", m("2026-03")).unwrap();
    let ids: Vec<&str> = itens.iter().map(|i| i.compra_id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b"]);
    let item = itens.iter().find(|i| i.compra_id == "a").unwrap();
    assert_eq!(item.descricao, "Primeira");
    assert_eq!(item.data, d("2026-03-01"));
    assert_eq!(item.parcela, 1);
    assert_eq!(item.total_parcelas, 1);
    assert_eq!(item.valor, Centavos(2000));
}

#[test]
fn total_pago_e_restante_da_fatura() {
    let mut estado = Estado::novo(Centavos(100000));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "Compra"))
        .unwrap();
    estado = estado
        .pagar_fatura(
            "pag1",
            "c1",
            m("2026-03"),
            d("2026-03-20"),
            Some(Centavos(10000)),
        )
        .unwrap();

    assert_eq!(
        estado.total_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(30000)
    );
    assert_eq!(
        estado.pago_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(10000)
    );
    assert_eq!(
        estado.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(20000)
    );
}

#[test]
fn status_da_fatura_vazia_paga_fechada_e_aberta() {
    let mut estado = Estado::novo(Centavos(100000));
    estado = add_cartao(&estado, cartao());

    assert_eq!(
        estado
            .status_da_fatura("c1", m("2026-03"), d("2026-03-15"))
            .unwrap(),
        StatusFatura::Vazia
    );

    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "Compra"))
        .unwrap();

    assert_eq!(
        estado
            .status_da_fatura("c1", m("2026-03"), d("2026-03-05"))
            .unwrap(),
        StatusFatura::Aberta
    );
    assert_eq!(
        estado
            .status_da_fatura("c1", m("2026-03"), d("2026-03-11"))
            .unwrap(),
        StatusFatura::Fechada
    );

    estado = estado
        .pagar_fatura("pag1", "c1", m("2026-03"), d("2026-03-20"), None)
        .unwrap();
    assert_eq!(
        estado
            .status_da_fatura("c1", m("2026-03"), d("2026-03-20"))
            .unwrap(),
        StatusFatura::Paga
    );
}

#[test]
fn virada_do_mes_600_em_3x_dia_5_fechamento_10() {
    let mut estado = Estado::novo(Centavos(0));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-05", 60000, 3, "Compra"))
        .unwrap();

    assert_eq!(
        estado.faturas_pendentes("c1", d("2026-03-08")).unwrap(),
        vec![m("2026-03")]
    );
    assert_eq!(
        estado.faturas_pendentes("c1", d("2026-03-12")).unwrap(),
        vec![m("2026-03"), m("2026-04")]
    );

    let r = estado.resumo(d("2026-03-12"));
    let card = &r.cartoes[0];
    assert_eq!(card.pendente_total, Centavos(40000));
    assert_eq!(card.comprometido_futuro, Centavos(20000));
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-04")).unwrap(),
        Centavos(20000)
    );
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-05")).unwrap(),
        Centavos(20000)
    );
}

#[test]
fn faturas_pendentes_nao_inclui_futuras_nem_pagas() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-01-05", 30000, 3, "Compra"))
        .unwrap();
    estado = estado
        .pagar_fatura("pag1", "c1", m("2026-01"), d("2026-01-10"), None)
        .unwrap();

    assert_eq!(
        estado.faturas_pendentes("c1", d("2026-01-15")).unwrap(),
        vec![m("2026-02")]
    );
}

#[test]
fn exemplo_da_ideia_central_1500_200_100_1200() {
    let mut estado = Estado::novo(Centavos(150000));
    estado = add_cartao(
        &estado,
        Cartao {
            id: "cA".into(),
            nome: "A".into(),
            ..cartao()
        },
    );
    estado = add_cartao(&estado, cartao_fech(20).clone_com_id("cB", "B"));
    estado = estado
        .adicionar_compra_cartao(compra("ca", "cA", "2026-03-01", 20000, 1, "A"))
        .unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("cb", "cB", "2026-03-01", 10000, 1, "B"))
        .unwrap();

    let r = estado.resumo(d("2026-03-01"));
    assert_eq!(r.na_conta, Centavos(150000));
    assert_eq!(r.faturas_pendentes_total, Centavos(30000));
    assert_eq!(r.livre, Centavos(120000));
}

#[test]
fn resumo_considera_entradas_gastos_e_pagamentos_na_conta() {
    let mut estado = Estado::novo(Centavos(100000));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_entrada(entrada("e1", "2026-03-01", 50000, "Salario"))
        .unwrap();
    estado = estado
        .adicionar_gasto_a_vista(gasto("g1", "2026-03-02", 20000, "Mercado"))
        .unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "Compra"))
        .unwrap();
    estado = estado
        .pagar_fatura(
            "pag1",
            "c1",
            m("2026-03"),
            d("2026-03-20"),
            Some(Centavos(10000)),
        )
        .unwrap();

    let r = estado.resumo(d("2026-03-20"));
    // 100000 + 50000 - 20000 - 10000 = 120000
    assert_eq!(r.na_conta, Centavos(120000));
    assert_eq!(r.faturas_pendentes_total, Centavos(20000));
    assert_eq!(r.livre, Centavos(100000));
    assert_eq!(r.cartoes[0].limite_usado, Centavos(20000));
    assert_eq!(r.cartoes[0].limite_disponivel, Centavos(480000));
}

#[test]
fn resumo_expoe_pendentes_com_status_e_vencimento() {
    let mut estado = Estado::novo(Centavos(0));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-05", 10000, 1, "Compra"))
        .unwrap();

    let r = estado.resumo(d("2026-03-12"));
    let pendente = &r.cartoes[0].pendentes[0];
    assert_eq!(pendente.mes_fatura, m("2026-03"));
    assert_eq!(pendente.total, Centavos(10000));
    assert_eq!(pendente.restante, Centavos(10000));
    assert_eq!(pendente.status, StatusFatura::Fechada);
    assert_eq!(pendente.vencimento, d("2026-03-20"));
}

#[test]
fn situacao_da_compra_antes_durante_e_depois_de_pagar_3_de_10_faltam_8() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-01-05", 100000, 10, "Compra"))
        .unwrap();

    let s = estado.situacao_da_compra("compra1").unwrap();
    assert_eq!(s.total_parcelas, 10);
    assert_eq!(s.parcela_atual, 1);
    assert_eq!(s.faltam, 10);
    assert_eq!(s.valor_restante, Centavos(100000));

    estado = estado
        .pagar_fatura("p1", "c1", m("2026-01"), d("2026-01-10"), None)
        .unwrap();
    estado = estado
        .pagar_fatura("p2", "c1", m("2026-02"), d("2026-02-10"), None)
        .unwrap();

    let s = estado.situacao_da_compra("compra1").unwrap();
    assert_eq!(s.total_parcelas, 10);
    assert_eq!(s.faltam, 8);
    assert_eq!(s.parcela_atual, 3);
    assert_eq!(s.valor_restante, Centavos(80000));
}

#[test]
fn situacao_da_compra_totalmente_paga_faltam_0_parcela_atual_total() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = add_cartao(&estado, cartao());
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-01-05", 20000, 2, "Compra"))
        .unwrap();
    estado = estado
        .pagar_fatura("p1", "c1", m("2026-01"), d("2026-01-10"), None)
        .unwrap();
    estado = estado
        .pagar_fatura("p2", "c1", m("2026-02"), d("2026-02-10"), None)
        .unwrap();

    let s = estado.situacao_da_compra("compra1").unwrap();
    assert_eq!(s.faltam, 0);
    assert_eq!(s.parcela_atual, 2);
    assert_eq!(s.valor_restante, Centavos(0));
}

#[test]
fn situacao_da_compra_de_id_inexistente_e_erro() {
    let estado = Estado::novo(Centavos(0));
    assert!(matches!(
        estado.situacao_da_compra("nada"),
        Err(Erro::IdInexistente(_))
    ));
}

// helper local: troca id e nome de um cartao base
trait CloneComId {
    fn clone_com_id(&self, id: &str, nome: &str) -> Cartao;
}

impl CloneComId for Cartao {
    fn clone_com_id(&self, id: &str, nome: &str) -> Cartao {
        Cartao {
            id: id.into(),
            nome: nome.into(),
            ..self.clone()
        }
    }
}
