//! Terminal adapter for headless reports: maps parsed CLI flags onto the
//! engine's transport-neutral [`ReportRequest`], prints diagnostics and the
//! rendered report, and writes the legacy CLI report cache.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::cli::Cli;
use crate::headless::reporter::{HeadlessReporter, ReportService};
use crate::models::report::{ReportProducer, ReportRequest};

/// Run the full report pipeline and return the final JSON payload plus exit code.
///
/// This is the top-level function called from `main.rs` (or tests). It loads
/// all data, evaluates the requested report types, formats the output, writes
/// it to stdout, and returns the exit code.
///
/// `workspace_root` is the root of the **catalog** repository (used to locate
/// `catalog/`). This is distinct from downstream workspaces listed in the
/// registry. The report producer stays `vfa-tui` at this crate's version.
pub fn run(reporter: &HeadlessReporter, cli: &Cli, workspace_root: &Path) -> (Value, u8) {
    let request = ReportRequest {
        catalog_root: workspace_root.to_path_buf(),
        registry_path: PathBuf::from(&cli.registry),
        policy_path: PathBuf::from(&cli.policies),
        index_path: PathBuf::from(&cli.index_path),
        report_types: cli.report_types(),
        format: reporter.format.clone(),
        workspace_filter: cli.workspace_filter.clone(),
        allow_empty_policy: cli.allow_empty_policy,
        producer: ReportProducer {
            name: "vfa-tui".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
    };
    let result = ReportService::generate(&request);
    if !reporter.quiet {
        for diagnostic in &result.diagnostics {
            eprintln!("{diagnostic}");
        }
    }
    result.persist_cache(&request.index_path);
    let output = reporter.render(&result.payload, &request.report_types);
    println!("{output}");
    (result.payload, result.exit_code)
}
