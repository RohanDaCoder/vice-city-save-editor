//! Error type shared by the save-file parser and editor.

use std::fmt;

/// Everything that can go wrong while reading or editing a save file.
#[derive(Debug)]
pub enum Error {
    /// The file is too small to be a save file.
    TooSmall {
        /// Number of bytes in the input.
        len: usize,
    },
    /// A block size would reach past the end of the file.
    BlockOverrun {
        /// Zero-based index of the offending block.
        block: usize,
        /// Size dword read from the file.
        size: u32,
    },
    /// More blocks than any sane save file contains (corrupt or not a save).
    TooManyBlocks {
        /// Block count seen before giving up.
        count: usize,
    },
    /// The file does not contain the expected block.
    MissingBlock {
        /// Zero-based index of the missing block.
        index: usize,
    },
    /// A block is shorter than the field access requires.
    BlockTooSmall {
        /// Human-readable block name, e.g. `"player info"`.
        block: &'static str,
        /// Byte offset that had to exist.
        offset: usize,
        /// Actual length of the block data.
        len: usize,
    },
    /// The value is not valid for the field.
    InvalidValue {
        /// Field name.
        field: &'static str,
        /// Why it was rejected.
        reason: String,
    },
    /// A lookup by name failed.
    UnknownField(String),
    /// The block does not match the expected layout.
    UnexpectedLayout {
        /// Human-readable block name.
        block: &'static str,
        /// What was wrong.
        reason: String,
    },
    /// Underlying I/O failure.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::TooSmall { len } => {
                write!(f, "file is too small to be a save file ({len} bytes)")
            }
            Error::BlockOverrun { block, size } => {
                write!(
                    f,
                    "block {block} (size {size}) overruns the end of the file"
                )
            }
            Error::TooManyBlocks { count } => {
                write!(
                    f,
                    "save file declares more than {count} blocks; not a valid save"
                )
            }
            Error::MissingBlock { index } => write!(f, "save file is missing block {index}"),
            Error::BlockTooSmall { block, offset, len } => write!(
                f,
                "{block} block is too small: need offset {offset}, have {len} bytes"
            ),
            Error::InvalidValue { field, reason } => {
                write!(f, "invalid value for {field}: {reason}")
            }
            Error::UnknownField(name) => write!(f, "unknown field: {name}"),
            Error::UnexpectedLayout { block, reason } => {
                write!(f, "unexpected {block} block layout: {reason}")
            }
            Error::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

/// Convenience alias used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
