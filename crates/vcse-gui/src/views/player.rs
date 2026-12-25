//! Player tab: health, armor, position, model and wanted level.

use eframe::egui;
use vcsave::SaveFile;

use crate::row;
use crate::status::Status;

/// Renders the player tab.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    egui::Grid::new("player")
        .min_col_width(190.0)
        .striped(true)
        .show(ui, |ui| {
            row!(
                ui,
                save,
                status,
                dirty,
                "Health",
                player_health,
                set_player_health
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Armor",
                player_armor,
                set_player_armor
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Max health",
                max_health,
                set_max_health
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Max armor",
                max_armor,
                set_max_armor
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Max stamina",
                max_stamina,
                set_max_stamina
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Max wanted level",
                max_wanted_level,
                set_max_wanted_level
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Player model id",
                player_model,
                set_player_model
            );
            ui.end_row();

            ui.strong("Player model name");
            match save.player_model_name() {
                Ok(mut name) => {
                    if ui.text_edit_singleline(&mut name).changed() {
                        match save.set_player_model_name(&name) {
                            Ok(()) => *dirty = true,
                            Err(err) => *status = Status::Error(err.to_string()),
                        }
                    }
                }
                Err(err) => {
                    ui.weak(format!("unreadable ({err})"));
                }
            }
            ui.end_row();

            for (label, axis) in [("Position X", 0usize), ("Position Y", 1), ("Position Z", 2)] {
                position_axis(ui, save, status, dirty, label, axis);
            }
        });
}

/// Renders one editable position axis row.
fn position_axis(
    ui: &mut egui::Ui,
    save: &mut SaveFile,
    status: &mut Status,
    dirty: &mut bool,
    label: &str,
    axis: usize,
) {
    ui.strong(label);
    match save.player_position() {
        Ok(mut position) => {
            if ui
                .add(
                    egui::DragValue::new(&mut position[axis])
                        .speed(0.5)
                        .fixed_decimals(2),
                )
                .changed()
            {
                match save.set_player_position(position) {
                    Ok(()) => *dirty = true,
                    Err(err) => *status = Status::Error(err.to_string()),
                }
            }
        }
        Err(err) => {
            ui.weak(format!("unreadable ({err})"));
        }
    }
    ui.end_row();
}
