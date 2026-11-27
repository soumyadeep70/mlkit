//! Top bar: brand, the task selector (exactly one active), theme toggle.

use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Vec2};
use egui_phosphor::regular as icon;

use super::VizApp;
use crate::viz::data::Task;
use crate::viz::theme::ThemeMode;
use crate::viz::ui::icons::task_icon;
use crate::viz::ui::widgets::{icon_badge, vsep};

impl VizApp {
    pub(super) fn task_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        let mut pick = None;
        let mut flip_theme = false;
        let (mut run_all, mut pause_all, mut reset_all) = (false, false, false);

        egui::TopBottomPanel::top("task_bar")
            .exact_height(52.0)
            .frame(
                Frame::new()
                    .fill(pal.panel)
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    icon_badge(ui, icon::BRAIN, 30.0, pal.accent, pal.on_accent);
                    ui.label(RichText::new("mlkit").size(17.0).strong());
                    ui.label(RichText::new("visualizer").size(14.0).color(pal.weak));

                    ui.add_space(12.0);
                    vsep(ui, &pal);
                    ui.add_space(12.0);

                    ui.label(RichText::new("TASK").size(11.0).strong().color(pal.weak));
                    for t in [Task::Regression, Task::Classification, Task::Clustering] {
                        let text =
                            RichText::new(format!("{}  {}", task_icon(t), t.label())).size(14.5);
                        let b = egui::Button::new(text)
                            .selected(self.task == t)
                            .min_size(Vec2::new(0.0, 34.0));
                        if ui.add(b).clicked() {
                            pick = Some(t);
                        }
                    }

                    // Right side (right-to-left): theme toggle, separator, then the global run controls.
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (ic, tip) = match self.theme {
                            ThemeMode::Dark => (icon::SUN, "Switch to light mode"),
                            ThemeMode::Light => (icon::MOON, "Switch to dark mode"),
                        };
                        if ui
                            .add(egui::Button::new(RichText::new(ic).size(19.0)).frame(false))
                            .on_hover_text(tip)
                            .clicked()
                        {
                            flip_theme = true;
                        }
                        ui.add_space(8.0);
                        vsep(ui, &pal);
                        ui.add_space(8.0);

                        let btn = |ic: &str, label: &str| {
                            egui::Button::new(RichText::new(format!("{ic}  {label}")))
                                .min_size(Vec2::new(0.0, 32.0))
                        };
                        // (added right-to-left, so they read: Run all · Pause all · Reset all)
                        let running = self.panels.iter().filter(|p| p.running).count();
                        reset_all |= ui
                            .add(btn(icon::ARROW_COUNTER_CLOCKWISE, "Reset all"))
                            .on_hover_text("Re-initialise every model")
                            .clicked();
                        if running != 0 {
                            pause_all |= ui
                                .add(btn(icon::PAUSE, "Pause all"))
                                .on_hover_text("Pause every panel")
                                .clicked();
                        }
                        if running != self.panels.len() {
                            run_all |= ui
                                .add(btn(icon::PLAY, "Run all"))
                                .on_hover_text("Start every panel")
                                .clicked();
                        }
                    });
                });
            });

        if let Some(t) = pick {
            ctx.memory_mut(|m| m.close_popup()); // don't leave a stale speed menu open
            self.set_task(t);
        }
        if run_all {
            self.panels.iter_mut().for_each(|p| p.running = true);
        }
        if pause_all {
            self.panels.iter_mut().for_each(|p| p.running = false);
        }
        if reset_all {
            self.reset_all();
        }
        if flip_theme {
            let m = self.theme.toggled();
            self.set_theme(ctx, m);
        }
    }
}
