//! Headless reporter data models — output format, report types, and structured output.

use serde::Serialize;
use std::path::PathBuf;

/// Caller identity; the shared engine never substitutes its package version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportProducer {
    pub name: String,
    pub version: String,
}

/// Owned, adapter-neutral inputs. Paths are selected by the caller, not CWD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportRequest {
    pub catalog_root: PathBuf,
    pub registry_path: PathBuf,
    pub policy_path: PathBuf,
    /// Recorded for provenance; generation never opens or writes this index.
    pub index_path: PathBuf,
    pub report_types: Vec<ReportType>,
    pub format: OutputFormat,
    pub workspace_filter: Option<String>,
    /// Accept a run that evaluates zero policy rules. `false` fails closed:
    /// such a run is an operational error rather than a 100% compliant report.
    pub allow_empty_policy: bool,
    pub producer: ReportProducer,
}

/// Source observation quality, independent of the legacy payload and exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReportInputStatus {
    Current,
    NotConfigured,
    Unavailable,
    Partial,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReportQuality {
    pub catalog: ReportInputStatus,
    pub registry: ReportInputStatus,
    pub policy: ReportInputStatus,
    /// Gate configuration read: `gates.toml`, else inferred `package.json`
    /// scripts. A present source that cannot be read or parsed is unavailable.
    /// Not configured when no gates report was requested (nothing is read).
    pub gates: ReportInputStatus,
    /// Files listed by the integrity manifest. A listed file that is present but
    /// unreadable is not evidence of a missing file. Not configured when no
    /// integrity report was requested.
    pub integrity: ReportInputStatus,
    /// Combined registry resolution and actual scan completeness. A filter that
    /// selects zero workspaces of a configured registry is vacuously current,
    /// not scan proof: check `expected_workspaces`.
    pub workspaces: ReportInputStatus,
    pub expected_workspaces: usize,
    pub available_workspaces: usize,
    /// Fully scanned workspaces; incomplete workspaces are explicitly excluded.
    pub successful_workspaces: usize,
    /// Legacy scores retain their historical semantics, and must not be shown
    /// as complete health when this flag is false.
    pub legacy_scores_complete: bool,
}

impl ReportQuality {
    /// Dependency quality of a requested report, independently of its findings.
    /// Policy configuration affects policy/summary reports only; gate
    /// configuration affects the gates report only (both are part of `All`).
    pub fn for_report(&self, report: &ReportType) -> ReportInputStatus {
        let mut inputs = vec![self.catalog];
        if matches!(
            report,
            ReportType::Coverage
                | ReportType::Violations
                | ReportType::Drift
                | ReportType::Stale
                | ReportType::Versions
                | ReportType::Summary
                | ReportType::All
        ) {
            inputs.extend([self.registry, self.workspaces]);
        }
        if matches!(
            report,
            ReportType::Violations | ReportType::Summary | ReportType::All
        ) {
            inputs.push(self.policy);
        }
        if matches!(report, ReportType::Gates | ReportType::All) {
            inputs.push(self.gates);
        }
        if matches!(report, ReportType::Integrity | ReportType::All) {
            inputs.push(self.integrity);
        }
        if inputs.contains(&ReportInputStatus::Unavailable) {
            ReportInputStatus::Unavailable
        } else if inputs.contains(&ReportInputStatus::Partial) {
            ReportInputStatus::Partial
        } else if inputs.contains(&ReportInputStatus::NotConfigured) {
            ReportInputStatus::NotConfigured
        } else {
            ReportInputStatus::Current
        }
    }
}

/// Combined resolution and scan quality for this workspace observation.
/// Not `Serialize`: native paths need not be UTF-8, which serde rejects.
#[derive(Debug, Clone)]
pub struct ReportWorkspaceProvenance {
    pub path: PathBuf,
    pub name: String,
    pub status: ReportInputStatus,
    pub diagnostic: Option<String>,
}

/// Not `Serialize`: native paths need not be UTF-8, which serde rejects.
#[derive(Debug, Clone)]
pub struct ReportProvenance {
    /// Selected paths are preserved as supplied, not claimed to be canonical.
    pub catalog_root: PathBuf,
    pub registry_path: PathBuf,
    pub policy_path: PathBuf,
    pub index_path: PathBuf,
    pub observed_at: String,
    pub workspaces: Vec<ReportWorkspaceProvenance>,
}

