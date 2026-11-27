//! Central area: picks the best grid (rows x columns) for the algorithm panels and draws them.

use eframe::egui::{self, Frame, Margin, RichText, Stroke};
use egui_phosphor::regular as icon;

use super::VizApp;
use crate::viz::ui::card::{CardEvent, CardLayout, MIN_CARD_W, MIN_SIDE, draw_card, plan_card};
use crate::viz::ui::icons::group_icon;

impl VizApp {
    pub(super) fn canvas(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(pal.canvas).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                if self.panels.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}  Pick one or more algorithms in the bar above",
                                icon::BRAIN
                            ))
                            .size(16.0)
                            .color(pal.weak),
                        );
                    });
                    return;
                }
                // Measure BEFORE entering the scroll area (inside it the width is unbounded).
                let avail_w = ui.available_width() - 4.0;
                let avail_h = (ui.available_height() - 10.0).max(100.0);
                let gap = ui.spacing().item_spacing;
                let n = self.panels.len();
                let max_cols =
                    (((avail_w + gap.x) / (MIN_CARD_W + gap.x)).floor() as usize).clamp(1, n);

                // Try every column count; keep the one that gives the biggest plots.
                let eval = |cols: usize,
                            constrained: bool|
                 -> (f32, usize, f32, Option<f32>, CardLayout) {
                    let rows = (n + cols - 1) / cols;
                    let cw = (avail_w - gap.x * (cols as f32 - 1.0)) / cols as f32;
                    let ch = (avail_h - gap.y * (rows as f32 - 1.0)) / rows as f32;
                    let (lay, fixed_h) = if constrained {
                        (plan_card(cw, ch, f32::MAX), Some(ch))
                    } else {
                        (plan_card(cw, 1.0e6, 380.0), None)
                    };
                    let empty = (rows * cols - n) as f32;
                    (
                        lay.side - 20.0 * empty + 0.01 * cols as f32,
                        cols,
                        cw,
                        fixed_h,
                        lay,
                    )
                };
                let pick = |constrained: bool| {
                    (1..=max_cols)
                        .map(|c| eval(c, constrained))
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .unwrap()
                };
                let mut best = pick(true);
                if best.4.side < MIN_SIDE {
                    best = pick(false); // not enough room: natural card size + vertical scroll
                }
                let (_, cols, cw, fixed_h, lay) = best;

                let mut events: Vec<(usize, CardEvent)> = Vec::new();
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for row in self.panels.chunks_mut(cols) {
                            ui.horizontal_top(|ui| {
                                for p in row.iter_mut() {
                                    Frame::new()
                                        .fill(pal.card)
                                        .stroke(Stroke::new(1.0_f32, pal.border))
                                        .corner_radius(10.0)
                                        .inner_margin(0.0)
                                        .show(ui, |ui| {
                                            ui.set_width(cw - 2.0);
                                            if let Some(h) = fixed_h {
                                                ui.set_min_height(h - 2.0);
                                            }
                                            // Frame inherits the parent's (horizontal) layout – force top-down.
                                            ui.vertical(|ui| {
                                                let e = &self.registry[p.entry];
                                                let entry = p.entry;
                                                let ev = draw_card(
                                                    ui,
                                                    &pal,
                                                    p,
                                                    e.name,
                                                    group_icon(e.group),
                                                    &self.data,
                                                    self.show_test,
                                                    &lay,
                                                    cw - 2.0,
                                                );
                                                if let Some(ev) = ev {
                                                    events.push((entry, ev));
                                                }
                                            });
                                        });
                                }
                            });
                        }
                    });

                // Card buttons that need the dataset are applied here.
                for (entry, ev) in events {
                    if let Some(p) = self.panels.iter_mut().find(|p| p.entry == entry) {
                        match ev {
                            CardEvent::Step => p.step(&self.data),
                            CardEvent::Reset => p.reset(&self.data, self.seed),
                        }
                    }
                }
            });
    }
}
