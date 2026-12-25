//! The editor views, one per tab.

pub mod clock;
pub mod flags;
pub mod missions;
pub mod money;
pub mod player;
pub mod stats;
pub mod weapons;

use eframe::egui::Ui;
use vcsave::SaveFile;

use crate::status::Status;

/// The selectable editor tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Health, armor, position, model.
    Player,
    /// Money, displayed money, hidden packages.
    Money,
    /// The ten weapon slots.
    Weapons,
    /// Cheat-style on/off toggles.
    Flags,
    /// Game clock, weather and speed.
    Clock,
    /// The full statistics table.
    Stats,
    /// The storyline mission checklist.
    Missions,
}

impl Tab {
    /// Every tab in display order, with its label.
    pub const ALL: [(Tab, &str); 7] = [
        (Tab::Player, "Player"),
        (Tab::Money, "Money"),
        (Tab::Weapons, "Weapons"),
        (Tab::Flags, "Flags"),
        (Tab::Clock, "Clock & Weather"),
        (Tab::Stats, "Stats"),
        (Tab::Missions, "Missions"),
    ];
}

/// Renders the active tab for the loaded save.
pub fn show(ui: &mut Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool, tab: Tab) {
    match tab {
        Tab::Player => player::show(ui, save, status, dirty),
        Tab::Money => money::show(ui, save, status, dirty),
        Tab::Weapons => weapons::show(ui, save, status, dirty),
        Tab::Flags => flags::show(ui, save, status, dirty),
        Tab::Clock => clock::show(ui, save, status, dirty),
        Tab::Stats => stats::show(ui, save, status, dirty),
        Tab::Missions => missions::show(ui, save, status, dirty),
    }
}
