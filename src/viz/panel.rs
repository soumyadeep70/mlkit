//! Runtime state of ONE selected algorithm: its model, hyper-parameter values,
//! loss history, cached prediction grid, and its own run/speed controls.
//! No egui code in here – it is plain data + logic.

use web_time::{Duration, Instant};

use super::data::{Dataset, Task};
use super::model::{ParamSpec, Params, VizModel};
use super::registry::AlgoEntry;

const REG_POINTS: usize = 160;
/// In "unrestricted" mode a panel trains for at most this long per frame,
/// so the UI stays responsive while still running as fast as possible.
const UNRESTRICTED_BUDGET: Duration = Duration::from_millis(6);
/// Loss histories are thinned (every 2nd point) beyond this length.
const MAX_HISTORY: usize = 20_000;

pub(crate) struct Panel {
    pub(crate) entry: usize,
    pub(crate) spec: Vec<ParamSpec>,
    pub(crate) values: Params,
    pub(crate) model: Box<dyn VizModel>,
    pub(crate) train_hist: Vec<f32>,
    pub(crate) test_hist: Vec<f32>,
    pub(crate) grid: Vec<f32>,
    pub(crate) grid_res: usize,
    pub(crate) dirty: bool,
    pub(crate) epoch: usize,
    // per-panel run controls
    pub(crate) running: bool,
    pub(crate) epochs_per_frame: u32,
    pub(crate) unrestricted: bool,
}

impl Panel {
    pub(crate) fn new(
        entry: &AlgoEntry,
        idx: usize,
        task: Task,
        data: &Dataset,
        seed: u64,
    ) -> Self {
        let spec = (entry.params)();
        let values = spec.iter().map(|s| (s.key, s.default)).collect();
        let mut p = Panel {
            entry: idx,
            spec,
            values,
            model: (entry.build)(task),
            train_hist: vec![],
            test_hist: vec![],
            grid: vec![],
            grid_res: 0,
            dirty: true,
            epoch: 0,
            running: false,
            epochs_per_frame: 2,
            unrestricted: false,
        };
        p.reset(data, seed);
        p
    }

    pub(crate) fn reset(&mut self, data: &Dataset, seed: u64) {
        self.model.reset(&self.values, data, seed);
        self.train_hist.clear();
        self.test_hist.clear();
        self.epoch = 0;
        let s = self.model.evaluate(data);
        self.train_hist.push(s.train_loss as f32);
        self.test_hist.push(s.test_loss as f32);
        self.dirty = true;
    }

    /// One epoch (no-op for non-iterative models).
    pub(crate) fn step(&mut self, data: &Dataset) {
        if !self.model.iterative() {
            return;
        }
        let s = self.model.step(data);
        self.train_hist.push(s.train_loss as f32);
        self.test_hist.push(s.test_loss as f32);
        self.epoch += 1;
        self.dirty = true;
        if self.train_hist.len() > MAX_HISTORY {
            thin(&mut self.train_hist);
            thin(&mut self.test_hist);
        }
    }

    /// True while this panel wants more frames.
    pub(crate) fn is_active(&self) -> bool {
        self.running && self.model.iterative()
    }

    /// Called once per frame: run as many epochs as this panel's speed allows.
    pub(crate) fn advance(&mut self, data: &Dataset) {
        if !self.is_active() {
            return;
        }
        if self.unrestricted {
            let t = Instant::now();
            loop {
                self.step(data);
                if t.elapsed() >= UNRESTRICTED_BUDGET {
                    break;
                }
            }
        } else {
            for _ in 0..self.epochs_per_frame {
                self.step(data);
            }
        }
    }

    pub(crate) fn refresh_grid(&mut self, res: usize, task: Task) {
        if !self.dirty && self.grid_res == res {
            return;
        }
        self.grid.clear();
        match task {
            Task::Classification | Task::Clustering => {
                for j in 0..=res {
                    for i in 0..=res {
                        let x = i as f64 / res as f64 * 2.0 - 1.0;
                        let y = j as f64 / res as f64 * 2.0 - 1.0;
                        let v = self.model.predict([x, y]);
                        self.grid.push(match task {
                            Task::Clustering => {
                                if v.is_finite() {
                                    v as f32
                                } else {
                                    -1.0
                                }
                            }
                            _ => {
                                if v.is_finite() {
                                    v.clamp(0.0, 1.0) as f32
                                } else {
                                    0.5
                                }
                            }
                        });
                    }
                }
            }
            Task::Regression => {
                for i in 0..REG_POINTS {
                    let x = i as f64 / (REG_POINTS - 1) as f64 * 2.0 - 1.0;
                    let v = self.model.predict([x, 0.0]);
                    self.grid.push(if v.is_finite() {
                        v.clamp(-10.0, 10.0) as f32
                    } else {
                        0.0
                    });
                }
            }
        }
        self.grid_res = res;
        self.dirty = false;
    }
}

fn thin(v: &mut Vec<f32>) {
    let mut i = 0;
    v.retain(|_| {
        i += 1;
        i % 2 == 0
    });
}
