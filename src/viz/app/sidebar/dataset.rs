//! Section 1 – dataset generation (datasets shown are the ones for the active task).

use eframe::egui::{self, Vec2};
use egui_phosphor::regular as icon;

use crate::viz::app::VizApp;
use crate::viz::data::{DatasetKind, Task};
use crate::viz::ui::icons::dataset_icon;
use crate::viz::ui::widgets::{field_label, full_slider, section};

impl VizApp {
    pub(super) fn section_dataset(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let task = self.task;
        let mut regen = false;

        section(ui, &pal, icon::DATABASE, "Dataset generation", |ui| {
            field_label(ui, &pal, &format!("{} datasets", task.label()));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for k in DatasetKind::ALL.iter().filter(|k| k.task() == task) {
                    let text = egui::RichText::new(format!("{}  {}", dataset_icon(*k), k.name()));
                    if ui.add(egui::Button::new(text).selected(self.kind == *k)).clicked() && self.kind != *k {
                        self.kind = *k;
                        regen = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.y = 3.0;
            field_label(ui, &pal, "Samples");
            regen |= full_slider(ui, egui::Slider::new(&mut self.n_samples, 50..=500)).changed();
            ui.add_space(6.0);
            field_label(ui, &pal, if task == Task::Clustering { "Cluster spread" } else { "Noise" });
            regen |= full_slider(ui, egui::Slider::new(&mut self.noise, 0.0..=0.5)).changed();
            if task != Task::Clustering {
                ui.add_space(6.0);
                field_label(ui, &pal, "Train split");
                regen |= full_slider(ui, egui::Slider::new(&mut self.train_ratio, 0.1..=0.9)).changed();
            }
            ui.add_space(6.0);
            field_label(ui, &pal, "Random seed");
            ui.horizontal(|ui| {
                regen |= ui.add(egui::DragValue::new(&mut self.seed)).changed();
                if ui.button(format!("{}  New sample", icon::DICE_FIVE)).clicked() {
                    self.seed = self.seed.wrapping_add(1);
                    regen = true;
                }
            });
        });

        if regen {
            self.regenerate();
        }
    }
}
