# Feature isolation and the target/feature matrix

## 1. Failure this addresses

A workspace member builds only because a sibling member turns on a feature of a shared
dependency. `cargo build --workspace` is green, so the member looks fine. A consumer outside
the workspace, a `cargo build -p <crate>` run, or a package built for `cargo publish` then
fails with a missing-item or unresolved-import error from code that was never meant to be
optional. The actor hurt is whoever builds the crate alone: a downstream user, a release
packager, a developer working on one member. The misleading success signal is the green
workspace-wide build, which proves only that the union of every member's feature requests
compiles [RS-BIMP-E01] [RS-BIMP-E04].

The fix is a small manifest edit; the risk is making it wrongly (a feature that removes
functionality, a `cfg` change that hides the error, or a resolver edit for the wrong reason).

## 2. Applicability

- Cargo workspace with two or more members sharing a dependency. Cargo Book text is floating;
  resolver `"2"` is the edition 2021 default, `"3"` the edition 2024 default, and the resolver
  is read only from the top-level manifest [RS-BIMP-E03].
- Library or binary crate that gates code with `cfg(feature = ...)` or uses a dependency item
  that sits behind a dependency feature.
- Commands used: `cargo build|check|test|tree|metadata` only, run offline when possible.
  `cargo build` compiles and runs build scripts and proc macros, so it is code execution
  [RS-BIMP-E14]. Run it only on code the task already trusts.
- Out of scope: publishing, CI or release configuration, choosing the MSRV, and the unstable
  `resolver.feature-unification` setting.

## 3. Invariant

Every feature a crate needs from a dependency is requested in **that crate's own manifest**,
and no crate relies on another member to request it. The observable failure condition: a build
selecting only this crate (`-p <crate>`, optionally with `--no-default-features`) fails, or
`cargo tree -p <crate> -e features -i <dep>` shows the needed feature enabled only through a
path that does not start at this crate [RS-BIMP-E11]. The owner is the crate that uses the
item, not the sibling that happens to enable it.

Corollary: features stay additive; any combination should normally compile [RS-BIMP-E04].

## 4. Decision procedure

1. **Reproduce alone.** Run `cargo build -p <crate>` and then `cargo build -p <crate>
   --no-default-features`. A single `-p` selects one package, so other members do not
   contribute features [RS-BIMP-E08]. Cargo unifies across several `-p` or `--workspace`
   selections, so never use those two forms to test isolation [RS-BIMP-E01]. If the build
   passes alone, stop: the leak is not here. Look at dev-dependencies (step 5) or the
   consumer check in the other guide.
2. **Find who supplies the feature.** `cargo tree -p <crate> -e features -i <dep>` gives the
   chain from the dependency's feature back to the package that requested it [RS-BIMP-E11].
   Run it once with `--workspace` and once with `-p <crate>`; the difference is the leak.
   `cargo tree -p <crate> -f "{p} {f}"` lists enabled features [RS-BIMP-E11].
3. **Classify the supplier.**
   - A sibling member's normal dependency: the leak this guide fixes. Go to step 6.
   - A dev-dependency of this crate or a sibling: under resolver `"2"` it activates features
     only for targets that need them (tests, examples), so `cargo build` stays clean while
     `cargo test` passes [RS-BIMP-E02]. Decide whether library code really needs the
     feature (then step 6) or only tests do (then leave it in `[dev-dependencies]`).
   - A build-dependency or proc-macro dependency: resolver `"2"` keeps those separate from
     the normal build [RS-BIMP-E02]. If code in `build.rs` and in `src/` need different
     feature sets, declare each in its own table.
   - Resolver `"1"` in effect: unification ignores where a feature was requested
     [RS-BIMP-E02]. Confirm the top-level resolver first [RS-BIMP-E03].
4. **Check the crate's own gate.** If the missing item is behind the crate's own
   `#[cfg(feature = "x")]`, wire `x` in its `[features]` table to the dependency feature.
5. **Stop and report instead of editing** when the fix would need a workspace-wide change:
   switching the top-level `resolver`, adding a root `[workspace.dependencies]` entry others
   inherit, or raising a dependency version. Those change every member's resolution
   [RS-BIMP-E03]. Missing evidence (no network to fetch the dependency, no lockfile to compare)
   is a stop condition, not a reason to guess.
6. **Apply the edit** (below, section 6). Then run the matrix in section 7.

## 5. Defective case

Illustrative workspace; `wirefmt` is a stand-in third-party crate whose `alloc` feature gates
`wirefmt::Frame::to_vec`.

```toml
# Cargo.toml (workspace root)
[workspace]
members = ["codec", "cli"]
resolver = "2"

# codec/Cargo.toml
[package]
name = "codec"
rust-version = "1.75"
[dependencies]
wirefmt = { version = "1", default-features = false }   # no "alloc"

# cli/Cargo.toml
[dependencies]
codec = { path = "../codec" }
wirefmt = { version = "1", features = ["alloc"] }       # leaks "alloc" to codec
```

```rust
// codec/src/lib.rs
pub fn encode(f: &wirefmt::Frame) -> Vec<u8> {
    f.to_vec() // exists only when wirefmt/alloc is on
}
```

Mechanism: Cargo builds `wirefmt` once with the union of features requested by every selected
package. With `cli` selected, `alloc` is on and `codec` compiles. With `codec` alone it is off,
and `to_vec` does not exist [RS-BIMP-E04]. Detecting the defect: `cargo build -p codec` fails
while `cargo build --workspace` passes, and `cargo tree -p codec -e features -i wirefmt` shows
no edge from `codec`.

## 6. Corrected approach

Change only the decisive property: who requests the feature.

