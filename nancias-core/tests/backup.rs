use nancias_core::*;

// Porta de referencia-js/tests/backup.test.js + casos extras do SPEC Rust:
// ids repetidos por colecao, compra/pagamento apontando para cartao inexistente
// e fatura com pago acima do total.

fn d(texto: &str) -> Data {
    texto.parse().unwrap()
}

fn m(texto: &str) -> Mes {
    texto.parse().unwrap()
}

fn estado_completo() -> Estado {
    let mut estado = Estado::novo(Centavos(100000));
    estado = estado
        .adicionar_cartao(Cartao {
            id: "c1".into(),
            nome: "Cartao A".into(),
            limite: Centavos(500000),
            dia_fechamento: 10,
            dia_vencimento: 20,
        })
        .unwrap();
    estado = estado
        .adicionar_entrada(Entrada {
            id: "e1".into(),
            data: d("2026-03-01"),
            valor: Centavos(50000),
            descricao: "Salario".into(),
        })
        .unwrap();
    estado = estado
        .adicionar_gasto_a_vista(GastoAVista {
            id: "g1".into(),
            data: d("2026-03-02"),
            valor: Centavos(20000),
            descricao: "Mercado".into(),
        })
        .unwrap();
    estado = estado
        .adicionar_compra_cartao(CompraCartao {
            id: "compra1".into(),
            cartao_id: "c1".into(),
            data: d("2026-03-01"),
            valor_total: Centavos(30000),
            parcelas: 3,
            descricao: "Compra".into(),
        })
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
    estado
}

#[test]
fn exportar_backup_gera_json_com_versao_1_e_estado() {
    let estado = estado_completo();
    let parsed: serde_json::Value = serde_json::from_str(&exportar_backup(&estado)).unwrap();
    assert_eq!(parsed["versao"], 1);
    let voltou: Estado = serde_json::from_value(parsed["estado"].clone()).unwrap();
    assert_eq!(voltou, estado);
}

#[test]
fn exportar_backup_usa_chaves_camel_case() {
    let texto = exportar_backup(&estado_completo());
    let parsed: serde_json::Value = serde_json::from_str(&texto).unwrap();
    let estado = &parsed["estado"];
    assert!(estado["saldoInicial"].is_number());
    assert!(estado["gastosAVista"].is_array());
    assert!(estado["comprasCartao"].is_array());
    assert!(estado["pagamentosFatura"].is_array());
    assert!(estado["cartoes"][0]["diaFechamento"].is_number());
    assert!(estado["comprasCartao"][0]["cartaoId"].is_string());
    assert!(estado["comprasCartao"][0]["valorTotal"].is_number());
    // Datas e meses viram strings "AAAA-MM-DD" / "AAAA-MM".
    assert_eq!(estado["entradas"][0]["data"], "2026-03-01");
    assert_eq!(estado["pagamentosFatura"][0]["mesFatura"], "2026-03");
}

#[test]
fn backup_ida_e_volta_devolve_estado_igual() {
    let estado = estado_completo();
    let texto = exportar_backup(&estado);
    assert_eq!(importar_backup(&texto).unwrap(), estado);
}

#[test]
fn importar_backup_rejeita_json_quebrado() {
    assert!(matches!(
        importar_backup("{nao json"),
        Err(Erro::BackupInvalido(_))
    ));
    assert!(matches!(importar_backup(""), Err(Erro::BackupInvalido(_))));
}

