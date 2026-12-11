# Final report: Linux-only foreground bridge preparation

Outcome: approved partial slice verified; full tasks 1.4/1.5 stay unchecked.

- EngineBridge retains bounded tasks and owned outcomes, updates only weak entities on foreground, rejects Busy/premature release/stopped admission and routes cancel/shutdown independently.
- Final Desktop tests: 3 bridge + 6 shared engine + 1 UI, zero failed/ignored. Existing runtime unit/integration tests pass 10+2 in each TUI feature mode.
- Real final native X11 and Wayland bridge scenarios pass; runtime destruction and actual host join on ThreadId(2) precede window removal on foreground ThreadId(1). Original bootstrap scenarios also pass; four source-bound records settle exactly.
- Wrong scenario/host and missing display each exit 1. Isolated space/Unicode relocated positive passes; unwired-delivery mutation exits 101 on the real state assertion.
- Production normal binary, strict clippy including explicit native target, fmt, provenance/feature/spec mutants, docs/spelling/integrity and unchanged checkbox/frozen input checks pass.

Actual team: parent implements/integrates/verifies; one native source-review agent in two bounded turns, no worker edits/tests. Actual serving model/effort and exact usage are unverified; no cost-saving claim. No review repair was needed.

Permissions: actual WSLg native probes used approved command escalation after prior sandbox display limitations. No installations, package downloads, dependency/lock changes, Docker/guest actions, credentials, commits, pushes or remote execution. Local password file and unrelated work are preserved.

Evidence: results/command-results.json, verification-transcript.md, final-source-settlement.json, negative-native-results.json and final-*/ structured observations. Raw ignored logs remain local; their hashes and selected labeled assertions are recorded.

Not rerun: full TUI suites, repository-wide npm validation, clean-machine packaging, other OSes. Existing engine source/manifests/locks are unchanged; targeted regression evidence is not a claim those broader gates passed this wave.

Deferred: normal bootstrap user-facing report/catalog controls, complete application/session/D10/process lifecycle, failure/early-close joined cleanup, visible pixels/AT/IME/clipboard, native macOS ARM64 and Windows. The Intel Docker VM does not close any such gate.

## Publication follow-up

The user subsequently requested Git commit and push of the delivered work. Parent
will publish this verified slice and the earlier local Compose commit only on
`feature/gpui-desktop-alpha`, without force, merge or release. No native/full-task
gate is waived. Remote readback is recorded by the subsequent continuation.
