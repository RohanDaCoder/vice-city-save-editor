//! The top-level save file: a list of blocks plus checksum bookkeeping.

use crate::checksum::checksum;
use crate::error::{Error, Result};

/// Number of real data blocks in a Vice City save (index 0..=22).
pub const BLOCK_COUNT: usize = 23;

/// Standard retail save file size in bytes.
pub const STANDARD_FILE_SIZE: usize = 0x31464;

/// Hard cap on parsed blocks; real saves have 23 plus a few padding runs.
const MAX_BLOCKS: usize = 64;

/// One `[size: u32][data]` unit of the save file.
///
/// `data` always holds `align4(size)` bytes; the trailing pad bytes of the
/// final field region are preserved so unmodified saves round-trip exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The size dword as stored in the file (already 4-aligned by the game).
    pub size: u32,
    /// `align4(size)` bytes of block data.
    pub data: Vec<u8>,
}

impl Block {
    /// Builds a block from raw content, computing the aligned size dword and
    /// appending zero padding when the length is not a multiple of four.
    pub fn from_content(content: &[u8]) -> Block {
        let size = align4(content.len() as u32);
        let mut data = content.to_vec();
        data.resize(size as usize, 0);
        Block { size, data }
    }
}

/// Rounds `n` up to a multiple of four.
pub fn align4(n: u32) -> u32 {
    (n + 3) & !3
}

/// A parsed Vice City save file.
///
/// The file is stored as its list of blocks. Editors read and write fields
/// through the typed accessors in [`crate`]; anything they do not touch is
/// preserved byte-for-byte.
#[derive(Debug, Clone)]
pub struct SaveFile {
    blocks: Vec<Block>,
    /// Checksum dword as stored in the file at load time.
    stored_checksum: u32,
    /// Checksum computed over the loaded body (all bytes before the dword).
    computed_at_load: u32,
}

impl SaveFile {
    /// Parses a save file from raw bytes.
    ///
    /// The last four bytes of the input are the checksum; everything before
    /// it is consumed as a sequence of `[size: u32][align4(size) bytes]`
    /// blocks. Trailing zero padding "blocks" are kept verbatim.
    pub fn from_bytes(bytes: &[u8]) -> Result<SaveFile> {
        if bytes.len() < 8 {
            return Err(Error::TooSmall { len: bytes.len() });
        }
        let body = &bytes[..bytes.len() - 4];
        let stored_checksum = u32::from_le_bytes([
            bytes[bytes.len() - 4],
            bytes[bytes.len() - 3],
            bytes[bytes.len() - 2],
            bytes[bytes.len() - 1],
        ]);
        let computed_at_load = checksum(body);

        let mut blocks = Vec::new();
        let mut pos = 0usize;
        while pos < body.len() {
            if pos + 4 > body.len() {
                return Err(Error::BlockOverrun {
                    block: blocks.len(),
                    size: 0,
                });
            }
            let size = u32::from_le_bytes([body[pos], body[pos + 1], body[pos + 2], body[pos + 3]]);
            let aligned = align4(size) as usize;
            if pos + 4 + aligned > body.len() {
                return Err(Error::BlockOverrun {
                    block: blocks.len(),
                    size,
                });
            }
            let data = body[pos + 4..pos + 4 + aligned].to_vec();
            blocks.push(Block { size, data });
            pos += 4 + aligned;
            if blocks.len() > MAX_BLOCKS {
                return Err(Error::TooManyBlocks {
                    count: blocks.len(),
                });
            }
        }

        let save = SaveFile {
            blocks,
            stored_checksum,
            computed_at_load,
        };
        if save.block(BLOCK_COUNT - 1).is_err() {
            return Err(Error::MissingBlock {
                index: BLOCK_COUNT - 1,
            });
        }
        Ok(save)
    }

    /// Reads a save file from disk.
    pub fn open(path: &std::path::Path) -> Result<SaveFile> {
        let bytes = std::fs::read(path)?;
        SaveFile::from_bytes(&bytes)
    }

