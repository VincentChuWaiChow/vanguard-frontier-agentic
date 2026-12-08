# Incremental migration, boundaries, and interop

## 1. Failure this addresses

The Rust option has been approved, and the migration still fails. The new code is embedded in
the host process, so its first panic aborts the host. The domain crate imports the HTTP
adapter, so every refactor touches everything. The new crates join the main workspace and
silently change dependency resolution and feature sets for crates that were not part of the
migration. The rollback plan exists only on paper.

Decision supported: **at which boundary is Rust introduced, which way do dependencies point,
what does the workspace grouping couple, and how is each step reversed?**

## 2. Applicability

- Introducing Rust next to an existing system as an in-process library (Rust-to-Rust), an
  FFI-embedded component (`cdylib`/`staticlib` called from C, C++, Python, and so on), a
  sidecar process, or a separate service.
- Cargo facts were verified against the current Cargo book. Resolver "3" requires Rust 1.84 or
  later [RS-ARC-E02]. Confirm the project's toolchain and `resolver` setting before applying
  version-dependent statements.
- Soundness of the FFI code itself (pointer validity, ownership transfer, ABI choice) belongs
  to `rust-unsafe-ffi-soundness-agent`. This reference covers only the architectural
  consequences of choosing that boundary.

## 3. Invariant

| Boundary | Failure domain | Data ownership | Rollback unit |
|---|---|---|---|
| In-process Rust library | Same process | Shared types across crates | Revert the dependency version |
| FFI-embedded | Same process as a non-Rust host; an abort ends the host | Explicit at every call | Host build or runtime switch to the old code path |
| Sidecar process | Separate process, same host or pod | Serialized at an IPC contract | Route traffic back to the old path |
| Separate service | Separate deployment | Serialized at a network contract | Route traffic back to the old service |

Whatever the choice, three things must hold:

1. The failure domain is stated and accepted by the owner of the host system.
2. Dependencies point toward stable domain crates, never from domain crates toward adapters.
3. Every migration step has a working rollback that does not depend on finishing later steps.

## 4. Decision procedure

1. **Choose the boundary by requirement, not by habit.** Start from the process or service
   boundary. Move to FFI only for a stated reason, such as a per-call latency budget that IPC
   cannot meet (measured, via `rust-performance-economics-agent`) or a deployment that cannot
   run a second process.
2. **State the FFI failure domain.** With the default `panic = "unwind"`, a Rust panic that
   reaches an `extern "C"` boundary aborts the process. A foreign unwind entering Rust through
   a non-unwinding ABI is undefined behaviour [RS-ARC-E06]. Either way, an embedded component
   shares the host's fate. The host's owner must accept that, or the boundary moves out of
   process.
3. **Do not rely on the library's own profile.** Cargo reads `[profile]` settings only from the
   workspace-root manifest and ignores them in dependencies [RS-ARC-E04]. A library crate that
   assumes `panic = "abort"` or particular optimisation settings in its own `Cargo.toml` does
   not get them when another workspace consumes it.
4. **Draw dependency direction.** Domain crates (types, invariants, pure logic) depend on
   nothing I/O-specific. Adapters (HTTP, database, FFI shim) depend on the domain. The binary
   crate wires them together. Any edge from domain to adapter is a finding.
5. **Decide workspace membership deliberately.** One workspace means one shared `Cargo.lock`
   and output directory [RS-ARC-E01], one resolver version set at the root [RS-ARC-E02], and
   dependency features unified across the members built in one invocation, apart from the
   build-dependency, proc-macro, dev-dependency, and target-specific exceptions of resolver
   "2" and later [RS-ARC-E03]. Joining the main workspace couples the new crates' dependency
   upgrades to every other member. A separate workspace keeps them independent and costs a
   second lock file to maintain.
6. **Sequence the steps.** Each step must be releasable on its own: build the shim behind a
   switch, shadow-run and compare outputs, shift a small traffic share, widen, and finally
   retire the old path after the success criterion is met.
7. **Set pilot gates.** Record the baseline, success criterion, abandonment criterion, decision
   date, and owner (see `adoption-decision-record.md`).

## 5. Defective case

```toml
# Cargo.toml (workspace root of the existing monorepo)
[workspace]
members = ["legacy/*", "billing-core", "billing-http", "billing-ffi"]
resolver = "2"

# billing-core/Cargo.toml
[dependencies]
billing-http = { path = "../billing-http" }   # domain -> adapter
sqlx = { version = "0.8", features = ["postgres", "runtime-tokio"] }
```

```rust
// billing-ffi/src/lib.rs, loaded into a C++ host as a cdylib
#[unsafe(no_mangle)]
pub extern "C" fn billing_compute(ptr: *const u8, len: usize) -> i64 {
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let req: Request = serde_json::from_slice(input).unwrap();   // panics on bad input
    billing_core::compute(&req).unwrap().cents
}
```

