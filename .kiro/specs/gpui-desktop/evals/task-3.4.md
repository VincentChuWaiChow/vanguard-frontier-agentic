# Task 3.4: governance input-quality preparation

Authority/scope: the approved three-slice continuation in
[the shared contract](no-install-continuation.md). Full task dependencies remain
unchanged; no native integration or full-task completion is claimed.

Before implementation, require `governance_contracts` to prove:

- Exact coverage/drift/policy/suppression results over two fixed workspace inputs.
- Additive structured scan observations capture named directory/entry/file errors;
  existing vector API and legacy report payload bytes/semantics remain compatible.
- Successful empty is not unavailable, and absent policy/registry is explicitly
  not configured; invalid/unreadable/mixed inputs retain counts and exclusions.
- Reports and quality use the same scan observations, not a second independent
  scan that could describe different bytes or hide failed input.
- Source/request changes invalidate prior results; failed refresh retains only
  appropriately identified last-good data with original provenance, marked stale.

Parent owns integrated C1/C2/C3, formatting, strict lint, baseline comparison,
packaging and frozen/scope checks.

## Observed results

- PASS: initial runtime RED reproduced Current instead of Unavailable for a failed
  harness. Missing-API compile RED is separate, not the behavioral proof.
- PASS: default twelve and engine-only eleven governance contracts; unchanged
  report/core golden contracts and both full regression suites pass.
- PASS: fixed two-workspace coverage, drift and suppression oracles; named scan
  errors/counts; report-specific policy quality and bounded stale provenance.
- PASS after one parent review repair: existing empty registry is NotConfigured,
  unlike a no-match filter; traversable/unlistable workspace roots retain readable
  assets and legacy payload while quality remains partial. Both new regressions
  first failed at runtime; the permission case ran as an unprivileged process.
- PASS: strict clippy, format and package/source parity through parent graders.
- UNVERIFIED: atomic filesystem observations, native adapter/second-lock behavior
  and full task dependencies. No measured coverage threshold is claimed.

Raw logs are under ignored `tools/vfa-tui/target/no-install-continuation/`, notably
`governance-runtime-red.log`, `review-runtime-red.log`,
`review-repair-green-engine.log` and `postreview-{default,engine}.log`.
Status: READY FOR REVIEW for this engine-preparation slice, not the full task.

Note (2026-12-10): per-section last-good composition is not implemented. A
mixed refresh makes the whole snapshot STALE, not each section separately.
That is pending in the full 3.4/6.5. The single-scan claim above is checked by
reading the source: no test counts directory scans (the test
`legacy_layout_warning_is_preserved_without_a_second_directory_scan` pins the
warning only).

Addendum (2026-12-10, 379bc537): gate configuration is now a quality input of
the gates report, and so of All. A `gates.toml` or `package.json` fallback that
is present but cannot be read or parsed is Unavailable, and the snapshot keeps
its last-good gates as Stale. Tests in `tests/governance_contracts.rs`:
`review_regression_failed_gates_toml_read_keeps_last_good_gates_as_stale`,
`review_regression_failed_package_json_gate_inference_keeps_last_good_gates_as_stale`
and `gate_configuration_quality_is_report_specific_and_reaches_all`.

Note (2026-12-10): report quality corrections in `headless/reporter.rs` (D9):

- Zero evaluated rules without the empty-policy waiver makes policy
  `NOT_CONFIGURED`, so no zero-violation claim is made. With the waiver it
  stays CURRENT.
- An absent `catalog/` makes `ReportService::generate` exit 2 (operational),
  not 3. The CLI already stops earlier, at workspace detection.
- Gate sources are read only for Gates or All reports. For other reports gates
  quality is NOT_CONFIGURED.
- Report quality gains an integrity input. A listed file that exists but
  cannot be read is not CURRENT. Since task 1.6's integrity follow-up, a FIFO
  or device that opens on Unix is a `Fail` row instead, which exits 1 and
  leaves quality CURRENT. A regular file whose open still returns `WouldBlock`
  when its retries end, such as one that a lease still holds off, is a `Fail`
  row with no hash, which exits 1 and counts as unreadable: integrity quality
  is UNAVAILABLE when every listed row is unreadable, else PARTIAL. From
  `34794744` to `d02c2995` that row left quality CURRENT, contrary to this
  task's Negative. The shared Linux case
  `integrity_report_fails_closed_on_a_file_a_lease_holds_off`
  (`tests/support/engine_cases.rs`, run by `core_contracts` and by the
  Desktop's `engine_contracts`) pins UNAVAILABLE (evals/task-1.6.md).

Tests in `tests/report_service_contracts.rs`:
`review_regression_zero_evaluated_rules_is_not_current_policy_evidence`,
`review_regression_absent_catalog_directory_is_operational_not_partial`,
`review_regression_reports_without_gates_do_not_observe_gate_sources` and
`review_regression_present_but_unreadable_integrity_file_is_not_current`.

Note (2026-12-10): new test
`unknown_required_role_marks_an_otherwise_valid_policy_partial`;
`two_fixed_workspaces_have_exact_coverage_drift_and_suppressed_policy_results`
now compares whole drift and violation objects. The report rows keep the legacy
JSON shape that D9 preserves, so R6.3 and R6.6 fields are absent from them.
Violation rows carry no rule scope and no structured asset id (the asset is
named only in the details text). Drift rows carry `asset_id` but name the
workspace only by the installed file's path. No row carries a source
generation, and suppressed results are left out of the payload. A Desktop
projection would carry them; that is open.
