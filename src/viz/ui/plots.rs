//! Low-level painters: decision heatmap, regression curve, loss curve.
//! Pure drawing – they only read a `Panel` and a `Dataset`.

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Shape, Stroke};

use crate::viz::data::Dataset;
use crate::viz::panel::Panel;
use crate::viz::theme::Palette;

pub(crate) const REG_Y: f64 = 1.5;
pub(crate) const ORANGE: (u8, u8, u8) = (0xf5, 0x93, 0x22); // class 0
pub(crate) const BLUE: (u8, u8, u8) = (0x08, 0x77, 0xbd); // class 1

pub(crate) fn class_color(p: f32, alpha: u8) -> Color32 {
    let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * p) as u8;
    Color32::from_rgba_unmultiplied(
        l(ORANGE.0, BLUE.0),
        l(ORANGE.1, BLUE.1),
        l(ORANGE.2, BLUE.2),
        alpha,
    )
}

pub(crate) fn frame(p: &egui::Painter, r: Rect, s: Stroke) {
    let c = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
    ];
    for i in 0..4 {
        p.line_segment([c[i], c[(i + 1) % 4]], s);
    }
}

pub(crate) fn draw_curve(painter: &egui::Painter, r: Rect, h: &[f32], ymax: f32, color: Color32) {
    let n = h.len();
    if n < 2 {
        return;
    }
    let stride = (n / (r.width() as usize).max(1)).max(1);
    let mut pts = Vec::new();
    let mut i = 0;
    while i < n {
        pts.push(i);
        i += stride;
    }
    if *pts.last().unwrap() != n - 1 {
        pts.push(n - 1);
    }
    let line: Vec<Pos2> = pts
        .into_iter()
        .filter(|&i| h[i].is_finite())
        .map(|i| {
            let x = r.left() + r.width() * i as f32 / (n - 1) as f32;
            let y = r.bottom() - 4.0 - (r.height() - 8.0) * (h[i] / ymax).clamp(0.0, 1.0);
            Pos2::new(x, y)
        })
        .collect();
    if line.len() >= 2 {
        painter.add(Shape::line(line, Stroke::new(1.8_f32, color)));
    }
}

pub(crate) fn draw_class_plot(
    painter: &egui::Painter,
    pal: &Palette,
    r: Rect,
    p: &Panel,
    data: &Dataset,
    show_test: bool,
) {
    let res = p.grid_res;
    let n = res + 1;
    if res > 0 && p.grid.len() == n * n {
        let mut mesh = Mesh::default();
        for j in 0..n {
            for i in 0..n {
                let pos = Pos2::new(
                    r.left() + r.width() * i as f32 / res as f32,
                    r.bottom() - r.height() * j as f32 / res as f32,
                );
                mesh.colored_vertex(pos, class_color(p.grid[j * n + i], pal.heat_alpha));
            }
        }
        for j in 0..res {
            for i in 0..res {
                let a = (j * n + i) as u32;
                let nn = n as u32;
                mesh.add_triangle(a, a + 1, a + nn);
                mesh.add_triangle(a + 1, a + nn + 1, a + nn);
            }
        }
        painter.add(Shape::mesh(mesh));
    }
    let map = |x: [f64; 2]| {
        Pos2::new(
            r.left() + r.width() * ((x[0] + 1.0) / 2.0) as f32,
            r.bottom() - r.height() * ((x[1] + 1.0) / 2.0) as f32,
        )
    };
    for s in &data.train {
        painter.circle(
            map(s.x),
            3.6,
            class_color(s.y as f32, 255),
            Stroke::new(1.2_f32, Color32::WHITE),
        );
    }
    if show_test {
        for s in &data.test {
            painter.circle_stroke(
                map(s.x),
                3.6,
                Stroke::new(1.6_f32, class_color(s.y as f32, 255)),
            );
        }
    }
}

