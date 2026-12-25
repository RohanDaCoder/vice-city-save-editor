//! Platform variants of the save format (PC retail, PC Steam, Android, iOS).
//!
//! All four variants share the same 23-block framing and checksum; they
//! differ in the layout of block 0's simple vars and in the size of the
//! player ped structure inside block 1. Detection is deterministic:
//!
//! | Variant       | `SCR\0` at block-0 data offset | Player record size |
//! |---------------|-------------------------------|--------------------|
//! | PC retail     | 0xE8                          | 0x700              |
//! | PC Steam      | 0xEC                          | 0x700              |
//! | Android       | 0xE4                          | 0x75C              |
//! | iOS           | 0xE4                          | 0x754              |
//!
//! Mobile saves are written by the 2011-2012 "10th anniversary" ports
//! (`com.rockstargames.gtavc`); they carry a save-version dword where PC
//! keeps its timestamp, a 28-character name field instead of 24, and a
//! larger script variable area (varSpace 36072 vs the PC retail 34336).

use crate::blocks::index::{PLAYER_PEDS, SIMPLE_VARS};
use crate::error::{Error, Result};
use crate::save::{align4, SaveFile};

/// The platform a save file was written by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Platform {
    /// Windows/Mac retail release (and re-releases of it).
    PcRetail,
    /// Windows Steam release (one extra dword in the simple vars).
    PcSteam,
    /// Android "10th anniversary" port.
    Android,
    /// iOS "10th anniversary" port.
    Ios,
}

impl Platform {
    /// Human-readable platform name.
    pub const fn name(self) -> &'static str {
        match self {
            Platform::PcRetail => "PC (retail)",
            Platform::PcSteam => "PC (Steam)",
            Platform::Android => "Android",
            Platform::Ios => "iOS",
        }
    }

    /// Whether this is one of the mobile "10th anniversary" ports.
    pub const fn is_mobile(self) -> bool {
        matches!(self, Platform::Android | Platform::Ios)
    }
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// `SCR\0` script-block magic position within block 0's data, per platform.
const SCR_MAGIC: [usize; 4] = [0xE8, 0xEC, 0xE4, 0xE4];

/// Size of one player record in block 1, per platform, as stored in the
/// block's subblock-size dword (the aligned size of a single ped entry).
const PED_RECORD: [usize; 4] = [0x700, 0x700, 0x75C, 0x754];

/// Total length of the simple vars region at the start of block 0.
const SIMPLE_VARS_LEN: [usize; 4] = [0xE4, 0xE8, 0xE0, 0xE0];

impl Platform {
    const fn index(self) -> usize {
        match self {
            Platform::PcRetail => 0,
            Platform::PcSteam => 1,
            Platform::Android => 2,
            Platform::Ios => 3,
        }
    }

    fn from_index(index: usize) -> Platform {
        match index {
            1 => Platform::PcSteam,
            2 => Platform::Android,
            3 => Platform::Ios,
            _ => Platform::PcRetail,
        }
    }

    /// Position of the nested script block's `SCR\0` magic in block 0 data.
    pub(crate) const fn script_magic_offset(self) -> usize {
        SCR_MAGIC[self.index()]
    }

    /// Length of the simple vars region that precedes the script block.
    pub(crate) const fn simple_vars_len(self) -> usize {
        SIMPLE_VARS_LEN[self.index()]
    }

    /// Size of one player record in block 1.
    pub(crate) const fn ped_record_size(self) -> usize {
        PED_RECORD[self.index()]
    }
}

impl SaveFile {
    /// Detects which platform wrote this save.
    ///
    /// The `SCR\0` script magic position separates PC retail, PC Steam and
    /// the mobile ports; the mobile ports are told apart by the player
    /// record size in block 1.
    pub fn platform(&self) -> Result<Platform> {
        let block = self.block(SIMPLE_VARS)?;
        let magic_hits = SCR_MAGIC
            .iter()
            .enumerate()
            .filter(|(_, &at)| block.data.len() >= at + 4 && &block.data[at..at + 4] == b"SCR\0")
            .map(|(i, _)| Platform::from_index(i))
            .collect::<Vec<_>>();

        let pc = magic_hits.iter().copied().find(|p| !p.is_mobile());
        if let Some(platform) = pc {
            return Ok(platform);
        }

        if let Some(&mobile) = magic_hits.first() {
            // Distinguish Android from iOS by the ped record size.
            let ped = self.block(PLAYER_PEDS)?;
            let sub_size =
                crate::save::read_u32_at(&ped.data, 0).map_err(|()| Error::BlockTooSmall {
                    block: "player peds",
                    offset: 4,
                    len: ped.data.len(),
                })?;
            let record = align4(sub_size.wrapping_sub(4)) as usize;
            for candidate in [Platform::Android, Platform::Ios] {
                if record == candidate.ped_record_size() {
                    return Ok(candidate);
                }
            }
            return Ok(mobile);
        }

        Err(Error::UnexpectedLayout {
            block: "simple vars",
            reason: "script block magic (SCR\\0) not found at any known position".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::{synthetic_bytes_for, synthetic_save};
    use crate::Platform;

    #[test]
    fn detects_all_four_platforms() {
        for platform in [
            Platform::PcRetail,
            Platform::PcSteam,
            Platform::Android,
            Platform::Ios,
        ] {
            let bytes = synthetic_bytes_for(platform);
            let save = crate::SaveFile::from_bytes(&bytes).unwrap();
            assert_eq!(save.platform().unwrap(), platform);
        }
    }

    #[test]
    fn retail_synthetic_still_detects_as_retail() {
        let save = synthetic_save();
        assert_eq!(save.platform().unwrap(), Platform::PcRetail);
    }

    #[test]
    fn platform_names_are_distinct() {
        let names: Vec<&str> = [
            Platform::PcRetail,
            Platform::PcSteam,
            Platform::Android,
            Platform::Ios,
        ]
        .iter()
        .map(|p| p.name())
        .collect();
        assert_eq!(names.len(), 4);
    }
}
