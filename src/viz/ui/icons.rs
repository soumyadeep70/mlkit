//! Icon choices (Phosphor font) for tasks, datasets and algorithm groups.

use egui_phosphor::regular as icon;

use crate::viz::data::{DatasetKind, Task};

pub(crate) fn task_icon(t: Task) -> &'static str {
    match t {
        Task::Regression => icon::CHART_LINE_UP,
        Task::Classification => icon::CIRCLES_THREE,
        Task::Clustering => icon::SHAPES,
    }
}

pub(crate) fn dataset_icon(k: DatasetKind) -> &'static str {
    match k {
        DatasetKind::Gaussians => icon::DOTS_NINE,
        DatasetKind::Circle => icon::CIRCLE,
        DatasetKind::Xor => icon::SQUARES_FOUR,
        DatasetKind::Moons => icon::MOON,
        DatasetKind::Spiral => icon::SPIRAL,
        DatasetKind::Linear => icon::LINE_SEGMENT,
        DatasetKind::Sine => icon::WAVE_SINE,
        DatasetKind::Quadratic => icon::CHART_LINE_UP,
        DatasetKind::Blobs => icon::CIRCLES_FOUR,
        DatasetKind::Anisotropic => icon::ARROWS_OUT_CARDINAL,
        DatasetKind::Rings => icon::CIRCLE_DASHED,
        DatasetKind::Crescents => icon::MOON_STARS,
    }
}

pub(crate) fn group_icon(group: &str) -> &'static str {
    match group {
        "Regression" => icon::CHART_LINE_UP,
        "Classification" => icon::CIRCLES_THREE,
        "Clustering" => icon::SHAPES,
        "Neural networks" => icon::GRAPH,
        _ => icon::ATOM,
    }
}
