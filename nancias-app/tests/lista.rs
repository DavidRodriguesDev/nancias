//! Lista de lancamentos e cartoes: numeracao, selecao e remocao com
//! confirmacao. A lista mostra tudo na ordem das colecoes do core; o numero
//! escolhido e o indice nessa mesma ordem.

use nancias_app::navegacao::{Acao, Comando, Modo, Sessao};
use nancias_app::telas::{self, Alvo};
use nancias_core::{
    Cartao, Centavos, CompraCartao, Data, Entrada, Estado, GastoAVista, Mes, PagamentoFatura,
};

fn hoje() -> Data {
    Data::novo(2026, 11, 15).unwrap()
}

fn data(ano: i32, mes: u8, dia: u8) -> Data {
    Data::novo(ano, mes, dia).unwrap()
}

/// Estado com uma entrada, um gasto a vista, uma compra, um pagamento e um
/// cartao "nu" referenciado pela compra e pelo pagamento.
fn estado_cheio() -> Estado {
    Estado {
        saldo_inicial: Centavos(1_000_000),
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
            descricao: "geladeira".into(),
        }],
        pagamentos_fatura: vec![PagamentoFatura {
            id: "p1".into(),
            cartao_id: "nu".into(),
            mes_fatura: Mes::novo(2026, 11).unwrap(),
            data: data(2026, 11, 28),
            valor: Centavos(30_000),
        }],
    }
}

fn sessao_na_lista(estado: Estado) -> Sessao {
    let mut sessao = Sessao::novo(estado, hoje());
    sessao.executa(Acao::Comando(Comando::Lancamentos));
    sessao
}

fn digita(sessao: &mut Sessao, numero: usize) {
    for c in numero.to_string().chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
}

#[test]
fn comando_lancamentos_abre_a_lista() {
    let sessao = sessao_na_lista(estado_cheio());
    assert_eq!(
        sessao.modo,
        Modo::Lista {
            selecao: String::new()
        }
    );
    let texto = sessao.linhas().join("\n");
    assert!(texto.contains("salario"));
    assert!(texto.contains("geladeira"));
    assert!(texto.contains("Nubank"));
    assert!(texto.contains("Itau"));
}

#[test]
fn selecionaveis_seguem_a_ordem_dos_lancamentos_e_depois_dos_cartoes() {
    let alvos = telas::selecionaveis(&estado_cheio());
    let ids: Vec<&str> = alvos
        .iter()
        .map(|a| match a {
            Alvo::Lancamento(item) => item.id.as_str(),
            Alvo::Cartao { id, .. } => id.as_str(),
        })
        .collect();
    assert_eq!(ids, ["e1", "g1", "c1", "p1", "nu", "itau"]);
}

#[test]
fn numero_mais_confirmar_abre_a_confirmacao_do_item() {
    let mut sessao = sessao_na_lista(estado_cheio());
    digita(&mut sessao, 2); // g1, gasto a vista
    sessao.executa(Acao::Confirmar);
    match &sessao.modo {
        Modo::Confirmar { alvo } => match alvo {
            Alvo::Lancamento(item) => assert_eq!(item.id, "g1"),
            outro => panic!("esperava lancamento, veio {outro:?}"),
        },
        outro => panic!("esperava confirmacao, veio {outro:?}"),
    }
}

#[test]
fn confirmar_remove_o_lancamento_e_volta_ao_inicio() {
    let mut sessao = sessao_na_lista(estado_cheio());
    digita(&mut sessao, 1); // e1
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(mudou, "remover altera o estado e pede persistencia");
    assert_eq!(sessao.modo, Modo::Inicio);
    assert!(sessao.estado.entradas.is_empty());
    assert_eq!(sessao.estado.gastos_a_vista.len(), 1);
}

#[test]
fn voltar_na_confirmacao_cancela_sem_remover() {
    let mut sessao = sessao_na_lista(estado_cheio());
    let antes = sessao.estado.clone();
    digita(&mut sessao, 1);
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Voltar);

    assert!(!mudou);
    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado, antes);
}