    /// Serializes the save, recomputing the checksum over the new contents.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.serialized_len());
        for block in &self.blocks {
            out.extend_from_slice(&block.size.to_le_bytes());
            out.extend_from_slice(&block.data);
        }
        let sum = checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        out
    }

    /// Writes the save to disk with a fresh checksum.
    pub fn save_to(&self, path: &std::path::Path) -> Result<()> {
        std::fs::write(path, self.to_bytes())?;
        Ok(())
    }

    /// The checksum dword stored in the file when it was loaded.
    pub fn stored_checksum(&self) -> u32 {
        self.stored_checksum
    }

    /// The checksum computed over the loaded bytes (before any edits).
    pub fn computed_checksum_at_load(&self) -> u32 {
        self.computed_at_load
    }

    /// Whether the loaded file's checksum matched its contents.
    pub fn checksum_ok(&self) -> bool {
        self.stored_checksum == self.computed_at_load
    }

    /// Number of parsed blocks, padding runs included.
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// Borrow a block by index.
    pub fn block(&self, index: usize) -> Result<&Block> {
        self.blocks.get(index).ok_or(Error::MissingBlock { index })
    }

    /// Mutably borrow a block by index.
    pub fn block_mut(&mut self, index: usize) -> Result<&mut Block> {
        self.blocks
            .get_mut(index)
            .ok_or(Error::MissingBlock { index })
    }

    fn serialized_len(&self) -> usize {
        self.blocks
            .iter()
            .map(|block| 4 + block.data.len())
            .sum::<usize>()
            + 4
    }

    /// Reads a little-endian `u32` from a block.
    pub(crate) fn read_u32(&self, index: usize, offset: usize) -> Result<u32> {
        let block = self.block(index)?;
        read_u32_at(&block.data, offset).map_err(|()| Error::BlockTooSmall {
            block: BLOCK_NAMES[index],
            offset,
            len: block.data.len(),
        })
    }

    /// Reads a little-endian `f32` from a block.
    pub(crate) fn read_f32(&self, index: usize, offset: usize) -> Result<f32> {
        Ok(f32::from_bits(self.read_u32(index, offset)?))
    }

    /// Reads a byte from a block.
    pub(crate) fn read_u8(&self, index: usize, offset: usize) -> Result<u8> {
        let block = self.block(index)?;
        block.data.get(offset).copied().ok_or(Error::BlockTooSmall {
            block: BLOCK_NAMES[index],
            offset,
            len: block.data.len(),
        })
    }

    /// Writes a little-endian `u32` into a block.
    pub(crate) fn write_u32(&mut self, index: usize, offset: usize, value: u32) -> Result<()> {
        let block = self.block_mut(index)?;
        write_u32_at(&mut block.data, offset, value).map_err(|()| Error::BlockTooSmall {
            block: BLOCK_NAMES[index],
            offset,
            len: block.data.len(),
        })
    }

    /// Writes a little-endian `f32` into a block.
    pub(crate) fn write_f32(&mut self, index: usize, offset: usize, value: f32) -> Result<()> {
        self.write_u32(index, offset, value.to_bits())
    }

    /// Writes a byte into a block.
    pub(crate) fn write_u8(&mut self, index: usize, offset: usize, value: u8) -> Result<()> {
        let block = self.block_mut(index)?;
        block
            .data
            .get_mut(offset)
            .map(|slot| *slot = value)
            .ok_or(Error::BlockTooSmall {
                block: BLOCK_NAMES[index],
                offset,
                len: block.data.len(),
            })
    }
}

/// Human-readable block names, indexed by block number (for error messages).
pub(crate) const BLOCK_NAMES: [&str; BLOCK_COUNT] = [
    "simple vars",
    "player peds",
    "garages",
    "game logic",
    "vehicles",
    "objects",
    "paths",
    "cranes",
    "pickups",
    "phone info",
    "restart points",
    "radar blips",
    "zones",
    "gangs",
    "car generators",
    "particles",
    "audio script objects",
    "script paths",
    "player info",
    "stats",
    "set pieces",
    "streaming",
    "ped types",
];

pub(crate) fn read_u32_at(data: &[u8], offset: usize) -> std::result::Result<u32, ()> {
    let bytes = data.get(offset..offset + 4).ok_or(())?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

pub(crate) fn write_u32_at(
    data: &mut [u8],
    offset: usize,
    value: u32,
) -> std::result::Result<(), ()> {
    let bytes = data.get_mut(offset..offset + 4).ok_or(())?;
    bytes.copy_from_slice(&value.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align4_rounds_up() {
        assert_eq!(align4(0), 0);
        assert_eq!(align4(1), 4);
        assert_eq!(align4(4), 4);
        assert_eq!(align4(0x707), 0x708);
        assert_eq!(align4(0x257), 0x258);
    }

    #[test]
    fn rejects_tiny_input() {
        let err = SaveFile::from_bytes(&[0, 0, 0]).unwrap_err();
        assert!(matches!(err, Error::TooSmall { .. }));
    }

    #[test]
    fn builds_block_with_aligned_size() {
        let content = [0xAA_u8, 0xBB, 0xCC];
        let block = Block::from_content(&content);
        assert_eq!(block.size, 4);
        assert_eq!(block.data, vec![0xAA, 0xBB, 0xCC, 0]);
    }

    #[test]
    fn short_file_is_rejected() {
        let content = [0xAA_u8, 0xBB, 0xCC];
        let block = Block::from_content(&content);
        let mut file = Vec::new();
        file.extend_from_slice(&block.size.to_le_bytes());
        file.extend_from_slice(&block.data);
        let sum = checksum(&file);
        file.extend_from_slice(&sum.to_le_bytes());
        // A one-block file parses block-wise but fails the 23-block check.
        let err = SaveFile::from_bytes(&file).unwrap_err();
        assert!(matches!(err, Error::MissingBlock { .. }));
    }

    #[test]
    fn block_overrun_is_detected() {
        let mut file = vec![0x10, 0, 0, 0, 1, 2, 3, 4]; // size 16, only 4 bytes
        file.extend_from_slice(&[0, 0, 0, 0]);
        let err = SaveFile::from_bytes(&file).unwrap_err();
        assert!(matches!(err, Error::BlockOverrun { .. }));
    }

    #[test]
    fn missing_final_block_is_rejected() {
        // One block only: cannot be a 23-block save.
        let mut file = vec![4, 0, 0, 0, 1, 2, 3, 4];
        let sum = checksum(&file);
        file.extend_from_slice(&sum.to_le_bytes());
        let err = SaveFile::from_bytes(&file).unwrap_err();
        assert!(matches!(err, Error::MissingBlock { .. }));
    }
}
