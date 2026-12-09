# Compatibility matrix

## 1. Failure this addresses

A crate promises "supports Rust 1.70" and "all features tested", and a consumer finds both
false at the worst moment. The MSRV was never built, the resolver quietly picked a dependency
that needs a newer compiler, or a feature combination nobody built fails to compile. Each
promise rested on a declaration, or on one convenient configuration, instead of a build of the
configuration that was promised.

Decision supported: **which toolchain, feature, and target combinations do we actually
support, and what evidence shows that each one checks, compiles, links, packages, and runs?**

## 2. Applicability

- Libraries and binaries that declare `rust-version`, publish features, or ship to more than
  one target. Workspaces count too: the resolver setting is global and is read only from the
  top-level manifest [RS-BLD-E02].
- Cargo facts come from the current Cargo Book (floating). The `incompatible-rust-versions`
  setting is respected as of Cargo 1.84 [RS-BLD-E03]. Older toolchains behave differently.
  Confirm the toolchain that produced the lockfile.
- CI-provider syntax (GitHub Actions and similar) below is illustrative **design judgment**.
  No provider documentation is on this board's allow-list.

## 3. Invariant

A support claim names a configuration and the stage it reached. Stages are distinct:

| Stage | Command shape | What it shows | What it does not show |
|---|---|---|---|
| Source check | `cargo check` | Type and borrow checking | Errors emitted only during code generation [RS-BLD-E01] |
| Compile | `cargo build` | Code generation for that target | Linking against the target's native libraries, if host-only |
| Link | `cargo build` with the real target linker and sysroot | The binary links | Runtime behaviour |
| Package | `cargo package` | The published `.crate` builds from a clean state [RS-BLD-E11] | Behaviour for consumers |
| Execute | `cargo test` on the target (or an emulator, recorded as such) | Tests pass there | Configurations not in the matrix |

Every row of the support matrix has a toolchain, a feature set, a target, `--locked` or not,
and the highest stage it reached in CI. Anything else is an unverified claim.

## 4. Decision procedure

1. **Read the promises.** `rust-version`, documented features, documented targets, README
   badges. Cargo treats `rust-version` as support expectations, including verification by
   automated testing. It is not a guarantee [RS-BLD-E05].
2. **Read the resolver policy.** Under resolver `"3"` (or `incompatible-rust-versions =
   "fallback"`), the resolver prefers dependencies whose `rust-version` is at or below yours.
   When no compatible version satisfies a requirement, it does not error. It picks an
   incompatible version [RS-BLD-E02] [RS-BLD-E03]. MSRV-aware resolution is a preference. It
   does not prove MSRV compatibility.
3. **Find the MSRV job.** Is there a CI job on the declared toolchain, using the committed
   lockfile with `--locked`? `--locked` fails if `Cargo.lock` is missing or Cargo would change
   it [RS-BLD-E07]. Without such a job, the MSRV is a declaration.
4. **Find the job's stage.** The Cargo guide's example MSRV job uses `cargo check`, because
   most contributor issues are API availability, not behaviour [RS-BLD-E06]. Record it as
   source-check evidence, not test evidence.
5. **Enumerate features.** Features unify across the graph, should be additive, and mutually
   exclusive features should be avoided (or guarded with `compile_error!`). Full coverage
   needs exponentially many configurations, and tests run only the default set unless told
   otherwise [RS-BLD-E04]. Choose the supported set explicitly: default, `--no-default-features`,
   each documented feature alone, and documented bundles.
6. **Enumerate targets** and the stage each reaches. A target checked but never linked or run
   is listed at the check stage.
7. **Write the matrix**, and mark each unsupported combination as unsupported rather than
   leaving it silent.

## 5. Defective case

```toml
# Cargo.toml
[package]
name = "ledger-store"
edition = "2021"
rust-version = "1.70"

[features]
default = ["backend-sqlite"]
backend-sqlite = ["dep:rusqlite"]
backend-postgres = ["dep:tokio-postgres"]
```

```toml
# .cargo/config.toml
[resolver]
incompatible-rust-versions = "fallback"   # "so the lockfile stays MSRV-safe"
```

```rust
#[cfg(feature = "backend-postgres")]
pub use pg::connect;
#[cfg(all(feature = "backend-sqlite", not(feature = "backend-postgres")))]
pub use sqlite::connect;
```

```yaml
# CI (illustrative)
- run: rustup default stable
- run: cargo test --all-features
```

Analysis:

