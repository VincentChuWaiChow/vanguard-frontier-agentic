//! Wall-clock timestamps for audit records, gate results and reports.
//!
//! Backed by the `time` crate (already in the dependency tree through ratatui and
//! tracing-subscriber) instead of `chrono`, which is flagged unmaintained by
//! RUSTSEC-2026-0543. Formatting is done by hand from the date/time components, so no
//! optional `time` features are needed and the output is identical on every platform.
//!
//! Only UTC is produced. The formatting functions take an explicit instant so tests are
//! deterministic; the `now_*` wrappers are the only places that read the clock.

use time::OffsetDateTime;

/// RFC 3339 UTC timestamp with millisecond precision, e.g. `2025-01-01T00:00:00.123Z`.
pub fn format_millis(at: OffsetDateTime) -> String {
    let at = at.to_offset(time::UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second(),
        at.millisecond()
    )
}

/// Calendar date in UTC, e.g. `2025-01-01`.
pub fn format_date(at: OffsetDateTime) -> String {
    let at = at.to_offset(time::UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}",
        at.year(),
        u8::from(at.month()),
        at.day()
    )
}

/// Parse an RFC 3339 timestamp with any offset and re-emit it in UTC with a `Z`
/// suffix. Fractional seconds are omitted when zero and otherwise use the shortest
/// of 3, 6 or 9 digits that is exact, so equivalent instants written with
/// different offsets compare equal.
///
/// Total and fail-closed: returns `None`, never panics, for anything outside this
/// contract, and every `Some` value canonicalizes to itself.
/// - The date/time separator must be `T`, `t` or a space (RFC 3339 section 5.6).
///   The `time` parser alone accepts any byte there.
/// - Leap seconds (`:60`) are rejected. `time` would turn them into
///   `:59.999999999`, which aliases a different, real instant and drops any
///   fraction. A UTC clock never produces them.
/// - Instants whose UTC form falls outside years 0000-9999 are rejected,
///   because RFC 3339 has no wider year field.
/// - The offset sign must be ASCII `+` or `-`, as the RFC 3339 grammar requires.
///   chrono also accepted U+2212 MINUS SIGN there; this does not.
///
/// Outside those refusals the output matches the chrono form previously stored,
/// `to_rfc3339_opts(SecondsFormat::AutoSi, true)`. A differential run over a grid
/// of dates, ASCII separators, times, fractions and ASCII offsets found no other
/// difference; inputs outside that grid were not compared exhaustively.
pub fn canonical_rfc3339(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    if !matches!(bytes.get(10), Some(b'T' | b't' | b' ')) || bytes.get(17..19) == Some(b"60") {
        return None;
    }
    let at = OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
        .ok()?
        .checked_to_offset(time::UtcOffset::UTC)?;
    if !(0..=9999).contains(&at.year()) {
        return None;
    }
    let nanos = at.nanosecond();
    let fraction = if nanos == 0 {
        String::new()
    } else if nanos % 1_000_000 == 0 {
        format!(".{:03}", nanos / 1_000_000)
    } else if nanos % 1_000 == 0 {
        format!(".{:06}", nanos / 1_000)
    } else {
        format!(".{nanos:09}")
    };
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{fraction}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    ))
}

/// Current instant as an RFC 3339 UTC timestamp with millisecond precision.
pub fn now_millis() -> String {
    format_millis(OffsetDateTime::now_utc())
}

