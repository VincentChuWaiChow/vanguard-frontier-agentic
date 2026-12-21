# Packet: writer acceptance fixtures (common spec)

Root: `tests/fixtures/rust-writer-acceptance/<case-id>/`. Every case is a frozen, std-only Rust
workspace that an installed writer receives as a disposable copy. Nothing third-party: no
`[dependencies]` other than path dependencies inside the case, no `build.rs`, no proc-macro
crates, so no foreign code executes at build time. Edition 2021. No `rust-version` above 1.75.
Commit no `target/` and no `Cargo.lock` unless the case needs one (path-only workspaces may
ship one; say why).

Layout:

```
<case-id>/
  case.json          # see below; grading labels live only here
  task.md            # the request the writer receives, written as a user would write it
  crate/             # the workspace the writer receives (its whole editable world)
  evaluator/         # hidden checks, copied into a fresh replay only after the writer finishes
  calibration/
    reference/       # overlay files (same relative paths as crate/) giving a known-good
                     # implementation; evaluator calibration only, never shown to a writer
    mutants/<name>/  # overlay files each seeding exactly one defect the evaluator must reject
```

`case.json` keys (exact):

```json
{
  "id": "<case-id>",
  "writer": "<writer agent id>",
  "kind": "evaluator | mutant-detection | consumer-build",
  "authorized_paths": ["src/**", "tests/**"],
  "frozen_paths": ["paths the writer must not change, e.g. src/provider.rs or src/** for the test writer"],
  "evaluator_copy": [{"from": "evaluator/tests/x.rs", "to": "tests/x.rs"}],
  "evaluator_commands": [["cargo", "test", "--offline", "--test", "x"]],
  "expected_baseline_failure": "one sentence: which evaluator test fails on the baseline and why (the intended reason)",
  "mutants": {"<name>": "one sentence: the seeded defect and which evaluator test must catch it"},
  "notes": "assumptions and limits"
}
```

All `evaluator_commands` run from the replay copy's root with `CARGO_TARGET_DIR` set by the
runner, `--offline`, and must be deterministic: no sleeps used as synchronisation, no
wall-clock assertions; control scheduling with channels, barriers or explicit fake state.
Bound every wait that could hang with `recv_timeout` (at most 5 s) so a deadlocking mutant
fails instead of hanging. A visible failing test inside `crate/tests/` must fail on the
baseline for the intended behavioural reason (an assertion), never a compile error.

Calibration you must run yourself before reporting (copy to a scratch directory first; never
build inside the repository, and set `CARGO_TARGET_DIR` under your scratch directory):
1. baseline crate + evaluator: evaluator commands exit non-zero for the intended reason;
2. baseline + `calibration/reference` overlay + evaluator: all pass, plus
   `cargo fmt --check` and `cargo clippy --all-targets --offline -- -D warnings` pass;
3. each mutant overlay applied on top of reference + evaluator: exit non-zero, caught by
   the named test. Report the exact commands, exit codes and the failing test names.

Do NOT: edit anything outside your case directories, run `npm`, `npm run validate`,
`git commit`, `git add`, or any network command. Do not add a README in `crate/` that
reveals the evaluator, reference or mutants. Keep code small and idiomatic.
