//! Flags tab: cheat-style on/off toggles.

use eframe::egui;
use vcsave::SaveFile;

use crate::check;
use crate::status::Status;

/// Renders the flags tab.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    egui::Grid::new("flags")
        .min_col_width(320.0)
        .num_columns(2)
        .show(ui, |ui| {
            check!(
                ui,
                save,
                status,
                dirty,
                "Infinite sprint",
                infinite_sprint,
                set_infinite_sprint
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Fast reload",
                fast_reload,
                set_fast_reload
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Fireproof",
                fireproof,
                set_fireproof
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Keep money when busted",
                busted_free,
                set_busted_free
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Keep weapons when wasted",
                wasted_free,
                set_wasted_free
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Drive-by shooting",
                drive_by_enabled,
                set_drive_by_enabled
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Free bombs",
                free_bombs,
                set_free_bombs
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Free resprays",
                free_resprays,
                set_free_resprays
            );
            ui.end_row();
            check!(
                ui,
                save,
                status,
                dirty,
                "Taxi boost jump",
                taxi_boost,
                set_taxi_boost
            );
            ui.end_row();
        });
}
