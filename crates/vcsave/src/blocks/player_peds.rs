//! Block 1: player peds — position, health, armor, weapons, stamina.

use crate::blocks::index::PLAYER_PEDS;
use crate::error::{Error, Result};
use crate::save::SaveFile;

/// Number of weapon slots in the save (0..=9).
pub const WEAPON_SLOTS: usize = 10;

/// Offset of the single player structure inside the block data.
const PLAYER_OFFSET: usize = 8;
/// Size of one player structure.
const PLAYER_SIZE: usize = 0x6FF;

// Offsets relative to the player structure.
const PED_TYPE: usize = 0x0;
const PED_MODEL: usize = 0x4;
const POSITION: usize = 0x3E; // 0xA header + 0x34 inside CPlayerPed
const HEALTH: usize = 0x35E;
const ARMOR: usize = 0x362;
const WEAPON_SLOT0: usize = 0x412; // 0xA + 0x408
const WEAPON_STRIDE: usize = 0x18;
const WEAPON_AMMO_DELTA: usize = 0xC;
const SELECTED_WEAPON: usize = 0x50E; // 0xA + 0x504
const MAX_STAMINA: usize = 0x60E; // 0xA + 0x604
const MAX_WANTED: usize = 0x6E2;
const MAX_CHAOS: usize = 0x6E6;
const MODEL_NAME: usize = 0x6EA;

/// One weapon slot: weapon id plus ammo count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WeaponSlot {
    /// Weapon id (see [`crate::data::weapon_name`]); 0 = unarmed.
    pub weapon: u32,
    /// Ammo count; melee weapons carry 0.
    pub ammo: u32,
}

impl SaveFile {
    fn player_base(&self) -> Result<usize> {
        let block = self.block(PLAYER_PEDS)?;
        let count =
            crate::save::read_u32_at(&block.data, 4).map_err(|()| Error::BlockTooSmall {
                block: "player peds",
                offset: 8,
                len: block.data.len(),
            })?;
        if count == 0 {
            return Err(Error::UnexpectedLayout {
                block: "player peds",
                reason: "save contains no player entry".into(),
            });
        }
        if block.data.len() < PLAYER_OFFSET + PLAYER_SIZE {
            return Err(Error::UnexpectedLayout {
                block: "player peds",
                reason: format!(
                    "player structure ({} bytes) does not fit in block ({} bytes)",
                    PLAYER_SIZE,
                    block.data.len()
                ),
            });
        }
        Ok(PLAYER_OFFSET)
    }

    /// Player ped type (always 0 in practice).
    pub fn player_ped_type(&self) -> Result<u32> {
        let base = self.player_base()?;
        self.read_u32(PLAYER_PEDS, base + PED_TYPE)
    }

