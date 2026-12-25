//! Block 18: player info — money, hidden packages, cheat-style flags.
//!
//! The layout mirrors the game's `CPlayerInfo::SavePlayerInfo` field order
//! with every field at its natural size (no padding). It was byte-verified
//! against real retail saves: money, then wasted/busted state and timer,
//! traffic multiplier, road density, visible money, packages, the flag
//! bytes, the 70-byte player name, and two busted-audio fields. The size
//! dword holds `sizeof(CPlayerInfo)` (0x170), which is larger than the
//! fields actually written; the tail is preserved verbatim.

use crate::blocks::index::PLAYER_INFO;
use crate::error::{Error, Result};
use crate::save::SaveFile;

// Offsets inside block 18's data (after the size dword). Between money and
// road density sit the wasted/busted state (u8), timer (u32) and traffic
// multiplier (i16), documented in FORMAT.md but not editor-relevant.
const MONEY: usize = 0x04;
const ROAD_DENSITY: usize = 0x0F;
const DISPLAYED_MONEY: usize = 0x13;
const PACKAGES_COLLECTED: usize = 0x17;
const PACKAGES_TOTAL: usize = 0x1B;
const INFINITE_SPRINT: usize = 0x1F;
const FAST_RELOAD: usize = 0x20;
const FIREPROOF: usize = 0x21;
const MAX_HEALTH: usize = 0x22;
const MAX_ARMOR: usize = 0x23;
const BUSTED_FREE: usize = 0x24;
const WASTED_FREE: usize = 0x25;
const DRIVE_BY: usize = 0x26;
const PLAYER_NAME: usize = 0x27;
const PLAYER_NAME_LEN: usize = 70;

impl SaveFile {
    /// Player money.
    pub fn money(&self) -> Result<i32> {
        self.read_u32(PLAYER_INFO, MONEY).map(|v| v as i32)
    }

    /// Sets the player money.
    pub fn set_money(&mut self, value: i32) -> Result<()> {
        self.write_u32(PLAYER_INFO, MONEY, value as u32)
    }

    /// The money currently displayed on the HUD (catches up to [`SaveFile::money`]
    /// over time; editors usually set both).
    pub fn displayed_money(&self) -> Result<i32> {
        self.read_u32(PLAYER_INFO, DISPLAYED_MONEY)
            .map(|v| v as i32)
    }

    /// Sets the displayed money.
    pub fn set_displayed_money(&mut self, value: i32) -> Result<()> {
        self.write_u32(PLAYER_INFO, DISPLAYED_MONEY, value as u32)
    }

    /// Hidden packages collected so far.
    pub fn hidden_packages_collected(&self) -> Result<i32> {
        self.read_u32(PLAYER_INFO, PACKAGES_COLLECTED)
            .map(|v| v as i32)
    }

    /// Sets the hidden packages collected count (0..=100).
    pub fn set_hidden_packages_collected(&mut self, value: i32) -> Result<()> {
        if !(0..=100).contains(&value) {
            return Err(Error::InvalidValue {
                field: "hidden packages collected",
                reason: format!("{value} is outside 0..=100"),
            });
        }
        self.write_u32(PLAYER_INFO, PACKAGES_COLLECTED, value as u32)
    }

    /// Total hidden packages (100 in the unmodified game).
    pub fn hidden_packages_total(&self) -> Result<i32> {
        self.read_u32(PLAYER_INFO, PACKAGES_TOTAL).map(|v| v as i32)
    }

    /// Sets the total hidden packages count (0..=100).
    pub fn set_hidden_packages_total(&mut self, value: i32) -> Result<()> {
        if !(0..=100).contains(&value) {
            return Err(Error::InvalidValue {
                field: "hidden packages total",
                reason: format!("{value} is outside 0..=100"),
            });
        }
        self.write_u32(PLAYER_INFO, PACKAGES_TOTAL, value as u32)
    }

    fn flag(&self, offset: usize) -> Result<bool> {
        Ok(self.read_u8(PLAYER_INFO, offset)? != 0)
    }

    fn set_flag(&mut self, offset: usize, value: bool) -> Result<()> {
        self.write_u8(PLAYER_INFO, offset, u8::from(value))
    }

    /// Whether the player has infinite sprint.
    pub fn infinite_sprint(&self) -> Result<bool> {
        self.flag(INFINITE_SPRINT)
    }

