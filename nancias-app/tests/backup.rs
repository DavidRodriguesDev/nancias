//! Backup: exportar o JSON do estado pela tela e importar um JSON colado.
//! O formato e o mesmo de `exportar_backup`/`importar_backup` do core, que ja
//! e o proprio arquivo em disco.

use nancias_app::navegacao::{Acao, Comando, Modo, Sessao};
use nancias_core::{Centavos, Data, Estado, exportar_backup};

fn hoje() -> Data {
    Data::novo(2026, 11, 15).unwrap()
}

fn estado_cheio() -> Estado {
    let mut estado = Estado::novo(Centavos(1_000_000));
    estado = estado
        .adicionar_entrada(nancias_core::Entrada {
            id: "e1".into(),
            data: hoje(),
            valor: Centavos(1_200_000),
            descricao: "salario".into(),
        })
        .unwrap();
    estado
}

fn sessao_no_backup(estado: Estado) -> Sessao {
    let mut sessao = Sessao::novo(estado, hoje());
    sessao.executa(Acao::Comando(Comando::Backup));
    sessao
}

#[test]
fn comando_backup_abre_a_exportacao_com_o_json_do_estado() {
    let sessao = sessao_no_backup(estado_cheio());
    match &sessao.modo {
        Modo::Backup { texto, importar } => {
            assert!(!importar);
            assert!(texto.contains("\"versao\":1"), "{texto}");
            assert_eq!(texto, &exportar_backup(&sessao.estado));
        }
        outro => panic!("esperava backup, veio {outro:?}"),
    }
}

#[test]
fn digito_dois_vira_modo_importacao_com_buffer_vazio() {
    let mut sessao = sessao_no_backup(estado_cheio());
    sessao.executa(Acao::Digito(2));
    match &sessao.modo {
        Modo::Backup { texto, importar } => {
            assert!(*importar);
            assert!(texto.is_empty());
        }
        outro => panic!("esperava backup, veio {outro:?}"),
    }
}

#[test]
fn digito_um_volta_a_exportar() {
    let mut sessao = sessao_no_backup(estado_cheio());
    sessao.executa(Acao::Digito(2));
    sessao.executa(Acao::Digito(1));
    match &sessao.modo {
        Modo::Backup { texto, importar } => {
            assert!(!*importar);
            assert_eq!(texto, &exportar_backup(&sessao.estado));
        }
        outro => panic!("esperava backup, veio {outro:?}"),
    }
}

#[test]
fn importar_um_backup_valido_troca_o_estado_e_volta_ao_inicio() {
    let outro = estado_cheio();
    let json = exportar_backup(&outro);

    let mut sessao = sessao_no_backup(Estado::novo(Centavos(0)));
    sessao.executa(Acao::Digito(2));
    // Simula o texto colado no buffer de importacao.
    if let Modo::Backup { texto, .. } = &mut sessao.modo {
        *texto = json;
    }

    let mudou = sessao.executa(Acao::Confirmar);
    assert!(mudou, "importar troca o estado e pede persistencia");
    assert_eq!(sessao.modo, Modo::Inicio);
    assert_eq!(sessao.estado, outro);
    assert!(sessao.mensagem.is_none());
}

#[test]
fn json_quebrado_mostra_o_erro_e_nao_troca_o_estado() {
    let mut sessao = sessao_no_backup(estado_cheio());
    let antes = sessao.estado.clone();
    sessao.executa(Acao::Digito(2));
    if let Modo::Backup { texto, .. } = &mut sessao.modo {
        *texto = "{ isso nao e json".into();
    }

    let mudou = sessao.executa(Acao::Confirmar);
    assert!(!mudou);
    assert_eq!(sessao.estado, antes);
    assert!(matches!(sessao.modo, Modo::Backup { .. }));
    let mensagem = sessao.mensagem.as_deref().unwrap_or_default();
    assert!(mensagem.contains("backup invalido"), "{mensagem:?}");
}

#[test]
fn importacao_pede_o_teclado_do_sistema_e_a_exportacao_nao() {
    let mut sessao = sessao_no_backup(estado_cheio());
    assert!(!sessao.pede_teclado_sistema(), "exportacao so copia texto");
    sessao.executa(Acao::Digito(2));
    assert!(sessao.pede_teclado_sistema(), "importacao cola o JSON");
    assert!(!sessao.aceita_teclado(), "teclado do app sai da frente");
    sessao.executa(Acao::Digito(1));
    assert!(!sessao.pede_teclado_sistema());
    assert!(sessao.aceita_teclado());
}

#[test]
fn confirmar_na_exportacao_nao_digita_nem_importa() {
    let mut sessao = sessao_no_backup(estado_cheio());
    let antes = sessao.estado.clone();
    let mudou = sessao.executa(Acao::Confirmar);
    assert!(!mudou);
    assert_eq!(sessao.estado, antes);
    assert!(matches!(
        sessao.modo,
        Modo::Backup {
            importar: false,
            ..
        }
    ));
}

#[test]
fn voltar_no_backup_retorna_ao_inicio() {
    let mut sessao = sessao_no_backup(estado_cheio());
    sessao.executa(Acao::Voltar);
    assert_eq!(sessao.modo, Modo::Inicio);
}

#[test]
fn tela_de_backup_tem_o_prompt_por_ultimo() {
    let sessao = sessao_no_backup(estado_cheio());
    assert_eq!(sessao.linhas().last().unwrap(), "> █");
}
