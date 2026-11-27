//! The egui application. `VizApp` owns ALL state; every UI region is an
//! `impl VizApp` block in a child module (children may touch private fields):
//!
//!   task_bar.rs    – top bar: brand, Regression | Classification | Clustering, theme
//!   algo_bar.rs    – second bar: multi-select algorithm chips (greyed when unsupported)
//!   sidebar/       – the single left pane: dataset · hyperparameters · general
//!   canvas.rs      – the grid of algorithm panels
//!   status_bar.rs  – bottom bar

mod algo_bar;
mod canvas;
mod sidebar;
mod status_bar;
mod task_bar;

use eframe::egui;

use crate::viz::data::{Dataset, DatasetKind, Task, generate};
use crate::viz::panel::Panel;
use crate::viz::registry::{AlgoEntry, registry};
use crate::viz::theme::{self, Palette, ThemeMode};

pub struct VizApp {
    registry: Vec<AlgoEntry>,
    /// The ONE active task; everything below follows from it.
    task: Task,
    kind: DatasetKind,
    n_samples: usize,
    noise: f64,
    train_ratio: f64,
    seed: u64,
    data: Dataset,
    panels: Vec<Panel>,
    grid_res: usize,
    show_test: bool,
    theme: ThemeMode,
    pal: Palette,
}

impl VizApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Icon font
        let mut fonts = egui::FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        cc.egui_ctx.set_fonts(fonts);

        let theme = match cc.egui_ctx.system_theme() {
            Some(egui::Theme::Light) => ThemeMode::Light,
            _ => ThemeMode::Dark,
        };
        let pal = theme::apply(&cc.egui_ctx, theme);

        let task = Task::Regression;
        let kind = task.default_dataset();
        let (n, noise, ratio, seed) = (200, 0.1, 0.5, 1);
        Self {
            registry: registry(),
            task,
            kind,
            n_samples: n,
            noise,
            train_ratio: ratio,
            seed,
            data: generate(kind, n, noise, ratio, seed),
            panels: vec![],
            grid_res: 40,
            show_test: true,
            theme,
            pal,
        }
    }

    /// Switch task: the whole app state follows (dataset, algorithms, panels).
    fn set_task(&mut self, task: Task) {
        if task == self.task {
            return;
        }
        self.task = task;
        self.kind = task.default_dataset();
        self.data = generate(
            self.kind,
            self.n_samples,
            self.noise,
            self.train_ratio,
            self.seed,
        );
    }

    /// New data (dataset or generation settings changed): drop algorithms the new
    /// dataset doesn't support, then re-initialise the rest.
    fn regenerate(&mut self) {
        self.data = generate(
            self.kind,
            self.n_samples,
            self.noise,
            self.train_ratio,
            self.seed,
        );
        let kind = self.kind;
        let reg = &self.registry;
        self.panels.retain(|p| reg[p.entry].supports(kind));
        self.reset_all();
    }

    fn toggle_algo(&mut self, i: usize, on: bool) {
        if on {
            if self.registry[i].supports(self.kind) {
                let p = Panel::new(&self.registry[i], i, self.task, &self.data, self.seed);
                self.panels.push(p);
                self.panels.sort_by_key(|p| p.entry);
            }
        } else {
            self.panels.retain(|p| p.entry != i);
        }
    }

    fn reset_all(&mut self) {
        for p in &mut self.panels {
            p.reset(&self.data, self.seed);
            p.running = false;
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.theme = mode;
        self.pal = theme::apply(ctx, mode);
    }

    /// Advance every running panel (each has its own speed) and refresh cached grids.
    fn tick(&mut self, ctx: &egui::Context) {
        let mut any = false;
        for p in &mut self.panels {
            if p.is_active() {
                any = true;
                p.advance(&self.data);
            }
        }
        if any {
            ctx.request_repaint();
        }
        let (task, res) = (self.task, self.grid_res);
        for p in &mut self.panels {
            p.refresh_grid(res, task);
        }
    }
}

impl eframe::App for VizApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Order matters: bars first so the side panel and canvas fill what's left.
        self.task_bar(ctx);
        self.algo_bar(ctx);
        self.status_bar(ctx);
        self.sidebar(ctx);
        self.tick(ctx);
        self.canvas(ctx);
    }
}
