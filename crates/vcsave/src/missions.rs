//! Mission tracking: which storyline missions the player has passed.
//!
//! Vice City stores mission completion in `main.scm` global variables that
//! are saved inside block 0's nested script block (after the simple vars):
//! the script block holds the whole variable area, and global `$N` lives at
//! byte offset `4 * N` within it.
//!
//! The slot numbers below are the retail PC `main.scm` allocation, derived
//! from the reconstructed original script sources and verified against real
//! save files (see `docs/ANALYSIS.md` for the derivation and the
//! ground-truth anchors). The mobile "10th anniversary" ports ship a
//! modified script with a different variable allocation, so mission state
//! is only exposed for PC saves.

use crate::blocks::index::SIMPLE_VARS;
use crate::error::{Error, Result};
use crate::save::SaveFile;

/// One storyline mission and the global variable that records its
/// completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mission {
    /// Display group (mission giver or strand).
    pub group: &'static str,
    /// Mission display name.
    pub name: &'static str,
    /// Original `main.scm` variable name of the passed flag.
    pub flag: &'static str,
    /// Global variable slot number (`$N` in SCM notation).
    pub slot: u16,
}

/// Mission groups, in display order.
pub const MISSION_GROUPS: [&str; 19] = [
    "Intro",
    "Ken Rosenberg",
    "Colonel Cortez",
    "Ricardo Diaz",
    "Avery Carrington",
    "Kent Paul & Lance",
    "Phil Cassidy",
    "Umberto Robina",
    "Auntie Poulet",
    "Love Fist",
    "Big Mitch Baker",
    "Mr. Black (Assassinations)",
    "Malibu Club (asset)",
    "Interglobal Films (asset)",
    "Kaufman Cabs (asset)",
    "Print Works (asset)",
    "Cherry Poppers (asset)",
    "Vercetti Gang",
    "Side Challenges",
];