pub(crate) fn draw_reg_plot(
    painter: &egui::Painter,
    pal: &Palette,
    r: Rect,
    p: &Panel,
    data: &Dataset,
    show_test: bool,
) {
    let map = |x: f64, y: f64| {
        Pos2::new(
            r.left() + r.width() * ((x + 1.0) / 2.0) as f32,
            r.bottom() - r.height() * ((y + REG_Y) / (2.0 * REG_Y)) as f32,
        )
    };
    painter.line_segment(
        [map(-1.0, 0.0), map(1.0, 0.0)],
        Stroke::new(1.0_f32, pal.border),
    );
    let blue = Color32::from_rgb(BLUE.0, BLUE.1, BLUE.2);
    for s in &data.train {
        painter.circle(
            map(s.x[0], s.y),
            3.2,
            blue,
            Stroke::new(1.2_f32, Color32::WHITE),
        );
    }
    if show_test {
        for s in &data.test {
            painter.circle_stroke(map(s.x[0], s.y), 3.2, Stroke::new(1.6_f32, blue));
        }
    }
    let n = p.grid.len();
    if n >= 2 {
        let line: Vec<Pos2> = (0..n)
            .map(|i| map(i as f64 / (n - 1) as f64 * 2.0 - 1.0, p.grid[i] as f64))
            .collect();
        painter.add(Shape::line(
            line,
            Stroke::new(2.6_f32, Color32::from_rgb(ORANGE.0, ORANGE.1, ORANGE.2)),
        ));
    }
}

/// Categorical colour for cluster `id` (negative = noise / unassigned).
pub(crate) fn cluster_color(id: f32, alpha: u8) -> Color32 {
    const PAL: [(u8, u8, u8); 8] = [
        (0x4e, 0x79, 0xa7), // blue
        (0xf2, 0x8e, 0x2b), // orange
        (0xe1, 0x57, 0x59), // red
        (0x76, 0xb7, 0xb2), // teal
        (0x59, 0xa1, 0x4f), // green
        (0xed, 0xc9, 0x48), // yellow
        (0xb0, 0x7a, 0xa1), // purple
        (0xff, 0x9d, 0xa7), // pink
    ];
    if id < 0.0 {
        return Color32::from_rgba_unmultiplied(0x80, 0x84, 0x90, alpha);
    }
    let (r, g, b) = PAL[(id.round() as usize) % PAL.len()];
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

pub(crate) fn draw_cluster_plot(
    painter: &egui::Painter,
    pal: &Palette,
    r: Rect,
    p: &Panel,
    data: &Dataset,
) {
    let res = p.grid_res;
    let n = res + 1;
    // Region map: one flat-coloured quad per cell (no blending across cluster borders).
    if res > 0 && p.grid.len() == n * n {
        let mut mesh = Mesh::default();
        let (cw, ch) = (r.width() / res as f32, r.height() / res as f32);
        let alpha = pal.heat_alpha.saturating_sub(40);
        for j in 0..res {
            for i in 0..res {
                let col = cluster_color(p.grid[j * n + i], alpha);
                let x0 = r.left() + cw * i as f32;
                let y1 = r.bottom() - ch * j as f32;
                let base = mesh.vertices.len() as u32;
                mesh.colored_vertex(Pos2::new(x0, y1 - ch), col);
                mesh.colored_vertex(Pos2::new(x0 + cw, y1 - ch), col);
                mesh.colored_vertex(Pos2::new(x0 + cw, y1), col);
                mesh.colored_vertex(Pos2::new(x0, y1), col);
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.add_triangle(base, base + 2, base + 3);
            }
        }
        painter.add(Shape::mesh(mesh));
    }
    let map = |x: [f64; 2]| {
        Pos2::new(
            r.left() + r.width() * ((x[0] + 1.0) / 2.0) as f32,
            r.bottom() - r.height() * ((x[1] + 1.0) / 2.0) as f32,
        )
    };
    for s in &data.train {
        let id = p.model.predict(s.x) as f32;
        painter.circle(
            map(s.x),
            3.6,
            cluster_color(id, 255),
            Stroke::new(1.2_f32, Color32::WHITE),
        );
    }
    for (i, c) in p.model.centers().iter().enumerate() {
        painter.circle(
            map(*c),
            7.5,
            cluster_color(i as f32, 255),
            Stroke::new(2.2_f32, pal.text),
        );
    }
}
