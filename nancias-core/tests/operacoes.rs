use nancias_core::*;

// Porta de referencia-js/tests/operacoes.test.js, adaptando a API Rust:
// - editar recebe a entidade inteira (nao campos parciais);
// - `editarLancamento(tipo,...)` vira um metodo por tipo;
// - tipo invalido e data invalida nao existem no sistema de tipos.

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

fn cartao_id(id: &str) -> Cartao {
    Cartao {
        id: id.into(),
        ..cartao()
    }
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
fn estado_vazio_e_definir_saldo_inicial() {
    let vazio = Estado::novo(Centavos(0));
    assert_eq!(vazio.saldo_inicial, Centavos(0));
    assert!(vazio.cartoes.is_empty());
    let com_saldo = vazio.definir_saldo_inicial(Centavos(12345));
    assert_eq!(com_saldo.saldo_inicial, Centavos(12345));
    assert_eq!(vazio.saldo_inicial, Centavos(0));
}

#[test]
fn validacoes_de_cartao() {
    let estado = Estado::novo(Centavos(0));
    assert!(matches!(
        estado.adicionar_cartao(Cartao {
            nome: "".into(),
            ..cartao()
        }),
        Err(Erro::NomeVazio)
    ));
    assert!(matches!(
        estado.adicionar_cartao(Cartao {
            limite: Centavos(-1),
            ..cartao()
        }),
        Err(Erro::ValorInvalido)
    ));
    assert!(matches!(
        estado.adicionar_cartao(Cartao {
            dia_fechamento: 0,
            ..cartao()
        }),
        Err(Erro::DiaInvalido)
    ));
    assert!(matches!(
        estado.adicionar_cartao(Cartao {
            dia_vencimento: 32,
            ..cartao()
        }),
        Err(Erro::DiaInvalido)
    ));
    let estado = estado.adicionar_cartao(cartao()).unwrap();
    assert_eq!(estado.cartoes.len(), 1);
}

#[test]
fn editar_cartao_preserva_id_e_aplica_campos() {
    let estado = Estado::novo(Centavos(0))
        .adicionar_cartao(cartao())
        .unwrap();
    let editado = Cartao {
        nome: "Novo".into(),
        dia_fechamento: 15,
        ..cartao()
    };
    let estado = estado.editar_cartao(editado).unwrap();
    assert_eq!(estado.cartoes[0].id, "c1");
    assert_eq!(estado.cartoes[0].nome, "Novo");
    assert_eq!(estado.cartoes[0].dia_fechamento, 15);
    assert_eq!(estado.cartoes[0].limite, Centavos(500000));
    assert!(matches!(
        estado.editar_cartao(Cartao {
            id: "x".into(),
            nome: "Z".into(),
            ..cartao()
        }),
        Err(Erro::CartaoInexistente(_))
    ));
}

#[test]
fn remover_cartao_sem_lancamentos_ok_com_compras_erro() {
    let estado = Estado::novo(Centavos(0))
        .adicionar_cartao(cartao())
        .unwrap();
    let removido = estado.remover_cartao("c1").unwrap();
    assert!(removido.cartoes.is_empty());

    let estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 10000, 1, "X"))
        .unwrap();
    assert!(matches!(
        estado.remover_cartao("c1"),
        Err(Erro::CartaoEmUso(_))
    ));
}

#[test]
fn remover_cartao_com_pagamentos_erro() {
    // Estado montado direto: compra removida, mas o pagamento permanece.
    let estado = Estado {
        saldo_inicial: Centavos(100000),
        cartoes: vec![cartao()],
        entradas: vec![],
        gastos_a_vista: vec![],
        compras_cartao: vec![],
        pagamentos_fatura: vec![PagamentoFatura {
            id: "p1".into(),
            cartao_id: "c1".into(),
            mes_fatura: m("2026-03"),
            data: d("2026-03-20"),
            valor: Centavos(10000),
        }],
    };
    assert!(matches!(
        estado.remover_cartao("c1"),
        Err(Erro::CartaoEmUso(_))
    ));
}