/// Owned report plus explicit evidence quality. Metadata is not injected into
/// `payload`: doing so would change the existing executable JSON contract.
#[derive(Debug)]
pub struct ReportResult {
    pub payload: serde_json::Value,
    pub exit_code: u8,
    pub producer: ReportProducer,
    pub quality: ReportQuality,
    pub provenance: ReportProvenance,
    /// Ordered legacy progress/error messages; generation itself never prints.
    pub diagnostics: Vec<String>,
    /// Exact owned observations used to calculate the legacy report payload.
    pub scans: Vec<crate::federation::scanner::WorkspaceScan>,
    // Only the terminal adapter consumes this write plan (feature `report-cache`).
    // Core generation has the identical public result but does not need to
    // retain adapter cache data.
    #[cfg(feature = "report-cache")]
    pub(crate) persistence: crate::headless::reporter::ReportPersistence,
}

#[cfg(feature = "report-cache")]
impl ReportResult {
    /// Best-effort legacy CLI cache write of this report's coverage and drift
    /// rows into the SQLite index at `index_path`. Failures never change the
    /// report's status.
    pub fn persist_cache(&self, index_path: &std::path::Path) {
        self.persistence.persist(index_path);
    }
}

/// Which kind of report to produce in headless mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportType {
    Coverage,
    Violations,
    Drift,
    Stale,
    Gates,
    Integrity,
    Versions,
    Dependencies,
    Lifecycle,
    Summary,
    All,
}

/// Output format requested by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Markdown,
    Table,
}

/// Top-level envelope for a single headless report section.
///
/// Matches the CLI envelope: `report_type`, `timestamp`, `console_version` and
/// `exit_code` at the top level, with the report-specific payload nested under
/// `data`.
#[derive(Debug, Serialize)]
pub struct HeadlessOutput {
    /// String representation of the [`ReportType`] that produced this output.
    pub report_type: String,
    /// ISO 8601 timestamp of when the report was generated.
    pub timestamp: String,
    /// Version of the `vfa-tui` binary that produced this output.
    pub console_version: String,
    /// Proposed exit code for this report section.
    pub exit_code: i32,
    /// Arbitrary report payload, nested under the `data` key.
    pub data: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_type_equality() {
        assert_eq!(ReportType::Coverage, ReportType::Coverage);
        assert_ne!(ReportType::Coverage, ReportType::Violations);
        assert_eq!(ReportType::All, ReportType::All);
    }

    #[test]
    fn output_format_equality() {
        assert_eq!(OutputFormat::Json, OutputFormat::Json);
        assert_ne!(OutputFormat::Json, OutputFormat::Markdown);
        assert_eq!(OutputFormat::Table, OutputFormat::Table);
    }

    #[test]
    fn headless_output_serializes_correctly() {
        let output = HeadlessOutput {
            report_type: "coverage".to_string(),
            timestamp: "2025-01-01T00:00:00.000Z".to_string(),
            console_version: "1.0.0".to_string(),
            exit_code: 0,
            data: serde_json::json!({"aggregate_score": 95.0}),
        };
        let json = serde_json::to_string(&output).expect("serialize");
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("parse");

        assert_eq!(parsed["report_type"], "coverage");
        assert_eq!(parsed["timestamp"], "2025-01-01T00:00:00.000Z");
        assert_eq!(parsed["console_version"], "1.0.0");
        assert_eq!(parsed["exit_code"], 0);
        // report-specific keys stay nested under `data`, as in the CLI envelope:
        assert_eq!(parsed["data"]["aggregate_score"], 95.0);
        assert!(parsed.get("aggregate_score").is_none());
    }

    #[test]
    fn headless_output_nests_data_like_the_cli_envelope() {
        // The CLI envelope nests the payload; a flattened shape is not the contract.
        let output = HeadlessOutput {
            report_type: "gates".to_string(),
            timestamp: "2025-06-01T00:00:00.000Z".to_string(),
            console_version: "2.0.0".to_string(),
            exit_code: 1,
            data: serde_json::json!({"gates_passed": 3, "gates_failed": 1}),
        };
        let json = serde_json::to_string(&output).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["exit_code"], 1);
        assert_eq!(parsed["data"]["gates_passed"], 3);
        assert_eq!(parsed["data"]["gates_failed"], 1);
        let mut keys: Vec<_> = parsed.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "console_version",
                "data",
                "exit_code",
                "report_type",
                "timestamp"
            ]
        );
    }

    #[test]
    fn report_type_all_variants_are_distinct() {
        let variants = [
            ReportType::Coverage,
            ReportType::Violations,
            ReportType::Drift,
            ReportType::Stale,
            ReportType::Gates,
            ReportType::Integrity,
            ReportType::Versions,
            ReportType::Dependencies,
            ReportType::Lifecycle,
            ReportType::Summary,
            ReportType::All,
        ];
        // Each variant is equal only to itself.
        for (i, a) in variants.iter().enumerate() {
            for (j, b) in variants.iter().enumerate() {
                if i == j {
                    assert_eq!(a, b);
                } else {
                    assert_ne!(a, b);
                }
            }
        }
    }
}
