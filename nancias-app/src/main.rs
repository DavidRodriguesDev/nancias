//! Binario de desktop do Nancias: abre a mesma janela da lib.

fn main() -> eframe::Result {
    // No desktop o estado mora no diretorio de onde o app foi aberto.
    let dir = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    nancias_app::app::executar(nancias_app::app::opcoes(), dir)
}