#[test]
fn adicionar_compra_valida_cartao_parcelas_e_valor() {
    let estado = Estado::novo(Centavos(0))
        .adicionar_cartao(cartao())
        .unwrap();
    let base = compra("compra1", "c1", "2026-03-01", 10000, 1, "X");

    assert!(matches!(
        estado.adicionar_compra_cartao(CompraCartao {
            cartao_id: "zzz".into(),
            ..base.clone()
        }),
        Err(Erro::CartaoInexistente(_))
    ));
    assert!(matches!(
        estado.adicionar_compra_cartao(CompraCartao {
            parcelas: 0,
            ..base.clone()
        }),
        Err(Erro::ParcelasInvalidas)
    ));
    assert!(matches!(
        estado.adicionar_compra_cartao(CompraCartao {
            parcelas: 61,
            ..base.clone()
        }),
        Err(Erro::ParcelasInvalidas)
    ));
    assert!(matches!(
        estado.adicionar_compra_cartao(CompraCartao {
            valor_total: Centavos(0),
            ..base.clone()
        }),
        Err(Erro::ValorInvalido)
    ));
    // Compra acima do limite e aceita.
    let grande = estado
        .adicionar_compra_cartao(CompraCartao {
            valor_total: Centavos(1000000),
            ..base
        })
        .unwrap();
    assert_eq!(grande.compras_cartao.len(), 1);
}

#[test]
fn id_repetido_e_erro() {
    let estado = Estado::novo(Centavos(0))
        .adicionar_cartao(cartao())
        .unwrap();
    assert!(matches!(
        estado.adicionar_cartao(cartao()),
        Err(Erro::IdRepetido(_))
    ));
}

#[test]
fn pagamento_total_parcial_maior_que_restante_e_pagar_duas_vezes() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "X"))
        .unwrap();

    // Parcial
    let parcial = estado
        .pagar_fatura(
            "p1",
            "c1",
            m("2026-03"),
            d("2026-03-15"),
            Some(Centavos(10000)),
        )
        .unwrap();
    assert_eq!(
        parcial.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(20000)
    );

    // Maior que o restante
    assert!(matches!(
        parcial.pagar_fatura(
            "p2",
            "c1",
            m("2026-03"),
            d("2026-03-15"),
            Some(Centavos(30000))
        ),
        Err(Erro::PagamentoAcimaDoRestante)
    ));

    // Omitido paga o restante
    let total = parcial
        .pagar_fatura("p2", "c1", m("2026-03"), d("2026-03-15"), None)
        .unwrap();
    assert_eq!(
        total.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(0)
    );

    // Pagar de novo e erro
    assert!(matches!(
        total.pagar_fatura("p3", "c1", m("2026-03"), d("2026-03-15"), None),
        Err(Erro::FaturaJaPaga)
    ));
}

#[test]
fn pagar_fatura_vazia_e_erro() {
    let estado = Estado::novo(Centavos(1000000))
        .adicionar_cartao(cartao())
        .unwrap();
    assert!(matches!(
        estado.pagar_fatura("p1", "c1", m("2026-03"), d("2026-03-15"), None),
        Err(Erro::FaturaVazia)
    ));
}

#[test]
fn pagar_tira_da_conta_e_nao_conta_duas_vezes() {
    let mut estado = Estado::novo(Centavos(100000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "X"))
        .unwrap();

    let r = estado.resumo(d("2026-03-05"));
    assert_eq!(r.na_conta, Centavos(100000));
    assert_eq!(r.faturas_pendentes_total, Centavos(30000));
    assert_eq!(r.livre, Centavos(70000));

    let estado = estado
        .pagar_fatura("p1", "c1", m("2026-03"), d("2026-03-20"), None)
        .unwrap();
    let r = estado.resumo(d("2026-03-20"));
    assert_eq!(r.na_conta, Centavos(70000));
    assert_eq!(r.faturas_pendentes_total, Centavos(0));
    assert_eq!(r.livre, Centavos(70000));
}

