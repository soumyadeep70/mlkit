//! One chart card: header bar (name, run controls, epoch pill) + plot + loss curve,
//! and the per-card layout planner (`plan_card`) that decides stacked vs side-by-side.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Pos2, Rect, RichText, Sense,
    Stroke, Vec2, text::LayoutJob, text::TextWrapping,
};
use egui_phosphor::regular as icon;

use super::plots::{draw_class_plot, draw_cluster_plot, draw_curve, draw_reg_plot, frame};
use super::widgets::icon_btn;
use crate::viz::data::{Dataset, Task};
use crate::viz::panel::Panel;
use crate::viz::theme::Palette;

pub(crate) const MIN_CARD_W: f32 = 300.0;
pub(crate) const MIN_SIDE: f32 = 200.0;
pub(crate) const HEADER_H: f32 = 36.0;
pub(crate) const BODY_PAD: f32 = 8.0;
pub(crate) const STATS_H: f32 = 56.0; // legend line + summary line + spacing
pub(crate) const MIN_LOSS_H: f32 = 80.0;

/// Things a card asks the app to do (they need the dataset, which the card doesn't own).
pub(crate) enum CardEvent {
    Step,
    Reset,
}

#[derive(Clone, Copy)]
pub(crate) struct CardLayout {
    pub(crate) wide: bool, // plot left / loss right  (else plot on top, loss below)
    pub(crate) side: f32,  // square plot size
    pub(crate) loss_h: f32, // loss-curve height
}

/// Decide how to arrange one card of outer size `cw` x `ch`.
pub(crate) fn plan_card(cw: f32, ch: f32, max_side: f32) -> CardLayout {
    let bw = (cw - 2.0 - 2.0 * BODY_PAD).max(100.0);
    let bh = (ch - 2.0 - HEADER_H - 2.0 * BODY_PAD).max(100.0);
    let stacked_side = bw.min(bh - MIN_LOSS_H - STATS_H).min(max_side).max(60.0);
    let wide_side = bh.min(bw * 0.6).min(max_side).max(60.0);
    if bw >= 520.0 && wide_side * 1.15 > stacked_side {
        CardLayout {
            wide: true,
            side: wide_side,
            loss_h: (wide_side - STATS_H).clamp(MIN_LOSS_H, 480.0),
        }
    } else {
        CardLayout {
            wide: false,
            side: stacked_side,
            loss_h: (bh - stacked_side - STATS_H).clamp(MIN_LOSS_H, 360.0),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_card(
    ui: &mut egui::Ui,
    pal: &Palette,
    p: &mut Panel,
    name: &str,
    ic: &str,
    data: &Dataset,
    show_test: bool,
    lay: &CardLayout,
    w: f32,
) -> Option<CardEvent> {
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut event = None;

    // ── header bar ──
    let (hr, _) = ui.allocate_exact_size(Vec2::new(w, HEADER_H), Sense::hover());
    let hp = ui.painter_at(hr);
    hp.rect_filled(
        hr,
        CornerRadius {
            nw: 9,
            ne: 9,
            sw: 0,
            se: 0,
        },
        pal.card_header,
    );
    hp.line_segment(
        [hr.left_bottom(), hr.right_bottom()],
        Stroke::new(1.0_f32, pal.border),
    );

    // epoch pill (right edge)
    let right = if p.model.iterative() {
        format!("epoch {}", p.epoch)
    } else {
        "no epochs".to_string()
    };
    let g = hp.layout_no_wrap(right, FontId::monospace(11.5), pal.weak);
    let pill_w = g.size().x + 16.0;
    let pill = Rect::from_min_size(
        Pos2::new(hr.right() - 10.0 - pill_w, hr.center().y - 10.0),
        Vec2::new(pill_w, 20.0),
    );
    hp.rect_filled(pill, 10.0, pal.chip);
    hp.galley(
        Pos2::new(pill.left() + 8.0, pill.center().y - g.size().y / 2.0),
        g,
        pal.weak,
    );

    // run controls (left of the pill) – only for iterative models
    let mut name_right = pill.left() - 8.0;
    if p.model.iterative() {
        const CTRL_W: f32 = 4.0 * 26.0 + 3.0 * 2.0;
        let ctrl = Rect::from_min_max(
            Pos2::new(pill.left() - 6.0 - CTRL_W, hr.top()),
            Pos2::new(pill.left() - 6.0, hr.bottom()),
        );
        name_right = ctrl.left() - 6.0;
        ui.scope_builder(egui::UiBuilder::new().max_rect(ctrl).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let (pic, tip) = if p.running { (icon::PAUSE, "Pause") } else { (icon::PLAY, "Play") };
            if icon_btn(ui, pal, pic, tip, pal.accent).clicked() {
                p.running = !p.running;
            }
            if icon_btn(ui, pal, icon::SKIP_FORWARD, "Run one epoch", pal.text).clicked() {
                p.running = false;
                event = Some(CardEvent::Step);
            }
            if icon_btn(ui, pal, icon::ARROW_COUNTER_CLOCKWISE, "Re-initialise this model", pal.text).clicked() {
                event = Some(CardEvent::Reset);
            }
            // speed popover
            ui.scope(|ui| {
                let v = ui.visuals_mut();
                v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                v.widgets.inactive.bg_stroke = Stroke::NONE;
                let label = if p.unrestricted { icon::INFINITY } else { icon::GAUGE };
                ui.menu_button(RichText::new(label).size(16.0).color(pal.text), |ui| {
                    ui.set_min_width(230.0);
                    ui.label(RichText::new("Training speed").strong());
                    ui.add_space(2.0);
                    ui.checkbox(&mut p.unrestricted, "Unrestricted (as fast as possible)");
                    ui.add_enabled(
                        !p.unrestricted,
                        egui::Slider::new(&mut p.epochs_per_frame, 1..=200).logarithmic(true).suffix(" epochs/frame"),
                    );
                    ui.label(
                        RichText::new("Unrestricted trains for ~6 ms every frame, so the UI stays smooth.")
                            .small()
                            .color(pal.weak),
                    );
                })
                .response
                .on_hover_text("Training speed");
            });
        });
    }

    // icon + (truncated) name on the left
    let name_left = hr.left() + 36.0;
    hp.text(
        hr.left_center() + Vec2::new(12.0, 0.0),
        Align2::LEFT_CENTER,
        ic,
        FontId::proportional(17.0),
        pal.accent,
    );
    let mut job =
        LayoutJob::simple_singleline(name.to_owned(), FontId::proportional(14.0), pal.text);
    job.wrap = TextWrapping {
        max_width: (name_right - name_left).max(30.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let ng = hp.layout_job(job);
    hp.galley(
        Pos2::new(name_left, hr.center().y - ng.size().y / 2.0),
        ng,
        pal.text,
    );

    // ── body ──
    let p: &Panel = p;
    Frame::new().inner_margin(BODY_PAD).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let bw = w - 2.0 * BODY_PAD;
            if lay.wide {
                let gap = ui.spacing().item_spacing.x;
                ui.horizontal_top(|ui| {
                    draw_main_plot(ui, pal, p, data, show_test, lay.side);
                    ui.vertical(|ui| {
                        let rest = (bw - lay.side - gap).max(100.0);
                        ui.set_width(rest);
                        draw_info(ui, pal, p, data, rest, lay.loss_h);
                    });
                });
            } else {
                let pad = ((bw - lay.side) / 2.0 - ui.spacing().item_spacing.x).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(pad);
                    draw_main_plot(ui, pal, p, data, show_test, lay.side);
                });
                draw_info(ui, pal, p, data, bw, lay.loss_h);
            }
        });
    });
    event
}

