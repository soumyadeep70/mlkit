//! Light / dark themes and the colour palette shared by the widgets and plots.

use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle, Theme, Vec2, Visuals};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggled(self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub nav: Color32,         // far-left navigation rail + status bar
    pub panel: Color32,       // settings pane + toolbar
    pub canvas: Color32,      // area behind the chart cards
    pub card: Color32,        // card body
    pub card_header: Color32, // card header bar
    pub plot_bg: Color32,     // plot / input background
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_soft: Color32, // translucent accent (selected rows)
    pub on_accent: Color32,
    pub hover: Color32,
    pub chip: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub train: Color32,
    pub test: Color32,
    pub heat_alpha: u8, // decision-heatmap opacity
}

pub fn palette(mode: ThemeMode) -> Palette {
    let c = Color32::from_rgb;
    match mode {
        ThemeMode::Dark => Palette {
            nav: c(0x13, 0x15, 0x1a),
            panel: c(0x1a, 0x1d, 0x23),
            canvas: c(0x11, 0x13, 0x17),
            card: c(0x1c, 0x1f, 0x26),
            card_header: c(0x24, 0x28, 0x32),
            plot_bg: c(0x0f, 0x11, 0x15),
            border: c(0x2c, 0x31, 0x3c),
            text: c(0xe7, 0xe9, 0xee),
            weak: c(0x8d, 0x94, 0xa3),
            accent: c(0x4d, 0x8d, 0xff),
            accent_soft: Color32::from_rgba_unmultiplied(0x4d, 0x8d, 0xff, 40),
            on_accent: Color32::WHITE,
            hover: c(0x27, 0x2c, 0x37),
            chip: c(0x2b, 0x31, 0x3d),
            good: c(0x3f, 0xb9, 0x50),
            warn: c(0xe3, 0xb3, 0x41),
            train: c(0xe7, 0xe9, 0xee),
            test: c(0xe3, 0xb3, 0x41),
            heat_alpha: 120,
        },
        ThemeMode::Light => Palette {
            nav: c(0xe6, 0xe9, 0xee),
            panel: c(0xf6, 0xf7, 0xf9),
            canvas: c(0xec, 0xee, 0xf2),
            card: c(0xff, 0xff, 0xff),
            card_header: c(0xf1, 0xf3, 0xf7),
            plot_bg: c(0xfb, 0xfc, 0xfe),
            border: c(0xd5, 0xd9, 0xe0),
            text: c(0x1d, 0x21, 0x27),
            weak: c(0x66, 0x70, 0x85),
            accent: c(0x25, 0x63, 0xeb),
            accent_soft: Color32::from_rgba_unmultiplied(0x25, 0x63, 0xeb, 30),
            on_accent: Color32::WHITE,
            hover: c(0xe2, 0xe5, 0xeb),
            chip: c(0xe6, 0xe9, 0xef),
            good: c(0x1a, 0x7f, 0x37),
            warn: c(0xb7, 0x79, 0x1f),
            train: c(0x1d, 0x21, 0x27),
            test: c(0xc2, 0x78, 0x03),
            heat_alpha: 150,
        },
    }
}

fn visuals(mut v: Visuals, p: &Palette) -> Visuals {
    let r = CornerRadius::same(6);
    v.panel_fill = p.panel;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.extreme_bg_color = p.plot_bg;
    v.faint_bg_color = p.card_header;
    v.hyperlink_color = p.accent;
    v.slider_trailing_fill = true;
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0_f32, p.on_accent);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);

    w.inactive.bg_fill = p.chip;
    w.inactive.weak_bg_fill = p.chip;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);

    w.hovered.bg_fill = p.hover;
    w.hovered.weak_bg_fill = p.hover;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    w.hovered.fg_stroke = Stroke::new(1.5_f32, p.text);

    w.active.bg_fill = p.accent_soft;
    w.active.weak_bg_fill = p.accent_soft;
    w.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    w.active.fg_stroke = Stroke::new(1.5_f32, p.text);

    w.open.bg_fill = p.hover;
    w.open.weak_bg_fill = p.hover;
    w.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    w.open.fg_stroke = Stroke::new(1.0_f32, p.text);

    for s in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        s.corner_radius = r;
    }
    v
}

/// Install both themes, switch to `mode`, and return the matching palette.
pub fn apply(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let dark = palette(ThemeMode::Dark);
    let light = palette(ThemeMode::Light);
    ctx.set_visuals_of(Theme::Dark, visuals(Visuals::dark(), &dark));
    ctx.set_visuals_of(Theme::Light, visuals(Visuals::light(), &light));
    ctx.set_theme(match mode {
        ThemeMode::Dark => Theme::Dark,
        ThemeMode::Light => Theme::Light,
    });
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(10.0, 5.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.slider_width = 160.0;
        s.text_styles
            .insert(TextStyle::Heading, FontId::proportional(19.0));
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(11.5));
        s.text_styles
            .insert(TextStyle::Monospace, FontId::monospace(13.0));
    });
    palette(mode)
}
