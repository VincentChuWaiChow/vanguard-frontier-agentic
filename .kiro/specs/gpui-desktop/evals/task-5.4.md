# Task 5.4: trusted gate runs in the engine (2026-12-26)

Scope: task 5.4 in tasks.md. That is design D3, D5, D7 and D8, verification V6,
V7 and V11, and requirements R7.1 to R7.6, R9.1 to R9.3, R10.5, R15.8 and R15.9.

Authority: on 2026-12-26 the owner chose "Build both parts" for the validation
workflow: this task, then 6.6 with the application startup it needs, as separate
pull requests. Every merge stays the owner's decision. The task stays unchecked
until its dependencies (1.5, 2.6, 3.1, 4.3, 4.4, 4.5) are.

## Decisions

Made before the code, from the approved design. Each one narrows what the design
leaves open; none changes it.

- **D-1, full validation is one launch.** The full run is `npm run validate`,
  started once as the package script `validate`. The engine never rebuilds that
  pipeline from its parts and never runs its parts side by side (D5, R7.2).
- **D-2, a gate is a package script.** A gate definition comes from the existing
  reader: `gates.toml` in the checkout, or else the `validate:*` scripts of
  `package.json`. It can be run only when it is exactly `npm run <script>`,
  because a package script is the only kind of validation run that task 4.5 can
  list and trust. Any other command is refused by name and starts nothing.
- **D-3, prerequisites.** A gate's `depends_on` gates run first, in the order of
  the existing dependency graph, one at a time, each as its own launch with its
  own trust decision and its own record. Nothing is taken from a cache.
- **D-4, one step, one operation.** Each launch is one operation of the source
  session and one operation in the journal, under the same ID. The session
  operation always reaches a terminal state and is released, also when the start
  is refused, so a refused run cannot block the choice of another checkout.
- **D-5, nothing is spent on a refusal that can be seen first.** A start asks
  the journal's state before it asks for the authorization, because a package
  script's trust covers one launch and a refused start uses it up.
- **D-6, a step's result.** The status of a step is the one that task 4.3
  records for the same end (`ActionEnd::status`), so the screen and the journal
  cannot disagree. A stop counts as a cancel or a timeout only with a verified
  cleanup. A host that failed, or an answer that never came, is `INTERRUPTED`.
  A step keeps the exit code, the cleanup facts and the output loss as they were
  observed, and the request under which the host says how far its record got.
- **D-7, the whole run.** A run has succeeded only when every one of its steps
  ended `SUCCEEDED`. After any other end, the later steps are not started and
  say which gate they waited for. Until then the run is unfinished, never a
  success.
- **D-8, time limits.** A gate has the time limit of its definition (300
  seconds unless `gates.toml` says otherwise). The full run has its own limit of
  60 minutes.
- **D-9, what this task does not do.** It shows nothing. It keeps no result
  after the run value is dropped, apart from the journal. Output display,
  Run and Cancel controls and the close question are task 6.6.

## Observable checks defined before implementation

1. The full run starts the real npm once with the script `validate`, and the
   scripts of its pipeline run in the written order and stop at the first
   failure, as `npm run validate` does in a terminal.
2. A gate that passes ends `SUCCEEDED` with exit code 0, and its start and end
   are in the journal under the operation ID of the session.
3. A gate that fails ends `FAILED` with npm's exit code. The run is failed.
4. With `gates.toml`: a gate with a prerequisite runs the prerequisite first.
   When the prerequisite fails, the gate is not started, says which gate it
   waited for, and the run is failed.
5. An unknown gate, a `gates.toml` gate that is not `npm run <script>`, a
   dependency cycle and an unreadable definition are refused by name before
   anything is asked or started.
6. Without trust nothing starts: a start without an approval returns the trust
   question, and the question lists the declared effects (R15.8).
7. A script that changed after the approval starts nothing and returns a new
   question that names the changed file (R15.9).
8. A missing Node is refused with the helper's own correction text, and
   nothing is started (R7.3).
9. A host without a journal, and a journal that is not ready, refuse the start
   before the trust is used up: the same approval still starts the gate once
   the journal is ready.
10. A journal that cannot save the start: the step ends `FAILED`, the script did
    not run, and the run is failed (R10.5).
11. A cancelled gate is never a success, and its later steps are not started.
    A gate that runs into its time limit is never a success either.
12. After every end, and after every refused start, the session has no
    operation left, and another checkout can be selected.
13. A result that belongs to another request is refused and changes nothing.

## Graders

From `tools`: `cargo test --locked -p vfa-engine --test trusted_validation`, the
unit tests in `validation.rs`, then the full gates in CLAUDE.md. Each refusal is
also checked by breaking the code it depends on and seeing a test fail. Linux
results do not stand in for Windows or macOS.

## Built

`tools/vfa-engine/src/engine/validation.rs`, registered in `engine/mod.rs` for
Unix and Windows. `ValidationPlan::observe` reads the gate definitions the
existing parser reads and orders them with the existing graph. `ValidationRun`
reviews, starts, finishes and gives up one step at a time; it starts nothing
itself after an end, so every step waits for its own approval.

## Evidence (Linux x86_64, 2026-12-26)

- `cargo test --locked -p vfa-engine --test trusted_validation`: 14 passed. They
  use the installed Node and npm in a temporary checkout and a host with a real
  journal. The same binary passed 12 times in a row and 8 copies at once.
- One unit test in `validation.rs` for the answers a real host rarely gives.
- 32 deliberate faults, one at a time, in `validation.rs`: 31 made a test fail at
  once. One did not: accepting `<anything> run <script>` as a package script. A
  gate that names another runner was added to the fixture, and the fault now
  fails check 5.

## Limits

- Not exercised on Windows or macOS outside headless CI.
- No caller yet. Desktop starts its host without a journal, so a start there is
  refused with the evidence reason until the application startup opens one.
- The 60 minute limit of the full run is a decision, not a measurement.
- Trust covers package scripts only, so a gate with any other command cannot be
  run from here. Every gate this repository infers is `npm run <script>`.
