//! The ONE left pane: three collapsible sections, one file each.

mod dataset;
mod general;
mod hyperparams;

use eframe::egui::{self, Frame, Margin};

use super::VizApp;

impl VizApp {
    pub(super) fn sidebar(&mut self, ctx: &egui::Context) {
        let pal = self.pal;
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(340.0)
            .width_range(290.0..=520.0)
            .frame(Frame::new().fill(pal.panel).inner_margin(Margin::symmetric(12, 10)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    self.section_dataset(ui);
                    self.section_hyperparams(ui);
                    self.section_general(ui);
                    ui.add_space(8.0);
                });
            });
    }
}
