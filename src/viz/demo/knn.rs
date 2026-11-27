//! k-nearest neighbours (lazy, non-iterative).


use crate::viz::data::{Dataset, Sample};
use crate::viz::model::{pf, Params, StepStats, VizModel};

// ───────────────────────────── k-NN ─────────────────────────────

pub struct Knn {
    k: usize,
    pts: Vec<Sample>,
}

impl Knn {
    pub fn new() -> Self {
        Self { k: 5, pts: vec![] }
    }
    fn err(&self, s: &[Sample]) -> f64 {
        if s.is_empty() {
            return 0.0;
        }
        s.iter().filter(|d| (self.predict(d.x) > 0.5) != (d.y > 0.5)).count() as f64 / s.len() as f64
    }
}

impl VizModel for Knn {
    fn reset(&mut self, p: &Params, data: &Dataset, _seed: u64) {
        self.k = pf(p, "k").max(1.0) as usize;
        self.pts = data.train.clone();
    }
    fn step(&mut self, data: &Dataset) -> StepStats {
        self.evaluate(data)
    }
    fn evaluate(&self, data: &Dataset) -> StepStats {
        StepStats { train_loss: self.err(&data.train), test_loss: self.err(&data.test) }
    }
    fn predict(&self, x: [f64; 2]) -> f64 {
        if self.pts.is_empty() {
            return 0.5;
        }
        let mut d: Vec<(f64, f64)> = self
            .pts
            .iter()
            .map(|s| ((s.x[0] - x[0]).powi(2) + (s.x[1] - x[1]).powi(2), s.y))
            .collect();
        let k = self.k.min(d.len());
        d.select_nth_unstable_by(k - 1, |a, b| a.0.total_cmp(&b.0));
        d[..k].iter().map(|v| v.1).sum::<f64>() / k as f64
    }
    fn iterative(&self) -> bool {
        false
    }
    fn loss_name(&self) -> &'static str {
        "error rate"
    }
}

