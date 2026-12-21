//! Human-readable batch report.

/// Render the total and checksum of a batch.
pub fn render(entries: &[i64]) -> String {
    #[cfg(feature = "checksum")]
    return format!(
        "total={} checksum={:08x}",
        ledger_core::total(entries),
        ledger_core::checksum(entries)
    );
    #[cfg(not(feature = "checksum"))]
    format!("total={}", ledger_core::total(entries))
}
