//! Persistencia em disco: ausencia, round-trip, corrupcao e escrita atomica.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use nancias_app::armazenamento::{ARQUIVO, INVALIDO, carregar, salvar};
use nancias_core::{Cartao, Centavos, CompraCartao, Data, Estado, Mes, exportar_backup};

/// Diretorio unico no temp para cada teste, sem tocar nos outros.
fn dir_de_teste(nome: &str) -> PathBuf {
    let sufixo = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nancias-{nome}-{sufixo}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn estado_cheio() -> Estado {
    let cartao = Cartao {
        id: "nu".into(),
        nome: "Nubank".into(),
        limite: Centavos(500_000),
        dia_fechamento: 20,
        dia_vencimento: 28,
    };
    let compra = CompraCartao {
        id: "c1".into(),
        cartao_id: "nu".into(),
        data: Data::novo(2026, 11, 10).unwrap(),
        valor_total: Centavos(120_000),
        parcelas: 3,
        descricao: "geladeira".into(),
    };
    Estado::novo(Centavos(800_000))
        .adicionar_cartao(cartao)
        .unwrap()
        .adicionar_compra_cartao(compra)
        .unwrap()
        .pagar_fatura(
            "p1",
            "nu",
            Mes::novo(2026, 11).unwrap(),
            Data::novo(2026, 11, 28).unwrap(),
            Some(Centavos(30_000)),
        )
        .unwrap()
}

#[test]
fn arquivo_ausente_devolve_estado_vazio() {
    let dir = dir_de_teste("ausente");
    assert_eq!(carregar(&dir).unwrap(), Estado::default());
}

#[test]
fn round_trip_preserva_cartao_compra_e_pagamento() {
    let dir = dir_de_teste("roundtrip");
    let original = estado_cheio();

    salvar(&dir, &original).unwrap();
    let lido = carregar(&dir).unwrap();

    assert_eq!(lido, original);
    assert_eq!(lido.cartoes.len(), 1);
    assert_eq!(lido.compras_cartao.len(), 1);
    assert_eq!(lido.pagamentos_fatura.len(), 1);
}

#[test]
fn arquivo_gravado_e_o_json_do_backup() {
    let dir = dir_de_teste("formato");
    let estado = estado_cheio();
    salvar(&dir, &estado).unwrap();

    let texto = fs::read_to_string(dir.join(ARQUIVO)).unwrap();
    assert_eq!(texto, exportar_backup(&estado));
    assert!(texto.contains("\"versao\":1"));
}

#[test]
fn arquivo_corrompido_devolve_erro() {
    let dir = dir_de_teste("corrompido");
    fs::write(dir.join(ARQUIVO), "{ isso nao e json").unwrap();

    let erro = carregar(&dir).unwrap_err();
    assert!(erro.contains(ARQUIVO), "{erro}");
}

#[test]
fn arquivo_temporario_nao_sobra_apos_salvar() {
    let dir = dir_de_teste("tmp");
    salvar(&dir, &estado_cheio()).unwrap();

    let temporario = dir.join(format!("{ARQUIVO}.tmp"));
    assert!(!temporario.exists(), "{temporario:?} sobrou");
    assert!(dir.join(ARQUIVO).exists());
}

#[test]
fn salvar_duas_vezes_mantem_so_o_estado_novo() {
    let dir = dir_de_teste("duasvezes");
    salvar(&dir, &estado_cheio()).unwrap();

    let novo = Estado::novo(Centavos(123));
    salvar(&dir, &novo).unwrap();

    assert_eq!(carregar(&dir).unwrap(), novo);
}

#[test]
fn salvar_preserva_arquivo_corrompido_antes_de_sobrescrever() {
    let dir = dir_de_teste("preserva");
    let quebrado = "{ isso nao e json";
    fs::write(dir.join(ARQUIVO), quebrado).unwrap();

    salvar(&dir, &estado_cheio()).unwrap();

    assert_eq!(fs::read_to_string(dir.join(INVALIDO)).unwrap(), quebrado);
    assert_eq!(carregar(&dir).unwrap(), estado_cheio());
}

#[test]
fn salvar_nao_cria_o_invalido_quando_o_anterior_era_valido() {
    let dir = dir_de_teste("sem-invalido");
    salvar(&dir, &estado_cheio()).unwrap();
    salvar(&dir, &Estado::novo(Centavos(1))).unwrap();

    assert!(!dir.join(INVALIDO).exists());
}

#[test]
fn arquivo_ilegivel_e_preservado_antes_de_sobrescrever() {
    // Presente mas impossivel de ler como texto (aqui, um diretorio) nao e
    // "app novo": o caminho ocupado nao pode ser apagado por engano.
    let dir = dir_de_teste("ilegivel");
    fs::create_dir(dir.join(ARQUIVO)).unwrap();
    fs::write(dir.join(ARQUIVO).join("resto"), "conteudo").unwrap();

    salvar(&dir, &estado_cheio()).unwrap();

    let invalido = dir.join(INVALIDO);
    assert!(invalido.is_dir(), "o ilegivel deveria virar .invalid");
    assert_eq!(
        fs::read_to_string(invalido.join("resto")).unwrap(),
        "conteudo"
    );
    assert_eq!(carregar(&dir).unwrap(), estado_cheio());
}

#[test]
fn segundo_invalido_nao_apaga_o_primeiro() {
    let dir = dir_de_teste("invalido-dois");
    let primeiro = "{ primeiro quebrado";
    let segundo = "{ segundo quebrado";

    fs::write(dir.join(ARQUIVO), primeiro).unwrap();
    salvar(&dir, &estado_cheio()).unwrap();
    fs::write(dir.join(ARQUIVO), segundo).unwrap();
    salvar(&dir, &Estado::novo(Centavos(1))).unwrap();

    assert_eq!(fs::read_to_string(dir.join(INVALIDO)).unwrap(), primeiro);
    assert_eq!(
        fs::read_to_string(dir.join(format!("{INVALIDO}.1"))).unwrap(),
        segundo
    );
}

#[test]
fn salvar_cria_o_diretorio_quando_falta() {
    let dir = dir_de_teste("cria");
    let fundo = dir.join("a").join("b");

    salvar(&fundo, &estado_cheio()).unwrap();
    assert_eq!(carregar(&fundo).unwrap(), estado_cheio());
}
