//! Block 0: simple vars (save name, timestamp, clock, weather, camera).

use crate::blocks::index::SIMPLE_VARS;
use crate::error::{Error, Result};
use crate::save::SaveFile;

/// Offset of the `SCR\0` script magic within block 0's data for the Steam
/// layout (non-Steam saves have it four bytes earlier, so a hit here is
/// unambiguous: no sane script size dword can spell `SCR\0`).
const SCR_MAGIC_STEAM: usize = 0xEC;

/// The save's SYSTEMTIME stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveTimestamp {
    /// Year.
    pub year: u16,
    /// Month (1..=12).
    pub month: u16,
    /// Day of week (0 = Sunday).
    pub day_of_week: u16,
    /// Day of month.
    pub day: u16,
    /// Hour (0..=23).
    pub hour: u16,
    /// Minute.
    pub minute: u16,
    /// Second.
    pub second: u16,
    /// Millisecond.
    pub millisecond: u16,
}

impl std::fmt::Display for SaveTimestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

impl SaveFile {
    /// Whether the nested script block magic sits at the Steam layout
    /// position (field offsets after 0x54 shift by four bytes in the Steam
    /// version of the game).
    pub fn is_steam_save(&self) -> bool {
        let Ok(block) = self.block(SIMPLE_VARS) else {
            return false;
        };
        block.data.len() > SCR_MAGIC_STEAM + 4
            && block.data[SCR_MAGIC_STEAM..SCR_MAGIC_STEAM + 4] == *b"SCR\0"
    }

    fn simple_vars_shift(&self) -> usize {
        if self.is_steam_save() {
            4
        } else {
            0
        }
    }

    /// The save name (the "last mission passed" string, UTF-16LE).
    pub fn save_name(&self) -> Result<String> {
        let block = self.block(SIMPLE_VARS)?;
        let raw = block.data.get(0..48).ok_or(Error::BlockTooSmall {
            block: "simple vars",
            offset: 48,
            len: block.data.len(),
        })?;
        let units: Vec<u16> = raw
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .take_while(|&unit| unit != 0)
            .collect();
        Ok(String::from_utf16_lossy(&units))
    }

    /// Overwrites the save name. Longer than 23 UTF-16 units is an error;
    /// the remaining space is filled with NULs.
    pub fn set_save_name(&mut self, name: &str) -> Result<()> {
        let units: Vec<u16> = name.encode_utf16().collect();
        if units.len() > 23 {
            return Err(Error::InvalidValue {
                field: "save name",
                reason: format!(
                    "{} characters is longer than the 23-character field",
                    name.chars().count()
                ),
            });
        }
        let block = self.block_mut(SIMPLE_VARS)?;
        for (i, unit) in units.iter().enumerate() {
            block.data[i * 2..i * 2 + 2].copy_from_slice(&unit.to_le_bytes());
        }
        for i in units.len()..24 {
            block.data[i * 2..i * 2 + 2].copy_from_slice(&0u16.to_le_bytes());
        }
        Ok(())
    }

