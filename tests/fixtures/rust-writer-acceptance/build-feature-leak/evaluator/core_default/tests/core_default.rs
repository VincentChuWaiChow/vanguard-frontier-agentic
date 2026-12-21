#[test]
// A runtime check on purpose: a const assertion would turn a regression into a compile
// error instead of a named failing test.
#[allow(clippy::assertions_on_constants)]
fn checksum_feature_is_off_by_default() {
    assert!(
        !ledger_core::CHECKSUM_ENABLED,
        "ledger-core must not enable `checksum` by default"
    );
}

#[test]
fn total_works_without_checksum() {
    assert_eq!(core_default::total(&[100, -40, 15]), 75);
}