#[test]
fn tecla_que_nao_e_confirmar_cancela_e_volta_a_lista() {
    // Em Confirmar, OK remove; CANCELAR (Voltar) sai; qualquer outra tecla
    // (digito, ponto, apagar) devolve a lista sem remover nem mudar de tela.
    for acao in [Acao::Digito(3), Acao::Ponto, Acao::Apagar] {
        let mut sessao = sessao_na_lista(estado_cheio());
        let antes = sessao.estado.clone();
        digita(&mut sessao, 1); // e1
        sessao.executa(Acao::Confirmar);
        assert!(matches!(sessao.modo, Modo::Confirmar { .. }));

        let mudou = sessao.executa(acao);
        assert!(!mudou, "{acao:?} nao muda o estado");
        assert_eq!(sessao.estado, antes, "{acao:?} removeu o lancamento");
        assert_eq!(
            sessao.modo,
            Modo::Lista {
                selecao: String::new()
            },
            "{acao:?} deveria cancelar e voltar a lista"
        );
        assert!(sessao.mensagem.is_none());
    }
}

#[test]
fn remover_cartao_em_uso_mostra_o_erro_e_nao_remove() {
    let mut sessao = sessao_na_lista(estado_cheio());
    let antes = sessao.estado.clone();
    digita(&mut sessao, 5); // "nu", usado por compra e pagamento
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(!mudou);
    assert!(matches!(sessao.modo, Modo::Confirmar { .. }));
    assert_eq!(sessao.estado, antes);
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("nu"), "{mensagem:?}");
}

#[test]
fn remover_cartao_sem_uso_funciona() {
    let mut sessao = sessao_na_lista(estado_cheio());
    digita(&mut sessao, 6); // "itau", livre
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(mudou);
    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado.cartoes.len(), 1);
    assert_eq!(sessao.estado.cartoes[0].id, "nu");
}

#[test]
fn numero_fora_da_faixa_mostra_mensagem_e_fica_na_lista() {
    let mut sessao = sessao_na_lista(estado_cheio());
    digita(&mut sessao, 99);
    sessao.executa(Acao::Confirmar);

    assert!(matches!(sessao.modo, Modo::Lista { .. }));
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("99"), "{mensagem:?}");
}

#[test]
fn numero_zero_nao_seleciona_o_primeiro_item() {
    let mut sessao = sessao_na_lista(estado_cheio());
    let antes = sessao.estado.clone();
    digita(&mut sessao, 0);
    sessao.executa(Acao::Confirmar);

    assert!(matches!(sessao.modo, Modo::Lista { .. }));
    assert_eq!(sessao.estado, antes);
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("item inexistente: 0"), "{mensagem:?}");
}

#[test]
fn confirmar_sem_numero_pede_o_numero() {
    let mut sessao = sessao_na_lista(estado_cheio());
    sessao.executa(Acao::Confirmar);

    assert!(matches!(sessao.modo, Modo::Lista { .. }));
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("numero"), "{mensagem:?}");
}

#[test]
fn apagar_corrige_o_numero_digitado() {
    let mut sessao = sessao_na_lista(estado_cheio());
    digita(&mut sessao, 12);
    sessao.executa(Acao::Apagar); // 1
    sessao.executa(Acao::Confirmar);
    match &sessao.modo {
        Modo::Confirmar { alvo } => match alvo {
            Alvo::Lancamento(item) => assert_eq!(item.id, "e1"),
            outro => panic!("esperava lancamento, veio {outro:?}"),
        },
        outro => panic!("esperava confirmacao, veio {outro:?}"),
    }
}

#[test]
fn lista_vazia_avisa_e_nao_quebra() {
    let sessao = sessao_na_lista(Estado::novo(Centavos(0)));
    let texto = sessao.linhas().join("\n");
    assert!(texto.contains("sem lancamentos"));
    assert_eq!(sessao.linhas().last().unwrap(), "> █");
}
