# Result 01: Admission and shared tests

## Summary
Admit the current request as a test-only continuation of the existing task 2.1 preparation; not full task completion. Explicitly add shared support and Desktop wrapper paths. No fresh approval needed while production/dependencies/native gates stay unchanged.

## Evidence
Existing four synchronous ProgramSpec cases need no Tokio; Desktop already has serde_json/tempfile. Existing helper compilation uses the consuming manifest root and must receive explicit TUI/helper/artifact/compiler inputs when shared. Existing async executor/gate/tree tests cannot be called Desktop parity.

## Handoff
Extract validation/debug/native-byte/platform guards unchanged. Add one finite snapshot/exit/streams ProgramSpec.command case only, with bounded capture/runtime and actual direct-child wait; retain existing async TUI cases. No SubprocessExecutor, cancellation or descendant ownership parity claim.

## Files changed
None by the source-only reviewer.

## Risks
Child Drop is not a wait; retain fixture and read threads until cleanup. Missing helpers, wrong argv and invalid encodings must fail, not skip. Model/effort serving identity unverified.

## Verification run
Read-only discovery; parent executes checks.

## Open questions
None within the narrow scope.
