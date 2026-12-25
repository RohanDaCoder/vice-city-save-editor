//! Missions tab: the storyline mission checklist, like the reference tool.

use eframe::egui;
use vcsave::{MissionState, SaveFile, MISSIONS, MISSION_GROUPS};

use crate::status::Status;

/// Renders the missions tab: every tracked mission grouped by giver, with a
/// checkbox that toggles its passed flag.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    let mission_list = match save.mission_states() {
        Ok(list) => list,
        Err(err) => {
            ui.add_space(8.0);
            ui.colored_label(
                egui::Color32::from_rgb(0xC0, 0x39, 0x2B),
                "Mission flags are not available for this save.",
            );
            ui.label(format!("{err}."));
            ui.add_space(8.0);
            ui.weak(
                "Everything else in the editor still works; only the mission \
                 checklist needs the PC script layout.",
            );
            return;
        }
    };

    let passed = mission_list.iter().filter(|state| state.passed).count();
    ui.horizontal(|ui| {
        ui.heading("Storyline missions");
        ui.weak(format!("{passed}/{} passed", mission_list.len()));
    });
    ui.add_space(4.0);
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        let mut current_group = "";
        for group in MISSION_GROUPS {
            let group_states: Vec<&MissionState> = mission_list
                .iter()
                .filter(|state| state.mission.group == group)
                .collect();
            if group_states.is_empty() {
                continue;
            }
            if !current_group.is_empty() {
                ui.add_space(6.0);
            }
            current_group = group;
            ui.strong(group);
            for state in group_states {
                let mission = state.mission;
                let mut passed = state.passed;
                if ui.checkbox(&mut passed, mission.name).changed() {
                    match save.set_mission_passed(mission.name, passed) {
                        Ok(()) => {
                            *dirty = true;
                            *status = Status::Info(format!(
                                "mission {}: {}",
                                mission.name,
                                if passed { "passed" } else { "not passed" }
                            ));
                        }
                        Err(err) => {
                            *status = Status::Error(format!("mission {}: {err}", mission.name));
                        }
                    }
                }
            }
        }
        ui.add_space(8.0);
        ui.weak(format!(
            "{} tracked missions; toggles write the main.scm global variable \
             that the game itself uses.",
            MISSIONS.len()
        ));
    });
}
