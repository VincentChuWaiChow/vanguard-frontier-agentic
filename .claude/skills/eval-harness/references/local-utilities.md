# Local Framework Utilities

The mechanical utilities ship in `scripts/lib/eval-harness/`. Paths here are
relative to this skill's own folder; run commands as
`node <skill-dir>/scripts/eval-harness.js ...`.

```sh
node scripts/eval-harness.js example
```

- Capsule: hash-linked journal with five lineages and local integrity checks.
- Inspection: source digests, validated variant paths, and syntactic warnings.
- Replay: declared tools and content-addressed fixtures. Missing fixtures fail
  closed; SE3 and above are refused in replay. Record mode invokes the registered
  implementation, so only register trusted functions.
- Receipt: offline verification of capsule and artifact bytes, with named checks.
- Retrospective preparation: `node scripts/eval-harness.js capsule group <dir> [<dir> ...]`
  groups 1 to 100 explicitly selected, verified local capsule snapshots from one
  task family by declared harness version. Repeated snapshots count once;
  conflicting identities or invalid capsules reject the whole report. This is
  read-only record counting, with no new rollouts, scores or promotion. Use small,
  quiescent capsules. Payloads, directory arguments and raw run/capsule IDs are
  omitted, but task-family/version labels are verbatim and digest references are
  linkable; review them before sharing. Operational validation remains pending.

Full CLI usage is in the header of `scripts/eval-harness.js`. The example and its
fixtures are described in `examples/eval-harness/README.md`; the containment
requirements and the limits of static inspection are in
`docs/architecture/eval-harness-frameworks.md`.
