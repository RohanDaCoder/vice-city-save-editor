//! `vcse-gui`: the graphical Vice City save editor, built on egui.
//!
//! Re-exports egui so the shared row macros can reference
//! `$crate::egui` without depending on call-site imports.

pub use eframe::egui;

mod app;
mod fields;
mod status;
mod update;
mod views;

use std::sync::Arc;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vice City Save Editor")
            .with_inner_size([780.0, 640.0])
            .with_icon(Arc::new(window_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Vice City Save Editor",
        options,
        Box::new(|cc| Ok(Box::new(app::SaveEditorApp::new(cc)))),
    )
}

/// Decodes the bundled application icon for the native window.
fn window_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../../../assets/icon.png"))
        .expect("bundled icon.png decodes")
        .to_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}