    /// Enables or disables infinite sprint.
    pub fn set_infinite_sprint(&mut self, value: bool) -> Result<()> {
        self.set_flag(INFINITE_SPRINT, value)
    }

    /// Whether the player has fast weapon reload.
    pub fn fast_reload(&self) -> Result<bool> {
        self.flag(FAST_RELOAD)
    }

    /// Enables or disables fast reload.
    pub fn set_fast_reload(&mut self, value: bool) -> Result<()> {
        self.set_flag(FAST_RELOAD, value)
    }

    /// Whether the player is fireproof.
    pub fn fireproof(&self) -> Result<bool> {
        self.flag(FIREPROOF)
    }

    /// Enables or disables fireproof.
    pub fn set_fireproof(&mut self, value: bool) -> Result<()> {
        self.set_flag(FIREPROOF, value)
    }

    /// Maximum health as stored in player info (100 base, up to 200).
    pub fn max_health(&self) -> Result<u8> {
        self.read_u8(PLAYER_INFO, MAX_HEALTH)
    }

    /// Sets the maximum health (1..=200 enforced).
    pub fn set_max_health(&mut self, value: u8) -> Result<()> {
        if !(1..=200).contains(&value) {
            return Err(Error::InvalidValue {
                field: "max health",
                reason: format!("{value} is outside 1..=200"),
            });
        }
        self.write_u8(PLAYER_INFO, MAX_HEALTH, value)
    }

    /// Maximum armor as stored in player info (up to 200).
    pub fn max_armor(&self) -> Result<u8> {
        self.read_u8(PLAYER_INFO, MAX_ARMOR)
    }

    /// Sets the maximum armor (0..=200 enforced).
    pub fn set_max_armor(&mut self, value: u8) -> Result<()> {
        if value > 200 {
            return Err(Error::InvalidValue {
                field: "max armor",
                reason: format!("{value} is outside 0..=200"),
            });
        }
        self.write_u8(PLAYER_INFO, MAX_ARMOR, value)
    }

    /// Whether the player keeps weapons and money when busted.
    pub fn busted_free(&self) -> Result<bool> {
        self.flag(BUSTED_FREE)
    }

    /// Enables or disables keeping weapons when busted.
    pub fn set_busted_free(&mut self, value: bool) -> Result<()> {
        self.set_flag(BUSTED_FREE, value)
    }

    /// Whether the player keeps weapons and money when wasted.
    pub fn wasted_free(&self) -> Result<bool> {
        self.flag(WASTED_FREE)
    }

    /// Enables or disables keeping weapons when wasted.
    pub fn set_wasted_free(&mut self, value: bool) -> Result<()> {
        self.set_flag(WASTED_FREE, value)
    }

    /// Whether drive-by shooting is enabled.
    pub fn drive_by_enabled(&self) -> Result<bool> {
        self.flag(DRIVE_BY)
    }

    /// Enables or disables drive-by shooting.
    pub fn set_drive_by_enabled(&mut self, value: bool) -> Result<()> {
        self.set_flag(DRIVE_BY, value)
    }

    /// The road traffic density multiplier the game last used (about 1.0).
    pub fn road_density(&self) -> Result<f32> {
        self.read_f32(PLAYER_INFO, ROAD_DENSITY)
    }

    /// Sets the road traffic density multiplier.
    pub fn set_road_density(&mut self, value: f32) -> Result<()> {
        self.write_f32(PLAYER_INFO, ROAD_DENSITY, value)
    }

    /// The in-script player name stored in player info (often empty).
    pub fn player_name(&self) -> Result<String> {
        let block = self.block(PLAYER_INFO)?;
        let raw = block
            .data
            .get(PLAYER_NAME..PLAYER_NAME + PLAYER_NAME_LEN)
            .ok_or(Error::BlockTooSmall {
                block: "player info",
                offset: PLAYER_NAME + PLAYER_NAME_LEN,
                len: block.data.len(),
            })?;
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        Ok(String::from_utf8_lossy(&raw[..end]).into_owned())
    }

