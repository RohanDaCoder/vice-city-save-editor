//! Block 2: garages — free services and the 48 stored-car slots.

use crate::blocks::index::GARAGES;
use crate::error::{Error, Result};
use crate::save::SaveFile;

/// Number of stored-car slots.
pub const STORED_CAR_SLOTS: usize = 48;

/// Offset of the stored-car array inside block 2's data.
const STORED_CARS: usize = 0x30;
/// Size of one stored car.
const STORED_CAR_SIZE: usize = 0x28;

/// A car stored in a garage, as the game saves it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StoredCar {
    /// Vehicle model id (see [`crate::data::vehicle_name`]); 0 = empty slot.
    pub model: u32,
    /// Position inside the garage.
    pub position: [f32; 3],
    /// Rotation vector.
    pub rotation: [f32; 3],
    /// Proof bitmask: bit 0 bulletproof, bit 1 fireproof, bit 2 explosion
    /// proof, bit 3 damage proof.
    pub proofs: u32,
    /// Primary colour index.
    pub primary_color: u8,
    /// Secondary colour index.
    pub secondary_color: u8,
    /// Radio station (0..=9, 10 = off).
    pub radio: u8,
    /// Model variation byte 1.
    pub variation1: u8,
    /// Model variation byte 2.
    pub variation2: u8,
    /// Bomb type: 0 none, 1 timer, 2 speed, 3 remote, 4 timer armed,
    /// 5 speed armed.
    pub bomb: u8,
}

impl StoredCar {
    /// Whether the slot holds a car.
    pub fn is_empty(&self) -> bool {
        self.model == 0
    }

    /// Whether every proof bit is set (the classic "all-proof" car).
    pub fn is_all_proof(&self) -> bool {
        self.proofs & 0xF == 0xF
    }
}

impl SaveFile {
    /// Number of garages the save reports as active.
    pub fn garage_count(&self) -> Result<u32> {
        self.read_u32(GARAGES, 0x04)
    }

    /// Whether bomb fitting is free.
    pub fn free_bombs(&self) -> Result<bool> {
        Ok(self.read_u32(GARAGES, 0x08)? != 0)
    }

    /// Makes bomb fitting free (or not).
    pub fn set_free_bombs(&mut self, value: bool) -> Result<()> {
        self.write_u32(GARAGES, 0x08, u32::from(value))
    }

    /// whether resprays are free.
    pub fn free_resprays(&self) -> Result<bool> {
        Ok(self.read_u32(GARAGES, 0x0C)? != 0)
    }

    /// Makes resprays free (or not).
    pub fn set_free_resprays(&mut self, value: bool) -> Result<()> {
        self.write_u32(GARAGES, 0x0C, u32::from(value))
    }

    /// Sunshine Autos collection flags for one of the four list garages
    /// (0..=3). Bit i (of six) means car i+1 was delivered.
    pub fn sunshine_autos_flags(&self, garage: usize) -> Result<u32> {
        if garage > 3 {
            return Err(Error::InvalidValue {
                field: "Sunshine Autos garage",
                reason: format!("index {garage} is outside 0..=3"),
            });
        }
        self.read_u32(GARAGES, 0x1C + garage * 4)
    }

    /// Sets the Sunshine Autos collection flags for one garage.
    pub fn set_sunshine_autos_flags(&mut self, garage: usize, flags: u32) -> Result<()> {
        if garage > 3 {
            return Err(Error::InvalidValue {
                field: "Sunshine Autos garage",
                reason: format!("index {garage} is outside 0..=3"),
            });
        }
        self.write_u32(GARAGES, 0x1C + garage * 4, flags)
    }

    /// Reads one stored car slot (0..=47).
    pub fn stored_car(&self, slot: usize) -> Result<StoredCar> {
        Self::validate_car_slot(slot)?;
        let at = STORED_CARS + slot * STORED_CAR_SIZE;
        let block = self.block(GARAGES)?;
        let raw = block
            .data
            .get(at..at + STORED_CAR_SIZE)
            .ok_or(Error::BlockTooSmall {
                block: "garages",
                offset: at + STORED_CAR_SIZE,
                len: block.data.len(),
            })?;
        let u32_at =
            |off: usize| u32::from_le_bytes([raw[off], raw[off + 1], raw[off + 2], raw[off + 3]]);
        let f32_at = |off: usize| f32::from_bits(u32_at(off));
        Ok(StoredCar {
            model: u32_at(0),
            position: [f32_at(4), f32_at(8), f32_at(12)],
            rotation: [f32_at(16), f32_at(20), f32_at(24)],
            proofs: u32_at(28),
            primary_color: raw[32],
            secondary_color: raw[33],
            radio: raw[34],
            variation1: raw[35],
            variation2: raw[36],
            bomb: raw[37],
        })
    }