    /// The save timestamp.
    pub fn save_timestamp(&self) -> Result<SaveTimestamp> {
        let block = self.block(SIMPLE_VARS)?;
        let raw = block.data.get(0x30..0x40).ok_or(Error::BlockTooSmall {
            block: "simple vars",
            offset: 0x40,
            len: block.data.len(),
        })?;
        let word = |i: usize| u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]);
        Ok(SaveTimestamp {
            year: word(0),
            month: word(1),
            day_of_week: word(2),
            day: word(3),
            hour: word(4),
            minute: word(5),
            second: word(6),
            millisecond: word(7),
        })
    }

    /// The file-size marker stored by the game (retail: 0x31441).
    pub fn file_size_marker(&self) -> Result<u32> {
        self.read_u32(SIMPLE_VARS, 0x40)
    }

    /// The current island / level index.
    pub fn current_level(&self) -> Result<u32> {
        self.read_u32(SIMPLE_VARS, 0x44)
    }

    /// Camera position (x, y, z).
    pub fn camera_position(&self) -> Result<[f32; 3]> {
        Ok([
            self.read_f32(SIMPLE_VARS, 0x48)?,
            self.read_f32(SIMPLE_VARS, 0x4C)?,
            self.read_f32(SIMPLE_VARS, 0x50)?,
        ])
    }

    /// Milliseconds per in-game minute (1000 = normal).
    pub fn milliseconds_per_game_minute(&self) -> Result<u32> {
        self.read_u32(SIMPLE_VARS, 0x54 + self.simple_vars_shift())
    }

    /// Sets milliseconds per in-game minute.
    pub fn set_milliseconds_per_game_minute(&mut self, value: u32) -> Result<()> {
        self.write_u32(SIMPLE_VARS, 0x54 + self.simple_vars_shift(), value)
    }

    /// In-game clock hour (0..=23).
    pub fn game_hour(&self) -> Result<u8> {
        self.read_u8(SIMPLE_VARS, 0x5C + self.simple_vars_shift())
    }

    /// Sets the in-game clock hour.
    pub fn set_game_hour(&mut self, hour: u8) -> Result<()> {
        if hour > 23 {
            return Err(Error::InvalidValue {
                field: "game hour",
                reason: format!("{hour} is outside 0..=23"),
            });
        }
        self.write_u8(SIMPLE_VARS, 0x5C + self.simple_vars_shift(), hour)
    }

    /// In-game clock minute (0..=59).
    pub fn game_minute(&self) -> Result<u8> {
        self.read_u8(SIMPLE_VARS, 0x60 + self.simple_vars_shift())
    }

    /// Sets the in-game clock minute.
    pub fn set_game_minute(&mut self, minute: u8) -> Result<()> {
        if minute > 59 {
            return Err(Error::InvalidValue {
                field: "game minute",
                reason: format!("{minute} is outside 0..=59"),
            });
        }
        self.write_u8(SIMPLE_VARS, 0x60 + self.simple_vars_shift(), minute)
    }

    /// The game time scale (1.0 = normal speed).
    pub fn time_scale(&self) -> Result<f32> {
        self.read_f32(SIMPLE_VARS, 0x6C + self.simple_vars_shift())
    }

    /// Sets the game time scale.
    pub fn set_time_scale(&mut self, value: f32) -> Result<()> {
        self.write_f32(SIMPLE_VARS, 0x6C + self.simple_vars_shift(), value)
    }

    /// Previous weather type id.
    pub fn old_weather(&self) -> Result<u16> {
        Ok(self.read_u32(SIMPLE_VARS, 0x88 + self.simple_vars_shift())? as u16)
    }

    /// Sets the previous weather type id.
    pub fn set_old_weather(&mut self, weather: u16) -> Result<()> {
        self.write_u32(
            SIMPLE_VARS,
            0x88 + self.simple_vars_shift(),
            u32::from(weather),
        )
    }

    /// Next weather type id.
    pub fn new_weather(&self) -> Result<u16> {
        Ok(self.read_u32(SIMPLE_VARS, 0x8C + self.simple_vars_shift())? as u16)
    }

    /// Sets the next weather type id.
    pub fn set_new_weather(&mut self, weather: u16) -> Result<()> {
        self.write_u32(
            SIMPLE_VARS,
            0x8C + self.simple_vars_shift(),
            u32::from(weather),
        )
    }

    /// Whether taxi boost jump is enabled.
    pub fn taxi_boost(&self) -> Result<bool> {
        Ok(self.read_u8(SIMPLE_VARS, 0xA8 + self.simple_vars_shift())? != 0)
    }

    /// Enables or disables taxi boost jump.
    pub fn set_taxi_boost(&mut self, enabled: bool) -> Result<()> {
        self.write_u8(
            SIMPLE_VARS,
            0xA8 + self.simple_vars_shift(),
            u8::from(enabled),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::blocks::index::SIMPLE_VARS;
    use crate::error::Error;
    use crate::testing::synthetic_save;

    #[test]
    fn detects_non_steam_layout() {
        let save = synthetic_save();
        assert!(!save.is_steam_save());
        assert_eq!(save.save_name().unwrap(), "Test Save");
    }

    #[test]
    fn reads_and_writes_save_name() {
        let mut save = synthetic_save();
        save.set_save_name("Anarchy in the VC").unwrap();
        assert_eq!(save.save_name().unwrap(), "Anarchy in the VC");
        // Field is NUL-padded.
        let block = save.block(SIMPLE_VARS).unwrap();
        assert_eq!(&block.data[40..44], &[0, 0, 0, 0]);
    }

    #[test]
    fn rejects_overlong_save_name() {
        let mut save = synthetic_save();
        let err = save.set_save_name(&"x".repeat(24)).unwrap_err();
        assert!(matches!(err, Error::InvalidValue { .. }));
    }

    #[test]
    fn round_trips_clock_and_weather() {
        let mut save = synthetic_save();
        assert_eq!(save.game_hour().unwrap(), 12);
        save.set_game_hour(23).unwrap();
        save.set_game_minute(59).unwrap();
        save.set_time_scale(0.5).unwrap();
        save.set_new_weather(3).unwrap();
        assert_eq!(save.game_hour().unwrap(), 23);
        assert_eq!(save.game_minute().unwrap(), 59);
        assert_eq!(save.time_scale().unwrap(), 0.5);
        assert_eq!(save.new_weather().unwrap(), 3);
    }

    #[test]
    fn rejects_out_of_range_clock() {
        let mut save = synthetic_save();
        assert!(save.set_game_hour(24).is_err());
        assert!(save.set_game_minute(60).is_err());
    }

    #[test]
    fn timestamp_is_readable() {
        let save = synthetic_save();
        let stamp = save.save_timestamp().unwrap();
        assert_eq!(stamp.year, 2026);
        assert_eq!(stamp.hour, 12);
        assert_eq!(stamp.to_string(), "2026-06-15 12:30:00");
    }
}
