//! Linear / polynomial regression and logistic regression (one struct, two tasks).


use super::{loss_of, sigmoid};
use crate::viz::data::{Dataset, Task};
use crate::viz::model::{pf, Params, StepStats, VizModel};

// ───────────────────────── linear / logistic ─────────────────────────

pub struct LinearModel {
    task: Task,
    degree: usize,
    lr: f64,
    l2: f64,
    w: Vec<f64>,
}

impl LinearModel {
    pub fn new(task: Task) -> Self {
        Self { task, degree: 1, lr: 0.1, l2: 0.0, w: vec![] }
    }
    fn phi(&self, x: [f64; 2]) -> Vec<f64> {
        let mut f = Vec::new();
        match self.task {
            Task::Regression => {
                for k in 0..=self.degree {
                    f.push(x[0].powi(k as i32));
                }
            }
            Task::Classification | Task::Clustering => {
                for total in 0..=self.degree {
                    for i in 0..=total {
                        f.push(x[0].powi((total - i) as i32) * x[1].powi(i as i32));
                    }
                }
            }
        }
        f
    }
    fn pred_phi(&self, phi: &[f64]) -> f64 {
        let z: f64 = self.w.iter().zip(phi).map(|(w, f)| w * f).sum();
        match self.task {
            Task::Classification | Task::Clustering => sigmoid(z),
            Task::Regression => z,
        }
    }
}

impl VizModel for LinearModel {
    fn reset(&mut self, p: &Params, _d: &Dataset, _seed: u64) {
        self.degree = pf(p, "degree").max(1.0) as usize;
        self.lr = pf(p, "lr");
        self.l2 = pf(p, "l2");
        self.w = vec![0.0; self.phi([0.0, 0.0]).len()];
    }
    fn set_param(&mut self, key: &str, v: f64) {
        match key {
            "lr" => self.lr = v,
            "l2" => self.l2 = v,
            _ => {}
        }
    }
    fn step(&mut self, data: &Dataset) -> StepStats {
        let n = data.train.len().max(1) as f64;
        let mut g = vec![0.0; self.w.len()];
        for s in &data.train {
            let phi = self.phi(s.x);
            let p = self.pred_phi(&phi);
            let e = match self.task {
                Task::Classification | Task::Clustering => p - s.y,
                Task::Regression => 2.0 * (p - s.y),
            };
            for (gi, f) in g.iter_mut().zip(&phi) {
                *gi += e * f;
            }
        }
        for k in 0..self.w.len() {
            let reg = if k == 0 { 0.0 } else { self.l2 * self.w[k] };
            self.w[k] -= self.lr * (g[k] / n + reg);
        }
        self.evaluate(data)
    }
    fn evaluate(&self, data: &Dataset) -> StepStats {
        StepStats {
            train_loss: loss_of(self.task, &data.train, |x| self.predict(x)),
            test_loss: loss_of(self.task, &data.test, |x| self.predict(x)),
        }
    }
    fn predict(&self, x: [f64; 2]) -> f64 {
        self.pred_phi(&self.phi(x))
    }
    fn loss_name(&self) -> &'static str {
        match self.task {
            Task::Classification | Task::Clustering => "log-loss",
            Task::Regression => "MSE",
        }
    }
    fn summary(&self) -> String {
        format!("{} weights", self.w.len())
    }
}