/// Every tracked mission, ordered by group then story order. Slots are the
/// retail PC `main.scm` globals, byte-verified against real saves.
pub const MISSIONS: &[Mission] = &[
    // Intro
    Mission {
        group: "Intro",
        name: "In the Beginning...",
        flag: "flag_intro_passed",
        slot: 220,
    },
    Mission {
        group: "Intro",
        name: "An Old Friend",
        flag: "flag_hotel_mission1_passed",
        slot: 222,
    },
    // Ken Rosenberg (lawyer strand)
    Mission {
        group: "Ken Rosenberg",
        name: "The Party",
        flag: "flag_lawyer_mission1_passed",
        slot: 224,
    },
    Mission {
        group: "Ken Rosenberg",
        name: "Back Alley Brawl",
        flag: "flag_lawyer_mission2_passed",
        slot: 225,
    },
    Mission {
        group: "Ken Rosenberg",
        name: "Jury Fury",
        flag: "flag_lawyer_mission3_passed",
        slot: 226,
    },
    Mission {
        group: "Ken Rosenberg",
        name: "Riot",
        flag: "flag_lawyer_mission4_passed",
        slot: 227,
    },
    // Colonel Cortez (general strand)
    Mission {
        group: "Colonel Cortez",
        name: "Treacherous Swine",
        flag: "flag_general_mission1_passed",
        slot: 229,
    },
    Mission {
        group: "Colonel Cortez",
        name: "Mall Shootout",
        flag: "flag_general_mission2_passed",
        slot: 230,
    },
    Mission {
        group: "Colonel Cortez",
        name: "Guardian Angels",
        flag: "flag_general_mission3_passed",
        slot: 231,
    },
    Mission {
        group: "Colonel Cortez",
        name: "Sir, Yes Sir!",
        flag: "flag_general_mission4_passed",
        slot: 232,
    },
    Mission {
        group: "Colonel Cortez",
        name: "All Hands On Deck!",
        flag: "flag_general_mission5_passed",
        slot: 233,
    },
    // Ricardo Diaz (baron strand)
    Mission {
        group: "Ricardo Diaz",
        name: "The Chase",
        flag: "flag_baron_mission1_passed",
        slot: 235,
    },
    Mission {
        group: "Ricardo Diaz",
        name: "Phnom Penh '86",
        flag: "flag_baron_mission2_passed",
        slot: 236,
    },
    Mission {
        group: "Ricardo Diaz",
        name: "The Fastest Boat",
        flag: "flag_baron_mission3_passed",
        slot: 237,
    },
    Mission {
        group: "Ricardo Diaz",
        name: "Supply & Demand",
        flag: "flag_baron_mission4_passed",
        slot: 238,
    },
    Mission {
        group: "Ricardo Diaz",
        name: "Rub Out",
        flag: "flag_baron_mission5_passed",
        slot: 239,
    },
    // Kent Paul / Lance
    Mission {
        group: "Kent Paul & Lance",
        name: "Death Row",
        flag: "flag_kent_mission1_passed",
        slot: 242,
    },
    // Avery Carrington (sergio strand)
    Mission {
        group: "Avery Carrington",
        name: "Four Iron",
        flag: "flag_sergio_mission1_passed",
        slot: 244,
    },
    Mission {
        group: "Avery Carrington",
        name: "Two Bit Hit",
        flag: "flag_sergio_mission2_passed",
        slot: 245,
    },
    Mission {
        group: "Avery Carrington",
        name: "Demolition Man",
        flag: "flag_sergio_mission3_passed",
        slot: 246,
    },
    // Phil Cassidy
    Mission {
        group: "Phil Cassidy",
        name: "Gun Runner",
        flag: "flag_phil_mission1_passed",
        slot: 254,
    },
    Mission {
        group: "Phil Cassidy",
        name: "Boomshine Saigon",
        flag: "flag_phil_mission2_passed",
        slot: 255,
    },
    // Umberto Robina (cuban strand)
    Mission {
        group: "Umberto Robina",
        name: "Stunt Boat Challenge",
        flag: "flag_cuban_mission1_passed",
        slot: 279,
    },
    Mission {
        group: "Umberto Robina",
        name: "Cannon Fodder",
        flag: "flag_cuban_mission2_passed",
        slot: 280,
    },
    Mission {
        group: "Umberto Robina",
        name: "Naval Engagement",
        flag: "flag_cuban_mission3_passed",
        slot: 281,
    },
    Mission {
        group: "Umberto Robina",
        name: "Trojan Voodoo",
        flag: "flag_cuban_mission4_passed",
        slot: 282,
    },
    // Auntie Poulet (haitian strand)
    Mission {
        group: "Auntie Poulet",
        name: "Juju Scramble",
        flag: "flag_haitian_mission1_passed",
        slot: 284,
    },
    Mission {
        group: "Auntie Poulet",
        name: "Bombs Away!",
        flag: "flag_haitian_mission2_passed",
        slot: 285,
    },
    Mission {
        group: "Auntie Poulet",
        name: "Dirty Lickin's",
        flag: "flag_haitian_mission3_passed",
        slot: 286,
    },
    // Love Fist (rock strand)
    Mission {
        group: "Love Fist",
        name: "Love Juice",
        flag: "flag_rock_mission1_passed",
        slot: 288,
    },
    Mission {
        group: "Love Fist",
        name: "Psycho Killer",
        flag: "flag_rock_mission2_passed",
        slot: 289,
    },
    Mission {
        group: "Love Fist",
        name: "Publicity Tour",
        flag: "flag_rock_mission3_passed",
        slot: 290,
    },
    // Big Mitch Baker (bike strand)
    Mission {
        group: "Big Mitch Baker",
        name: "Alloy Wheels of Steel",
        flag: "flag_bikers_mission1_passed",
        slot: 275,
    },
    Mission {
        group: "Big Mitch Baker",
        name: "Messing with the Man",
        flag: "flag_bikers_mission2_passed",
        slot: 276,
    },
    Mission {
        group: "Big Mitch Baker",
        name: "Hog Tied",
        flag: "flag_bikers_mission3_passed",
        slot: 277,
    },
    // Mr. Black payphone assassinations (assin strand)
    Mission {
        group: "Mr. Black (Assassinations)",
        name: "Road Kill",
        flag: "flag_assin_mission1_passed",
        slot: 298,
    },
    Mission {
        group: "Mr. Black (Assassinations)",
        name: "Waste the Wife",
        flag: "flag_assin_mission2_passed",
        slot: 299,
    },
    Mission {
        group: "Mr. Black (Assassinations)",
        name: "Autocide",
        flag: "flag_assin_mission3_passed",
        slot: 300,
    },
    Mission {
        group: "Mr. Black (Assassinations)",
        name: "Check Out at the Check In",
        flag: "flag_assin_mission4_passed",
        slot: 301,
    },
    Mission {
        group: "Mr. Black (Assassinations)",
        name: "Loose Ends",
        flag: "flag_assin_mission5_passed",
        slot: 302,
    },
    // Malibu Club asset (bankjob strand)
    Mission {
        group: "Malibu Club (asset)",
        name: "No Escape?",
        flag: "flag_bankjob_mission1_passed",
        slot: 248,
    },
    Mission {
        group: "Malibu Club (asset)",
        name: "The Shootist",
        flag: "flag_bankjob_mission2_passed",
        slot: 249,
    },
    Mission {
        group: "Malibu Club (asset)",
        name: "The Driver",
        flag: "flag_bankjob_mission3_passed",
        slot: 250,
    },
    Mission {
        group: "Malibu Club (asset)",
        name: "The Job",
        flag: "flag_bankjob_mission4_passed",
        slot: 251,
    },
    // Interglobal Films asset (porn strand)
    Mission {
        group: "Interglobal Films (asset)",
        name: "Recruitment Drive",
        flag: "flag_porn_mission1_passed",
        slot: 257,
    },
    Mission {
        group: "Interglobal Films (asset)",
        name: "Dildo Dodo",
        flag: "flag_porn_mission2_passed",
        slot: 258,
    },
    Mission {
        group: "Interglobal Films (asset)",
        name: "Martha's Mug Shot",
        flag: "flag_porn_mission3_passed",
        slot: 259,
    },
    Mission {
        group: "Interglobal Films (asset)",
        name: "G-Spotlight",
        flag: "flag_porn_mission4_passed",
        slot: 260,
    },
    // Kaufman Cabs asset (taxiwar strand)
    Mission {
        group: "Kaufman Cabs (asset)",
        name: "V.I.P.",
        flag: "flag_taxiwar_mission1_passed",
        slot: 308,
    },
    Mission {
        group: "Kaufman Cabs (asset)",
        name: "Friendly Rivalry",
        flag: "flag_taxiwar_mission2_passed",
        slot: 309,
    },
    Mission {
        group: "Kaufman Cabs (asset)",
        name: "Cabmaggedon",
        flag: "flag_taxiwar_mission3_passed",
        slot: 310,
    },
    // Print Works asset (counter strand)
    Mission {
        group: "Print Works (asset)",
        name: "Spilling the Beans",
        flag: "flag_counter_mission1_passed",
        slot: 272,
    },
    Mission {
        group: "Print Works (asset)",
        name: "Hit the Courier",
        flag: "flag_counter_mission2_passed",
        slot: 273,
    },
    // Cherry Poppers asset
    Mission {
        group: "Cherry Poppers (asset)",
        name: "Distribution",
        flag: "flag_icecream_mission1_passed",
        slot: 337,
    },
    // Vercetti Gang (protect strand + finale)
    Mission {
        group: "Vercetti Gang",
        name: "Shakedown",
        flag: "flag_protect_mission1_passed",
        slot: 266,
    },
    Mission {
        group: "Vercetti Gang",
        name: "Bar Brawl",
        flag: "flag_protect_mission2_passed",
        slot: 267,
    },
    Mission {
        group: "Vercetti Gang",
        name: "Cop Land",
        flag: "flag_protect_mission3_passed",
        slot: 268,
    },
    Mission {
        group: "Vercetti Gang",
        name: "Cap the Collector",
        flag: "flag_finale_mission1_passed",
        slot: 269,
    },
    Mission {
        group: "Vercetti Gang",
        name: "Keep Your Friends Close...",
        flag: "flag_finale_mission2_passed",
        slot: 270,
    },
    // Side challenges
    Mission {
        group: "Side Challenges",
        name: "PCJ Playground",
        flag: "flag_4x4_mission1_passed",
        slot: 339,
    },
    Mission {
        group: "Side Challenges",
        name: "Cone Crazy",
        flag: "flag_carpark1_passed",
        slot: 351,
    },
    Mission {
        group: "Side Challenges",
        name: "Kickstart",
        flag: "flag_kickstart_mission1_passed",
        slot: 361,
    },
    Mission {
        group: "Side Challenges",
        name: "Trial by Dirt",
        flag: "flag_bmx_1_passed",
        slot: 363,
    },
    Mission {
        group: "Side Challenges",
        name: "Test Track",
        flag: "flag_bmx_2_passed",
        slot: 364,
    },
    Mission {
        group: "Side Challenges",
        name: "Downtown Chopper Checkpoint",
        flag: "flag_rc1_passed",
        slot: 383,
    },
    Mission {
        group: "Side Challenges",
        name: "Ocean Beach Chopper Checkpoint",
        flag: "flag_rc2_passed",
        slot: 384,
    },
    Mission {
        group: "Side Challenges",
        name: "Vice Point Chopper Checkpoint",
        flag: "flag_rc3_passed",
        slot: 385,
    },
    Mission {
        group: "Side Challenges",
        name: "Little Haiti Chopper Checkpoint",
        flag: "flag_rc4_passed",
        slot: 386,
    },
];

