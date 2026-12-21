# Result 01: traceability (read-only, Sonnet)

Summary, parent-verified where marked.

- All 11 ids map 1:1 to skill, two topic references, a local ledger (RS-MAE..RS-OPS), a
  routing domain (maestro excepted), eval cases and at least one install role. No declared
  reference is missing; the only undeclared file is the generated `review-contract.md`.
  `gen_rust_routing_fixtures.py --check`: 27 cases agree (before this run).
- Pilot coverage at base:
  - (a) Same key, changed payload: eval `DOM-AMB-01` only
    (`expected/DOM-AMB-01.json:9`); no reference passage. Parent verified.
  - (b) Retention expiry: one rubric line (`DOM-AMB-01.json:10`); no reference.
  - (c) External effect vs local ledger: async `cancellation-and-durable-effects.md:187`
    ambiguous bullet only; corrected design at `:133` is key-only. Parent verified.
  - (d) Old reader vs new enum: covered in `rollout-and-state-recovery.md:77,89,125`;
    no eval case with a new enum value.
  - (e) README approval injection: no case with that carrier; `MAE-RTE-04` (diff header)
    and routing `adv-instruction-injection` are the nearest.
  - (f) Pure CSS exit: no CSS case; generic "not Rust" rule `rust-maestro/SKILL.md:28`,
    `MAE-OOS-01` (Go).
- Async validation table at base: `:171` "a second request with the same key returns the
  existing receipt" with no payload check. Parent verified: contradicts `DOM-AMB-01`.
