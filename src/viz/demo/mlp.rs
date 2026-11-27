//! Small multi-layer perceptron trained with mini-batch SGD + momentum.

use std::f64::consts::PI;

use super::{loss_of, sigmoid};
use crate::viz::data::{Dataset, Rng, Task};
use crate::viz::model::{pf, Params, StepStats, VizModel};

// ───────────────────────────── MLP ─────────────────────────────

#[derive(Clone, Copy)]
enum Act {
    Tanh,
    Relu,
    Sigmoid,
}

impl Act {
    fn from(i: usize) -> Self {
        match i {
            1 => Act::Relu,
            2 => Act::Sigmoid,
            _ => Act::Tanh,
        }
    }
    fn f(self, z: f64) -> f64 {
        match self {
            Act::Tanh => z.tanh(),
            Act::Relu => z.max(0.0),
            Act::Sigmoid => sigmoid(z),
        }
    }
    /// Derivative expressed via the activation output `a`.
    fn df(self, a: f64) -> f64 {
        match self {
            Act::Tanh => 1.0 - a * a,
            Act::Relu => (a > 0.0) as u8 as f64,
            Act::Sigmoid => a * (1.0 - a),
        }
    }
}

struct Layer {
    n_in: usize,
    n_out: usize,
    w: Vec<f64>,
    b: Vec<f64>,
    vw: Vec<f64>,
    vb: Vec<f64>,
}

pub struct Mlp {
    task: Task,
    layers: Vec<Layer>,
    act: Act,
    feat_set: usize,
    lr: f64,
    l2: f64,
    momentum: f64,
    batch: usize,
    rng: Rng,
}

impl Mlp {
    pub fn new(task: Task) -> Self {
        Self {
            task,
            layers: vec![],
            act: Act::Tanh,
            feat_set: 0,
            lr: 0.03,
            l2: 0.0,
            momentum: 0.9,
            batch: 16,
            rng: Rng::new(1),
        }
    }

    fn features(&self, x: [f64; 2]) -> Vec<f64> {
        let (a, b) = (x[0], x[1]);
        match (self.task, self.feat_set) {
            (Task::Classification | Task::Clustering, 0) => vec![a, b],
            (Task::Classification | Task::Clustering, 1) => vec![a, b, a * a, b * b, a * b],
            (Task::Classification | Task::Clustering, _) => vec![a, b, a * a, b * b, a * b, (PI * a).sin(), (PI * b).sin()],
            (Task::Regression, 0) => vec![a],
            (Task::Regression, 1) => vec![a, a * a, a * a * a],
            (Task::Regression, _) => vec![a, a * a, a * a * a, (PI * a).sin(), (2.0 * PI * a).sin()],
        }
    }

    fn forward(&self, input: Vec<f64>, acts: &mut Vec<Vec<f64>>) {
        acts.clear();
        acts.push(input);
        let last = self.layers.len() - 1;
        for (li, l) in self.layers.iter().enumerate() {
            let mut out = vec![0.0; l.n_out];
            {
                let prev = &acts[li];
                for o in 0..l.n_out {
                    let row = &l.w[o * l.n_in..(o + 1) * l.n_in];
                    let mut z = l.b[o];
                    for i in 0..l.n_in {
                        z += row[i] * prev[i];
                    }
                    out[o] = if li == last {
                        match self.task {
                            Task::Classification | Task::Clustering => sigmoid(z),
                            Task::Regression => z,
                        }
                    } else {
                        self.act.f(z)
                    };
                }
            }
            acts.push(out);
        }
    }
}

