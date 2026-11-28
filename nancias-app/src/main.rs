//! Binario de desktop do Nancias: abre a mesma janela da lib.

fn main() -> eframe::Result {
    nancias_app::app::executar(nancias_app::app::opcoes())
}
