//! k-Means (Lloyd's algorithm). One epoch = one assign + update step.

use crate::viz::data::{Dataset, Rng, Sample};
use crate::viz::model::{pf, Params, StepStats, VizModel};

pub struct KMeans {
    k: usize,
    centers: Vec<[f64; 2]>,
    rng: Rng,
}

fn d2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

impl KMeans {
    pub fn new() -> Self {
        Self { k: 3, centers: vec![], rng: Rng::new(1) }
    }

    fn nearest(&self, x: [f64; 2]) -> (usize, f64) {
        self.centers
            .iter()
            .enumerate()
            .map(|(i, c)| (i, d2(*c, x)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((0, 0.0))
    }

    fn inertia(&self, s: &[Sample]) -> f64 {
        if s.is_empty() || self.centers.is_empty() {
            return 0.0;
        }
        s.iter().map(|p| self.nearest(p.x).1).sum::<f64>() / s.len() as f64
    }
}

impl VizModel for KMeans {
    fn reset(&mut self, p: &Params, data: &Dataset, seed: u64) {
        self.k = pf(p, "k").max(1.0) as usize;
        self.rng = Rng::new(seed ^ 0x5EED);
        self.centers.clear();
        let pts = &data.train;
        if pts.is_empty() {
            return;
        }
        let k = self.k.min(pts.len());
        if pf(p, "init") as usize == 1 {
            // random distinct points
            let mut idx: Vec<usize> = (0..pts.len()).collect();
            self.rng.shuffle(&mut idx);
            self.centers.extend(idx.iter().take(k).map(|&i| pts[i].x));
        } else {
            // k-means++
            self.centers.push(pts[self.rng.below(pts.len())].x);
            while self.centers.len() < k {
                let dist: Vec<f64> = pts
                    .iter()
                    .map(|s| self.centers.iter().map(|c| d2(*c, s.x)).fold(f64::MAX, f64::min))
                    .collect();
                let total: f64 = dist.iter().sum();
                let mut r = self.rng.uniform() * total;
                let mut pick = pts.len() - 1;
                for (i, d) in dist.iter().enumerate() {
                    r -= d;
                    if r <= 0.0 {
                        pick = i;
                        break;
                    }
                }
                self.centers.push(pts[pick].x);
            }
        }
    }

    fn step(&mut self, data: &Dataset) -> StepStats {
        let k = self.centers.len();
        let mut sum = vec![[0.0, 0.0]; k];
        let mut cnt = vec![0usize; k];
        for s in &data.train {
            let (c, _) = self.nearest(s.x);
            sum[c][0] += s.x[0];
            sum[c][1] += s.x[1];
            cnt[c] += 1;
        }
        for c in 0..k {
            if cnt[c] > 0 {
                self.centers[c] = [sum[c][0] / cnt[c] as f64, sum[c][1] / cnt[c] as f64];
            }
        }
        self.evaluate(data)
    }

    fn evaluate(&self, data: &Dataset) -> StepStats {
        StepStats { train_loss: self.inertia(&data.train), test_loss: 0.0 }
    }

    fn predict(&self, x: [f64; 2]) -> f64 {
        self.nearest(x).0 as f64
    }

    fn centers(&self) -> Vec<[f64; 2]> {
        self.centers.clone()
    }

    fn loss_name(&self) -> &'static str {
        "inertia (MSE)"
    }

    fn summary(&self) -> String {
        format!("k = {}", self.centers.len())
    }
}
