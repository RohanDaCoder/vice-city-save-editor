//! Weapons tab: the ten weapon slots (id + ammo).

use eframe::egui;
use vcsave::data::weapon_name;
use vcsave::{SaveFile, WEAPON_SLOTS};

use crate::status::Status;

/// Renders the weapons tab.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    egui::Grid::new("weapons")
        .min_col_width(90.0)
        .striped(true)
        .show(ui, |ui| {
            ui.strong("Slot");
            ui.strong("Weapon id");
            ui.strong("Name");
            ui.strong("Ammo");
            ui.end_row();

            for slot in 0..WEAPON_SLOTS {
                ui.label(format!("{slot}"));
                match save.weapon(slot) {
                    Ok(mut entry) => {
                        let weapon = ui.add(
                            egui::DragValue::new(&mut entry.weapon)
                                .range(0..=352)
                                .speed(0.25),
                        );
                        ui.weak(weapon_name(entry.weapon).unwrap_or("unknown"));
                        let ammo = ui.add(egui::DragValue::new(&mut entry.ammo));
                        if weapon.changed() || ammo.changed() {
                            match save.set_weapon(slot, entry) {
                                Ok(()) => *dirty = true,
                                Err(err) => *status = Status::Error(err.to_string()),
                            }
                        }
                    }
                    Err(err) => {
                        ui.weak(format!("unreadable ({err})"));
                        ui.end_row();
                        continue;
                    }
                }
                ui.end_row();
            }
        });
}
