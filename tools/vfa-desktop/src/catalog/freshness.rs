//! How current the shown data is (task 6.3, R4.1-R4.3, R4.6). Everything
//! here reads the engine's published snapshot; nothing consults a clock.

use std::time::{SystemTime, UNIX_EPOCH};

use vfa_engine::engine::snapshot::{CatalogSnapshot, CollectionKind, CollectionStatus};

use super::details::inert;
use crate::checkout_picker::DataStatus;

/// `observed_at` as `YYYY-MM-DD HH:MM:SS UTC`. Display only: it is the time
/// of the attempt that published the snapshot, not the age of retained data.
pub fn observed_utc(time: SystemTime) -> String {
    let Ok(since) = time.duration_since(UNIX_EPOCH) else {
        return "an unknown time".to_string();
    };
    let secs = since.as_secs();
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Days since 1970-01-01 to a proleptic Gregorian date (Howard Hinnant's
/// `civil_from_days`, for non-negative days).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// One line: revision, observation time, and whether every collection is
/// current.
pub fn summary(snapshot: &CatalogSnapshot) -> String {
    let state = if snapshot.is_current_data() {
        "all catalog data current".to_string()
    } else {
        "not all catalog data is current".to_string()
    };
    format!(
        "Revision {}, observed {}: {state}.",
        snapshot.revision(),
        observed_utc(snapshot.observed_at())
    )
}

/// The engine collections, named as the Desktop names them. Providers share
/// the agents file; the integrity manifest has no browse view until 6.4.
const FILES: [(CollectionKind, &str); 6] = [
    (CollectionKind::Agents, "Agents"),
    (CollectionKind::Skills, "Skills"),
    (CollectionKind::Roles, "Install roles"),
    (CollectionKind::McpReferences, "MCP references"),
    (CollectionKind::Rules, "Rules"),
    (CollectionKind::Integrity, "Integrity manifest"),
];

/// Every catalog file that is not current, with its status and first issue
/// as inert text (R4.2, R4.3), then every other load error, such as one of
/// an optional file, so "not current" is never left unexplained.
pub fn problems(snapshot: &CatalogSnapshot) -> Vec<String> {
    let issues: Vec<String> = FILES
        .iter()
        .flat_map(|(kind, _)| snapshot.collection(*kind).issues.iter().cloned())
        .collect();
    let other = snapshot
        .catalog()
        .load_errors
        .iter()
        .map(ToString::to_string)
        // A source-level failure gives every collection the same issue and
        // also records it as a load error naming the checkout; list it once.
        .filter(|error| {
            !issues
                .iter()
                .any(|issue| !issue.is_empty() && error.contains(issue.as_str()))
        })
        .map(|error| format!("Load error: {}", inert(&error)));
    let files = FILES.into_iter().filter_map(|(kind, name)| {
        let state = snapshot.collection(kind);
        if matches!(
            state.status,
            CollectionStatus::Current | CollectionStatus::Empty
        ) {
            return None;
        }
        let word = DataStatus::from(state.status).word();
        Some(match state.issues.first() {
            Some(issue) => format!("{name}: {word}. {}", inert(issue)),
            None => format!("{name}: {word}."),
        })
    });
    files.chain(other).collect()
}

/// The gate a Preview must pass before confirmation (R4.6): the data must be
/// current and the selection must belong to that same current data. Never
/// sufficient on its own; the Preview adds its own checks.
pub fn confirmation_allowed(snapshot: &CatalogSnapshot, selection_is_current: bool) -> bool {
    snapshot.is_current_data() && selection_is_current
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn observed_time_is_calendar_utc() {
        assert_eq!(observed_utc(UNIX_EPOCH), "1970-01-01 00:00:00 UTC");
        // 2000-02-29 (leap day) 12:34:56 UTC.
        let leap = UNIX_EPOCH + Duration::from_secs(951_827_696);
        assert_eq!(observed_utc(leap), "2000-02-29 12:34:56 UTC");
        // 2026-12-20 17:59:39 UTC.
        let recent = UNIX_EPOCH + Duration::from_secs(1_797_789_579);
        assert_eq!(observed_utc(recent), "2026-12-20 17:59:39 UTC");
    }
}
