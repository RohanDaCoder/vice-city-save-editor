//! Block 13: gang data — cars, skins and weapons per gang.

use crate::blocks::index::GANGS;
use crate::error::{Error, Result};
use crate::save::SaveFile;

/// Number of gangs (the last two are unused by the unmodified game).
pub const GANG_COUNT: usize = 9;

/// Offset of the gang array inside block 13's data.
const GANGS_AT: usize = 0x0C;
/// Size of one gang descriptor.
const GANG_SIZE: usize = 0x18;

/// Names of the nine gang slots, in save order.
pub const GANG_NAMES: [&str; GANG_COUNT] = [
    "Vercetti Gang",
    "Cubans",
    "Haitians",
    "Street Wannabes",
    "Diaz Gang",
    "Bikers",
    "Sharks",
    "Security Guards",
    "Unused",
];

/// One gang's spawn configuration.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gang {
    /// Gang car model id, -1 = none.
    pub car_model: i32,
    /// First ped model id used for gang members.
    pub ped_model_1: u32,
    /// Second ped model id used for gang members.
    pub ped_model_2: u32,
    /// Which ped model is preferred (-1, 0 or 1).
    pub ped_preference: i8,
    /// Weapon id for the first weapon slot.
    pub weapon_1: u32,
    /// Weapon id for the second weapon slot.
    pub weapon_2: u32,
}

impl SaveFile {
    /// Reads one gang's configuration (0..=8).
    pub fn gang(&self, index: usize) -> Result<Gang> {
        Self::validate_gang_index(index)?;
        let at = GANGS_AT + index * GANG_SIZE;
        Ok(Gang {
            car_model: self.read_u32(GANGS, at)? as i32,
            ped_model_1: self.read_u32(GANGS, at + 4)?,
            ped_model_2: self.read_u32(GANGS, at + 8)?,
            ped_preference: self.read_u8(GANGS, at + 12)? as i8,
            weapon_1: self.read_u32(GANGS, at + 16)?,
            weapon_2: self.read_u32(GANGS, at + 20)?,
        })
    }

    /// Writes one gang's configuration.
    pub fn set_gang(&mut self, index: usize, gang: Gang) -> Result<()> {
        Self::validate_gang_index(index)?;
        if gang.ped_preference < -1 || gang.ped_preference > 1 {
            return Err(Error::InvalidValue {
                field: "gang ped preference",
                reason: format!("{} is outside -1..=1", gang.ped_preference),
            });
        }
        let at = GANGS_AT + index * GANG_SIZE;
        self.write_u32(GANGS, at, gang.car_model as u32)?;
        self.write_u32(GANGS, at + 4, gang.ped_model_1)?;
        self.write_u32(GANGS, at + 8, gang.ped_model_2)?;
        self.write_u8(GANGS, at + 12, gang.ped_preference as u8)?;
        self.write_u32(GANGS, at + 16, gang.weapon_1)?;
        self.write_u32(GANGS, at + 20, gang.weapon_2)
    }

    fn validate_gang_index(index: usize) -> Result<()> {
        if index >= GANG_COUNT {
            return Err(Error::InvalidValue {
                field: "gang index",
                reason: format!("{index} is outside 0..={}", GANG_COUNT - 1),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::synthetic_save;

    #[test]
    fn reads_and_writes_gang() {
        let mut save = synthetic_save();
        let gang = Gang {
            car_model: 141, // Infernus
            ped_model_1: 95,
            ped_model_2: 96,
            ped_preference: 0,
            weapon_1: 22, // Tec-9
            weapon_2: 26, // M4
        };
        save.set_gang(1, gang).unwrap();
        assert_eq!(save.gang(1).unwrap(), gang);
    }

    #[test]
    fn gang_index_validation() {
        let mut save = synthetic_save();
        assert!(save.gang(9).is_err());
        assert!(save.set_gang(9, Gang::default()).is_err());
        let bad = Gang {
            ped_preference: 2,
            ..Gang::default()
        };
        assert!(save.set_gang(0, bad).is_err());
    }

    #[test]
    fn gang_edits_do_not_bleed() {
        let mut save = synthetic_save();
        let before = save.gang(0).unwrap();
        save.set_gang(
            1,
            Gang {
                car_model: 200,
                ..Gang::default()
            },
        )
        .unwrap();
        assert_eq!(save.gang(0).unwrap(), before);
    }
}
