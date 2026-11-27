//! Small reusable, stateless widgets. Each takes the `Palette` explicitly,
//! so nothing here depends on `VizApp`.

use eframe::egui::{self, Align2, Color32, FontId, Frame, Margin, RichText, Sense, Stroke, Vec2};

use crate::viz::theme::Palette;

pub(crate) fn icon_badge(ui: &mut egui::Ui, ic: &str, size: f32, fill: Color32, fg: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(rect, size * 0.26, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        ic,
        FontId::proportional(size * 0.55),
        fg,
    );
}

pub(crate) fn vsep(ui: &mut egui::Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 24.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, pal.border);
}

/// Compact icon-only button (background appears on hover).
pub(crate) fn icon_btn(
    ui: &mut egui::Ui,
    pal: &Palette,
    ic: &str,
    tip: &str,
    color: Color32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, pal.hover);
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        ic,
        FontId::proportional(16.0),
        color,
    );
    resp.on_hover_text(tip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Collapsible rounded card used for the sidebar sections.
pub(crate) fn section(
    ui: &mut egui::Ui,
    pal: &Palette,
    ic: &str,
    title: &str,
    add: impl FnOnce(&mut egui::Ui),
) {
    Frame::new()
        .fill(pal.card)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .corner_radius(10.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::CollapsingHeader::new(
                RichText::new(format!("{ic}  {title}")).strong().size(14.5),
            )
            .default_open(true)
            .show(ui, |ui| {
                ui.add_space(4.0);
                add(ui);
            });
        });
}

pub(crate) fn field_label(ui: &mut egui::Ui, pal: &Palette, text: &str) {
    ui.label(RichText::new(text).small().color(pal.weak));
}

/// Slider that stretches to the width of its container.
pub(crate) fn full_slider(ui: &mut egui::Ui, s: egui::Slider<'_>) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 84.0).max(80.0);
        ui.add(s)
    })
    .inner
}
