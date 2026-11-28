//! O APK so e montado no CI (nao ha SDK local), entao o que da para travar
//! aqui e o texto do `Cargo.toml` que o cargo-apk2 le. Os pontos abaixo foram
//! os que fizeram o app desenhar por baixo do furo da camera frontal.

const CARGO: &str = include_str!("../Cargo.toml");

const SECAO_APP: &str = "package.metadata.android.application";
const SECAO_SDK: &str = "package.metadata.android.sdk";

/// Linhas nao comentadas (e nao vazias) de uma secao `[cabecalho]` do toml.
/// Olhar a secao certa importa: uma chave colocada fora dela e ignorada pelo
/// cargo-apk2, que entao cai no padrao do runner.
fn linhas_da_secao(cabecalho: &str) -> Vec<&'static str> {
    let mut dentro = false;
    CARGO
        .lines()
        .filter(|l| {
            let l = l.trim_start();
            if l.starts_with('[') {
                dentro = l.starts_with(&format!("[{cabecalho}]"));
                return false;
            }
            dentro && !l.starts_with('#') && !l.is_empty()
        })
        .collect()
}

/// Valor de uma linha `chave = valor` (sem comentario apos `#`).
fn valor(linha: &'static str) -> &'static str {
    let (_, v) = linha.split_once('=').expect("linha sem `=`");
    v.split('#').next().unwrap_or_default().trim()
}

/// Valor da `chave` dentro de uma secao, se existir.
fn campo(secao: &[&'static str], chave: &str) -> Option<&'static str> {
    secao.iter().find_map(|linha| {
        let (k, _) = linha.split_once('=')?;
        (k.trim() == chave).then(|| valor(linha))
    })
}

#[test]
fn tema_nao_esconde_a_barra_de_status() {
    // `Theme.*.Fullscreen` tira a barra de status, que e justamente onde fica
    // o furo da camera do Poco X7 Pro.
    let tema = campo(&linhas_da_secao(SECAO_APP), "theme")
        .expect("Cargo.toml sem `theme =` em [package.metadata.android.application]");
    assert!(
        !tema.contains("Fullscreen"),
        "tema fullscreen faz o conteudo invadir a area do furo da camera: {tema}"
    );
    assert_eq!(
        tema.trim_matches('"'),
        "@android:style/Theme.Black.NoTitleBar",
        "esperava um tema sem action bar, com barra de status e fundo preto"
    );
}

#[test]
fn target_sdk_declara_abaixo_de_35_na_secao_certa() {
    // Sem target explicito o cargo-apk2 usa a plataforma mais alta do runner;
    // com targetSdk >= 35 o Android 15 forca edge-to-edge e desenha atras da
    // barra de status. Por isso o valor precisa existir na secao certa e ser < 35.
    let alvo = campo(&linhas_da_secao(SECAO_SDK), "target_sdk_version")
        .expect("falta `target_sdk_version` em [package.metadata.android.sdk]");
    let numero: u32 = alvo
        .parse()
        .unwrap_or_else(|_| panic!("target_sdk_version nao e inteiro: {alvo}"));
    assert!(
        numero < 35,
        "targetSdk >= 35 forca edge-to-edge e o conteudo cai sob o furo: {numero}"
    );
}
