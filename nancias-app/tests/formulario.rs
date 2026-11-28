//! Formularios: cada um preenche um registro do core, com validacao so no
//! `Confirmar` do ultimo campo, e nada e aplicado quando algum campo e invalido.

use nancias_app::formulario::{Formulario, FormularioAberto};
use nancias_app::navegacao::{Acao, Comando, Modo, Sessao};
use nancias_core::{Cartao, Centavos, CompraCartao, Data, Estado};

fn hoje() -> Data {
    Data::novo(2026, 11, 15).unwrap()
}

fn data(ano: i32, mes: u8, dia: u8) -> Data {
    Data::novo(ano, mes, dia).unwrap()
}

fn estado_vazio() -> Estado {
    Estado::novo(Centavos(1_000_000))
}

fn estado_com_cartao() -> Estado {
    estado_vazio()
        .adicionar_cartao(Cartao {
            id: "nu".into(),
            nome: "Nubank".into(),
            limite: Centavos(500_000),
            dia_fechamento: 20,
            dia_vencimento: 28,
        })
        .unwrap()
}

/// Sessao com o formulario do comando aberto.
fn sessao_no(estado: Estado, comando: Comando) -> Sessao {
    let mut sessao = Sessao::novo(estado, hoje());
    sessao.executa(Acao::Comando(comando));
    sessao
}

#[test]
fn entrada_adiciona_exatamente_um_registro() {
    let mut sessao = sessao_no(estado_vazio(), Comando::LancarEntrada);
    for c in "20261115".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "1200,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    assert!(sessao.pede_teclado_sistema());
    sessao.executa(Acao::Confirmar); // descricao vazia, so confirma

    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado.entradas.len(), 1);
    let entrada = &sessao.estado.entradas[0];
    assert_eq!(entrada.valor, Centavos(120_000));
    assert_eq!(entrada.data, data(2026, 11, 15));
}

#[test]
fn gasto_a_vista_adiciona_exatamente_um_registro() {
    let mut sessao = sessao_no(estado_vazio(), Comando::GastoAVista);
    for c in "20261101".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "25,50".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Confirmar);

    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado.gastos_a_vista.len(), 1);
    assert_eq!(sessao.estado.gastos_a_vista[0].valor, Centavos(2_550));
}

#[test]
fn compra_usa_o_numero_do_cartao_da_lista() {
    let mut sessao = sessao_no(estado_com_cartao(), Comando::ComprarCartao);
    sessao.executa(Acao::Digito(1)); // cartao 1 = Nubank
    sessao.executa(Acao::Confirmar);
    for c in "20261110".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "300,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(3));
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Confirmar);

    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado.compras_cartao.len(), 1);
    let compra: &CompraCartao = &sessao.estado.compras_cartao[0];
    assert_eq!(compra.cartao_id, "nu");
    assert_eq!(compra.valor_total, Centavos(30_000));
    assert_eq!(compra.parcelas, 3);
}

#[test]
fn cartao_zero_e_recusado_sem_apontar_para_o_primeiro() {
    let mut sessao = sessao_no(estado_com_cartao(), Comando::ComprarCartao);
    let antes = sessao.estado.clone();
    sessao.executa(Acao::Digito(0)); // nao existe cartao 0
    if let Modo::Formulario(aberto) = &sessao.modo {
        assert_eq!(aberto.previa(), "! cartao nao encontrado: 0");
    } else {
        panic!("esperava formulario, veio {:?}", sessao.modo);
    }
    sessao.executa(Acao::Confirmar);
    for c in "20261110".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "100,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(1));
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(!mudou);
    assert!(matches!(sessao.modo, Modo::Formulario(_)));
    assert_eq!(sessao.estado, antes);
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("cartao nao encontrado"), "{mensagem:?}");
}

#[test]
fn previa_do_cartao_recusa_zero_e_aceita_um() {
    let mut aberto = FormularioAberto::novo(Formulario::Compra);
    assert!(aberto.previa().starts_with("! "), "{}", aberto.previa());
    aberto.tecla(Acao::Digito(0));
    assert_eq!(aberto.previa(), "! cartao nao encontrado: 0");
    aberto.tecla(Acao::Apagar);
    aberto.tecla(Acao::Digito(1));
    assert_eq!(aberto.previa(), "= #1");
}

