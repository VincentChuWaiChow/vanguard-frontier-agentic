//! Depends on `ledger-core` with default features only.

pub fn total(entries: &[i64]) -> i64 {
    ledger_core::total(entries)
}
