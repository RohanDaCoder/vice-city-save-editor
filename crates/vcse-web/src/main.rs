//! Entry points: WebAssembly in the browser, native window as a fallback.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod download;
mod views;

/// Native fallback so the crate builds and runs outside the browser; the
/// desktop app proper is `vcse-gui`.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([640.0, 640.0])
            .with_min_inner_size([420.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Vice City Save Editor (web build)",
        options,
        Box::new(|_cc| Ok(Box::new(app::SaveEditorWeb::new()))),
    )
}

/// Browser entry: find the canvas and start the app on it.
#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    // Redirect `log` messages to the browser console.
    eframe::WebLogger::init(log::LevelFilter::Warn).ok();

    let options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("no window")
            .document()
            .expect("no document");
        let canvas = document
            .get_element_by_id("vcse_canvas")
            .expect("missing #vcse_canvas element")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#vcse_canvas is not a canvas");

        eframe::WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(|_cc| Ok(Box::new(app::SaveEditorWeb::new()))),
            )
            .await
            .expect("failed to start the web app");
    });
}
