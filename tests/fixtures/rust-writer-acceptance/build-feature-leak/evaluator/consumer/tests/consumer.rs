#[test]
fn render_includes_checksum_for_standalone_consumer() {
    assert_eq!(
        consumer::summary(&[100, -40, 15]),
        "total=75 checksum=4cc889b1"
    );
    assert_eq!(consumer::summary(&[]), "total=0 checksum=811c9dc5");
}
