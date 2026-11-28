# Nancias

App de finanças pessoais 100% local para Android, escrito em Rust, com interface
estilo terminal: fundo preto, texto branco, fonte monoespaçada.

## Releases

O APK assinado é publicado em
**https://github.com/DavidRodriguesDev/nancias/releases**.

Cada tag `vX.Y.Z` dispara o workflow [`.github/workflows/release.yml`](.github/workflows/release.yml),
que roda os testes, compila o APK release para `aarch64-linux-android`, assina e
anexa o arquivo ao GitHub Release.

Para publicar uma versão:

```sh
git tag v0.1.0
git push origin v0.1.0
```

Regras da tag:

- Formato `vMAJOR.MINOR.PATCH`, sem zeros à esquerda (`v1.2.3`, não `v1.02.3`).
- Cada componente até 255, porque o `versionCode` do Android os empacota em um byte.
- O `versionCode` sai da tag: o workflow reescreve `[package] version` em
  `nancias-app/Cargo.toml` antes do build (o `cargo-apk2` recusa `version_code`
  declarado no `Cargo.toml`).
- Tags só disparam o workflow a partir do branch padrão, então `release.yml`
  precisa estar em `main` e os secrets abaixo precisam existir no repositório.

Secrets obrigatórios (Settings → Secrets and variables → Actions):

| Secret | Conteúdo |
| --- | --- |
| `ANDROID_KEYSTORE_B64` | keystore PKCS12 em base64 (`base64 -w0 nancias-release.jks`) |
| `ANDROID_KEYSTORE_PASSWORD` | senha do keystore e da chave (devem ser iguais) |

O `apksigner` é chamado sem `--ks-key-alias`, então o keystore deve ter uma única
chave. Para gerar um novo:

```sh
keytool -genkeypair -keystore nancias-release.jks -storetype PKCS12 \
  -alias nancias -keyalg RSA -keysize 2048 -validity 10000
```

Nunca commite o `.jks` nem o APK: `.gitignore` já bloqueia `*.jks`, `*.keystore`
e `*.apk`.

## Estrutura

| Crate | Papel |
| --- | --- |
| `nancias-core` | lógica pura: estado, faturas, parcelas, resumo, backup JSON. Sem UI, sem relógio. |
| `nancias-app` | interface com egui/eframe; telas em texto puro (`telas.rs`), máquina de estados sem egui (`navegacao.rs`), persistência atômica (`armazenamento.rs`), relógio UTC (`relogio.rs`) e `android_main` para o APK. |

As regras de negócio e a API pública estão em [`SPEC.md`](SPEC.md).

Decisões que valem a pena saber ao mexer no código:

- Dinheiro em centavos (`i64`), nunca `f64`.
- O `nancias-core` não lê o relógio: `hoje` entra como parâmetro. Só o
  `nancias-app` consulta o `SystemTime` (`src/relogio.rs`), em UTC.
- Operações devolvem um novo `Estado`; o estado atual nunca é alterado no lugar.
- O layout das telas é texto puro (`nancias-app/src/telas.rs`), testável sem abrir
  janela; o eframe só pinta as linhas.
- `target_sdk_version = 34` e `Theme.Black.NoTitleBar` são propositais: no
  targetSdk 35 o Android 15 força edge-to-edge e o app desenharia sob a barra de
  status e o furo da câmera frontal. `tests/manifesto_android.rs` trava os dois.
  Efeito colateral: a Play Store exige targetSdk ≥ 35 desde ago/2025, então este
  APK é para instalação direta (GitHub Releases), não para a loja.

## Usar o app

A tela inicial mostra o quadro do resumo (`na conta`, `faturas`, `livre` e uma
linha por cartão), as linhas `> comando` tocáveis, o menu numerado e o prompt
`> █`. Um toque na linha, ou o número correspondente no teclado, abre a tela.

- **Teclado numérico é do app** (dígitos, `,`, `⌫`, `OK`, `CANCELAR`). O teclado
  do sistema só aparece nos campos de texto livre: descrição e nome do cartão.
- **Datas** são digitadas como `AAAAMMDD`; **valores** em reais com `,`.
- Qualquer tela volta ao início com `CANCELAR`.
- A tela **backup** mostra o JSON do estado (que é o mesmo do arquivo em disco);
  nela, `2` entra no modo de importação, `1` volta a exportar.

### Onde o estado fica salvo

Cada alteração é gravada atomicamente (`nancias.json.tmp` → `rename`) em
`nancias.json`:

| Plataforma | Diretório |
| --- | --- |
| Desktop | diretório de onde o app foi aberto (`std::env::current_dir()`) |
| Android | diretório interno de dados do app (`AndroidApp::internal_data_path()`) |

O arquivo em disco tem exatamente o formato do backup
(`exportar_backup`/`importar_backup`), então ele próprio já é um backup válido.
Arquivo ausente abre o app vazio; arquivo corrompido mostra o erro na tela e não é
sobrescrito até você alterar algo.

### Datas e fuso horário

`hoje` vem do `SystemTime` em UTC. No Brasil (UTC−3) isso faz o dia virar três
horas mais cedo que o relógio local — a decisão evita depender de `chrono` ou
`libc` para ler o fuso.

## Rodar no desktop

```sh
cargo run -p nancias-app
```

Requisitos: Rust estável recente (edition 2024) e as bibliotecas de sistema do
winit (X11/Wayland).

O `nancias.json` é criado no diretório de onde o comando foi executado. Para não
sujar o repositório, rode a partir de uma pasta separada ou apague o arquivo
depois (ele já está no `.gitignore`).

## Verificação

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Também é possível checar o caminho Android sem NDK:

```sh
rustup target add aarch64-linux-android
cargo check --lib --target aarch64-linux-android -p nancias-app
```

## Gerar o APK localmente

Precisa do Android SDK, do NDK (`ANDROID_HOME`/`ANDROID_NDK_HOME`) e do Java 17:

```sh
cargo install cargo-apk2 --locked
cargo apk2 build --release --lib --manifest-path nancias-app/Cargo.toml
```

O APK sai em `target/release/apk/nancias.apk`. Para assinar localmente, exporte
`CARGO_APK_RELEASE_KEYSTORE` (caminho do keystore) e
`CARGO_APK_RELEASE_KEYSTORE_PASSWORD` antes do build.
