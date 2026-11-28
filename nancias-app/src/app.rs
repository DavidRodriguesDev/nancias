//! Janela do Nancias: pinta as linhas de `telas::inicio` em preto e branco.
//!
//! Fica na lib (e nao no binario) porque o Android carrega a cdylib e precisa
//! achar `android_main` nela; o binario de desktop reusa o mesmo codigo.

use eframe::egui;

use crate::{estado_exemplo, hoje_exemplo, telas};

/// Opcoes de janela usadas tanto no desktop quanto no Android.
pub fn opcoes() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Nancias")
            .with_inner_size([760.0, 520.0])
            .with_min_inner_size([320.0, 240.0]),
        ..Default::default()
    }
}

/// Abre o loop grafico do eframe ja com a tela inicial montada.
pub fn executar(opcoes: eframe::NativeOptions) -> eframe::Result {
    eframe::run_native(
        "Nancias",
        opcoes,
        Box::new(|cc| Ok(Box::new(Aplicativo::novo(cc)))),
    )
}

struct Aplicativo {
    linhas: Vec<String>,
}

impl Aplicativo {
    fn novo(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        ctx.set_theme(egui::ThemePreference::Dark);
        ctx.all_styles_mut(|style| {
            style.visuals.override_text_color = Some(egui::Color32::WHITE);
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::monospace(16.0));
            style.spacing.item_spacing = egui::vec2(0.0, 0.0);
        });
        Aplicativo {
            linhas: telas::inicio(&estado_exemplo(), hoje_exemplo()),
        }
    }
}

impl eframe::App for Aplicativo {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::BLACK.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let moldura = egui::Frame::NONE
            .fill(egui::Color32::BLACK)
            .inner_margin(egui::Margin::same(16));
        egui::CentralPanel::default().frame(moldura).show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            let texto = self.linhas.join("\n");
            ui.label(
                egui::RichText::new(texto)
                    .monospace()
                    .color(egui::Color32::WHITE),
            );
        });
    }
}
