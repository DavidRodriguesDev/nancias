//! Janela do Nancias: desenha as linhas da `Sessao` em preto e branco e traduz
//! toques em acoes da maquina de estados.
//!
//! Fica na lib (e nao no binario) porque o Android carrega a cdylib e precisa
//! achar `android_main` nela; o binario de desktop reusa o mesmo codigo.

use std::path::PathBuf;

use eframe::egui;
use nancias_core::Estado;

use crate::armazenamento;
use crate::navegacao::{Acao, COMANDOS, Comando, Modo, Sessao};
use crate::relogio;

const PRETO: egui::Color32 = egui::Color32::BLACK;
const BRANCO: egui::Color32 = egui::Color32::WHITE;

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

/// Abre o loop grafico do eframe com o estado carregado de `dir`.
pub fn executar(opcoes: eframe::NativeOptions, dir: PathBuf) -> eframe::Result {
    eframe::run_native(
        "Nancias",
        opcoes,
        Box::new(move |cc| Ok(Box::new(Aplicativo::novo(cc, dir)))),
    )
}

struct Aplicativo {
    sessao: Sessao,
    dir: PathBuf,
}

impl Aplicativo {
    fn novo(cc: &eframe::CreationContext<'_>, dir: PathBuf) -> Self {
        let ctx = &cc.egui_ctx;
        ctx.set_theme(egui::ThemePreference::Dark);
        ctx.all_styles_mut(|style| {
            style.visuals.override_text_color = Some(BRANCO);
            // Tudo preto por padrao; cinzas so no hover/selecao, nunca azul.
            style.visuals.widgets.noninteractive.bg_fill = PRETO;
            style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BRANCO);
            style.visuals.widgets.inactive.bg_fill = PRETO;
            style.visuals.widgets.inactive.weak_bg_fill = PRETO;
            style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BRANCO);
            style.visuals.widgets.hovered.bg_fill = egui::Color32::from_gray(40);
            style.visuals.widgets.active.bg_fill = egui::Color32::from_gray(60);
            style.visuals.selection.bg_fill = egui::Color32::from_gray(80);
            style.visuals.selection.stroke = egui::Stroke::new(1.0, BRANCO);
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::monospace(16.0));
            style.spacing.item_spacing = egui::vec2(0.0, 0.0);
            style.spacing.button_padding = egui::vec2(6.0, 6.0);
        });

        // Arquivo corrompido ou ilegivel: abre vazio e mostra o motivo, sem
        // sobrescrever o arquivo ate uma alteracao de verdade.
        let (estado, mensagem) = match armazenamento::carregar(&dir) {
            Ok(estado) => (estado, None),
            Err(erro) => (Estado::default(), Some(erro)),
        };
        let mut sessao = Sessao::novo(estado, relogio::hoje_utc());
        sessao.mensagem = mensagem;

        Aplicativo { sessao, dir }
    }

    /// Aplica a acao e, quando ela muda o estado, grava atomicamente.
    fn aplica(&mut self, acao: Acao) {
        let mudou = self.sessao.executa(acao);
        // A tela inicial mostra "hoje": recalculado ao voltar para ela, nunca
        // no meio de um formulario.
        if self.sessao.modo == Modo::Inicio {
            self.sessao.hoje = relogio::hoje_utc();
        }
        if mudou && let Err(erro) = armazenamento::salvar(&self.dir, &self.sessao.estado) {
            self.sessao.mensagem = Some(erro);
        }
    }

    /// JSON da exportacao de backup, se a sessao estiver nela.
    fn backup_exportado(&self) -> Option<&str> {
        match &self.sessao.modo {
            Modo::Backup {
                texto,
                importar: false,
            } => Some(texto),
            _ => None,
        }
    }

    /// Desenha as linhas da sessao, o campo de texto quando ativo e o teclado
    /// numerico. Devolve a acao tocada, se houver.
    fn desenha(&mut self, ui: &mut egui::Ui) -> Option<Acao> {
        let mut acao = None;
        let exportado = self.backup_exportado().map(str::to_owned);

        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        for linha in self.sessao.linhas() {
            let mut rotulo =
                egui::Label::new(egui::RichText::new(linha.clone()).monospace().color(BRANCO))
                    .sense(egui::Sense::click());
            // O JSON do backup e uma unica linha enorme: quebrada, cabe na
            // tela. Toques nas outras linhas seguem o alinhamento das colunas.
            let json = exportado.as_deref() == Some(linha.as_str());
            if json {
                rotulo = rotulo.wrap();
            }
            if ui.add(rotulo).clicked() {
                acao = acao_da_linha(&linha).or(if json { Some(Acao::Copiar) } else { None });
            }
        }

        if exportado.is_some() {
            ui.add_space(8.0);
            if botao(ui, "copiar").clicked() {
                acao = Some(Acao::Copiar);
            }
        }

        // Unico ponto que usa o teclado do sistema: campo de texto do
        // formulario e o JSON colado na importacao de backup. O buffer e
        // editado no lugar, entao texto e tela nunca divergem.
        if self.sessao.pede_teclado_sistema() {
            ui.add_space(8.0);
            match &mut self.sessao.modo {
                Modo::Formulario(formulario) => {
                    ui.add(
                        egui::TextEdit::singleline(&mut formulario.valores[formulario.campo])
                            .desired_width(f32::INFINITY),
                    );
                }
                Modo::Backup {
                    texto,
                    importar: true,
                } => {
                    ui.add(
                        egui::TextEdit::multiline(texto)
                            .desired_width(f32::INFINITY)
                            .desired_rows(4),
                    );
                }
                _ => {}
            }
        }

        if let Some(tocado) = teclado(ui, self.sessao.aceita_teclado()) {
            acao = Some(tocado);
        }

        acao
    }
}

