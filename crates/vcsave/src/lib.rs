//! # vcsave
//!
//! Parser and editor core for Grand Theft Auto: Vice City save files
//! (`GTAVCsf*.b` on PC, `GTA3sf*.b` on the Android/iOS 10th-anniversary
//! ports).
//!
//! The crate models a save as its list of blocks and exposes typed
//! accessors for the fields an editor cares about (player, money, weapons,
//! stats, garages, gangs, clock and weather, mission progress). Everything
//! it does not touch is preserved byte-for-byte, and the file checksum is
//! recomputed on serialization — an unmodified parse/write round-trip is
//! lossless.
//!
//! ```no_run
//! use vcsave::SaveFile;
//!
//! let mut save = SaveFile::open(std::path::Path::new("GTAVCsf1.b"))?;
//! save.set_money(1_000_000)?;
//! save.set_displayed_money(1_000_000)?;
//! save.set_player_health(200.0)?;
//! save.save_to(std::path::Path::new("GTAVCsf1.b"))?;
//! # Ok::<(), vcsave::Error>(())
//! ```
//!
//! The format facts behind every offset live in `docs/FORMAT.md`.

mod blocks;
mod checksum;
mod error;
mod missions;
mod platform;
mod save;

pub mod data;
pub mod testing;

pub use blocks::gangs::{Gang, GANG_COUNT, GANG_NAMES};
pub use blocks::garages::{StoredCar, STORED_CAR_SLOTS};
pub use blocks::player_peds::{WeaponSlot, WEAPON_SLOTS};
pub use blocks::simple_vars::SaveTimestamp;
pub use blocks::stats::{StatField, StatKind, StatValue, STATS_FIELDS};
pub use checksum::checksum;
pub use error::{Error, Result};
pub use missions::{Mission, MissionState, MISSIONS, MISSION_GROUPS};
pub use platform::Platform;
pub use save::{align4, Block, SaveFile, BLOCK_COUNT, STANDARD_FILE_SIZE};

/// A short summary of a save file, for `info` displays.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SaveInfo {
    /// Platform this save was written by.
    pub platform: Platform,
    /// Save name (last mission passed).
    pub save_name: String,
    /// Save timestamp, if the platform stores one.
    pub timestamp: Option<String>,
    /// Whether the checksum matched on load.
    pub checksum_ok: bool,
    /// Checksum dword as stored in the file.
    pub stored_checksum: u32,
    /// In-game hour.
    pub hour: u8,
    /// In-game minute.
    pub minute: u8,
    /// Player money.
    pub money: i32,
    /// Player health.
    pub health: f32,
    /// Player armor.
    pub armor: f32,
    /// Hidden packages collected out of total.
    pub packages: (i32, i32),
    /// Overall completion percentage, if computable.
    pub completion_percent: Option<f32>,
    /// Number of blocks (23 plus padding runs).
    pub block_count: usize,
    /// Serialized size in bytes.
    pub file_size: usize,
}

impl SaveFile {
    /// Collects a display summary of the save.
    pub fn info(&self) -> Result<SaveInfo> {
        Ok(SaveInfo {
            platform: self.platform()?,
            save_name: self.save_name()?,
            timestamp: self.save_timestamp()?.map(|stamp| stamp.to_string()),
            checksum_ok: self.checksum_ok(),
            stored_checksum: self.stored_checksum(),
            hour: self.game_hour()?,
            minute: self.game_minute()?,
            money: self.money()?,
            health: self.player_health()?,
            armor: self.player_armor()?,
            packages: (
                self.hidden_packages_collected()?,
                self.hidden_packages_total()?,
            ),
            completion_percent: self.completion_percent()?,
            block_count: self.block_count(),
            file_size: self.to_bytes().len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_save_round_trips_byte_for_byte() {
        let original = testing::synthetic_bytes();
        let save = SaveFile::from_bytes(&original).unwrap();
        assert!(save.checksum_ok());
        assert_eq!(save.to_bytes(), original);
    }

    #[test]
    fn modified_save_recomputes_checksum() {
        let save = {
            let mut save = testing::synthetic_save();
            save.set_money(123_456).unwrap();
            save
        };
        let bytes = save.to_bytes();
        let reparsed = SaveFile::from_bytes(&bytes).unwrap();
        assert!(reparsed.checksum_ok());
        assert_eq!(reparsed.money().unwrap(), 123_456);
    }

    #[test]
    fn edits_only_touch_their_field() {
        let original = testing::synthetic_bytes();
        let mut save = SaveFile::from_bytes(&original).unwrap();
        save.set_money(999).unwrap();
        save.set_player_health(123.0).unwrap();
        let modified = save.to_bytes();

        // Same length, exactly four bytes of block 18 and four bytes of
        // block 1 differ (plus the checksum dword).
        assert_eq!(modified.len(), original.len());
        let block_starts = |bytes: &[u8]| -> Vec<usize> {
            let mut starts = Vec::new();
            let mut pos = 0;
            while pos + 4 < bytes.len() - 4 {
                starts.push(pos);
                let size = u32::from_le_bytes([
                    bytes[pos],
                    bytes[pos + 1],
                    bytes[pos + 2],
                    bytes[pos + 3],
                ]);
                pos += 4 + ((size + 3) & !3) as usize;
            }
            starts
        };
        let starts = block_starts(&original);
        let money_at = starts[18] + 4 + 4;
        let health_at = starts[1] + 4 + 8 + 0x35E;
        let checksum_at = original.len() - 4;
        let mut diffs = 0;
        for (i, (a, b)) in original.iter().zip(modified.iter()).enumerate() {
            if a != b {
                assert!(
                    (money_at..money_at + 4).contains(&i)
                        || (health_at..health_at + 4).contains(&i)
                        || i >= checksum_at,
                    "unexpected byte change at {i:#x}"
                );
                diffs += 1;
            }
        }
        // At most 4 + 4 changed bytes (money, health) plus the checksum
        // dword; individual bytes may coincidentally match.
        assert!(diffs <= 12, "too many bytes changed: {diffs}");
    }
}