    /// Writes one stored car slot.
    pub fn set_stored_car(&mut self, slot: usize, car: StoredCar) -> Result<()> {
        Self::validate_car_slot(slot)?;
        if car.radio > 10 {
            return Err(Error::InvalidValue {
                field: "stored car radio",
                reason: format!("{} is outside 0..=10", car.radio),
            });
        }
        if car.bomb > 5 {
            return Err(Error::InvalidValue {
                field: "stored car bomb type",
                reason: format!("{} is outside 0..=5", car.bomb),
            });
        }
        let at = STORED_CARS + slot * STORED_CAR_SIZE;
        let block = self.block_mut(GARAGES)?;
        let len = block.data.len();
        let raw = block
            .data
            .get_mut(at..at + STORED_CAR_SIZE)
            .ok_or(Error::BlockTooSmall {
                block: "garages",
                offset: at + STORED_CAR_SIZE,
                len,
            })?;
        raw[0..4].copy_from_slice(&car.model.to_le_bytes());
        for (i, value) in car.position.iter().enumerate() {
            raw[4 + i * 4..8 + i * 4].copy_from_slice(&value.to_bits().to_le_bytes());
        }
        for (i, value) in car.rotation.iter().enumerate() {
            raw[16 + i * 4..20 + i * 4].copy_from_slice(&value.to_bits().to_le_bytes());
        }
        raw[28..32].copy_from_slice(&car.proofs.to_le_bytes());
        raw[32] = car.primary_color;
        raw[33] = car.secondary_color;
        raw[34] = car.radio;
        raw[35] = car.variation1;
        raw[36] = car.variation2;
        raw[37] = car.bomb;
        Ok(())
    }

    fn validate_car_slot(slot: usize) -> Result<()> {
        if slot >= STORED_CAR_SLOTS {
            return Err(Error::InvalidValue {
                field: "stored car slot",
                reason: format!("slot {slot} is outside 0..={}", STORED_CAR_SLOTS - 1),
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
    fn reads_garage_state() {
        let save = synthetic_save();
        assert!(save.free_bombs().unwrap());
        assert!(!save.free_resprays().unwrap());
        assert_eq!(save.sunshine_autos_flags(0).unwrap(), 0);
    }

    #[test]
    fn round_trips_free_services() {
        let mut save = synthetic_save();
        save.set_free_bombs(false).unwrap();
        save.set_free_resprays(true).unwrap();
        assert!(!save.free_bombs().unwrap());
        assert!(save.free_resprays().unwrap());
    }

    #[test]
    fn round_trips_stored_car() {
        let mut save = synthetic_save();
        let car = StoredCar {
            model: 145, // Cheetah
            position: [1.0, 2.0, 3.0],
            rotation: [0.0, 0.0, 1.0],
            proofs: 0xF,
            primary_color: 1,
            secondary_color: 2,
            radio: 4,
            variation1: 0,
            variation2: 0,
            bomb: 2,
        };
        save.set_stored_car(7, car).unwrap();
        let read_back = save.stored_car(7).unwrap();
        assert_eq!(read_back, car);
        assert!(read_back.is_all_proof());
        assert!(!read_back.is_empty());
    }

    #[test]
    fn stored_car_validation() {
        let mut save = synthetic_save();
        assert!(save.stored_car(48).is_err());
        let bad_radio = StoredCar {
            radio: 11,
            ..StoredCar::default()
        };
        assert!(save.set_stored_car(0, bad_radio).is_err());
        let bad_bomb = StoredCar {
            bomb: 6,
            ..StoredCar::default()
        };
        assert!(save.set_stored_car(0, bad_bomb).is_err());
    }

    #[test]
    fn modifying_car_leaves_neighbours_untouched() {
        let mut save = synthetic_save();
        let before = save.stored_car(6).unwrap();
        let car = StoredCar {
            model: 160,
            ..StoredCar::default()
        };
        save.set_stored_car(7, car).unwrap();
        assert_eq!(save.stored_car(6).unwrap(), before);
    }
}