    /// Player ped model index (skin id).
    pub fn player_model(&self) -> Result<u16> {
        let base = self.player_base()?;
        let block = self.block(PLAYER_PEDS)?;
        let bytes = block
            .data
            .get(base + PED_MODEL..base + PED_MODEL + 2)
            .ok_or(Error::BlockTooSmall {
                block: "player peds",
                offset: base + PED_MODEL + 2,
                len: block.data.len(),
            })?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Sets the player ped model index (skin id).
    pub fn set_player_model(&mut self, model: u16) -> Result<()> {
        let base = self.player_base()?;
        let block = self.block_mut(PLAYER_PEDS)?;
        let len = block.data.len();
        let at = base + PED_MODEL;
        let bytes = block.data.get_mut(at..at + 2).ok_or(Error::BlockTooSmall {
            block: "player peds",
            offset: at + 2,
            len,
        })?;
        bytes.copy_from_slice(&model.to_le_bytes());
        Ok(())
    }

    /// Player position (x, y, z).
    pub fn player_position(&self) -> Result<[f32; 3]> {
        let base = self.player_base()?;
        Ok([
            self.read_f32(PLAYER_PEDS, base + POSITION)?,
            self.read_f32(PLAYER_PEDS, base + POSITION + 4)?,
            self.read_f32(PLAYER_PEDS, base + POSITION + 8)?,
        ])
    }

    /// Sets the player position.
    pub fn set_player_position(&mut self, position: [f32; 3]) -> Result<()> {
        let base = self.player_base()?;
        self.write_f32(PLAYER_PEDS, base + POSITION, position[0])?;
        self.write_f32(PLAYER_PEDS, base + POSITION + 4, position[1])?;
        self.write_f32(PLAYER_PEDS, base + POSITION + 8, position[2])
    }

    /// Player health (100.0 = full base health).
    pub fn player_health(&self) -> Result<f32> {
        let base = self.player_base()?;
        self.read_f32(PLAYER_PEDS, base + HEALTH)
    }

    /// Sets the player health. Values outside `1.0..=1000.0` are rejected as
    /// almost certainly a mistake.
    pub fn set_player_health(&mut self, health: f32) -> Result<()> {
        if !(1.0..=1000.0).contains(&health) {
            return Err(Error::InvalidValue {
                field: "health",
                reason: format!("{health} is outside 1.0..=1000.0"),
            });
        }
        let base = self.player_base()?;
        self.write_f32(PLAYER_PEDS, base + HEALTH, health)
    }

    /// Player armor.
    pub fn player_armor(&self) -> Result<f32> {
        let base = self.player_base()?;
        self.read_f32(PLAYER_PEDS, base + ARMOR)
    }

    /// Sets the player armor. Values outside `0.0..=1000.0` are rejected.
    pub fn set_player_armor(&mut self, armor: f32) -> Result<()> {
        if !(0.0..=1000.0).contains(&armor) {
            return Err(Error::InvalidValue {
                field: "armor",
                reason: format!("{armor} is outside 0.0..=1000.0"),
            });
        }
        let base = self.player_base()?;
        self.write_f32(PLAYER_PEDS, base + ARMOR, armor)
    }

    /// Reads one weapon slot (0..=9).
    pub fn weapon(&self, slot: usize) -> Result<WeaponSlot> {
        if slot >= WEAPON_SLOTS {
            return Err(Error::InvalidValue {
                field: "weapon slot",
                reason: format!("slot {slot} is outside 0..=9"),
            });
        }
        let base = self.player_base()?;
        let at = base + WEAPON_SLOT0 + slot * WEAPON_STRIDE;
        Ok(WeaponSlot {
            weapon: self.read_u32(PLAYER_PEDS, at)?,
            ammo: self.read_u32(PLAYER_PEDS, at + WEAPON_AMMO_DELTA)?,
        })
    }

    /// Writes one weapon slot.
    pub fn set_weapon(&mut self, slot: usize, weapon: WeaponSlot) -> Result<()> {
        if slot >= WEAPON_SLOTS {
            return Err(Error::InvalidValue {
                field: "weapon slot",
                reason: format!("slot {slot} is outside 0..=9"),
            });
        }
        let base = self.player_base()?;
        let at = base + WEAPON_SLOT0 + slot * WEAPON_STRIDE;
        self.write_u32(PLAYER_PEDS, at, weapon.weapon)?;
        self.write_u32(PLAYER_PEDS, at + WEAPON_AMMO_DELTA, weapon.ammo)
    }

    /// The currently selected weapon slot.
    pub fn selected_weapon_slot(&self) -> Result<u8> {
        let base = self.player_base()?;
        self.read_u8(PLAYER_PEDS, base + SELECTED_WEAPON)
    }

    /// Player maximum stamina.
    pub fn max_stamina(&self) -> Result<f32> {
        let base = self.player_base()?;
        self.read_f32(PLAYER_PEDS, base + MAX_STAMINA)
    }

    /// Sets the player maximum stamina.
    pub fn set_max_stamina(&mut self, value: f32) -> Result<()> {
        let base = self.player_base()?;
        self.write_f32(PLAYER_PEDS, base + MAX_STAMINA, value)
    }

    /// Maximum wanted level the game will use (recommended: 4..=6).
    pub fn max_wanted_level(&self) -> Result<u32> {
        let base = self.player_base()?;
        self.read_u32(PLAYER_PEDS, base + MAX_WANTED)
    }

    /// Sets the maximum wanted level (0..=6 enforced).
    pub fn set_max_wanted_level(&mut self, level: u32) -> Result<()> {
        if level > 6 {
            return Err(Error::InvalidValue {
                field: "max wanted level",
                reason: format!("{level} is outside 0..=6"),
            });
        }
        let base = self.player_base()?;
        self.write_u32(PLAYER_PEDS, base + MAX_WANTED, level)
    }

    /// Maximum chaos / criminal points (recommended: 1800).
    pub fn max_chaos_level(&self) -> Result<u32> {
        let base = self.player_base()?;
        self.read_u32(PLAYER_PEDS, base + MAX_CHAOS)
    }

    /// Sets the maximum chaos / criminal points.
    pub fn set_max_chaos_level(&mut self, value: u32) -> Result<()> {
        let base = self.player_base()?;
        self.write_u32(PLAYER_PEDS, base + MAX_CHAOS, value)
    }

    /// The player's current model name (skin), up to 21 bytes.
    pub fn player_model_name(&self) -> Result<String> {
        let base = self.player_base()?;
        let block = self.block(PLAYER_PEDS)?;
        let raw = block
            .data
            .get(base + MODEL_NAME..base + MODEL_NAME + 21)
            .ok_or(Error::BlockTooSmall {
                block: "player peds",
                offset: base + MODEL_NAME + 21,
                len: block.data.len(),
            })?;
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        Ok(String::from_utf8_lossy(&raw[..end]).into_owned())
    }

    /// Sets the player model name (skin). At most 20 bytes; must be ASCII.
    pub fn set_player_model_name(&mut self, name: &str) -> Result<()> {
        if name.len() > 20 || !name.is_ascii() {
            return Err(Error::InvalidValue {
                field: "model name",
                reason: "must be ASCII and at most 20 characters".into(),
            });
        }
        let base = self.player_base()?;
        let block = self.block_mut(PLAYER_PEDS)?;
        let len = block.data.len();
        let at = base + MODEL_NAME;
        let raw = block
            .data
            .get_mut(at..at + 21)
            .ok_or(Error::BlockTooSmall {
                block: "player peds",
                offset: at + 21,
                len,
            })?;
        raw.fill(0);
        raw[..name.len()].copy_from_slice(name.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::synthetic_save;

    #[test]
    fn reads_player_fields() {
        let save = synthetic_save();
        assert_eq!(save.player_health().unwrap(), 100.0);
        assert_eq!(save.player_armor().unwrap(), 50.0);
        assert_eq!(save.player_position().unwrap(), [400.0, 500.0, 20.5]);
        assert_eq!(save.max_stamina().unwrap(), 100.0);
        assert_eq!(save.max_wanted_level().unwrap(), 6);
        assert_eq!(save.max_chaos_level().unwrap(), 1800);
        assert_eq!(save.player_model_name().unwrap(), "player");
        assert_eq!(save.player_model().unwrap(), 0);
    }

    #[test]
    fn round_trips_player_fields() {
        let mut save = synthetic_save();
        save.set_player_health(200.0).unwrap();
        save.set_player_armor(150.0).unwrap();
        save.set_player_position([100.0, -200.0, 30.0]).unwrap();
        save.set_max_wanted_level(4).unwrap();
        save.set_max_chaos_level(5600).unwrap();
        save.set_player_model_name("vercettisuit").unwrap();
        assert_eq!(save.player_health().unwrap(), 200.0);
        assert_eq!(save.player_armor().unwrap(), 150.0);
        assert_eq!(save.player_position().unwrap(), [100.0, -200.0, 30.0]);
        assert_eq!(save.max_wanted_level().unwrap(), 4);
        assert_eq!(save.max_chaos_level().unwrap(), 5600);
        assert_eq!(save.player_model_name().unwrap(), "vercettisuit");
    }

    #[test]
    fn rejects_invalid_values() {
        let mut save = synthetic_save();
        assert!(save.set_player_health(0.0).is_err());
        assert!(save.set_player_health(2000.0).is_err());
        assert!(save.set_player_armor(-1.0).is_err());
        assert!(save.set_max_wanted_level(7).is_err());
    }

    #[test]
    fn weapons_round_trip() {
        let mut save = synthetic_save();
        save.set_weapon(
            3,
            WeaponSlot {
                weapon: 17, // Colt .45
                ammo: 9999,
            },
        )
        .unwrap();
        save.set_weapon(
            9,
            WeaponSlot {
                weapon: 36, // Detonator
                ammo: 1,
            },
        )
        .unwrap();
        assert_eq!(
            save.weapon(3).unwrap(),
            WeaponSlot {
                weapon: 17,
                ammo: 9999
            }
        );
        assert_eq!(save.weapon(9).unwrap().weapon, 36);
        assert!(save.weapon(10).is_err());
        assert!(save.set_weapon(10, WeaponSlot::default()).is_err());
    }

    #[test]
    fn weapon_slots_do_not_overlap_selected_weapon() {
        // Slot 9 ammo must not collide with the selected-weapon byte.
        let mut save = synthetic_save();
        save.set_weapon(
            9,
            WeaponSlot {
                weapon: 33,
                ammo: 5000,
            },
        )
        .unwrap();
        assert_eq!(save.selected_weapon_slot().unwrap(), 0);
    }
}
