//! DBSCAN: density-based clustering. Non-iterative – computed once on reset.

use crate::viz::data::Dataset;
use crate::viz::model::{pf, Params, StepStats, VizModel};

const UNVISITED: i32 = -2;
const NOISE: i32 = -1;

pub struct Dbscan {
    eps: f64,
    /// (position, cluster) of every core point – used to label arbitrary x.
    cores: Vec<([f64; 2], i32)>,
    n_clusters: usize,
    n_noise: usize,
    n_points: usize,
}

impl Dbscan {
    pub fn new() -> Self {
        Self { eps: 0.1, cores: vec![], n_clusters: 0, n_noise: 0, n_points: 0 }
    }
}

impl VizModel for Dbscan {
    fn reset(&mut self, p: &Params, data: &Dataset, _seed: u64) {
        self.eps = pf(p, "eps");
        let min_pts = pf(p, "min_pts").max(1.0) as usize;
        let pts: Vec<[f64; 2]> = data.train.iter().map(|s| s.x).collect();
        let n = pts.len();
        let e2 = self.eps * self.eps;

        let nbrs: Vec<Vec<usize>> = (0..n)
            .map(|i| {
                (0..n)
                    .filter(|&j| (pts[i][0] - pts[j][0]).powi(2) + (pts[i][1] - pts[j][1]).powi(2) <= e2)
                    .collect()
            })
            .collect();
        let core: Vec<bool> = nbrs.iter().map(|v| v.len() >= min_pts).collect();

        let mut labels = vec![UNVISITED; n];
        let mut c = 0;
        for i in 0..n {
            if labels[i] != UNVISITED {
                continue;
            }
            if !core[i] {
                labels[i] = NOISE;
                continue;
            }
            labels[i] = c;
            let mut stack = vec![i];
            while let Some(q) = stack.pop() {
                for &j in &nbrs[q] {
                    if labels[j] == NOISE {
                        labels[j] = c;
                    } else if labels[j] == UNVISITED {
                        labels[j] = c;
                        if core[j] {
                            stack.push(j);
                        }
                    }
                }
            }
            c += 1;
        }

        self.cores = (0..n).filter(|&i| core[i]).map(|i| (pts[i], labels[i])).collect();
        self.n_clusters = c as usize;
        self.n_noise = labels.iter().filter(|&&l| l == NOISE).count();
        self.n_points = n;
    }

    fn step(&mut self, data: &Dataset) -> StepStats {
        self.evaluate(data)
    }

    fn evaluate(&self, _data: &Dataset) -> StepStats {
        let f = if self.n_points == 0 { 0.0 } else { self.n_noise as f64 / self.n_points as f64 };
        StepStats { train_loss: f, test_loss: 0.0 }
    }

    /// Label of the nearest core point within `eps`, else -1 (noise).
    fn predict(&self, x: [f64; 2]) -> f64 {
        let e2 = self.eps * self.eps;
        self.cores
            .iter()
            .map(|(p, l)| ((p[0] - x[0]).powi(2) + (p[1] - x[1]).powi(2), *l))
            .filter(|(d, _)| *d <= e2)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, l)| l as f64)
            .unwrap_or(-1.0)
    }

    fn iterative(&self) -> bool {
        false
    }

    fn loss_name(&self) -> &'static str {
        "noise fraction"
    }

    fn summary(&self) -> String {
        format!("{} clusters · {} noise points", self.n_clusters, self.n_noise)
    }
}
