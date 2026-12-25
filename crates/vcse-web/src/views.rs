//! The editor tabs of the web app.

use eframe::egui::{self, Ui};
use vcsave::{SaveFile, WeaponSlot, MISSION_GROUPS};

/// The selectable tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Load summary.
    Overview,
    /// Health, armor, position.
    Player,
    /// Money and packages.
    Money,
    /// The ten weapon slots.
    Weapons,
    /// Cheat-style toggles.
    Flags,
    /// The storyline mission checklist.
    Missions,
}

impl Tab {
    /// Every tab in display order, with its label.
    pub const ALL: [(Tab, &str); 6] = [
        (Tab::Overview, "Overview"),
        (Tab::Player, "Player"),
        (Tab::Money, "Money"),
        (Tab::Weapons, "Weapons"),
        (Tab::Flags, "Flags"),
        (Tab::Missions, "Missions"),
    ];
}

/// Renders the active tab.
pub fn show(
    ui: &mut Ui,
    save: &mut SaveFile,
    status: &mut String,
    status_is_error: &mut bool,
    dirty: &mut bool,
    tab: Tab,
) {
    let outcome = match tab {
        Tab::Overview => {
            overview(ui, save);
            None
        }
        Tab::Player => player(ui, save, dirty),
        Tab::Money => money(ui, save, dirty),
        Tab::Weapons => weapons(ui, save, dirty),
        Tab::Flags => flags(ui, save, dirty),
        Tab::Missions => missions(ui, save, dirty),
    };
    if let Some(err) = outcome {
        *status_is_error = true;
        *status = err.to_string();
    }
}

fn overview(ui: &mut Ui, save: &mut SaveFile) {
    egui::Grid::new("overview")
        .min_col_width(200.0)
        .striped(true)
        .show(ui, |ui| {
            let row = |ui: &mut Ui, label: &str, value: String| {
                ui.strong(label);
                ui.label(value);
                ui.end_row();
            };
            let platform = save
                .platform()
                .map_or_else(|err| format!("unknown ({err})"), |p| p.to_string());
            row(ui, "Platform", platform);
            row(ui, "Save name", save.save_name().unwrap_or_default());
            row(
                ui,
                "Saved",
                save.save_timestamp()
                    .ok()
                    .flatten()
                    .map_or_else(|| "(not stored)".to_string(), |t| t.to_string()),
            );
            row(
                ui,
                "Checksum",
                if save.checksum_ok() {
                    format!("OK ({:#010x})", save.stored_checksum())
                } else {
                    format!("mismatch (stored {:#010x})", save.stored_checksum())
                },
            );
            row(
                ui,
                "Money",
                format!("${}", save.money().unwrap_or_default()),
            );
            row(
                ui,
                "Health / armor",
                format!(
                    "{:.0} / {:.0}",
                    save.player_health().unwrap_or_default(),
                    save.player_armor().unwrap_or_default()
                ),
            );
            row(
                ui,
                "Hidden packages",
                format!(
                    "{}/{}",
                    save.hidden_packages_collected().unwrap_or_default(),
                    save.hidden_packages_total().unwrap_or_default()
                ),
            );
            row(
                ui,
                "Clock",
                format!(
                    "{:02}:{:02}",
                    save.game_hour().unwrap_or_default(),
                    save.game_minute().unwrap_or_default()
                ),
            );
            row(
                ui,
                "Completion",
                save.completion_percent()
                    .ok()
                    .flatten()
                    .map_or_else(|| "n/a".to_string(), |p| format!("{p:.1}%")),
            );
            match save.mission_states() {
                Ok(states) => row(
                    ui,
                    "Missions passed",
                    format!(
                        "{}/{}",
                        states.iter().filter(|s| s.passed).count(),
                        states.len()
                    ),
                ),
                Err(_) => row(
                    ui,
                    "Missions passed",
                    "not available (mobile script)".to_string(),
                ),
            }
            row(ui, "File size", format!("{} bytes", save.to_bytes().len()));
        });
    ui.add_space(8.0);
    ui.weak("Edit in the tabs above, then press \u{201c}Download edited save\u{201d}.");
}

