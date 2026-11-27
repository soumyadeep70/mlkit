//! Section 3 – general settings: plot options.

use eframe::egui;
use egui_phosphor::regular as icon;

use crate::viz::app::VizApp;
use crate::viz::data::Task;
use crate::viz::ui::widgets::{field_label, full_slider, section};

impl VizApp {
    pub(super) fn section_general(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let task = self.task;

        section(ui, &pal, icon::GEAR_SIX, "General settings", |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;

            field_label(ui, &pal, "Plots");
            ui.add_enabled(
                task != Task::Clustering,
                egui::Checkbox::new(&mut self.show_test, "Show test points (hollow)"),
            );
            if task != Task::Regression {
                ui.add_space(4.0);
                field_label(ui, &pal, "Decision-boundary resolution");
                full_slider(ui, egui::Slider::new(&mut self.grid_res, 20..=80));
            }
        });
    }
}
