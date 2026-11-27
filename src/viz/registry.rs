//! **Plug mlkit in here.**
//!
//! Each [`AlgoEntry`] makes one algorithm appear in the algorithm bar. To expose a
//! real mlkit algorithm:
//!
//! 1. write `struct MyAdapter { inner: mlkit::... }` and `impl VizModel for MyAdapter`
//!    (`reset` builds the mlkit model from `Params`, `step` runs one epoch, `predict` forwards),
//! 2. write a `fn my_params() -> Vec<ParamSpec>` listing its hyper-parameters,
//! 3. push an `AlgoEntry` below. Nothing else in the UI needs to change.
//!
//! `tasks` / `exclude` decide when the chip is enabled; otherwise it is greyed out.

use super::data::{DatasetKind, Task};
use super::demo::{Dbscan, KMeans, Knn, LinearModel, Mlp};
use super::model::{ParamSpec, VizModel};

pub struct AlgoEntry {
    pub id: &'static str,
    pub name: &'static str,
    /// Short label for the algorithm bar.
    pub short: &'static str,
    pub group: &'static str,
    pub tasks: &'static [Task],
    /// Datasets this algorithm cannot handle even though the task matches.
    pub exclude: &'static [DatasetKind],
    pub params: fn() -> Vec<ParamSpec>,
    pub build: fn(Task) -> Box<dyn VizModel>,
}

impl AlgoEntry {
    pub fn supports(&self, kind: DatasetKind) -> bool {
        self.tasks.contains(&kind.task()) && !self.exclude.contains(&kind)
    }
}

pub fn registry() -> Vec<AlgoEntry> {
    vec![
        AlgoEntry {
            id: "linear",
            name: "Linear / polynomial regression",
            short: "Linear reg.",
            group: "Regression",
            tasks: &[Task::Regression],
            exclude: &[],
            params: linear_params,
            build: |t| Box::new(LinearModel::new(t)),
        },
        AlgoEntry {
            id: "logistic",
            name: "Logistic regression",
            short: "Logistic",
            group: "Classification",
            tasks: &[Task::Classification],
            exclude: &[],
            params: logistic_params,
            build: |t| Box::new(LinearModel::new(t)),
        },
        AlgoEntry {
            id: "knn",
            name: "k-Nearest neighbours",
            short: "k-NN",
            group: "Classification",
            tasks: &[Task::Classification],
            exclude: &[],
            params: knn_params,
            build: |_| Box::new(Knn::new()),
        },
        AlgoEntry {
            id: "mlp",
            name: "Neural network (MLP)",
            short: "Neural net",
            group: "Neural networks",
            tasks: &[Task::Classification, Task::Regression],
            exclude: &[],
            params: mlp_params,
            build: |t| Box::new(Mlp::new(t)),
        },
        AlgoEntry {
            id: "kmeans",
            name: "k-Means clustering",
            short: "k-Means",
            group: "Clustering",
            tasks: &[Task::Clustering],
            exclude: &[],
            params: kmeans_params,
            build: |_| Box::new(KMeans::new()),
        },
        AlgoEntry {
            id: "dbscan",
            name: "DBSCAN (density-based)",
            short: "DBSCAN",
            group: "Clustering",
            tasks: &[Task::Clustering],
            exclude: &[],
            params: dbscan_params,
            build: |_| Box::new(Dbscan::new()),
        },
    ]
}

fn linear_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::int(
            "degree",
            "polynomial degree",
            1,
            9,
            3,
            false,
            "Highest power of x used as a feature",
        ),
        ParamSpec::float(
            "lr",
            "learning rate",
            1e-3,
            1.0,
            true,
            0.1,
            true,
            "Gradient-descent step size",
        ),
        ParamSpec::float(
            "l2",
            "L2 regularisation",
            0.0,
            0.1,
            false,
            0.0,
            true,
            "Weight-decay strength",
        ),
    ]
}

fn logistic_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::int(
            "degree",
            "polynomial degree",
            1,
            6,
            1,
            false,
            "Polynomial feature expansion of (x1, x2)",
        ),
        ParamSpec::float(
            "lr",
            "learning rate",
            1e-3,
            1.0,
            true,
            0.3,
            true,
            "Gradient-descent step size",
        ),
        ParamSpec::float(
            "l2",
            "L2 regularisation",
            0.0,
            0.1,
            false,
            0.0,
            true,
            "Weight-decay strength",
        ),
    ]
}

fn knn_params() -> Vec<ParamSpec> {
    vec![ParamSpec::int(
        "k",
        "k (neighbours)",
        1,
        50,
        5,
        false,
        "Number of neighbours that vote",
    )]
}

fn mlp_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::int(
            "layers",
            "hidden layers",
            0,
            6,
            2,
            false,
            "0 hidden layers = a plain linear / logistic model",
        ),
        ParamSpec::int(
            "neurons",
            "neurons / layer",
            1,
            16,
            6,
            false,
            "Width of each hidden layer",
        ),
        ParamSpec::choice(
            "act",
            "activation",
            &["tanh", "relu", "sigmoid"],
            0,
            false,
            "Hidden-layer non-linearity",
        ),
        ParamSpec::choice(
            "features",
            "input features",
            &["raw", "polynomial", "poly + sine"],
            0,
            false,
            "Hand-crafted input features",
        ),
        ParamSpec::float(
            "lr",
            "learning rate",
            1e-3,
            1.0,
            true,
            0.03,
            true,
            "SGD step size",
        ),
        ParamSpec::float(
            "momentum",
            "momentum",
            0.0,
            0.99,
            false,
            0.9,
            true,
            "SGD momentum",
        ),
        ParamSpec::float(
            "l2",
            "L2 regularisation",
            0.0,
            0.1,
            false,
            0.0,
            true,
            "Weight-decay strength",
        ),
        ParamSpec::int("batch", "batch size", 1, 128, 16, true, "Mini-batch size"),
    ]
}

fn kmeans_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::int("k", "clusters (k)", 2, 8, 3, false, "Number of centroids"),
        ParamSpec::choice(
            "init",
            "initialisation",
            &["k-means++", "random"],
            0,
            false,
            "How the first centroids are placed",
        ),
    ]
}

fn dbscan_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::float(
            "eps",
            "radius (eps)",
            0.03,
            0.4,
            false,
            0.1,
            false,
            "Neighbourhood radius",
        ),
        ParamSpec::int(
            "min_pts",
            "min points",
            2,
            20,
            5,
            false,
            "Points needed inside eps to form a dense core",
        ),
    ]
}
