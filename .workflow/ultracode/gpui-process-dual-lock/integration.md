# Integration

## Accepted
One shared synchronous oracle source, explicit source/artifact/compiler inputs, finite ProgramSpec.command test, unchanged async TUI cases and Desktop wrapper under its existing lock.

## Rejected
No transitive Tokio imports, dependency or production changes, arbitrary drain/cleanup claims, new helper binary target, unrelated user files or full task checkbox changes.

## Conflicts
Resolved formatter ownership: TUI formats the shared edition-2021 source; Desktop skips only that foreign traversal. Both format checks and actual compilation/lint pass.

## Decisions
Source reviewer found no blocker or repair. One later user-approved Compose test-only repair fixes a false credential shape; scanner and password file remain unchanged. Existing Node PATH is selected only for child regression commands; no installation.

## Final changes
Three Rust test files plus task/eval/workflow evidence. Compose repair is separately committed as 3229ba59. No production/helper/manifests/locks/frozen requirements/design changes.

## Verification still needed
No remaining code-verification gate for this preparation. Post-commit normal push and exact remote readback remain parent delivery steps, never inferred from local tests.

## Remaining risks
Only small descendant-free snapshot/exit/streams enter the std driver. Deadline/kill faults, arbitrary draining, async parity, native-byte execution, OS ownership, other native hosts and full task completion remain unverified.
