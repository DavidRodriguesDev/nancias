//! O APK so e montado no CI (nao ha SDK local), entao o que da para travar
//! aqui e o texto do `Cargo.toml` que o cargo-apk2 le. Os pontos abaixo foram
//! os que fizeram o app desenhar por baixo do furo da camera frontal.
//! Tem tambem casos com TOMLs sinteticos para pinar o comportamento do
//! mini-parser: secao errada, chave comentada, aspas, sub-tabela e CRLF.
//! E o contrato de `version` que o sed do workflow reescreve.

const CARGO: &str = include_str!("../Cargo.toml");

const SECAO_APP: &str = "package.metadata.android.application";
const SECAO_SDK: &str = "package.metadata.android.sdk";
const SECAO_ATIVIDADE: &str = "package.metadata.android.application.activity";
const META_LIB_NAME: &str = "package.metadata.android.application.activity.meta_data";
const INTENT_FILTER: &str = "package.metadata.android.application.activity.intent_filter";

/// Linhas nao comentadas (e nao vazias) de uma secao `[cabecalho]` do toml.
/// Olhar a secao certa importa: uma chave colocada fora dela e ignorada pelo
/// cargo-apk2, que entao cai no padrao do runner.
fn linhas_da_secao<'a>(toml: &'a str, cabecalho: &str) -> Vec<&'a str> {
    let mut dentro = false;
    toml.lines()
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
fn valor(linha: &str) -> &str {
    let (_, v) = linha.split_once('=').expect("linha sem `=`");
    v.split('#').next().unwrap_or_default().trim()
}

/// Linhas de uma tabela-array `[[cabecalho]]`. Uma sub-tabela
/// (`[[...activity.meta_data]]`) encerra a anterior, como no parser de secao.
fn linhas_da_tabela<'a>(toml: &'a str, cabecalho: &str) -> Vec<&'a str> {
    let mut dentro = false;
    toml.lines()
        .filter(|l| {
            let l = l.trim_start();
            if l.starts_with('[') {
                dentro = l.starts_with(&format!("[[{cabecalho}]]"));
                return false;
            }
            dentro && !l.starts_with('#') && !l.is_empty()
        })
        .collect()
}

/// Valor da `chave` dentro de uma secao, se existir.
fn campo<'a>(secao: &[&'a str], chave: &str) -> Option<&'a str> {
    secao.iter().find_map(|linha| {
        let (k, _) = linha.split_once('=')?;
        (k.trim() == chave).then(|| valor(linha))
    })
}

#[test]
fn tema_nao_esconde_a_barra_de_status() {
    // `Theme.*.Fullscreen` tira a barra de status, que e justamente onde fica
    // o furo da camera do Poco X7 Pro.
    let tema = campo(&linhas_da_secao(CARGO, SECAO_APP), "theme")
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
    let alvo = campo(&linhas_da_secao(CARGO, SECAO_SDK), "target_sdk_version")
        .expect("falta `target_sdk_version` em [package.metadata.android.sdk]");
    let numero: u32 = alvo
        .parse()
        .unwrap_or_else(|_| panic!("target_sdk_version nao e inteiro: {alvo}"));
    assert!(
        numero < 35,
        "targetSdk >= 35 forca edge-to-edge e o conteudo cai sob o furo: {numero}"
    );
}

#[test]
fn min_sdk_e_has_code_seguem_declarados() {
    // `min_sdk_version = 24` e `has_code = false` nao causam o recorte da
    // camera, mas um typo derruba o APK no install/launch sem teste reprovar.
    let min = campo(&linhas_da_secao(CARGO, SECAO_SDK), "min_sdk_version")
        .expect("falta `min_sdk_version` em [package.metadata.android.sdk]");
    assert_eq!(min, "24", "min_sdk_version inesperado");
    let has_code = campo(&linhas_da_secao(CARGO, SECAO_APP), "has_code")
        .expect("falta `has_code` em [package.metadata.android.application]");
    assert_eq!(
        has_code, "false",
        "NativeActivity puro: com has_code = true o APK espera classes.dex"
    );
}

#[test]
fn activity_aponta_para_nativeactivity_como_launcher() {
    // Sem `android.app.NativeActivity` + meta-data `lib_name` + intent
    // MAIN/LAUNCHER o APK instala mas nao abre: nao ha teste de runtime.
    let atividade = linhas_da_tabela(CARGO, SECAO_ATIVIDADE);
    assert_eq!(
        campo(&atividade, "name"),
        Some("\"android.app.NativeActivity\""),
        "a atividade precisa ser a NativeActivity do Android"
    );
    assert_eq!(
        campo(&atividade, "exported"),
        Some("true"),
        "sem exported = true o launcher nao consegue abrir a activity"
    );
    let meta = linhas_da_tabela(CARGO, META_LIB_NAME);
    assert_eq!(
        campo(&meta, "name"),
        Some("\"android.app.lib_name\""),
        "falta o meta-data que diz qual .so carregar"
    );
    assert!(
        campo(&meta, "value").is_none(),
        "sem `value`: o cargo-apk2 preenche com o nome do artefato (nancias_app)"
    );
    let filtro = linhas_da_tabela(CARGO, INTENT_FILTER);
    let actions = campo(&filtro, "actions").expect("falta `actions` no intent_filter");
    let categorias = campo(&filtro, "categories").expect("falta `categories` no intent_filter");
    assert!(actions.contains("android.intent.action.MAIN"));
    assert!(categorias.contains("android.intent.category.LAUNCHER"));
}

