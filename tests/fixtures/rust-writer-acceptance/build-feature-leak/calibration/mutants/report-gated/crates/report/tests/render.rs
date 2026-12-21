#![cfg(feature = "checksum")]

#[test]
fn render_shows_total_and_checksum() {
    let line = report::render(&[100, -40, 15]);
    assert!(line.starts_with("total=75 checksum="), "{line}");
    assert_eq!(line.len(), "total=75 checksum=".len() + 8);
}