#[test]
fn importar_backup_rejeita_versao_ausente_ou_desconhecida() {
    let estado = estado_completo();
    let corpo = serde_json::to_string(&estado).unwrap();

    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":2,"estado":{corpo}}}"#)),
        Err(Erro::VersaoDesconhecida(2))
    ));
    assert!(matches!(
        importar_backup(&format!(r#"{{"estado":{corpo}}}"#)),
        Err(Erro::BackupInvalido(_))
    ));
}

#[test]
fn importar_backup_rejeita_versao_que_nao_e_inteiro_positivo() {
    let estado = estado_completo();
    let corpo = serde_json::to_string(&estado).unwrap();
    for versao in ["1.5", "-1", "\"1\"", "null"] {
        assert!(matches!(
            importar_backup(&format!(r#"{{"versao":{versao},"estado":{corpo}}}"#)),
            Err(Erro::BackupInvalido(_))
        ));
    }
}

#[test]
fn importar_backup_rejeita_valores_e_dias_fora_de_faixa() {
    let estado = estado_completo();
    let base = serde_json::to_value(&estado).unwrap();

    let mut valor = base.clone();
    valor["entradas"][0]["valor"] = serde_json::json!(0);
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::ValorInvalido)
    ));

    let mut valor = base.clone();
    valor["comprasCartao"][0]["parcelas"] = serde_json::json!(0);
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::ParcelasInvalidas)
    ));

    let mut valor = base.clone();
    valor["cartoes"][0]["diaFechamento"] = serde_json::json!(0);
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::DiaInvalido)
    ));

    let mut valor = base;
    valor["saldoInicial"] = serde_json::json!(1_000_000_000_001i64);
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::ValorInvalido)
    ));
}

#[test]
fn importar_backup_rejeita_campo_faltando_ou_estrutura_invalida() {
    let estado = estado_completo();
    let mut valor = serde_json::to_value(&estado).unwrap();
    valor.as_object_mut().unwrap().remove("entradas");
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::BackupInvalido(_))
    ));

    let mut valor = serde_json::to_value(&estado).unwrap();
    valor["cartoes"] = serde_json::json!("x");
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::BackupInvalido(_))
    ));
}

#[test]
fn importar_backup_rejeita_data_invalida() {
    let estado = estado_completo();
    let mut valor = serde_json::to_value(&estado).unwrap();
    valor["entradas"][0]["data"] = serde_json::json!("2026-02-30");
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::DataInvalida(_))
    ));
}

#[test]
fn importar_backup_rejeita_id_repetido_por_colecao() {
    let estado = estado_completo();
    let mut valor = serde_json::to_value(&estado).unwrap();
    let primeira = valor["entradas"][0].clone();
    valor["entradas"].as_array_mut().unwrap().push(primeira);
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::IdRepetido(_))
    ));
}

#[test]
fn importar_backup_rejeita_compra_para_cartao_inexistente() {
    let estado = estado_completo();
    let mut valor = serde_json::to_value(&estado).unwrap();
    valor["comprasCartao"][0]["cartaoId"] = serde_json::json!("nao-existe");
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::CartaoInexistente(_))
    ));
}

#[test]
fn importar_backup_rejeita_pagamento_para_cartao_inexistente() {
    let estado = estado_completo();
    let mut valor = serde_json::to_value(&estado).unwrap();
    valor["pagamentosFatura"][0]["cartaoId"] = serde_json::json!("nao-existe");
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::CartaoInexistente(_))
    ));
}

#[test]
fn importar_backup_rejeita_fatura_com_pago_acima_do_total() {
    let mut estado = Estado::novo(Centavos(1000000));
    estado = estado
        .adicionar_cartao(Cartao {
            id: "c1".into(),
            nome: "Cartao A".into(),
            limite: Centavos(500000),
            dia_fechamento: 10,
            dia_vencimento: 20,
        })
        .unwrap();
    estado = estado
        .adicionar_compra_cartao(CompraCartao {
            id: "compra1".into(),
            cartao_id: "c1".into(),
            data: d("2026-03-01"),
            valor_total: Centavos(30000),
            parcelas: 1,
            descricao: "Compra".into(),
        })
        .unwrap();
    estado = estado
        .pagar_fatura("p1", "c1", m("2026-03"), d("2026-03-20"), None)
        .unwrap();

    // Reduz o total da fatura abaixo do que ja foi pago.
    let mut valor = serde_json::to_value(&estado).unwrap();
    valor["comprasCartao"][0]["valorTotal"] = serde_json::json!(10000);
    assert!(matches!(
        importar_backup(&format!(r#"{{"versao":1,"estado":{valor}}}"#)),
        Err(Erro::FaturaPagaAcimaDoTotal)
    ));
}