1. **MSRV declaration treated as proof.** No job builds on 1.70. The `fallback` setting only
   *prefers* compatible versions; if a dependency requirement has no 1.70-compatible release,
   the resolver silently picks a newer one [RS-BLD-E02]. The lockfile can need Rust 1.74 while
   CI stays green on stable. A consumer on 1.70 gets a Cargo error for the unsupported
   toolchain [RS-BLD-E05].
2. **All-features hides the other backend.** With both features on, the `cfg` picks Postgres,
   so `--all-features` never compiles the SQLite-only path. The default configuration, the one
   most users get, is not the one tested.
3. **`--no-default-features` fails.** Neither `connect` exists, so dependent code does not
   compile. Nobody built that configuration [RS-BLD-E04].
4. **Silent exclusivity.** The backends are effectively mutually exclusive. If the team adds the
   `compile_error!` guard Cargo recommends for unavoidable exclusivity [RS-BLD-E04],
   `--all-features` stops compiling at all, so it can no longer be the only CI configuration.
   Through feature unification, another crate in a consumer's graph that enables
   `backend-postgres` also switches that consumer's SQLite build [RS-BLD-E04].

## 6. Corrected approach

Bumping `rust-version` to "whatever stable is" hides the problem without fixing the promise.
Adding more `--all-features` jobs tests the same configuration again. Instead:

| Toolchain | Features | Target | Lockfile | Highest stage required |
|---|---|---|---|---|
| 1.70 (declared MSRV) | default | x86_64-unknown-linux-gnu | `--locked` | Execute (`cargo test`) |
| stable | default | x86_64-unknown-linux-gnu | `--locked` | Execute |
| stable | `--no-default-features --features backend-postgres` | x86_64-unknown-linux-gnu | `--locked` | Execute |
| stable | `--no-default-features` | x86_64-unknown-linux-gnu | `--locked` | Check, or declared unsupported |
| stable | default | aarch64-unknown-linux-gnu | `--locked` | Link (execute only if a runner exists) |

Also make the backends additive (both compiled, selected at runtime) or guard the exclusive
pair with `compile_error!` and document that only one may be enabled. Either way, the matrix
states it. If the MSRV job fails because a dependency needs a newer compiler, the owner either
pins a compatible version or raises `rust-version` and records the change as a breaking-support
decision. That owner is the crate maintainer, not this skill.

## 7. Validation steps and expected behaviour

Nothing was run by this skill. The change owner runs these in CI and supplies the output.

| Property | Test / command | Expected |
|---|---|---|
| MSRV builds with the committed lockfile | `cargo +1.70 test --locked` | Passes, or fails naming the dependency that needs a newer toolchain |
| Lockfile not silently re-resolved | Same job, `--locked` [RS-BLD-E07] | Error if Cargo would change `Cargo.lock` |
| Default feature set | `cargo test --locked` | Passes |
| Minimal set | `cargo check --no-default-features --locked` | Passes, or the row is marked unsupported |
| Exclusive pair guarded | `cargo check --all-features` | Fails with the `compile_error!` message if exclusivity is declared |
| Target link | `cargo build --target aarch64-unknown-linux-gnu --locked` | Links; recorded at link stage only |

## 8. Valid and ambiguous cases

- **Valid:** a binary-only project with no published MSRV that pins its toolchain in
  `rust-toolchain.toml` and builds only on it. The matrix has one toolchain row. That is honest.
- **Valid:** a crate whose features are additive and few, tested with default, none, and all.
  For it, `--all-features` is a useful row, not a misleading one.
- **Ambiguous:** a `cargo hack check --rust-version` job [RS-BLD-E06]. It proves API
  availability on the MSRV at the check stage only. Whether that suffices depends on whether
  the crate's promise covers behaviour. Ask the maintainer and record the stage.

## 9. Recovery implications

- A release that broke its MSRV is fixed by a patch release that restores compatibility or by
  an explicit, documented MSRV bump. Yanking is a consumer-visible decision for the maintainer.
- Consumers who already locked the incompatible version need the version to pin. Publish it in
  the release notes.

## 10. Sources and evidence limits

- Check stage limits: [RS-BLD-E01]. Resolver fallback and workspace scope: [RS-BLD-E02]
  [RS-BLD-E03]. Feature unification, exclusivity, and coverage: [RS-BLD-E04].
- `rust-version` expectations and errors: [RS-BLD-E05]. MSRV CI guidance: [RS-BLD-E06].
  `--locked`: [RS-BLD-E07]. Package verification: [RS-BLD-E11].
- Not established by any source here: which compiler release first accepts a given edition or
  syntax, CI provider behaviour, or that any matrix covers every feature combination. The
  matrix is a stated scope, not exhaustive coverage.
