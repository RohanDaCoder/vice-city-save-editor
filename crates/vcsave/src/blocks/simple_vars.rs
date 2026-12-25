//! Block 0: simple vars (save name, timestamp, clock, weather, camera).
//!
//! The simple-vars region has three layouts: PC retail (0xE4 bytes), PC
//! Steam (0xE8, one extra dword after the camera position) and the mobile
//! ports (0xE0: a save-version dword plus a 28-character name replace the
//! 24-character name and SYSTEMTIME). Fields at and after "ms per game
//! minute" shift accordingly; see `docs/FORMAT.md`.

use crate::blocks::index::SIMPLE_VARS;
use crate::error::{Error, Result};
use crate::platform::Platform;
use crate::save::SaveFile;

/// Retail offset of the first field that moves between layouts.
const SHIFT_BOUNDARY: usize = 0x54;

/// The save's SYSTEMTIME stamp (PC layouts only).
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
    /// Whether this save uses the Steam layout (one extra dword in the
    /// simple vars at field offset 0x54).
    pub fn is_steam_save(&self) -> bool {
        matches!(self.platform(), Ok(Platform::PcSteam))
    }

    /// Maps a PC-retail simple-vars offset (at or after the size marker at
    /// 0x40) to the offset for this save's platform. The mobile ports start
    /// the shared fields four bytes earlier; Steam inserts its extra dword
    /// only after the camera position.
    fn shifted(&self, retail_offset: usize) -> Result<usize> {
        let platform = self.platform()?;
        let shift = match platform {
            Platform::Android | Platform::Ios => -4,
            Platform::PcSteam if retail_offset >= SHIFT_BOUNDARY => 4,
            _ => 0,
        };
        Ok(retail_offset.wrapping_add_signed(shift as isize))
    }

    /// The save name: the "last mission passed" string, UTF-16LE. Mobile
    /// ports store the raw GXT key (e.g. `FIN_1`) instead of the resolved
    /// display text.
    pub fn save_name(&self) -> Result<String> {
        let platform = self.platform()?;
        let block = self.block(SIMPLE_VARS)?;
        let (start, units) = if platform.is_mobile() {
            (4usize, 28usize)
        } else {
            (0usize, 24usize)
        };
        let raw = block
            .data
            .get(start..start + units * 2)
            .ok_or(Error::BlockTooSmall {
                block: "simple vars",
                offset: start + units * 2,
                len: block.data.len(),
            })?;
        let units: Vec<u16> = raw
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .take_while(|&unit| unit != 0)
            .collect();
        Ok(String::from_utf16_lossy(&units))
    }

    /// Overwrites the save name. Longer than the platform's field capacity
    /// is an error; the remaining space is filled with NULs.
    pub fn set_save_name(&mut self, name: &str) -> Result<()> {
        let platform = self.platform()?;
        let (start, field_units) = if platform.is_mobile() {
            (4usize, 28usize)
        } else {
            (0usize, 24usize)
        };
        let units: Vec<u16> = name.encode_utf16().collect();
        if units.len() >= field_units {
            return Err(Error::InvalidValue {
                field: "save name",
                reason: format!(
                    "{} characters is longer than the {}-character field",
                    name.chars().count(),
                    field_units - 1
                ),
            });
        }
        let block = self.block_mut(SIMPLE_VARS)?;
        for (i, unit) in units.iter().enumerate() {
            let at = start + i * 2;
            block.data[at..at + 2].copy_from_slice(&unit.to_le_bytes());
        }
        for i in units.len()..field_units {
            let at = start + i * 2;
            block.data[at..at + 2].copy_from_slice(&0u16.to_le_bytes());
        }
        Ok(())
    }

    /// The save timestamp, if the platform stores one (the mobile ports do
    /// not; they keep a version dword instead).
    pub fn save_timestamp(&self) -> Result<Option<SaveTimestamp>> {
        if self.platform()?.is_mobile() {
            return Ok(None);
        }
        let block = self.block(SIMPLE_VARS)?;
        let raw = block.data.get(0x30..0x40).ok_or(Error::BlockTooSmall {
            block: "simple vars",
            offset: 0x40,
            len: block.data.len(),
        })?;
        let word = |i: usize| u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]);
        Ok(Some(SaveTimestamp {
            year: word(0),
            month: word(1),
            day_of_week: word(2),
            day: word(3),
            hour: word(4),
            minute: word(5),
            second: word(6),
            millisecond: word(7),
        }))
    }

    /// The file-size marker stored by the game (retail: 0x31441).
    pub fn file_size_marker(&self) -> Result<u32> {
        self.read_u32(SIMPLE_VARS, self.shifted(0x40)?)
    }

    /// The current island / level index.
    pub fn current_level(&self) -> Result<u32> {
        self.read_u32(SIMPLE_VARS, self.shifted(0x44)?)
    }

    /// Camera position (x, y, z).
    pub fn camera_position(&self) -> Result<[f32; 3]> {
        Ok([
            self.read_f32(SIMPLE_VARS, self.shifted(0x48)?)?,
            self.read_f32(SIMPLE_VARS, self.shifted(0x4C)?)?,
            self.read_f32(SIMPLE_VARS, self.shifted(0x50)?)?,
        ])
    }

    /// Milliseconds per in-game minute (1000 = normal).
    pub fn milliseconds_per_game_minute(&self) -> Result<u32> {
        self.read_u32(SIMPLE_VARS, self.shifted(SHIFT_BOUNDARY)?)
    }

    /// Sets milliseconds per in-game minute.
    pub fn set_milliseconds_per_game_minute(&mut self, value: u32) -> Result<()> {
        self.write_u32(SIMPLE_VARS, self.shifted(SHIFT_BOUNDARY)?, value)
    }

    /// In-game clock hour (0..=23).
    pub fn game_hour(&self) -> Result<u8> {
        self.read_u8(SIMPLE_VARS, self.shifted(0x5C)?)
    }

    /// Sets the in-game clock hour.
    pub fn set_game_hour(&mut self, hour: u8) -> Result<()> {
        if hour > 23 {
            return Err(Error::InvalidValue {
                field: "game hour",
                reason: format!("{hour} is outside 0..=23"),
            });
        }
        self.write_u8(SIMPLE_VARS, self.shifted(0x5C)?, hour)
    }

    /// In-game clock minute (0..=59).
    pub fn game_minute(&self) -> Result<u8> {
        self.read_u8(SIMPLE_VARS, self.shifted(0x60)?)
    }

    /// Sets the in-game clock minute.
    pub fn set_game_minute(&mut self, minute: u8) -> Result<()> {
        if minute > 59 {
            return Err(Error::InvalidValue {
                field: "game minute",
                reason: format!("{minute} is outside 0..=59"),
            });
        }
        self.write_u8(SIMPLE_VARS, self.shifted(0x60)?, minute)
    }

    /// The game time scale (1.0 = normal speed).
    pub fn time_scale(&self) -> Result<f32> {
        self.read_f32(SIMPLE_VARS, self.shifted(0x6C)?)
    }

    /// Sets the game time scale.
    pub fn set_time_scale(&mut self, value: f32) -> Result<()> {
        self.write_f32(SIMPLE_VARS, self.shifted(0x6C)?, value)
    }

    /// Previous weather type id.
    pub fn old_weather(&self) -> Result<u16> {
        Ok(self.read_u32(SIMPLE_VARS, self.shifted(0x88)?)? as u16)
    }

    /// Sets the previous weather type id.
    pub fn set_old_weather(&mut self, weather: u16) -> Result<()> {
        self.write_u32(SIMPLE_VARS, self.shifted(0x88)?, u32::from(weather))
    }

    /// Next weather type id.
    pub fn new_weather(&self) -> Result<u16> {
        Ok(self.read_u32(SIMPLE_VARS, self.shifted(0x8C)?)? as u16)
    }

    /// Sets the next weather type id.
    pub fn set_new_weather(&mut self, weather: u16) -> Result<()> {
        self.write_u32(SIMPLE_VARS, self.shifted(0x8C)?, u32::from(weather))
    }

    /// Whether taxi boost jump is enabled.
    pub fn taxi_boost(&self) -> Result<bool> {
        Ok(self.read_u8(SIMPLE_VARS, self.shifted(0xA8)?)? != 0)
    }

    /// Enables or disables taxi boost jump.
    pub fn set_taxi_boost(&mut self, enabled: bool) -> Result<()> {
        self.write_u8(SIMPLE_VARS, self.shifted(0xA8)?, u8::from(enabled))
    }
}

