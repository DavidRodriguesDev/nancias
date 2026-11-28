//! O APK so e montado no CI (nao ha SDK local), entao o que da para travar
//! aqui e o texto do `Cargo.toml` que o cargo-apk2 le. Os dois pontos abaixo
//! foram os que fizeram o app desenhar por baixo do furo da camera frontal.

const CARGO: &str = include_str!("../Cargo.toml");

#[test]
fn tema_nao_esconde_a_barra_de_status() {
    // `Theme.*.Fullscreen` tira a barra de status, que e justamente onde fica
    // o furo da camera do Poco X7 Pro.
    let tema = CARGO
        .lines()
        .find(|l| l.trim_start().starts_with("theme ="))
        .expect("Cargo.toml sem `theme =` em [package.metadata.android.application]");
    assert!(
        !tema.contains("Fullscreen"),
        "tema fullscreen faz o conteudo invadir a area do furo da camera: {tema}"
    );
    assert!(
        CARGO.contains("theme = \"@android:style/Theme.Black.NoTitleBar\""),
        "esperava um tema sem action bar, com barra de status e fundo preto"
    );
}

#[test]
fn target_abaixo_de_35_evita_edge_to_edge() {
    // A partir do targetSdk 35 o Android 15 ignora o tema e desenha atras da
    // barra de status. 34 mantem o conteudo dentro da area segura.
    assert!(
        CARGO.contains("target_sdk_version = 34"),
        "targetSdk >= 35 força edge-to-edge e o conteudo cai sob o furo"
    );
}