#[test]
fn pagamento_com_valor_vazio_paga_o_restante() {
    let estado = estado_com_cartao()
        .adicionar_compra_cartao(CompraCartao {
            id: "c1".into(),
            cartao_id: "nu".into(),
            data: data(2026, 11, 10),
            valor_total: Centavos(30_000),
            parcelas: 1,
            descricao: "mercado".into(),
        })
        .unwrap();
    let mut sessao = sessao_no(estado, Comando::PagarFatura);
    sessao.executa(Acao::Digito(1)); // cartao
    sessao.executa(Acao::Confirmar);
    for c in "202611".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "20261120".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Confirmar); // valor vazio

    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado.pagamentos_fatura.len(), 1);
    assert_eq!(sessao.estado.pagamentos_fatura[0].valor, Centavos(30_000));
}

#[test]
fn cartao_novo_entra_com_os_dias_e_limite() {
    let mut sessao = sessao_no(estado_vazio(), Comando::Cartoes);
    // Nome primeiro, pelo teclado do sistema.
    sessao.executa(Acao::Digito(1)); // ignorado em campo de texto
    assert!(sessao.pede_teclado_sistema());
    if let Modo::Formulario(aberto) = &mut sessao.modo {
        aberto.digita("Cartao Roxo");
    }
    sessao.executa(Acao::Confirmar);
    for c in "2000,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(1));
    sessao.executa(Acao::Digito(0));
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(1));
    sessao.executa(Acao::Digito(7));
    sessao.executa(Acao::Confirmar);

    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado.cartoes.len(), 1);
    let cartao = &sessao.estado.cartoes[0];
    assert_eq!(cartao.nome, "Cartao Roxo");
    assert_eq!(cartao.id, "cartao-cartaoroxo");
    assert_eq!(cartao.limite, Centavos(200_000));
    assert_eq!(cartao.dia_fechamento, 10);
    assert_eq!(cartao.dia_vencimento, 17);
}

#[test]
fn cartao_sem_nome_e_recusado_sem_mudar_o_estado() {
    let mut sessao = sessao_no(estado_vazio(), Comando::Cartoes);
    let antes = sessao.estado.clone();
    // Nome em branco: campo de texto so recebe texto do sistema.
    sessao.executa(Acao::Confirmar); // nome vazio
    for c in "1000,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(1));
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(5));
    let mudou = sessao.executa(Acao::Confirmar); // ultimo campo

    assert!(!mudou);
    assert!(matches!(sessao.modo, Modo::Formulario(_)));
    assert_eq!(sessao.estado, antes);
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("nome do cartao"), "{mensagem:?}");
}

#[test]
fn data_impossivel_mantem_o_formulario_e_nao_muda_o_estado() {
    let mut sessao = sessao_no(estado_vazio(), Comando::LancarEntrada);
    let antes = sessao.estado.clone();
    for c in "20260230".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "10,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(!mudou);
    assert!(matches!(sessao.modo, Modo::Formulario(_)));
    assert_eq!(sessao.estado, antes);
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.starts_with("data invalida"), "{mensagem:?}");
}

#[test]
fn valor_invalido_mantem_o_formulario_e_nao_muda_o_estado() {
    let mut sessao = sessao_no(estado_vazio(), Comando::GastoAVista);
    let antes = sessao.estado.clone();
    for c in "20261101".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    // Sem digitos: `ler_brl` recusa o buffer vazio.
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(!mudou);
    assert!(matches!(sessao.modo, Modo::Formulario(_)));
    assert_eq!(sessao.estado, antes);
}

