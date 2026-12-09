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
/// of 3, 6 or 9 digits that is exact. Returns `None` for input that is not RFC 3339.
///
/// This is the canonical form evidence and journal records have always stored
/// (it matches chrono's `to_rfc3339_opts(SecondsFormat::AutoSi, true)`), so
/// equivalent instants written with different offsets compare equal.
pub fn canonical_rfc3339(value: &str) -> Option<String> {
    let at = OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
        .ok()?
        .to_offset(time::UtcOffset::UTC);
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
        ] {
            assert_eq!(canonical_rfc3339(input), None, "{input}");
        }
    }
}
