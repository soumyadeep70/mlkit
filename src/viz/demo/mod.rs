//! Tiny stand-in models so the visualizer runs out of the box.
//! Replace/augment with adapters around real mlkit algorithms (see `registry.rs`).

mod dbscan;
mod kmeans;
mod knn;
mod linear;
mod mlp;

pub use dbscan::Dbscan;
pub use kmeans::KMeans;
pub use knn::Knn;
pub use linear::LinearModel;
pub use mlp::Mlp;


use super::data::{Sample, Task};

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

/// BCE for classification, MSE for regression.
fn loss_of(task: Task, s: &[Sample], pred: impl Fn([f64; 2]) -> f64) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let sum: f64 = s
        .iter()
        .map(|d| {
            let p = pred(d.x);
            match task {
                Task::Classification | Task::Clustering => {
                    let p = p.clamp(1e-9, 1.0 - 1e-9);
                    -(d.y * p.ln() + (1.0 - d.y) * (1.0 - p).ln())
                }
                Task::Regression => (p - d.y).powi(2),
            }
        })
        .sum();
    sum / s.len() as f64
}


#[cfg(test)]
mod tests {
    use crate::viz::model::Params;
    use crate::viz::data::{generate, DatasetKind};
    use crate::viz::registry::registry;

    #[test]
    fn every_entry_trains_and_loss_drops() {
        for (kind, ids) in [
            (DatasetKind::Circle, vec!["logistic", "knn", "mlp"]),
            (DatasetKind::Sine, vec!["linear", "mlp"]),
            (DatasetKind::Blobs, vec!["kmeans", "dbscan"]),
        ] {
            let data = generate(kind, 200, 0.05, 0.5, 3);
            for e in registry().iter().filter(|e| ids.contains(&e.id)) {
                let params: Params = (e.params)().iter().map(|s| (s.key, s.default)).collect();
                let mut m = (e.build)(kind.task());
                m.reset(&params, &data, 1);
                let first = m.evaluate(&data).train_loss;
                let mut last = first;
                for _ in 0..400 {
                    last = m.step(&data).train_loss;
                }
                println!("{:?} {:<10} {:.4} -> {:.4}", kind, e.id, first, last);
                assert!(last.is_finite() && last <= first + 1e-9, "{} did not improve", e.id);
            }
        }
    }
}