/// A mission plus its recorded state in a save file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissionState {
    /// The mission descriptor.
    pub mission: &'static Mission,
    /// Whether the save records the mission as passed.
    pub passed: bool,
}

impl SaveFile {
    /// Range of the script globals area inside block 0's data: the start
    /// offset and the variable-space size in bytes.
    fn script_globals_span(&self) -> Result<(usize, usize)> {
        let platform = self.platform()?;
        let block = self.block(SIMPLE_VARS)?;
        let magic = platform.script_magic_offset();
        if block.data.len() < magic + 12 || &block.data[magic..magic + 4] != b"SCR\0" {
            return Err(Error::UnexpectedLayout {
                block: "simple vars",
                reason: "script block magic (SCR\\0) missing".into(),
            });
        }
        let var_space =
            crate::save::read_u32_at(&block.data, magic + 8).map_err(|()| Error::BlockTooSmall {
                block: "simple vars",
                offset: magic + 12,
                len: block.data.len(),
            })? as usize;
        let globals = magic + 12;
        if block.data.len() < globals + var_space {
            return Err(Error::UnexpectedLayout {
                block: "simple vars",
                reason: format!(
                    "script variable area ({var_space} bytes) does not fit in the block"
                ),
            });
        }
        Ok((globals, var_space))
    }

