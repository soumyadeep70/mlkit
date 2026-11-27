//! Bottom status bar.

use eframe::egui::{self, Frame, Margin, RichText, Sense, Vec2};

use super::VizApp;

impl VizApp {
    pub(super) fn status_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        egui::TopBottomPanel::bottom("status")
            .exact_height(26.0)
            .frame(Frame::new().fill(pal.nav).inner_margin(Margin::symmetric(14, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let running = self.panels.iter().filter(|p| p.is_active()).count();
                    let (col, txt) = if running > 0 { (pal.good, format!("{running} training")) } else { (pal.warn, "Idle".to_string()) };
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, col);
                    let small = |t: String| RichText::new(t).small().color(pal.weak);
                    ui.label(small(txt));
                    ui.label(small("·".into()));
                    let split = if self.data.test.is_empty() {
                        format!("{} points", self.data.train.len())
                    } else {
                        format!("{} train / {} test", self.data.train.len(), self.data.test.len())
                    };
                    ui.label(small(format!("{} · {}  {}", self.task.label(), self.kind.name(), split)));
                    ui.label(small("·".into()));
                    let n = self.panels.len();
                    ui.label(small(format!("{n} algorithm{}", if n == 1 { "" } else { "s" })));
                });
            });
    }
}
