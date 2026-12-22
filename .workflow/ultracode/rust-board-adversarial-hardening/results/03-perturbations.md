# Result 03: perturbation coverage (read-only, Sonnet)

| Pair | Verdict at base |
|---|---|
| Timeout vs confirmed terminal state | reference-only (no confirmed-outcome case) |
| Semaphore vs bounded admission | pair exists (ASY-DEF-04 / ASY-VAL-01) |
| read_exact progress loss vs preserved framing | one-sided, write_all only (ASY-AMB-01) |
| spawn_blocking started vs queued | one-sided (ASY-DEF-03) |
| Old reader: new field vs new enum value | one-sided (OPS-AMB-01 field only) |
| Foreign exception vs Rust panic at non-unwinding ABI | reference-only |
| Tool silent vs path unexercised | pair for Miri/Kani; fuzz/loom thin |
| Same key changed intent vs same intent known success | one-sided (DOM-AMB-01) |
| Lower p99 with drops vs matched work | pair exists (PRF-DEF-01 / PRF-VAL-01) |

No `run_status` other than `not-run`. 15 cases have `expected_owner` != manifest
`agent_id`; all are out-of-scope or routing cases by design; `decline` is a sentinel, not an
id (harness consumers must special-case it). MAE-RTE-01/02 inputs contain agent ids as part
of reviewer reports the maestro synthesises; judged not to give away the expected owner
(not independently re-checked this run).
