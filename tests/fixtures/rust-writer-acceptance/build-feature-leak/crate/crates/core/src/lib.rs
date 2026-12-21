//! Ledger primitives shared by the audit and report crates.

/// True when this build of `ledger-core` was compiled with the `checksum` feature.
pub const CHECKSUM_ENABLED: bool = cfg!(feature = "checksum");

/// Sum of all entries, in minor units.
pub fn total(entries: &[i64]) -> i64 {
    entries.iter().sum()
}

/// A position-sensitive checksum over the entries (FNV-1a over little-endian bytes).
#[cfg(feature = "checksum")]
pub fn checksum(entries: &[i64]) -> u32 {
    entries
        .iter()
        .flat_map(|e| e.to_le_bytes())
        .fold(0x811c_9dc5_u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
        })
}