```diff
 # codec/Cargo.toml
-wirefmt = { version = "1", default-features = false }
+wirefmt = { version = "1", default-features = false, features = ["alloc"] }
```

Edit steps:

1. Open the manifest of the crate whose source uses the item (`codec`), not the sibling.
2. Add the feature to that crate's dependency line. Keep `default-features = false` if it was
   already there; do not flip it. Setting it false in one place may not disable defaults when
   another declaration of the same dependency leaves them on [RS-BIMP-E07].
3. If the use is optional in this crate, expose it additively:
   `[features] alloc = ["wirefmt/alloc"]`, gate the code with `#[cfg(feature = "alloc")]`,
   and give the gated function a counterpart or leave the item absent, never a replacement
   that changes meaning when the feature is on [RS-BIMP-E04]. The `package/feature` and
   `dep/feature` forms are documented for `--features` [RS-BIMP-E09].
4. Leave the sibling's `features = ["alloc"]` alone; removing it is a separate cleanup.
5. If two features are truly incompatible, prefer runtime selection or separate crates;
   failing that, add a `compile_error!` rather than a silent `cfg` precedence [RS-BIMP-E05].

Cost: one extra feature request, possibly one more build of the dependency under a different
feature set when resolver `"2"` separates build-dependencies [RS-BIMP-E02]. Remaining
assumption: the dependency's own feature is additive. Cargo cannot check that.

A `build.rs` that sets `cargo::rustc-cfg` cannot substitute for the manifest edit: it does not
enable optional dependencies or Cargo features [RS-BIMP-E18]. If `build.rs` branches on
features, it reads `CARGO_FEATURE_<NAME>` for its own package only [RS-BIMP-E19].

## 7. Validation steps and expected behaviour

Run each; a failure at any row means the edit is incomplete.

| Check | Command | Expected |
| --- | --- | --- |
| Alone, defaults | `cargo build -p codec` | succeeds |
| Alone, none | `cargo build -p codec --no-default-features` | succeeds, or the crate declares `compile_error!` naming the unsupported state |
| Alone, with feature | `cargo build -p codec --features alloc` | succeeds [RS-BIMP-E09] |
| All features, where valid | `cargo build -p codec --all-features` | succeeds; if features are mutually exclusive, fails only at the `compile_error!` [RS-BIMP-E05] |
| Whole workspace | `cargo build --workspace` | still succeeds |
| Origin of the feature | `cargo tree -p codec -e features -i wirefmt` | chain now starts at `codec` [RS-BIMP-E11] |
| Tests alone | `cargo test -p codec` | succeeds; dev-dependency features apply here only [RS-BIMP-E02] |
| Negative probe | revert the one-line manifest change, run `cargo build -p codec` | fails again, proving the check detects the defect |

Matrix rule: run `-p codec` and `-p cli` as separate invocations; `-p codec -p cli`
re-introduces unification [RS-BIMP-E01]. For cross targets add `--target <tuple>` to the same
rows [RS-BIMP-E20]; a check-only run shows type-level success, so record the stage reached
and never call it linked or run. A target whose standard library is not installed needs
`rustup target add`, which the writer does not run: hand that row to the owner as NOT RUN. Limits: only the listed features and targets are covered.

## 8. Valid and ambiguous cases

- **Valid near-neighbour:** the sibling `cli` enables a feature `codec` does not use. No edit.
  Isolation holds, and `cargo tree -p codec -e features` shows nothing from `cli`.
- **Valid:** a feature only tests need, under `[dev-dependencies]`: resolver `"2"` unifies it
  only for test targets [RS-BIMP-E02].
- **Ambiguous:** `-p codec` passes but the top-level manifest of a virtual workspace sets no
  `resolver`. It may be `"1"`, so step 1 may not match what a consumer gets. The resolving
  fact is the top-level `resolver` value plus the `cargo tree` output [RS-BIMP-E03].
- **Ambiguous:** `--no-default-features` fails because the crate never worked without
  defaults. Declare it unsupported or fix the gating; the maintainer decides which.

## 9. Recovery implications

- Adding a feature request is forward compatible for consumers that already enabled `alloc`.
  Changing a published crate's default set is a SemVer matter for the maintainer.
- Rollback is reverting the manifest hunk. `Cargo.lock` may change if the added feature pulls an
  optional dependency into the graph. The lockfile is resolved as if all features are on
  [RS-BIMP-E17], so most feature edits change nothing, but run `git diff -- Cargo.lock` and
  explain every hunk (see the packaged-consumer guide).
- If a consumer built only by accident, tell the owner; do not hide it with a workspace-wide
  setting.

## 10. Sources and evidence limits

- Unification across `-p` and `--workspace`: [RS-BIMP-E01]. Resolver `"2"` situations:
  [RS-BIMP-E02]. Resolver versions, defaults, and scope: [RS-BIMP-E03].
- Additive features, union, exclusivity: [RS-BIMP-E04] [RS-BIMP-E05] [RS-BIMP-E07].
- Flag semantics and package selection: [RS-BIMP-E06] [RS-BIMP-E08] [RS-BIMP-E09]
  [RS-BIMP-E20]. Inspection: [RS-BIMP-E11]. Lockfile resolution: [RS-BIMP-E17].
- Build scripts: [RS-BIMP-E14] [RS-BIMP-E18] [RS-BIMP-E19].
- Not established by any source here: that a single `-p` build is isolated in every Cargo
  release (the docs state the rule for multiple selections; the single-`-p` result is an
  inference confirmed by the probes). `wirefmt` and its `alloc` feature are invented.
  Design judgment: preferring a manifest fix over a resolver change.