    /// Reads one `main.scm` global variable (`$slot`) as i32. Returns
    /// `None` when the slot lies outside the saved variable area.
    ///
    /// Note: slot numbers are only meaningful against the script version
    /// the save was written by; see [`SaveFile::mission_states`].
    pub fn script_global(&self, slot: u16) -> Result<Option<i32>> {
        let (globals, var_space) = self.script_globals_span()?;
        let at = globals + 4 * usize::from(slot);
        if at + 4 > globals + var_space {
            return Ok(None);
        }
        let block = self.block(SIMPLE_VARS)?;
        let value =
            crate::save::read_u32_at(&block.data, at).map_err(|()| Error::BlockTooSmall {
                block: "simple vars",
                offset: at + 4,
                len: block.data.len(),
            })?;
        Ok(Some(value as i32))
    }

    /// Writes one `main.scm` global variable (`$slot`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidValue`] when the slot lies outside the saved
    /// variable area.
    pub fn set_script_global(&mut self, slot: u16, value: i32) -> Result<()> {
        let (globals, var_space) = self.script_globals_span()?;
        let at = globals + 4 * usize::from(slot);
        if at + 4 > globals + var_space {
            return Err(Error::InvalidValue {
                field: "script global",
                reason: format!("${slot} lies outside the saved variable area"),
            });
        }
        let block = self.block_mut(SIMPLE_VARS)?;
        crate::save::write_u32_at(&mut block.data, at, value as u32).map_err(|()| {
            Error::BlockTooSmall {
                block: "simple vars",
                offset: at + 4,
                len: block.data.len(),
            }
        })
    }

    /// The saved script variable area size in bytes.
    pub fn script_var_space(&self) -> Result<usize> {
        Ok(self.script_globals_span()?.1)
    }

    /// Reads every tracked mission's passed state.
    ///
    /// Only PC saves are supported: the mobile ports ship a different
    /// `main.scm` whose variable allocation does not match these slots.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnexpectedLayout`] for mobile saves.
    pub fn mission_states(&self) -> Result<Vec<MissionState>> {
        self.require_pc_script()?;
        MISSIONS
            .iter()
            .map(|mission| {
                Ok(MissionState {
                    mission,
                    passed: self.script_global(mission.slot)?.unwrap_or(0) == 1,
                })
            })
            .collect()
    }

    /// Reads one mission's passed state.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownField`] if no tracked mission has that name,
    /// and [`Error::UnexpectedLayout`] for mobile saves.
    pub fn mission_passed(&self, name: &str) -> Result<bool> {
        self.require_pc_script()?;
        let mission = find_mission(name)?;
        Ok(self.script_global(mission.slot)?.unwrap_or(0) == 1)
    }

    /// Marks one mission passed or not passed.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownField`] if no tracked mission has that name,
    /// and [`Error::UnexpectedLayout`] for mobile saves.
    pub fn set_mission_passed(&mut self, name: &str, passed: bool) -> Result<()> {
        self.require_pc_script()?;
        let mission = find_mission(name)?;
        self.set_script_global(mission.slot, i32::from(passed))
    }

