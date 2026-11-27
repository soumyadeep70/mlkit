//! Second top bar: one chip per algorithm. Multi-select; chips that can't handle the
//! current task/dataset are disabled (hover for the reason).

use eframe::egui::{self, Frame, Margin, RichText, Vec2};

use super::VizApp;
use crate::viz::ui::icons::group_icon;

impl VizApp {
    pub(super) fn algo_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let kind = self.kind;
        let mut toggle: Option<(usize, bool)> = None;

        egui::TopBottomPanel::top("algo_bar")
            .exact_height(48.0)
            .frame(
                Frame::new()
                    .fill(pal.nav)
                    .inner_margin(Margin::symmetric(14, 7)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new("ALGORITHMS")
                            .size(11.0)
                            .strong()
                            .color(pal.weak),
                    );
                    ui.add_space(4.0);
                    egui::ScrollArea::horizontal()
                        .id_salt("algo_bar_scroll")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                for (i, e) in self.registry.iter().enumerate() {
                                    if !e.supports(kind) {
                                        continue;
                                    }
                                    let on = self.panels.iter().any(|p| p.entry == i);
                                    let text = RichText::new(format!(
                                        "{}  {}",
                                        group_icon(e.group),
                                        e.short
                                    ));
                                    let btn = egui::Button::new(text)
                                        .selected(on)
                                        .min_size(Vec2::new(0.0, 32.0));
                                    if ui.add(btn).clicked() {
                                        toggle = Some((i, !on));
                                    }
                                }
                            });
                        });
                });
            });

        if let Some((i, on)) = toggle {
            self.toggle_algo(i, on);
        }
    }
}
