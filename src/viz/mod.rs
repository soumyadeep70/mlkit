//! Interactive, TensorFlow-Playground-style visualizer for mlkit.
//!
//! ```text
//! viz/
//! ├── data.rs        datasets + RNG                        (pure logic)
//! ├── model.rs       `VizModel` trait + `ParamSpec`        (the plug-in contract)
//! ├── registry.rs    list of algorithms  ← wire mlkit in here
//! ├── demo/          stand-in models (delete once mlkit is wired in)
//! ├── panel.rs       runtime state of one selected algorithm
//! ├── theme.rs       light/dark palette + egui style
//! ├── ui/            stateless drawing: widgets, plots, chart card
//! └── app/           `VizApp` state + one file per UI region
//! ```
//!
//! Dependency direction (no cycles): `data → model → registry/demo → panel → ui → app`.

pub mod app;
pub mod data;
pub mod demo;
pub mod model;
mod panel;
pub mod registry;
pub mod theme;
mod ui;

pub use app::VizApp;
