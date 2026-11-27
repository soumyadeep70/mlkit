//! Section 2 – hyper-parameter tuning: one collapsible group per selected algorithm,
//! built from its `ParamSpec`s (live params apply instantly, others re-initialise).

use eframe::egui::{self, RichText};
use egui_phosphor::regular as icon;

use crate::viz::app::VizApp;
use crate::viz::model::ParamKind;
use crate::viz::ui::icons::group_icon;
use crate::viz::ui::widgets::{full_slider, section};

impl VizApp {
    pub(super) fn section_hyperparams(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        section(ui, &pal, icon::SLIDERS_HORIZONTAL, "Hyperparameter tuning", |ui| {
            if self.panels.is_empty() {
                ui.label(RichText::new("Select an algorithm in the bar above to tune it here.").small().color(pal.weak));
                return;
            }
            for (pi, p) in self.panels.iter_mut().enumerate() {
                let entry = &self.registry[p.entry];
                let (data, seed) = (&self.data, self.seed);
                let title = RichText::new(format!("{}  {}", group_icon(entry.group), entry.name)).strong();
                egui::CollapsingHeader::new(title).id_salt(entry.id).default_open(true).show(ui, |ui| {
                    let mut changes: Vec<(&'static str, f64, bool)> = Vec::new();
                    ui.spacing_mut().item_spacing.y = 3.0;

                    for spec in &p.spec {
                        let cur = *p.values.get(spec.key).unwrap_or(&spec.default);
                        let mut v = cur;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(spec.label).small().color(pal.weak));
                            if spec.live {
                                ui.label(RichText::new(icon::LIGHTNING).small().color(pal.accent))
                                    .on_hover_text("Live: applies instantly without restarting training");
                            }
                        });
                        match &spec.kind {
                            ParamKind::Float { min, max, log } => {
                                full_slider(ui, egui::Slider::new(&mut v, *min..=*max).logarithmic(*log)).on_hover_text(spec.help);
                            }
                            ParamKind::Int { min, max } => {
                                full_slider(ui, egui::Slider::new(&mut v, *min..=*max).integer()).on_hover_text(spec.help);
                            }
                            ParamKind::Choice(opts) => {
                                let mut idx = cur as usize;
                                egui::ComboBox::from_id_salt((pi, spec.key))
                                    .width(ui.available_width() - 24.0)
                                    .selected_text(opts[idx.min(opts.len() - 1)])
                                    .show_ui(ui, |ui| {
                                        for (i, o) in opts.iter().enumerate() {
                                            ui.selectable_value(&mut idx, i, *o);
                                        }
                                    })
                                    .response
                                    .on_hover_text(spec.help);
                                v = idx as f64;
                            }
                        }
                        ui.add_space(6.0);
                        if (v - cur).abs() > f64::EPSILON {
                            changes.push((spec.key, v, spec.live));
                        }
                    }

                    let defaults = ui.small_button(format!("{}  Reset defaults", icon::ARROW_COUNTER_CLOCKWISE)).clicked();
                    let mut needs_reset = defaults;
                    if defaults {
                        for s in &p.spec {
                            p.values.insert(s.key, s.default);
                        }
                    }
                    for (k, v, live) in changes {
                        p.values.insert(k, v);
                        if live {
                            p.model.set_param(k, v);
                        } else {
                            needs_reset = true;
                        }
                    }
                    if needs_reset {
                        p.reset(data, seed);
                    }
                    ui.add_space(6.0);
                });
            }
        });
    }
}