/// An editable `f32` row; returns the new value when it changed.
fn f32_row(ui: &mut Ui, label: &str, value: f32) -> Option<f32> {
    ui.strong(label);
    let mut edited = value;
    let changed = ui
        .add(egui::DragValue::new(&mut edited).speed(1.0))
        .changed();
    ui.end_row();
    changed.then_some(edited)
}

/// An editable `i32` row; returns the new value when it changed.
fn i32_row(ui: &mut Ui, label: &str, value: i32) -> Option<i32> {
    ui.strong(label);
    let mut edited = value;
    let changed = ui
        .add(egui::DragValue::new(&mut edited).speed(1.0))
        .changed();
    ui.end_row();
    changed.then_some(edited)
}

fn player(ui: &mut Ui, save: &mut SaveFile, dirty: &mut bool) -> Option<vcsave::Error> {
    let mut error = None;
    egui::Grid::new("player")
        .min_col_width(200.0)
        .striped(true)
        .show(ui, |ui| {
            if let Some(v) = f32_row(ui, "Health", save.player_health().unwrap_or_default()) {
                if let Err(err) = save.set_player_health(v) {
                    error = Some(err);
                }
                *dirty = true;
            }
            if let Some(v) = f32_row(ui, "Armor", save.player_armor().unwrap_or_default()) {
                if let Err(err) = save.set_player_armor(v) {
                    error = Some(err);
                }
                *dirty = true;
            }
            let mut position = save.player_position().unwrap_or_default();
            for (index, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                if let Some(v) = f32_row(ui, &format!("Position {axis}"), position[index]) {
                    position[index] = v;
                    if let Err(err) = save.set_player_position(position) {
                        error = Some(err);
                    }
                    *dirty = true;
                }
            }
            if let Some(v) = f32_row(ui, "Max stamina", save.max_stamina().unwrap_or_default()) {
                if let Err(err) = save.set_max_stamina(v) {
                    error = Some(err);
                }
                *dirty = true;
            }
            if let Some(v) = i32_row(
                ui,
                "Max wanted level",
                save.max_wanted_level().unwrap_or_default() as i32,
            ) {
                if let Err(err) = save.set_max_wanted_level(v.clamp(0, 6) as u32) {
                    error = Some(err);
                }
                *dirty = true;
            }
        });
    error
}

fn money(ui: &mut Ui, save: &mut SaveFile, dirty: &mut bool) -> Option<vcsave::Error> {
    let mut error = None;
    egui::Grid::new("money")
        .min_col_width(200.0)
        .striped(true)
        .show(ui, |ui| {
            if let Some(v) = i32_row(ui, "Money", save.money().unwrap_or_default()) {
                if let Err(err) = save.set_money(v) {
                    error = Some(err);
                }
                *dirty = true;
            }
            if let Some(v) = i32_row(
                ui,
                "Displayed money",
                save.displayed_money().unwrap_or_default(),
            ) {
                if let Err(err) = save.set_displayed_money(v) {
                    error = Some(err);
                }
                *dirty = true;
            }
            if let Some(v) = i32_row(
                ui,
                "Hidden packages",
                save.hidden_packages_collected().unwrap_or_default(),
            ) {
                if let Err(err) = save.set_hidden_packages_collected(v.clamp(0, 100)) {
                    error = Some(err);
                }
                *dirty = true;
            }
        });
    error
}

