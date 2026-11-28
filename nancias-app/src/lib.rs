//! Interface do Nancias. A logica das telas fica em `telas`, sem egui, para
//! poder ser testada sem janela. O binario so desenha as linhas produzidas.

pub mod app;
pub mod armazenamento;
pub mod formulario;
pub mod navegacao;
pub mod relogio;
pub mod telas;

/// Entrada exigida pelo android-activity no `.so` empacotado pelo cargo-apk2.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    // O diretorio interno precisa ser lido antes de mover o `app` para as
    // opcoes do eframe. Sem ele, cai no diretorio temporario.
    let dir = app.internal_data_path().unwrap_or_else(std::env::temp_dir);
    let opcoes = eframe::NativeOptions {
        android_app: Some(app),
        ..crate::app::opcoes()
    };
    // Sem `eprintln!`: no Android a saida padrao nao chega ao logcat e a
    // activity fecharia sem deixar rastro. Deixar o Result propagar faz o
    // unwind gerar um tombstone visivel em `adb logcat`.
    if let Err(erro) = crate::app::executar(opcoes, dir) {
        panic!("falha ao abrir a janela: {erro}");
    }
}
