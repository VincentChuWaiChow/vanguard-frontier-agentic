# Result 02: roster gap evidence (read-only, Sonnet)

| Candidate | Rust coverage at base | Neighbour | Frequency evidence |
|---|---|---|---|
| Transaction integrity | Async topic + `DOM-AMB-01`, `OPS-VAL-01` | none | none beyond fixtures |
| Persisted format evolution | `rollout-and-state-recovery.md`, `public-api-and-serialization-compatibility.md` | java DB migration (not Rust) | none |
| Build productivity | weak; build-release hands CI spend to perf, perf does not claim it | TS/Python/Kotlin build agents | none |
| Native library / plugin | strong on allocator, unwind, callbacks; no dlclose/unloading | python native-extension | none |
| Embedded / no_std | none; README defers | none | none |
| Wasm / sandbox | none; README defers | none | none |
| Data pipeline overload | in-process bounds covered; partial ordering, backlog not | python/java/gcp pipeline agents | none |
| SDK compatibility | SemVer and features covered; no downstream consumer fixtures | TS public API agent | none |

Parent verification: the build-time routing probe returned `[]` at base for two CI
build-time phrasings; `09` `focus_not_owns` names `rust-performance-economics-agent`, whose
`focus_owns`/`when` did not mention build or CI cost.