Analysis:

1. **Failure domain.** A malformed payload makes `unwrap()` panic. The panic reaches an
   `extern "C"` boundary and aborts the C++ host process [RS-ARC-E06]. One bad request takes
   down every tenant served by that host. The plan never stated this.
2. **Dependency direction.** `billing-core` depends on `billing-http` and on a database driver.
   The domain crate cannot be tested, embedded, or reused without the adapters. The FFI cdylib
   now links HTTP and Postgres code the host never calls.
3. **Workspace coupling.** Adding the billing crates to the monorepo workspace puts them under
   the legacy crates' shared lock file [RS-ARC-E01]. Whenever CI builds members together
   (for example `cargo build --workspace`), shared normal dependencies are compiled with the
   union of the features all those members enable. Under `resolver = "2"`, features enabled
   on build-dependencies or proc-macros are not merged into normal uses, dev-dependency
   features join only when those targets are built, and target-specific features apply only
   to the target being built [RS-ARC-E03]. A dependency upgrade for billing
   becomes an upgrade for every member.
4. **No rollback unit.** The host calls `billing_compute` unconditionally, so reverting means
   rebuilding the host.
5. **Soundness of the shim** (pointer validity, length, lifetime) is out of scope here. Hand it
   to `rust-unsafe-ffi-soundness-agent`.

## 6. Corrected approach

- Move the boundary out of process unless a measured latency requirement forbids it: a sidecar
  with a versioned request/response contract, and the host keeping its existing code path
  behind a runtime switch.
- If FFI is kept for a stated, measured reason, the shim converts every failure into an error
  code at the boundary and never lets a panic reach `extern "C"`. Whether to use
  `catch_unwind`, `"C-unwind"`, or `panic = "abort"` is a soundness decision owned by
  `rust-unsafe-ffi-soundness-agent`. Remember that the library's own profile does not apply
  when it is consumed as a dependency [RS-ARC-E04].
- Invert the dependency: `billing-core` holds types and pure logic with no I/O dependencies.
  `billing-http`, `billing-db`, and `billing-ffi` depend on it.
- Decide workspace membership explicitly. A separate billing workspace is a reasonable default
  until the pilot passes, because it decouples lock-file and feature changes.

Why the naive fix ("replace `unwrap` with `expect`") is not enough: `expect` still panics. Only
the message changes. The failure domain and the missing rollback are untouched.

## 7. Validation steps and expected behaviour

Nothing here has been run. The change owner runs these in a trusted environment.

| Property | Test or command | Expected |
|---|---|---|
| Domain has no adapter deps | `cargo tree -p billing-core -e normal` | No HTTP, database, or FFI crate appears |
| Boundary survives bad input | Send malformed, truncated, and oversized payloads through the boundary | An error code or response is returned; the host process stays up |
| Workspace coupling is known | Compare `cargo tree -e features -i sqlx` with and without the billing members | The difference is recorded and accepted, or the workspaces are split |
| Rollback works at each step | Flip the runtime switch back during shadow and partial-traffic stages | Traffic returns to the old path without a host rebuild |

## 8. Valid and ambiguous cases

- **Valid: FFI-embedded.** A latency-critical codec where IPC overhead was *measured* to
  exceed the budget. The shim returns error codes, the host keeps a fallback, and the host
  owner has accepted the shared failure domain in writing. Approve, with the soundness review
  handed off.
- **Valid: one workspace.** All crates belong to one team, are released together, and are
  meant to share dependency versions. A shared lock file is then the desired behaviour, not a
  defect.
- **Ambiguous.** A Rust library consumed by several internal Rust services. Whether it should
  be a workspace member or a separately versioned crate depends on release cadence and on who
  owns its public API. Route the API stability question to `rust-domain-api-correctness-agent`.

## 9. Recovery implications

- Shadow-run outputs that disagree with the old path are the cheapest defects to fix. Record
  them as parity findings before shifting traffic.
- After the old path is retired, rollback means redeploying the previous version of the *whole*
  service. State the date after which that is the only rollback left.
- An abandoned pilot must remove its workspace members, lock-file entries, and build steps.
  Otherwise they keep influencing resolution and features for the remaining crates.

## 10. Sources and evidence limits

- Shared lock file and output directory in a workspace: [RS-ARC-E01]. Workspace-global resolver
  and the Rust 1.84 requirement for resolver "3": [RS-ARC-E02]. Feature unification: [RS-ARC-E03].
  Profiles read only from the root manifest: [RS-ARC-E04].
- Panic at a `"C"` boundary aborts; foreign unwind into a non-unwinding ABI is UB: [RS-ARC-E06].
- No source here establishes IPC versus FFI latency for any workload, the cost of a second
  workspace, or a team's ramp-up time. These are measurements or estimates for their owners.
