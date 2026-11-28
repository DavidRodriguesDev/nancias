//! Navegacao: menu numerado, comandos tocaveis, cursor e voltar.

use nancias_app::formulario::{Formulario, FormularioAberto};
use nancias_app::navegacao::{Acao, COMANDOS, Comando, Modo, Sessao};
use nancias_core::{Centavos, Data, Estado};

fn hoje() -> Data {
    Data::novo(2026, 11, 15).unwrap()
}

fn sessao() -> Sessao {
    Sessao::novo(Estado::novo(Centavos(1_000_000)), hoje())
}

#[test]
fn numeros_do_menu_vão_de_um_a_sete_na_ordem_dos_comandos() {
    for (indice, comando) in COMANDOS.iter().enumerate() {
        let numero = indice as u8 + 1;
        assert_eq!(comando.numero(), numero);
        assert_eq!(Comando::de_numero(numero), Some(*comando));
    }
    assert_eq!(Comando::de_numero(0), None);
    assert_eq!(Comando::de_numero(8), None);
    assert!(COMANDOS.iter().all(|c| *c != Comando::Inicio));
}

#[test]
fn inicio_e_a_tela_inicial_com_o_prompt_por_ultimo() {
    let sessao = sessao();
    assert_eq!(sessao.modo, Modo::Inicio);
    let linhas = sessao.linhas();
    assert_eq!(linhas.last().unwrap(), "> █");
    assert!(!sessao.pede_teclado_sistema());
}

#[test]
fn digito_do_menu_abre_o_formulario_correspondente() {
    let mut sessao = sessao();
    let mudou = sessao.executa(Acao::Digito(2));
    assert!(!mudou, "navegar nao altera o estado");
    assert_eq!(
        sessao.modo,
        Modo::Formulario(FormularioAberto::novo(Formulario::Gasto))
    );
}

#[test]
fn linha_tocavel_equivale_ao_digito_do_menu() {
    let mut por_numero = sessao();
    por_numero.executa(Acao::Digito(4));

    let mut por_linha = sessao();
    por_linha.executa(Acao::Comando(Comando::PagarFatura));

    assert_eq!(por_numero.modo, por_linha.modo);
    assert_eq!(
        por_linha.modo,
        Modo::Formulario(FormularioAberto::novo(Formulario::Pagamento))
    );
}

#[test]
fn digito_fora_do_menu_mostra_mensagem_e_nao_muda_de_tela() {
    let mut sessao = sessao();
    for numero in [0, 8, 9] {
        sessao.executa(Acao::Digito(numero));
        assert_eq!(sessao.modo, Modo::Inicio, "digito {numero}");
        let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
        assert!(mensagem.contains(&numero.to_string()), "{mensagem:?}");
    }
}

#[test]
fn voltar_de_qualquer_comando_retorna_ao_inicio() {
    for comando in COMANDOS {
        let mut sessao = sessao();
        sessao.executa(Acao::Comando(comando));
        assert_ne!(sessao.modo, Modo::Inicio);
        sessao.executa(Acao::Voltar);
        assert_eq!(sessao.modo, Modo::Inicio);
        assert!(sessao.mensagem.is_none());
    }
}

#[test]
fn mensagem_aparece_acima_do_cursor_sem_quebrar_o_prompt() {
    let mut sessao = sessao();
    sessao.executa(Acao::Digito(9));

    let linhas = sessao.linhas();
    assert_eq!(linhas.last().unwrap(), "> █");
    let penultima = &linhas[linhas.len() - 2];
    assert!(penultima.starts_with("! opcao invalida"), "{penultima:?}");
}

#[test]
fn trocar_de_comando_limpa_a_mensagem_anterior() {
    let mut sessao = sessao();
    sessao.executa(Acao::Digito(9));
    assert!(sessao.mensagem.is_some());

    sessao.executa(Acao::Digito(1));
    assert!(sessao.mensagem.is_none());
}

#[test]
fn copiar_e_ignorado_pela_sessao_em_qualquer_tela() {
    // Copiar so ocorre na janela (area de transferencia); a sessao nao tem
    // estado a mudar e nem sequer troca de tela.
    let mut no_inicio = sessao();
    let antes = no_inicio.estado.clone();
    assert!(!no_inicio.executa(Acao::Copiar), "copiar nao muda o estado");
    assert_eq!(no_inicio.modo, Modo::Inicio);
    assert_eq!(no_inicio.estado, antes);
    assert!(no_inicio.mensagem.is_none());

    let mut no_backup = sessao();
    no_backup.executa(Acao::Comando(Comando::Backup));
    let antes = no_backup.estado.clone();
    let json = if let Modo::Backup { texto, .. } = &no_backup.modo {
        texto.clone()
    } else {
        panic!("esperava backup");
    };
    assert!(!no_backup.executa(Acao::Copiar), "copiar nao muda o estado");
    assert!(matches!(no_backup.modo, Modo::Backup { .. }));
    assert_eq!(no_backup.estado, antes);
    assert!(matches!(
        no_backup.modo,
        Modo::Backup { ref texto, .. } if *texto == json
    ));
}

#[test]
fn digito_acima_de_nove_na_api_publica_e_recusado() {
    // O teclado desenhado so produz 0..=9, mas `Acao` e publico: um digito
    // fora da faixa nao pode virar caractere-lixo no buffer da lista.
    let mut sessao = sessao();
    sessao.executa(Acao::Comando(Comando::Lancamentos));
    let antes = sessao.estado.clone();

    assert!(
        !sessao.executa(Acao::Digito(10)),
        "digito invalido nao muda o estado"
    );
    assert_eq!(sessao.estado, antes);
    assert!(matches!(
        sessao.modo,
        Modo::Lista { ref selecao } if selecao.is_empty()
    ));
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("10"), "{mensagem:?}");
}

#[test]
fn teclas_numericas_nao_alteram_o_estado_do_app() {
    let mut sessao = sessao();
    let antes = sessao.estado.clone();
    for acao in [
        Acao::Digito(1),
        Acao::Ponto,
        Acao::Apagar,
        Acao::Confirmar,
        Acao::Voltar,
    ] {
        assert!(!sessao.executa(acao), "{acao:?} nao muda o estado");
    }
    assert_eq!(sessao.estado, antes);
}
