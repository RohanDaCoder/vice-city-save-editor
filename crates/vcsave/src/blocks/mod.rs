//! Typed accessors for the individual save blocks.
//!
//! Each module adds `impl SaveFile` methods for one block. All setters write
//! in place into the block's raw data, so unrelated bytes are never touched.
//! The full block order (all 23 blocks) is documented in `docs/FORMAT.md`.

pub(crate) mod gangs;
pub(crate) mod garages;
pub(crate) mod player_info;
pub(crate) mod player_peds;
pub(crate) mod simple_vars;
pub(crate) mod stats;

/// Indices of the blocks that have typed accessors.
pub mod index {
    /// Simple vars + nested script block.
    pub const SIMPLE_VARS: usize = 0;
    /// Player peds (the one player structure).
    pub const PLAYER_PEDS: usize = 1;
    /// Garages and stored cars.
    pub const GARAGES: usize = 2;
    /// Gang data.
    pub const GANGS: usize = 13;
    /// Player info (money, packages, cheat flags).
    pub const PLAYER_INFO: usize = 18;
    /// Statistics.
    pub const STATS: usize = 19;
}