impl eframe::App for Aplicativo {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        PRETO.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let moldura = egui::Frame::NONE
            .fill(PRETO)
            .inner_margin(egui::Margin::same(16));
        let mut acao = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                moldura.show(ui, |ui| {
                    acao = self.desenha(ui);
                });
            });
        if let Some(acao) = acao {
            // Copiar precisa do contexto da janela, entao nao passa pela
            // sessao: o JSON ja esta pronto em `Modo::Backup`.
            if acao == Acao::Copiar {
                if let Some(texto) = self.backup_exportado() {
                    ui.ctx().copy_text(texto.to_owned());
                    self.sessao.mensagem = Some("JSON copiado".to_string());
                }
            } else {
                self.aplica(acao);
            }
            ui.ctx().request_repaint();
        }
    }
}

/// Traduz uma linha tocavel de volta para a acao equivalente: `> lancar
/// entrada` vira `Comando(LancarEntrada)` e `1 lancar entrada` idem. Linhas
/// do quadro, da lista e o prompt (`> █`) nao casam com nenhum comando.
fn acao_da_linha(linha: &str) -> Option<Acao> {
    if let Some(resto) = linha.strip_prefix("> ") {
        let texto = resto.trim_end_matches('█').trim();
        return COMANDOS
            .iter()
            .copied()
            .find(|c| c.rotulo() == texto)
            .map(Acao::Comando);
    }
    let (numero, rotulo) = linha.split_once(' ')?;
    let numero: u8 = numero.parse().ok()?;
    let comando = Comando::de_numero(numero)?;
    (comando.rotulo() == rotulo).then_some(Acao::Comando(comando))
}

/// Teclado numerico desenhado pelo app: `1..9`, `,`, `0`, `⌫` e `OK`/`CANCELAR`.
/// Quando `numerico` e falso (campo de texto do sistema ativo) so as teclas de
/// navegacao aparecem, para nao brigar com o teclado do sistema.
fn teclado(ui: &mut egui::Ui, numerico: bool) -> Option<Acao> {
    let mut acao = None;
    ui.add_space(12.0);
    egui::Grid::new("teclado")
        .num_columns(3)
        .spacing([8.0, 8.0])
        .show(ui, |ui| {
            if numerico {
                for linha in [[1u8, 2, 3], [4, 5, 6], [7, 8, 9]] {
                    for digito in linha {
                        if botao(ui, &digito.to_string()).clicked() {
                            acao = Some(Acao::Digito(digito));
                        }
                    }
                    ui.end_row();
                }
                if botao(ui, ",").clicked() {
                    acao = Some(Acao::Ponto);
                }
                if botao(ui, "0").clicked() {
                    acao = Some(Acao::Digito(0));
                }
                if botao(ui, "⌫").clicked() {
                    acao = Some(Acao::Apagar);
                }
                ui.end_row();
            }
            if botao(ui, "OK").clicked() {
                acao = Some(Acao::Confirmar);
            }
            if botao(ui, "CANCELAR").clicked() {
                acao = Some(Acao::Voltar);
            }
            ui.end_row();
        });
    acao
}

fn botao(ui: &mut egui::Ui, texto: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(texto).monospace().color(BRANCO))
            .fill(PRETO)
            .stroke(egui::Stroke::new(1.0, BRANCO))
            .corner_radius(0)
            .min_size(egui::vec2(72.0, 44.0)),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::telas;

    #[test]
    fn linha_de_comando_vira_a_acao_do_menu() {
        assert_eq!(
            acao_da_linha("> lancar entrada"),
            Some(Acao::Comando(Comando::LancarEntrada))
        );
        assert_eq!(
            acao_da_linha("7 backup"),
            Some(Acao::Comando(Comando::Backup))
        );
    }

    #[test]
    fn linhas_decorativas_e_o_prompt_nao_sao_tocaveis() {
        for linha in [
            telas::PROMPT,
            "┌──────────┐",
            "│ na conta │",
            "na conta  R$ 10,00",
            "!",
            "! opcao invalida: 9",
            "sem lancamentos",
        ] {
            assert_eq!(acao_da_linha(linha), None, "{linha:?}");
        }
    }

    #[test]
    fn numero_que_nao_bate_com_o_rotulo_nao_e_tocavel() {
        // Um lancamento real da lista ("1 2026-11-15 R$ 10,00 entrada x")
        // comeca com numero, mas nao e um comando do menu.
        assert_eq!(acao_da_linha("1 2026-11-15 R$ 10,00 entrada mercado"), None);
        assert_eq!(acao_da_linha("8 nao existe"), None);
    }

    #[test]
    fn toda_linha_de_comando_da_tela_inicial_e_tocavel() {
        let sessao = Sessao::novo(nancias_core::Estado::default(), relogio::hoje_utc());
        let linhas = sessao.linhas();
        for comando in COMANDOS {
            let esperada = format!("> {}", comando.rotulo());
            assert!(linhas.contains(&esperada), "falta {esperada:?}");
            assert_eq!(acao_da_linha(&esperada), Some(Acao::Comando(comando)));
        }
    }
}
