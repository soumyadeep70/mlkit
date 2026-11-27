use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Task {
    Classification,
    Regression,
    Clustering,
}

impl Task {
    /// Dataset selected when the user switches to this task.
    pub fn default_dataset(self) -> DatasetKind {
        match self {
            Task::Classification => DatasetKind::Circle,
            Task::Regression => DatasetKind::Sine,
            Task::Clustering => DatasetKind::Blobs,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Task::Classification => "Classification",
            Task::Regression => "Regression",
            Task::Clustering => "Clustering",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DatasetKind {
    Gaussians,
    Circle,
    Xor,
    Moons,
    Spiral,
    Linear,
    Sine,
    Quadratic,
    Blobs,
    Anisotropic,
    Rings,
    Crescents,
}

impl DatasetKind {
    pub const ALL: [DatasetKind; 12] = [
        DatasetKind::Gaussians,
        DatasetKind::Circle,
        DatasetKind::Xor,
        DatasetKind::Moons,
        DatasetKind::Spiral,
        DatasetKind::Linear,
        DatasetKind::Sine,
        DatasetKind::Quadratic,
        DatasetKind::Blobs,
        DatasetKind::Anisotropic,
        DatasetKind::Rings,
        DatasetKind::Crescents,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DatasetKind::Gaussians => "Two gaussians",
            DatasetKind::Circle => "Circle",
            DatasetKind::Xor => "XOR",
            DatasetKind::Moons => "Moons",
            DatasetKind::Spiral => "Spiral",
            DatasetKind::Linear => "Line",
            DatasetKind::Sine => "Sine wave",
            DatasetKind::Quadratic => "Parabola",
            DatasetKind::Blobs => "Blobs",
            DatasetKind::Anisotropic => "Stretched blobs",
            DatasetKind::Rings => "Rings",
            DatasetKind::Crescents => "Crescents",
        }
    }

    pub fn task(self) -> Task {
        match self {
            DatasetKind::Linear | DatasetKind::Sine | DatasetKind::Quadratic => Task::Regression,
            DatasetKind::Blobs | DatasetKind::Anisotropic | DatasetKind::Rings | DatasetKind::Crescents => {
                Task::Clustering
            }
            _ => Task::Classification,
        }
    }
}

/// Small dependency-free xorshift RNG (keeps the wasm build trivial).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self((seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03) | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.uniform()
    }
    pub fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-12);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

/// One data point. Classification: `x` in [-1,1]², `y` ∈ {0,1}.
/// Regression: input is `x[0]` (`x[1]` = 0), `y` is the target.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub x: [f64; 2],
    pub y: f64,
}

#[derive(Clone)]
pub struct Dataset {
    pub kind: DatasetKind,
    pub train: Vec<Sample>,
    pub test: Vec<Sample>,
}

pub fn generate(kind: DatasetKind, n: usize, noise: f64, train_ratio: f64, seed: u64) -> Dataset {
    let mut rng = Rng::new(seed);
    let mut all: Vec<Sample> = (0..n).map(|i| sample(kind, i, noise, &mut rng)).collect();
    rng.shuffle(&mut all);
    // Clustering is unsupervised: every point is "training" data, no test split.
    let n_train = if kind.task() == Task::Clustering { all.len() } else { ((n as f64) * train_ratio).round() as usize };
    let test = all.split_off(n_train.min(all.len()));
    Dataset { kind, train: all, test }
}

fn sample(kind: DatasetKind, i: usize, noise: f64, rng: &mut Rng) -> Sample {
    let label = (i % 2) as f64;
    let jitter = |rng: &mut Rng| noise * 0.5 * rng.normal();
    match kind {
        DatasetKind::Gaussians => {
            let c = if label == 0.0 { -0.45 } else { 0.45 };
            let sd = 0.12 + noise * 0.8;
            Sample { x: [c + sd * rng.normal(), c + sd * rng.normal()], y: label }
        }
        DatasetKind::Circle => {
            let r = if label == 0.0 { rng.range(0.0, 0.35) } else { rng.range(0.6, 0.9) };
            let t = rng.range(0.0, 2.0 * PI);
            Sample { x: [r * t.cos() + jitter(rng), r * t.sin() + jitter(rng)], y: label }
        }
        DatasetKind::Xor => {
            let mut a = rng.range(-0.9, 0.9);
            let mut b = rng.range(-0.9, 0.9);
            if a.abs() < 0.1 { a += 0.2 * a.signum().max(0.5); }
            if b.abs() < 0.1 { b += 0.2 * b.signum().max(0.5); }
            let y = if a * b > 0.0 { 1.0 } else { 0.0 };
            Sample { x: [a + jitter(rng), b + jitter(rng)], y }
        }
        DatasetKind::Moons => {
            let t = rng.range(0.0, PI);
            let (px, py) = if label == 0.0 { (t.cos(), t.sin()) } else { (1.0 - t.cos(), 0.5 - t.sin()) };
            Sample { x: [(px - 0.5) * 0.65 + jitter(rng), (py - 0.25) * 0.65 + jitter(rng)], y: label }
        }
        DatasetKind::Spiral => {
            let t = rng.range(0.12, 1.0);
            let a = 3.2 * PI * t + label * PI;
            let r = 0.9 * t;
            Sample { x: [r * a.cos() + jitter(rng), r * a.sin() + jitter(rng)], y: label }
        }
        DatasetKind::Blobs => {
            let c = [(-0.55, -0.45), (0.55, -0.35), (0.0, 0.6)][i % 3];
            let sd = 0.1 + noise * 0.5;
            Sample { x: [c.0 + sd * rng.normal(), c.1 + sd * rng.normal()], y: (i % 3) as f64 }
        }
        DatasetKind::Anisotropic => {
            let c = [(-0.5, -0.5), (0.5, -0.1), (-0.1, 0.6)][i % 3];
            let sd = 0.07 + noise * 0.3;
            let (a, b) = (rng.normal() * sd * 2.5, rng.normal() * sd * 0.6);
            let th = 0.6 + 0.5 * (i % 3) as f64;
            Sample { x: [c.0 + a * th.cos() - b * th.sin(), c.1 + a * th.sin() + b * th.cos()], y: (i % 3) as f64 }
        }
        DatasetKind::Rings => {
            let r = if label == 0.0 { rng.range(0.25, 0.35) } else { rng.range(0.7, 0.8) };
            let t = rng.range(0.0, 2.0 * PI);
            Sample { x: [r * t.cos() + jitter(rng), r * t.sin() + jitter(rng)], y: label }
        }
        DatasetKind::Crescents => sample(DatasetKind::Moons, i, noise, rng),
        DatasetKind::Linear | DatasetKind::Sine | DatasetKind::Quadratic => {
            let x = rng.range(-1.0, 1.0);
            let f = match kind {
                DatasetKind::Linear => 0.7 * x + 0.1,
                DatasetKind::Sine => 0.8 * (2.0 * PI * x).sin(),
                _ => 1.2 * x * x - 0.5,
            };
            Sample { x: [x, 0.0], y: f + noise * 0.6 * rng.normal() }
        }
    }
}