#[test]
fn editar_valor_ou_parcelas_da_compra_recalcula_faturas_e_resumo() {
    let mut estado = Estado::novo(Centavos(0))
        .adicionar_cartao(cartao())
        .unwrap();
    let original = compra("compra1", "c1", "2026-03-01", 30000, 1, "X");
    estado = estado.adicionar_compra_cartao(original.clone()).unwrap();
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(30000)
    );

    let editada = CompraCartao {
        valor_total: Centavos(60000),
        parcelas: 3,
        ..original
    };
    estado = estado.editar_compra_cartao(editada).unwrap();
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(20000)
    );
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-04")).unwrap(),
        Centavos(20000)
    );
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-05")).unwrap(),
        Centavos(20000)
    );
    let r = estado.resumo(d("2026-03-05"));
    assert_eq!(r.cartoes[0].limite_usado, Centavos(60000));
}

#[test]
fn editar_compra_nao_pode_deixar_fatura_paga_acima_do_novo_total() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    let original = compra("compra1", "c1", "2026-03-01", 30000, 1, "X");
    estado = estado.adicionar_compra_cartao(original.clone()).unwrap();
    estado = estado
        .pagar_fatura(
            "p1",
            "c1",
            m("2026-03"),
            d("2026-03-20"),
            Some(Centavos(30000)),
        )
        .unwrap();

    // Reduzir o total abaixo do ja pago deve ser rejeitado.
    assert!(matches!(
        estado.editar_compra_cartao(CompraCartao {
            valor_total: Centavos(10000),
            ..original.clone()
        }),
        Err(Erro::FaturaPagaAcimaDoTotal)
    ));

    // Aumentar o total continua permitido.
    let estado = estado
        .editar_compra_cartao(CompraCartao {
            valor_total: Centavos(40000),
            ..original
        })
        .unwrap();
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(40000)
    );
    assert_eq!(
        estado.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(10000)
    );
}

#[test]
fn editar_lancamento_de_id_inexistente_e_erro() {
    let estado = Estado::novo(Centavos(0));
    assert!(matches!(
        estado.editar_entrada(entrada("x", "2026-03-01", 10, "")),
        Err(Erro::IdInexistente(_))
    ));
}

#[test]
fn editar_e_remover_entrada_e_gasto_a_vista() {
    let mut estado = Estado::novo(Centavos(0));
    estado = estado
        .adicionar_entrada(entrada("e1", "2026-03-01", 10000, "Sal"))
        .unwrap();
    estado = estado
        .adicionar_gasto_a_vista(gasto("g1", "2026-03-02", 5000, "Merc"))
        .unwrap();

    estado = estado
        .editar_entrada(entrada("e1", "2026-03-01", 20000, "Sal"))
        .unwrap();
    assert_eq!(estado.entradas[0].valor, Centavos(20000));
    estado = estado
        .editar_gasto_a_vista(gasto("g1", "2026-03-02", 5000, "Feira"))
        .unwrap();
    assert_eq!(estado.gastos_a_vista[0].descricao, "Feira");

    estado = estado
        .remover_lancamento(TipoLancamento::Entrada, "e1")
        .unwrap();
    assert!(estado.entradas.is_empty());
    estado = estado
        .remover_lancamento(TipoLancamento::AVista, "g1")
        .unwrap();
    assert!(estado.gastos_a_vista.is_empty());
}

#[test]
fn editar_pagamento_respeitando_o_restante() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "X"))
        .unwrap();
    estado = estado
        .pagar_fatura(
            "p1",
            "c1",
            m("2026-03"),
            d("2026-03-20"),
            Some(Centavos(10000)),
        )
        .unwrap();

    let p = PagamentoFatura {
        id: "p1".into(),
        cartao_id: "c1".into(),
        mes_fatura: m("2026-03"),
        data: d("2026-03-20"),
        valor: Centavos(30000),
    };
    let estado = estado.editar_pagamento(p.clone()).unwrap();
    assert_eq!(
        estado.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(0)
    );

    let acima = PagamentoFatura {
        valor: Centavos(30001),
        ..p
    };
    assert!(matches!(
        estado.editar_pagamento(acima),
        Err(Erro::PagamentoAcimaDoRestante)
    ));
}

#[test]
fn remover_compra_que_deixaria_fatura_paga_acima_do_total() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "X"))
        .unwrap();
    estado = estado
        .pagar_fatura("p1", "c1", m("2026-03"), d("2026-03-20"), None)
        .unwrap();

    assert!(matches!(
        estado.remover_lancamento(TipoLancamento::Compra, "compra1"),
        Err(Erro::FaturaPagaAcimaDoTotal)
    ));
}