fn weapons(ui: &mut Ui, save: &mut SaveFile, dirty: &mut bool) -> Option<vcsave::Error> {
    let mut error = None;
    egui::Grid::new("weapons")
        .min_col_width(110.0)
        .striped(true)
        .show(ui, |ui| {
            ui.strong("Slot");
            ui.strong("Weapon id");
            ui.strong("Ammo");
            ui.end_row();
            for slot in 0..vcsave::WEAPON_SLOTS {
                let current = save.weapon(slot).unwrap_or_default();
                ui.label(format!("{slot}"));
                let mut weapon = current.weapon as i32;
                if ui
                    .add(egui::DragValue::new(&mut weapon).range(0..=255).speed(1.0))
                    .changed()
                {
                    if let Err(err) = save.set_weapon(
                        slot,
                        WeaponSlot {
                            weapon: weapon as u32,
                            ammo: current.ammo,
                        },
                    ) {
                        error = Some(err);
                    }
                    *dirty = true;
                }
                let mut ammo = current.ammo as i32;
                if ui
                    .add(
                        egui::DragValue::new(&mut ammo)
                            .range(0..=999_999)
                            .speed(10.0),
                    )
                    .changed()
                {
                    if let Err(err) = save.set_weapon(
                        slot,
                        WeaponSlot {
                            weapon: current.weapon,
                            ammo: ammo as u32,
                        },
                    ) {
                        error = Some(err);
                    }
                    *dirty = true;
                }
                ui.weak(vcsave::data::weapon_name(current.weapon).unwrap_or("unknown weapon"));
                ui.end_row();
            }
        });
    error
}

fn flags(ui: &mut Ui, save: &mut SaveFile, dirty: &mut bool) -> Option<vcsave::Error> {
    type Get = fn(&SaveFile) -> vcsave::Result<bool>;
    type Set = fn(&mut SaveFile, bool) -> vcsave::Result<()>;
    let mut error = None;
    let toggles: [(&str, Get, Set); 9] = [
        (
            "Infinite sprint",
            SaveFile::infinite_sprint,
            SaveFile::set_infinite_sprint,
        ),
        (
            "Fast reload",
            SaveFile::fast_reload,
            SaveFile::set_fast_reload,
        ),
        ("Fireproof", SaveFile::fireproof, SaveFile::set_fireproof),
        (
            "Drive-by enabled",
            SaveFile::drive_by_enabled,
            SaveFile::set_drive_by_enabled,
        ),
        (
            "Keep money when busted",
            SaveFile::busted_free,
            SaveFile::set_busted_free,
        ),
        (
            "Keep weapons when wasted",
            SaveFile::wasted_free,
            SaveFile::set_wasted_free,
        ),
        ("Free bombs", SaveFile::free_bombs, SaveFile::set_free_bombs),
        (
            "Free resprays",
            SaveFile::free_resprays,
            SaveFile::set_free_resprays,
        ),
        ("Taxi boost", SaveFile::taxi_boost, SaveFile::set_taxi_boost),
    ];
    egui::Grid::new("flags").num_columns(2).show(ui, |ui| {
        for (index, (label, get, set)) in toggles.into_iter().enumerate() {
            let mut value = get(save).unwrap_or(false);
            if ui.checkbox(&mut value, label).changed() {
                match set(save, value) {
                    Ok(()) => *dirty = true,
                    Err(err) => error = Some(err),
                }
            }
            if index % 2 == 1 {
                ui.end_row();
            }
        }
    });
    error
}

fn missions(ui: &mut Ui, save: &mut SaveFile, dirty: &mut bool) -> Option<vcsave::Error> {
    let states = match save.mission_states() {
        Ok(states) => states,
        Err(err) => {
            ui.colored_label(
                egui::Color32::from_rgb(0xC0, 0x39, 0x2B),
                "Mission flags are not available for this save.",
            );
            ui.label(format!("{err}."));
            return None;
        }
    };
    let passed = states.iter().filter(|state| state.passed).count();
    ui.horizontal(|ui| {
        ui.strong("Storyline missions");
        ui.weak(format!("{passed}/{} passed", states.len()));
    });
    ui.add_space(4.0);
    let mut error = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for group in MISSION_GROUPS {
            let group_states: Vec<&vcsave::MissionState> = states
                .iter()
                .filter(|state| state.mission.group == group)
                .collect();
            if group_states.is_empty() {
                continue;
            }
            ui.add_space(4.0);
            ui.strong(group);
            for state in group_states {
                let mut value = state.passed;
                if ui.checkbox(&mut value, state.mission.name).changed() {
                    if let Err(err) = save.set_mission_passed(state.mission.name, value) {
                        error = Some(err);
                    } else {
                        *dirty = true;
                    }
                }
            }
        }
    });
    error
}
