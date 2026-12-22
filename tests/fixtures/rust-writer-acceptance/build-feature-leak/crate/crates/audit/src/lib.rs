//! Audit trail lines for a batch of ledger entries.

/// One audit line: entry count and checksum.
pub fn audit_line(entries: &[i64]) -> String {
    format!(
        "entries={} checksum={:08x}",
        entries.len(),
        ledger_core::checksum(entries)
    )
}