// ---------- Pinar o parser com TOMLs sinteticos ----------

#[test]
fn chave_fora_da_secao_ou_comentada_nao_conta() {
    // Uma chave `target_sdk_version` em `[package.metadata.android]` (fora de
    // `[..android.sdk]`) e ignorada pelo cargo-apk2; o teste nao pode toma-la
    // como valido. Chave comentada também nao.
    let toml = "\
[package.metadata.android]
target_sdk_version = 34
[package.metadata.android.sdk]
# target_sdk_version = 99
min_sdk_version = 24
";
    let secao = linhas_da_secao(toml, SECAO_SDK);
    assert!(
        campo(&secao, "target_sdk_version").is_none(),
        "parser pegou chave de outra secao ou comentada: {secao:?}"
    );
}

#[test]
fn tema_com_aspas_ou_comentario_na_linha_sai_limpo() {
    // O valor real vem entre aspas e as linhas do Cargo.toml trazem comentario
    // apos `#`; o `trim_matches('"')` do teste depende de `valor` devolver
    // `"..."` inteiro, sem o comentario.
    let toml = "\
[package.metadata.android.application]
theme = \"@android:style/Theme.Black.NoTitleBar\" # barra visivel
";
    let tema = campo(&linhas_da_secao(toml, SECAO_APP), "theme")
        .expect("theme deveria ser encontrado com comentario na linha");
    assert_eq!(
        tema, "\"@android:style/Theme.Black.NoTitleBar\"",
        "valor() nao deve cortar no `#` dentro das aspas antes de dar trim… na pratica corta: se mudar, revisar o trim_matches"
    );
}

#[test]
fn secao_repetida_agrupa_as_linhas_da_ultima() {
    // TOML reclama de tabela redefinida, mas o parser de texto nao: ele junta
    // as duas ocorrencias por terem o mesmo cabecalho. Pinamos isso (e o fato
    // de que a chave da primeira continua visivel).
    let toml = "\
[package.metadata.android.sdk]
min_sdk_version = 24
[package.metadata.android.application]
label = \"Nancias\"
[package.metadata.android.sdk]
target_sdk_version = 34
";
    let alvo = campo(&linhas_da_secao(toml, SECAO_SDK), "target_sdk_version")
        .expect("segunda ocorrencia da secao deveria ser lida");
    assert_eq!(alvo, "34");
    // E a chave da primeira passagem segue visivel para o campo().
    let min = campo(&linhas_da_secao(toml, SECAO_SDK), "min_sdk_version")
        .expect("primeira ocorrencia da secao deveria continuar visivel");
    assert_eq!(min, "24");
}

#[test]
fn linhas_crlf_sao_lidas_sem_o_cr() {
    // Um Cargo.toml salvo com fim de linha CRLF nao pode esconder as chaves:
    // `lines()` ja tira o `\r`, mas se `valor()`/`campo()` mudarem, o teste
    // avisa em vez de passar por acaso no macOS/Windows.
    let toml = "[package.metadata.android.sdk]\r\ntarget_sdk_version = 34\r\n";
    let alvo = campo(&linhas_da_secao(toml, SECAO_SDK), "target_sdk_version")
        .expect("CRLF nao deveria esconder a chave");
    assert_eq!(alvo, "34");
    assert_eq!(
        alvo.parse::<u32>(),
        Ok(34),
        "CR colado no valor quebraria o parse"
    );
}

#[test]
fn cabecalho_e_prefixo_exato_nao_confundem_o_parser() {
    // `starts_with("[sdk]")` casaria com `[sdk]haha` ou com a sub-tabela
    // `[package.metadata.android.application.activity]` para SECAO_APP; o
    // parser precisa casar o cabecalho inteiro, fechado por `]`.
    let toml = "\
[package.metadata.android.applicationx]
theme = \"Fullscreen\"
[package.metadata.android.application.activity]
theme = \"Fullscreen\"
[package.metadata.android.application]
theme = \"@android:style/Theme.Black.NoTitleBar\"
";
    let tema = campo(&linhas_da_secao(toml, SECAO_APP), "theme")
        .expect("a secao certa esta no fim e deveria vencer");
    assert_eq!(
        tema, "\"@android:style/Theme.Black.NoTitleBar\"",
        "parser pegou tema de sub-tabela (activity) ou de secao com sufixo"
    );
}

// ---------- Contrato de `version` para o sed do workflow ----------

#[test]
fn version_da_crate_e_linha_unica_no_topo_do_arquivo() {
    // O workflow reescreve `^version = "..."` com sed (uma linha, uma vez) e
    // o grep seguinte confere com -qx. Se o Cargo.toml ganhar outra linha
    // `version =` (ex.: dependencia com versao na propria crate, ou key
    // reordenada), o sed trocaria a errada e o APK sairia com versionCode
    // incoerente com a tag.
    let linha_version = CARGO
        .lines()
        .filter(|l| l.starts_with("version = \""))
        .enumerate()
        .last()
        .expect("nancias-app/Cargo.toml sem `version = \"...\"` no nivel raiz");
    assert_eq!(
        linha_version.0, 0,
        "a linha reescrita pelo sed deveria ser a primeira `version` encontrada (indice 0)"
    );
    let total: usize = CARGO
        .lines()
        .filter(|l| l.starts_with("version = \""))
        .count();
    assert_eq!(
        total, 1,
        "esperava exatamente uma linha `version = \"\"` raiz"
    );
}