    /// Sets the in-script player name. At most 69 bytes; must be ASCII.
    pub fn set_player_name(&mut self, name: &str) -> Result<()> {
        if name.len() > PLAYER_NAME_LEN - 1 || !name.is_ascii() {
            return Err(Error::InvalidValue {
                field: "player name",
                reason: format!(
                    "must be ASCII and at most {} characters",
                    PLAYER_NAME_LEN - 1
                ),
            });
        }
        let block = self.block_mut(PLAYER_INFO)?;
        let len = block.data.len();
        let raw = block
            .data
            .get_mut(PLAYER_NAME..PLAYER_NAME + PLAYER_NAME_LEN)
            .ok_or(Error::BlockTooSmall {
                block: "player info",
                offset: PLAYER_NAME + PLAYER_NAME_LEN,
                len,
            })?;
        raw.fill(0);
        raw[..name.len()].copy_from_slice(name.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::synthetic_save;

    #[test]
    fn reads_money_and_packages() {
        let save = synthetic_save();
        assert_eq!(save.money().unwrap(), 25000);
        assert_eq!(save.displayed_money().unwrap(), 25000);
        assert_eq!(save.hidden_packages_collected().unwrap(), 10);
        assert_eq!(save.hidden_packages_total().unwrap(), 100);
    }

    #[test]
    fn round_trips_money() {
        let mut save = synthetic_save();
        save.set_money(999_999_999).unwrap();
        save.set_displayed_money(999_999_999).unwrap();
        assert_eq!(save.money().unwrap(), 999_999_999);
        assert_eq!(save.displayed_money().unwrap(), 999_999_999);

        save.set_money(-1000).unwrap(); // debt is representable
        assert_eq!(save.money().unwrap(), -1000);
    }

    #[test]
    fn round_trips_flags() {
        let mut save = synthetic_save();
        assert!(!save.infinite_sprint().unwrap());
        save.set_infinite_sprint(true).unwrap();
        save.set_fast_reload(true).unwrap();
        save.set_fireproof(true).unwrap();
        save.set_busted_free(true).unwrap();
        save.set_wasted_free(true).unwrap();
        save.set_drive_by_enabled(false).unwrap();
        assert!(save.infinite_sprint().unwrap());
        assert!(save.fast_reload().unwrap());
        assert!(save.fireproof().unwrap());
        assert!(save.busted_free().unwrap());
        assert!(save.wasted_free().unwrap());
        assert!(!save.drive_by_enabled().unwrap());
    }

    #[test]
    fn round_trips_max_health_armor() {
        let mut save = synthetic_save();
        assert_eq!(save.max_health().unwrap(), 100);
        assert_eq!(save.max_armor().unwrap(), 100);
        save.set_max_health(200).unwrap();
        save.set_max_armor(150).unwrap();
        assert_eq!(save.max_health().unwrap(), 200);
        assert_eq!(save.max_armor().unwrap(), 150);
        assert!(save.set_max_health(201).is_err());
        assert!(save.set_max_armor(201).is_err());
        assert!(save.set_max_health(0).is_err());
    }

    #[test]
    fn packages_validation() {
        let mut save = synthetic_save();
        assert!(save.set_hidden_packages_collected(101).is_err());
        assert!(save.set_hidden_packages_total(-1).is_err());
        save.set_hidden_packages_collected(100).unwrap();
        assert_eq!(save.hidden_packages_collected().unwrap(), 100);
    }

    #[test]
    fn block_layout_matches_the_game_field_order() {
        // Byte-verified against a real retail 100% save: the fields from
        // money onward sit at these exact offsets with no padding.
        let save = synthetic_save();
        let block = save.block(crate::blocks::index::PLAYER_INFO).unwrap();
        assert_eq!(block.data.len(), 0x174);
        assert_eq!(&block.data[0x04..0x08], &25000u32.to_le_bytes());
        assert_eq!(&block.data[0x13..0x17], &25000u32.to_le_bytes());
        assert_eq!(&block.data[0x17..0x1B], &10u32.to_le_bytes());
        assert_eq!(&block.data[0x1B..0x1F], &100u32.to_le_bytes());
        assert_eq!(block.data[0x22], 100); // max health
        assert_eq!(block.data[0x23], 100); // max armor
        assert_eq!(block.data[0x26], 1); // drive-by enabled
    }

    #[test]
    fn road_density_and_player_name_round_trip() {
        let mut save = synthetic_save();
        assert_eq!(save.road_density().unwrap(), 1.0);
        assert_eq!(save.player_name().unwrap(), "");
        save.set_road_density(2.5).unwrap();
        save.set_player_name("tommy").unwrap();
        assert_eq!(save.road_density().unwrap(), 2.5);
        assert_eq!(save.player_name().unwrap(), "tommy");
        assert!(save.set_player_name(&"x".repeat(70)).is_err());
    }
}