#[cfg(test)]
mod tests {
    use crate::blocks::index::SIMPLE_VARS;
    use crate::error::Error;
    use crate::platform::Platform;
    use crate::testing::{synthetic_save, synthetic_save_for};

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
    fn mobile_save_name_is_the_gxt_key() {
        let save = synthetic_save_for(Platform::Android);
        assert_eq!(save.save_name().unwrap(), "FIN_1");
        assert_eq!(save.platform().unwrap(), Platform::Android);
    }

    #[test]
    fn mobile_save_name_round_trips() {
        for platform in [Platform::Android, Platform::Ios] {
            let mut save = synthetic_save_for(platform);
            save.set_save_name("The Party").unwrap();
            assert_eq!(save.save_name().unwrap(), "The Party");
        }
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
    fn clock_and_weather_work_on_all_platforms() {
        for platform in [
            Platform::PcRetail,
            Platform::PcSteam,
            Platform::Android,
            Platform::Ios,
        ] {
            let mut save = synthetic_save_for(platform);
            assert_eq!(save.game_hour().unwrap(), 12, "{platform}");
            assert_eq!(save.milliseconds_per_game_minute().unwrap(), 1000);
            assert_eq!(save.new_weather().unwrap(), 2);
            save.set_game_hour(6).unwrap();
            save.set_new_weather(4).unwrap();
            assert_eq!(save.game_hour().unwrap(), 6);
            assert_eq!(save.new_weather().unwrap(), 4);
        }
    }

    #[test]
    fn rejects_out_of_range_clock() {
        let mut save = synthetic_save();
        assert!(save.set_game_hour(24).is_err());
        assert!(save.set_game_minute(60).is_err());
    }

    #[test]
    fn timestamp_is_readable_on_pc_and_absent_on_mobile() {
        let save = synthetic_save();
        let stamp = save.save_timestamp().unwrap().unwrap();
        assert_eq!(stamp.year, 2026);
        assert_eq!(stamp.hour, 12);
        assert_eq!(stamp.to_string(), "2026-06-15 12:30:00");

        for platform in [Platform::Android, Platform::Ios] {
            let save = synthetic_save_for(platform);
            assert!(save.save_timestamp().unwrap().is_none(), "{platform}");
        }
    }

    #[test]
    fn steam_layout_has_extra_dword() {
        let save = synthetic_save_for(Platform::PcSteam);
        assert!(save.is_steam_save());
        // The Steam magic dword sits right after the camera position.
        let block = save.block(SIMPLE_VARS).unwrap();
        assert_eq!(&block.data[0x54..0x58], &0x3DF5_C2FDu32.to_le_bytes());
        assert_eq!(save.milliseconds_per_game_minute().unwrap(), 1000);
    }
}