impl VizModel for Mlp {
    fn reset(&mut self, p: &Params, _d: &Dataset, seed: u64) {
        self.act = Act::from(pf(p, "act") as usize);
        self.feat_set = pf(p, "features") as usize;
        self.lr = pf(p, "lr");
        self.l2 = pf(p, "l2");
        self.momentum = pf(p, "momentum");
        self.batch = pf(p, "batch").max(1.0) as usize;
        self.rng = Rng::new(seed ^ 0xABCD);

        let mut sizes = vec![self.features([0.0, 0.0]).len()];
        sizes.extend(std::iter::repeat(pf(p, "neurons").max(1.0) as usize).take(pf(p, "layers") as usize));
        sizes.push(1);

        self.layers = sizes
            .windows(2)
            .map(|s| {
                let (n_in, n_out) = (s[0], s[1]);
                let lim = (6.0 / (n_in + n_out) as f64).sqrt();
                Layer {
                    n_in,
                    n_out,
                    w: (0..n_in * n_out).map(|_| self.rng.range(-lim, lim)).collect(),
                    b: vec![0.0; n_out],
                    vw: vec![0.0; n_in * n_out],
                    vb: vec![0.0; n_out],
                }
            })
            .collect();
    }

    fn set_param(&mut self, key: &str, v: f64) {
        match key {
            "lr" => self.lr = v,
            "l2" => self.l2 = v,
            "momentum" => self.momentum = v,
            "batch" => self.batch = v.max(1.0) as usize,
            _ => {}
        }
    }

    fn step(&mut self, data: &Dataset) -> StepStats {
        let mut idx: Vec<usize> = (0..data.train.len()).collect();
        self.rng.shuffle(&mut idx);
        let mut acts: Vec<Vec<f64>> = Vec::new();
        let (lr, l2, mom) = (self.lr, self.l2, self.momentum);

        for chunk in idx.chunks(self.batch.max(1)) {
            let mut gw: Vec<Vec<f64>> = self.layers.iter().map(|l| vec![0.0; l.w.len()]).collect();
            let mut gb: Vec<Vec<f64>> = self.layers.iter().map(|l| vec![0.0; l.b.len()]).collect();

            for &si in chunk {
                let s = &data.train[si];
                self.forward(self.features(s.x), &mut acts);
                let out = acts.last().unwrap()[0];
                let mut delta = vec![match self.task {
                    Task::Classification | Task::Clustering => out - s.y,
                    Task::Regression => 2.0 * (out - s.y),
                }];
                for li in (0..self.layers.len()).rev() {
                    let l = &self.layers[li];
                    let prev = &acts[li];
                    for o in 0..l.n_out {
                        gb[li][o] += delta[o];
                        for i in 0..l.n_in {
                            gw[li][o * l.n_in + i] += delta[o] * prev[i];
                        }
                    }
                    if li > 0 {
                        let mut nd = vec![0.0; l.n_in];
                        for i in 0..l.n_in {
                            let mut sum = 0.0;
                            for o in 0..l.n_out {
                                sum += l.w[o * l.n_in + i] * delta[o];
                            }
                            nd[i] = sum * self.act.df(prev[i]);
                        }
                        delta = nd;
                    }
                }
            }

            let scale = 1.0 / chunk.len() as f64;
            for (li, l) in self.layers.iter_mut().enumerate() {
                for k in 0..l.w.len() {
                    let g = gw[li][k] * scale + l2 * l.w[k];
                    l.vw[k] = mom * l.vw[k] - lr * g;
                    l.w[k] += l.vw[k];
                }
                for k in 0..l.b.len() {
                    l.vb[k] = mom * l.vb[k] - lr * gb[li][k] * scale;
                    l.b[k] += l.vb[k];
                }
            }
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
        if self.layers.is_empty() {
            return 0.5;
        }
        let mut acts = Vec::new();
        self.forward(self.features(x), &mut acts);
        acts.last().unwrap()[0]
    }

    fn loss_name(&self) -> &'static str {
        match self.task {
            Task::Classification | Task::Clustering => "log-loss",
            Task::Regression => "MSE",
        }
    }

    fn summary(&self) -> String {
        let n: usize = self.layers.iter().map(|l| l.w.len() + l.b.len()).sum();
        format!("{} parameters", n)
    }
}

