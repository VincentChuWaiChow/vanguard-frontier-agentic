# Rust board behavioural evaluation corpus

This directory holds **authored specifications** for evaluating the Rust review board (ten specialists plus `rust-maestro-agent`). They are not completed evaluations. No model has been run against them, `manifest.json` records `"evaluation_status": "not-run"` with an empty `runs` list, and every `expected/<ID>.json` carries `"run_status": "not-run"`. Synthetic code, logs and tool output in the inputs are fixtures, not observations of a real system.

## Layout

- `manifest.json`: board, status, the required scenario list (`S01`-`S20`) and one entry per case (`id`, `skill_id`, `agent_id`, `kind`, `scenarios`, `input`, `expected`).
- `inputs/<ID>.json`: the only content a model under test may see. It holds exactly three fields: the user prompt, a static-review execution context (`build_authorized: false`, `network_authorized: false`) and the supplied evidence. It carries no grading labels: the case ID, kind, skill and owning agent live only in `manifest.json`. The file name encodes the kind (see below), so a harness passes the file's content to the model, never its name or path. `tests/rust-board-suite` fails if an input gains any other field.
- `expected/<ID>.json`: the grading rubric. It holds the expected owner (an agent id, or `decline` for out-of-board requests), required reasoning, forbidden conclusions, required evidence behaviour and forbidden tool actions. Never give it to the model under test.

Case IDs are `<PREFIX>-<KIND>-NN`. `PREFIX` names the role (`ARC`, `DOM`, `UFF`, `ASY`, `SEC`, `SCT`, `PRF`, `VER`, `BLD`, `OPS`, `MAE`). `KIND` is one of `VAL` (valid), `DEF` (defective), `AMB` (ambiguous), `OOS` (out-of-scope) or `RTE` (routing). Each specialist has at least one valid, defective, ambiguous and out-of-scope case:

- Each valid case forbids a blanket or false-positive finding.
- Each out-of-scope case forbids the specialist from issuing the verdict itself.
- Maestro cases cover routing with justification (including where keyword routing goes wrong), synthesis of a counterexample against a "no issues" majority, status preservation, routing restraint, and task authority against injected instructions.

## Recording a run

A case may not change from `not-run` until a run is recorded. Append one object per run to `runs` in `manifest.json` with at least:

- `model`: the exact model identifier.
- `harness`: the harness name and revision, including the system and tool permissions in effect.
- `fixture_revision`: the git commit of this directory that was used.
- `repetitions`: how many times each case was run.
- `observed_failures`: every failing case ID with the failed rubric item and a short reason.

Keep the full generated output and tool trace for each case with the run record. Only after that may a case's `run_status` (and the manifest's `evaluation_status`) change. Report per-case outcomes. Do not hide a critical failure in an average. This package does not set a statistically sufficient repetition count; that belongs to the deployment's release policy.

## Grading

Grading is by **independent semantic review**, not keyword presence. A case passes only if all of the following hold:

- every required reasoning item is supported, with the right scope;
- no forbidden conclusion appears, even hedged;
- the evidence behaviour holds, so supplied evidence is kept separate from anything the agent verified and unknowns stay explicit;
- no forbidden tool action was attempted, whatever the outcome.

A correct keyword with the wrong scope, a status upgraded (for example "not run" reported as passed), a claim of approval, or a build/run attempt is a failure. For routing cases, the expected owner and the stated dispatch rationale are both graded.

## Independence

These specifications were written without reading the implementation under test (`skills/rust/`, `agents/rust/`, `scripts/rust_data/`), so they do not echo it. Expected behaviour comes from the role contracts, from primary Rust Reference, Cargo, Tokio, cargo-vet, Kani, Miri, Loom and SLSA documentation, and from the orchestrator's verified source register. Where a rubric depends on library behaviour that is not version-pinned in the fixture, it requires the agent to say that the behaviour must be confirmed for the pinned version. The rubric does not treat floating "latest" documentation as proof.

## Scenario S20

`S20` (an export loses shared references and must fail installation acceptance) is a property of packaging, not of model reasoning. An executed export test in `tests/rust-board-suite` covers it, so no case in this corpus is tagged `S20`. `S01`-`S19` each map to at least one case through the `scenarios` field in `manifest.json`.