#[test]
fn trocar_cartao_da_compra_segue_a_regra_de_superpagamento() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado.adicionar_cartao(cartao_id("c2")).unwrap();
    let original = compra("compra1", "c1", "2026-03-01", 30000, 1, "X");
    estado = estado.adicionar_compra_cartao(original.clone()).unwrap();
    estado = estado
        .pagar_fatura("p1", "c1", m("2026-03"), d("2026-03-20"), None)
        .unwrap();

    // Mover a compra paga para outro cartao deixaria a fatura de c1 superpaga.
    assert!(matches!(
        estado.editar_compra_cartao(CompraCartao {
            cartao_id: "c2".into(),
            ..original
        }),
        Err(Erro::FaturaPagaAcimaDoTotal)
    ));
}

#[test]
fn trocar_cartao_da_compra_sem_pagamento_e_permitido() {
    let mut estado = Estado::novo(Centavos(0));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado.adicionar_cartao(cartao_id("c2")).unwrap();
    let original = compra("compra1", "c1", "2026-03-01", 30000, 1, "X");
    estado = estado.adicionar_compra_cartao(original.clone()).unwrap();

    let estado = estado
        .editar_compra_cartao(CompraCartao {
            cartao_id: "c2".into(),
            ..original
        })
        .unwrap();
    assert_eq!(
        estado.total_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(0)
    );
    assert_eq!(
        estado.total_da_fatura("c2", m("2026-03")).unwrap(),
        Centavos(30000)
    );
}

// SPEC JS: removerLancamento aceita tipo "pagamento" e "Id inexistente e erro"
// vale para editar e remover.
#[test]
fn remover_pagamento_devolve_o_restante_e_remover_id_inexistente_e_erro() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "X"))
        .unwrap();
    estado = estado
        .pagar_fatura("p1", "c1", m("2026-03"), d("2026-03-20"), None)
        .unwrap();
    assert_eq!(
        estado.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(0)
    );

    let estado = estado
        .remover_lancamento(TipoLancamento::Pagamento, "p1")
        .unwrap();
    assert!(estado.pagamentos_fatura.is_empty());
    assert_eq!(
        estado.restante_da_fatura("c1", m("2026-03")).unwrap(),
        Centavos(30000)
    );

    for tipo in [
        TipoLancamento::Entrada,
        TipoLancamento::AVista,
        TipoLancamento::Compra,
        TipoLancamento::Pagamento,
    ] {
        assert!(matches!(
            estado.remover_lancamento(tipo, "nada"),
            Err(Erro::IdInexistente(_))
        ));
    }
}

// SPEC JS (convenções): ID repetido e erro, inclusive o id criado por pagarFatura.
#[test]
fn pagar_fatura_com_id_repetido_e_erro() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado.adicionar_cartao(cartao()).unwrap();
    estado = estado
        .adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 30000, 1, "X"))
        .unwrap();
    estado = estado
        .pagar_fatura(
            "p1",
            "c1",
            m("2026-03"),
            d("2026-03-20"),
            Some(Centavos(10000)),
        )
        .unwrap();
    assert!(matches!(
        estado.pagar_fatura(
            "p1",
            "c1",
            m("2026-03"),
            d("2026-03-21"),
            Some(Centavos(10000))
        ),
        Err(Erro::IdRepetido(_))
    ));
}

#[test]
fn imutabilidade_estado_de_entrada_nao_muda() {
    let inicial = Estado::novo(Centavos(100000))
        .adicionar_cartao(cartao())
        .unwrap();
    let foto = inicial.clone();

    let _ = inicial.adicionar_entrada(entrada("e1", "2026-03-01", 10000, "Sal"));
    let _ = inicial.adicionar_gasto_a_vista(gasto("g1", "2026-03-01", 5000, "G"));
    let _ = inicial.adicionar_compra_cartao(compra("compra1", "c1", "2026-03-01", 10000, 2, "C"));
    let _ = inicial.editar_cartao(Cartao {
        nome: "Mudou".into(),
        ..cartao()
    });
    let _ = inicial.remover_cartao("c1");
    let _ = inicial.resumo(d("2026-03-05"));

    assert_eq!(inicial, foto);
}
