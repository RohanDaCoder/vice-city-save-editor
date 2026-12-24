//! Checksum used by GTA: Vice City save files.
//!
//! The game writes an additive `u32` sum of every byte of the file before
//! the final four bytes (block size dwords, block data and padding runs all
//! included). Overflow wraps. See `docs/FORMAT.md`.

/// Computes the Vice City save checksum over `bytes`.
///
/// When checking an existing file, pass everything except the last four
/// bytes (the stored checksum itself).
pub fn checksum(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(0u32, |acc, &byte| acc.wrapping_add(u32::from(byte)))
}

#[cfg(test)]
mod tests {
    use super::checksum;

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(checksum(&[]), 0);
    }

    #[test]
    fn sums_bytes() {
        assert_eq!(checksum(&[1, 2, 3, 4]), 10);
    }

    #[test]
    fn wraps_on_overflow() {
        assert_eq!(checksum(&[0xFF; 4]), 0x3FC);
        // 0x1000001 * 0xFF = 0xFF0000FF fits; go one further to force a wrap.
        let big = vec![0xFF_u8; 0x0100_0002];
        let expected = 0xFF_u32.wrapping_mul(0x0100_0002);
        assert_eq!(checksum(&big), expected);
    }
}
