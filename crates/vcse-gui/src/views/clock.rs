//! Clock & weather tab: game time, weather ids and speed.

use eframe::egui;
use vcsave::SaveFile;

use crate::row;
use crate::row_range;
use crate::status::Status;

/// Renders the clock and weather tab.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    egui::Grid::new("clock")
        .min_col_width(190.0)
        .striped(true)
        .show(ui, |ui| {
            row_range!(
                ui,
                save,
                status,
                dirty,
                "Hour",
                game_hour,
                set_game_hour,
                0..=23
            );
            row_range!(
                ui,
                save,
                status,
                dirty,
                "Minute",
                game_minute,
                set_game_minute,
                0..=59
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Old weather id",
                old_weather,
                set_old_weather
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "New weather id",
                new_weather,
                set_new_weather
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Time scale",
                time_scale,
                set_time_scale
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Ms per game minute",
                milliseconds_per_game_minute,
                set_milliseconds_per_game_minute
            );
        });
}