fn draw_main_plot(
    ui: &mut egui::Ui,
    pal: &Palette,
    p: &Panel,
    data: &Dataset,
    show_test: bool,
    side: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, pal.plot_bg);
    match data.kind.task() {
        Task::Classification => draw_class_plot(&painter, pal, rect, p, data, show_test),
        Task::Regression => draw_reg_plot(&painter, pal, rect, p, data, show_test),
        Task::Clustering => draw_cluster_plot(&painter, pal, rect, p, data),
    }
    frame(&painter, rect, Stroke::new(1.0_f32, pal.border));
}

fn legend_item(ui: &mut egui::Ui, color: Color32, text: String) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 14.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 4.0, color);
    ui.label(RichText::new(text).monospace().size(12.0));
}

fn draw_info(ui: &mut egui::Ui, pal: &Palette, p: &Panel, data: &Dataset, w: f32, loss_h: f32) {
    let has_test = !data.test.is_empty();
    if p.model.iterative() {
        let (lrect, _) = ui.allocate_exact_size(Vec2::new(w, loss_h), Sense::hover());
        let lp = ui.painter_at(lrect);
        lp.rect_filled(lrect, 0.0, pal.plot_bg);
        for f in [0.25_f32, 0.5, 0.75] {
            let y = lrect.bottom() - lrect.height() * f;
            lp.line_segment(
                [Pos2::new(lrect.left(), y), Pos2::new(lrect.right(), y)],
                Stroke::new(1.0_f32, pal.border.gamma_multiply(0.5)),
            );
        }
        let ymax = p
            .train_hist
            .iter()
            .chain(if has_test {
                p.test_hist.iter()
            } else {
                [].iter()
            })
            .copied()
            .filter(|v| v.is_finite())
            .fold(1e-6_f32, f32::max);
        if has_test {
            draw_curve(&lp, lrect, &p.test_hist, ymax, pal.test);
        }
        draw_curve(&lp, lrect, &p.train_hist, ymax, pal.train);
        lp.text(
            lrect.left_top() + Vec2::new(5.0, 3.0),
            Align2::LEFT_TOP,
            format!("{ymax:.2}"),
            FontId::proportional(10.0),
            pal.weak,
        );
        lp.text(
            lrect.left_bottom() + Vec2::new(5.0, -3.0),
            Align2::LEFT_BOTTOM,
            "0",
            FontId::proportional(10.0),
            pal.weak,
        );
        frame(&lp, lrect, Stroke::new(1.0_f32, pal.border));
    }

    if let (Some(a), Some(b)) = (p.train_hist.last(), p.test_hist.last()) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            legend_item(ui, pal.train, format!("train {a:.4}"));
            if has_test {
                ui.add_space(8.0);
                legend_item(ui, pal.test, format!("test {b:.4}"));
            }
            ui.add_space(8.0);
            ui.label(RichText::new(p.model.loss_name()).small().color(pal.weak));
        });
    }
    let s = p.model.summary();
    if !s.is_empty() {
        ui.label(RichText::new(s).small().color(pal.weak));
    }
}