#[test]
fn parcela_zero_e_recusada() {
    let mut sessao = sessao_no(estado_com_cartao(), Comando::ComprarCartao);
    let antes = sessao.estado.clone();
    sessao.executa(Acao::Digito(1));
    sessao.executa(Acao::Confirmar);
    for c in "20261110".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Confirmar);
    for c in "100,00".chars() {
        sessao.executa(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    sessao.executa(Acao::Confirmar);
    sessao.executa(Acao::Digito(0));
    sessao.executa(Acao::Confirmar);
    let mudou = sessao.executa(Acao::Confirmar);

    assert!(!mudou);
    assert!(matches!(sessao.modo, Modo::Formulario(_)));
    assert_eq!(sessao.estado, antes);
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("parcelas"), "{mensagem:?}");
}

#[test]
fn voltar_descarta_o_buffer_sem_alterar_o_estado() {
    let mut sessao = sessao_no(estado_vazio(), Comando::LancarEntrada);
    let antes = sessao.estado.clone();
    for c in "20261115".chars() {
        sessao.executa(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    sessao.executa(Acao::Voltar);

    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado, antes);
    assert!(sessao.mensagem.is_none());
}

#[test]
fn previa_do_campo_ativo_mostra_o_valor_resolvido() {
    let mut aberto = FormularioAberto::novo(Formulario::Entrada);
    for c in "20261115".chars() {
        aberto.tecla(Acao::Digito(c.to_digit(10).unwrap() as u8));
    }
    assert_eq!(aberto.previa(), "= 2026-11-15");

    aberto.tecla(Acao::Confirmar);
    for c in "120,00".chars() {
        aberto.tecla(if c == ',' {
            Acao::Ponto
        } else {
            Acao::Digito(c.to_digit(10).unwrap() as u8)
        });
    }
    assert_eq!(aberto.previa(), "= R$ 120,00");
}

/// Quadro do formulario (da borda de cima ate a de baixo).
fn quadro_do_formulario(linhas: &[String]) -> Vec<String> {
    let inicio = linhas
        .iter()
        .position(|l| l.starts_with('┌'))
        .expect("quadro do formulario aberto");
    let fim = linhas
        .iter()
        .position(|l| l.starts_with('└'))
        .expect("quadro do formulario fechado");
    linhas[inicio..=fim].to_vec()
}

#[test]
fn todos_os_formularios_desenham_um_quadro_alinhado() {
    let comandos = [
        Comando::LancarEntrada,
        Comando::GastoAVista,
        Comando::ComprarCartao,
        Comando::PagarFatura,
        Comando::Cartoes,
    ];
    for comando in comandos {
        let sessao = sessao_no(estado_com_cartao(), comando);
        let quadro = quadro_do_formulario(&sessao.linhas());
        assert!(quadro.len() >= 3, "{comando:?}: quadro vazio");

        let largura = quadro[0].chars().count();
        for linha in &quadro {
            assert_eq!(
                linha.chars().count(),
                largura,
                "{comando:?}: linha desalinhada {linha:?}"
            );
        }
        for linha in &quadro[1..quadro.len() - 1] {
            assert!(
                linha.starts_with("│ ") && linha.ends_with(" │"),
                "{linha:?}"
            );
        }
    }
}

#[test]
fn teclado_do_sistema_so_nos_campos_de_texto() {
    let mut aberto = FormularioAberto::novo(Formulario::Entrada);
    assert!(!aberto.atual_pede_teclado_sistema(), "data e numerica");
    aberto.tecla(Acao::Confirmar);
    assert!(!aberto.atual_pede_teclado_sistema(), "valor e numerico");
    aberto.tecla(Acao::Confirmar);
    assert!(aberto.atual_pede_teclado_sistema(), "descricao e texto");
}

#[test]
fn digito_acima_de_nove_na_api_publica_e_ignorado() {
    // `tecla` e publica e recebe o enum `Acao`: um digito fora de 0..=9 nao
    // pode estourar `b'0' + d` (panico em debug) nem virar lixo no buffer.
    let mut aberto = FormularioAberto::novo(Formulario::Entrada);
    for d in [10_u8, 200, 255] {
        aberto.tecla(Acao::Digito(d));
        assert_eq!(aberto.valor_atual(), "", "digito {d} entrou no buffer");
    }
    aberto.tecla(Acao::Digito(1));
    assert_eq!(aberto.valor_atual(), "1");
}
