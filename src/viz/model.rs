//! The contract between the visualizer and any algorithm.
//!
//! To visualize an mlkit algorithm, implement [`VizModel`] for a thin adapter
//! around it and add an entry in `registry.rs`. The UI never touches mlkit
//! types directly.

use std::collections::BTreeMap;

use super::data::Dataset;

/// Current hyper-parameter values, keyed by `ParamSpec::key`.
pub type Params = BTreeMap<&'static str, f64>;

pub fn pf(p: &Params, key: &str) -> f64 {
    p.get(key).copied().unwrap_or(0.0)
}

#[derive(Clone, Debug)]
pub enum ParamKind {
    Float { min: f64, max: f64, log: bool },
    Int { min: f64, max: f64 },
    /// Value stored as the option index.
    Choice(&'static [&'static str]),
}

/// Describes one tunable hyper-parameter; the UI builds widgets from this.
#[derive(Clone, Debug)]
pub struct ParamSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ParamKind,
    pub default: f64,
    /// `true`: can change while training (`set_param`). `false`: triggers a re-init.
    pub live: bool,
    pub help: &'static str,
}

impl ParamSpec {
    pub fn float(key: &'static str, label: &'static str, min: f64, max: f64, log: bool, default: f64, live: bool, help: &'static str) -> Self {
        Self { key, label, kind: ParamKind::Float { min, max, log }, default, live, help }
    }
    pub fn int(key: &'static str, label: &'static str, min: i32, max: i32, default: i32, live: bool, help: &'static str) -> Self {
        Self { key, label, kind: ParamKind::Int { min: min as f64, max: max as f64 }, default: default as f64, live, help }
    }
    pub fn choice(key: &'static str, label: &'static str, opts: &'static [&'static str], default: usize, live: bool, help: &'static str) -> Self {
        Self { key, label, kind: ParamKind::Choice(opts), default: default as f64, live, help }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StepStats {
    pub train_loss: f64,
    pub test_loss: f64,
}

pub trait VizModel {
    /// (Re)initialise from scratch with the given hyper-parameters.
    fn reset(&mut self, params: &Params, data: &Dataset, seed: u64);

    /// Apply a `live` hyper-parameter change without re-initialising.
    fn set_param(&mut self, _key: &str, _value: f64) {}

    /// Run ONE epoch over the training set and return fresh losses.
    fn step(&mut self, data: &Dataset) -> StepStats;

    /// Losses without training (used for the epoch-0 point).
    fn evaluate(&self, data: &Dataset) -> StepStats;

    /// Classification: P(class 1) in [0,1]. Regression: predicted y.
    /// Clustering: cluster index (0,1,2,…) – use -1 for "noise / no cluster".
    /// Regression models receive `[x, 0.0]`.
    fn predict(&self, x: [f64; 2]) -> f64;

    /// Clustering models: current cluster centres (drawn as big markers).
    fn centers(&self) -> Vec<[f64; 2]> {
        Vec::new()
    }

    /// `false` for closed-form / lazy models (k-NN, …): no epochs, no loss curve.
    fn iterative(&self) -> bool {
        true
    }

    fn loss_name(&self) -> &'static str {
        "loss"
    }

    /// Short info line shown under the plot (e.g. parameter count).
    fn summary(&self) -> String {
        String::new()
    }
}