/// Current UTC calendar date.
pub fn today() -> String {
    format_date(OffsetDateTime::now_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(nanos: i128) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp_nanos(nanos).expect("valid instant")
    }

    #[test]
    fn millis_format_matches_the_audit_contract() {
        // 2025-01-01T00:00:00.123456789Z: sub-millisecond digits are truncated, not rounded.
        assert_eq!(
            format_millis(at(1_735_689_600_123_456_789)),
            "2025-01-01T00:00:00.123Z"
        );
        assert_eq!(
            format_millis(at(1_735_689_600_000_000_000)),
            "2025-01-01T00:00:00.000Z"
        );
    }

    #[test]
    fn non_utc_offsets_are_normalised_to_utc() {
        let plus_two =
            at(1_735_689_600_000_000_000).to_offset(time::UtcOffset::from_hms(2, 0, 0).unwrap());
        assert_eq!(format_millis(plus_two), "2025-01-01T00:00:00.000Z");
        assert_eq!(format_date(plus_two), "2025-01-01");
    }

    #[test]
    fn date_format_is_zero_padded() {
        // 2024-03-05T23:59:59Z
        assert_eq!(format_date(at(1_709_683_199_000_000_000)), "2024-03-05");
    }

    #[test]
    fn now_values_have_the_expected_shape() {
        let stamp = now_millis();
        assert_eq!(stamp.len(), 24, "{stamp}");
        assert!(
            stamp.ends_with('Z') && stamp.as_bytes()[10] == b'T',
            "{stamp}"
        );
        assert_eq!(today().len(), 10);
    }

    #[test]
    fn canonical_rfc3339_normalises_offsets_and_trims_fractions() {
        let cases = [
            ("2026-11-12T10:11:12Z", "2026-11-12T10:11:12Z"),
            ("2026-11-12T12:11:12+02:00", "2026-11-12T10:11:12Z"),
            ("2026-11-12T00:30:00-01:00", "2026-11-12T01:30:00Z"),
            ("2026-01-01T00:00:00+01:00", "2025-12-31T23:00:00Z"),
            ("2026-11-12T10:11:12.000Z", "2026-11-12T10:11:12Z"),
            ("2026-11-12T10:11:12.5Z", "2026-11-12T10:11:12.500Z"),
            ("2026-11-12T10:11:12.123400Z", "2026-11-12T10:11:12.123400Z"),
            ("2026-11-12T10:11:12.1234Z", "2026-11-12T10:11:12.123400Z"),
            (
                "2026-11-12T10:11:12.123456789Z",
                "2026-11-12T10:11:12.123456789Z",
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(
                canonical_rfc3339(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn canonical_rfc3339_rejects_non_rfc3339_input() {
        for input in [
            "",
            "2026-11-12",
            "2026-11-12T10:11:12",
            "2026-13-12T10:11:12Z",
            "2026-11-12T25:11:12Z",
            "1731406272",
            "not a time",
            // Only T, t or space separate date and time.
            "2026-11-12X10:11:12Z",
            "2026-11-12_10:11:12Z",
            "2026-11-12\n10:11:12Z",
            "2026-11-12\u{0}10:11:12Z",
            // Leap seconds are refused rather than smeared into :59.999999999.
            "2016-12-31T23:59:60Z",
            "2016-12-31T23:59:60.5Z",
            "2026-11-12T10:11:60Z",
            // UTC years outside 0000-9999 have no RFC 3339 form; these used to
            // panic (past 9999) or emit a three-digit negative year.
            "9999-12-31T23:30:00-01:00",
            "0000-01-01T00:30:00+01:00",
            // RFC 3339 offsets use ASCII signs; chrono also took U+2212.
            "2026-11-12T10:11:12\u{2212}01:00",
            "2026-11-12T10:11:12\u{2212}00:00",
        ] {
            assert_eq!(canonical_rfc3339(input), None, "{input:?}");
        }
    }

    #[test]
    fn canonical_rfc3339_accepts_rfc_separators_and_the_full_year_range() {
        let cases = [
            ("2026-11-12t10:11:12Z", "2026-11-12T10:11:12Z"),
            ("2026-11-12 10:11:12Z", "2026-11-12T10:11:12Z"),
            ("0000-01-01T00:00:00Z", "0000-01-01T00:00:00Z"),
            ("0000-01-01T00:30:00-01:00", "0000-01-01T01:30:00Z"),
            (
                "9999-12-31T23:59:59.999999999Z",
                "9999-12-31T23:59:59.999999999Z",
            ),
            ("9999-12-31T23:30:00+01:00", "9999-12-31T22:30:00Z"),
        ];
        for (input, expected) in cases {
            assert_eq!(
                canonical_rfc3339(input).as_deref(),
                Some(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn canonical_rfc3339_output_is_a_fixed_point() {
        for input in [
            "2026-11-12T12:11:12+02:00",
            "2026-11-12 10:11:12.1234Z",
            "0000-01-01T00:30:00-01:00",
            "9999-12-31T23:30:00+01:00",
        ] {
            let canonical = canonical_rfc3339(input).expect(input);
            assert_eq!(
                canonical_rfc3339(&canonical).as_deref(),
                Some(canonical.as_str())
            );
        }
    }
}
