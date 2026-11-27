//! Entry point for the mlkit visualizer (native + wasm32).
//!
//! Native: `cargo run --release --features viz --bin mlkit-viz`
//! Web:    `trunk serve --release`   (see index.html)

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 820.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("mlkit visualizer"),
        ..Default::default()
    };
    eframe::run_native(
        "mlkit visualizer",
        options,
        Box::new(|cc| Ok(Box::new(mlkit::viz::VizApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("the_canvas_id"))
            .expect("missing <canvas id=\"the_canvas_id\"> in index.html")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id is not a canvas");

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(mlkit::viz::VizApp::new(cc)))),
            )
            .await
            .expect("failed to start eframe");
    });
}