    fn require_pc_script(&self) -> Result<()> {
        match self.platform()? {
            platform if !platform.is_mobile() => Ok(()),
            platform => Err(Error::UnexpectedLayout {
                block: "script globals",
                reason: format!(
                    "mission flags are not mapped for {platform} saves: the \
                     10th-anniversary mobile ports ship a modified main.scm with a \
                     different variable allocation"
                ),
            }),
        }
    }
}

/// Finds a tracked mission by (case-insensitive, trimmed) display name.
fn find_mission(name: &str) -> Result<&'static Mission> {
    let wanted = name.trim().to_ascii_lowercase();
    MISSIONS
        .iter()
        .find(|mission| mission.name.to_ascii_lowercase() == wanted)
        .ok_or_else(|| Error::UnknownField(format!("no tracked mission named {name:?}")))
}

#[cfg(test)]
mod tests {
    use super::{find_mission, MISSIONS, MISSION_GROUPS};
    use crate::platform::Platform;
    use crate::testing::{synthetic_save, synthetic_save_for};

    #[test]
    fn every_mission_group_is_known() {
        for mission in MISSIONS {
            assert!(
                MISSION_GROUPS.contains(&mission.group),
                "unknown group {:?}",
                mission.group
            );
        }
    }

    #[test]
    fn mission_names_are_unique() {
        let mut names: Vec<&str> = MISSIONS.iter().map(|m| m.name).collect();
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "duplicate mission names");
    }

    #[test]
    fn find_mission_is_case_insensitive() {
        assert_eq!(find_mission("the party").unwrap().slot, 224);
        assert_eq!(
            find_mission("  Keep Your Friends Close... ").unwrap().slot,
            270
        );
        assert!(find_mission("No Such Mission").is_err());
    }

    #[test]
    fn reads_synthetic_mission_flags() {
        let save = synthetic_save();
        let states = save.mission_states().unwrap();
        let intro = states.iter().find(|s| s.mission.slot == 220).unwrap();
        let party = states.iter().find(|s| s.mission.slot == 224).unwrap();
        let riot = states.iter().find(|s| s.mission.slot == 227).unwrap();
        assert!(intro.passed);
        assert!(party.passed);
        assert!(!riot.passed);
    }

    #[test]
    fn mission_flag_round_trip() {
        let mut save = synthetic_save();
        assert!(!save.mission_passed("Riot").unwrap());
        save.set_mission_passed("Riot", true).unwrap();
        assert!(save.mission_passed("Riot").unwrap());
        assert_eq!(save.script_global(227).unwrap(), Some(1));
        save.set_mission_passed("riot", false).unwrap();
        assert!(!save.mission_passed("Riot").unwrap());
    }

    #[test]
    fn mission_edits_touch_exactly_one_dword() {
        let original = crate::testing::synthetic_bytes();
        let mut save = synthetic_save();
        save.set_mission_passed("Riot", true).unwrap();
        let modified = save.to_bytes();
        assert_eq!(modified.len(), original.len());
        let mut diffs = 0;
        for (i, (a, b)) in original.iter().zip(modified.iter()).enumerate() {
            if a != b {
                diffs += 1;
                assert!(
                    i >= original.len() - 4 || (0x100..0x1000).contains(&i),
                    "unexpected change at {i:#x}"
                );
            }
        }
        assert!(diffs <= 5, "too many bytes changed: {diffs}");
    }

    #[test]
    fn mobile_saves_reject_mission_access() {
        for platform in [Platform::Android, Platform::Ios] {
            let mut save = synthetic_save_for(platform);
            assert!(save.mission_states().is_err(), "{platform}");
            assert!(save.mission_passed("Riot").is_err(), "{platform}");
            assert!(save.set_mission_passed("Riot", true).is_err(), "{platform}");
        }
    }

    #[test]
    fn script_global_reports_out_of_range() {
        let save = synthetic_save();
        let mut save_mut = synthetic_save();
        // varSpace is 34336 bytes = 8584 slots; $9000 is beyond it.
        assert!(save.script_global(9000).unwrap().is_none());
        assert!(save_mut.set_script_global(9000, 1).is_err());
        assert_eq!(save.script_global(220).unwrap(), Some(1));
    }

    #[test]
    fn steam_saves_read_missions_at_shifted_position() {
        let save = synthetic_save_for(Platform::PcSteam);
        let states = save.mission_states().unwrap();
        assert!(
            states
                .iter()
                .find(|s| s.mission.slot == 220)
                .unwrap()
                .passed
        );
        assert!(
            states
                .iter()
                .find(|s| s.mission.slot == 224)
                .unwrap()
                .passed
        );
    }
}
