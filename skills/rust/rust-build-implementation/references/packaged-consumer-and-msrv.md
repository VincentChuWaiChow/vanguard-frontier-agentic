# Packaged consumer, MSRV, and lockfile changes

## 1. Failure this addresses

The workspace is green, `-p <crate>` is green, and a real user still cannot build the crate.
Three separate causes hide behind that one symptom. The manifest fix works only inside the
workspace because a path dependency, a workspace-inherited value, or a root-level setting does
not travel with the crate. The crate fails on the toolchain it declares because nothing built
it there. Or the edit silently re-resolved dependencies, and `Cargo.lock` now differs in ways
nobody can explain. The affected actor is the downstream builder or packager; the misleading
signal is a green build of the whole workspace on the developer's newest toolchain.

## 2. Applicability

- A crate edited under the feature-isolation guide, or any manifest edit that touches
  `[dependencies]`, `[features]`, `rust-version`, or the lockfile. Cargo Book text is floating;
  `rust-version` is respected as a hard error on older toolchains [RS-BIMP-E12].
- Toolchains installed through rustup, so `cargo +<version>` works [RS-BIMP-E20]. If only one
  toolchain exists, the MSRV check is **unverified**; say so, do not infer.
- Commands used: `cargo build|check|test|tree|metadata|package --list|package` and `git diff`.
  `cargo package` extracts the crate and rebuilds it, which runs build scripts and proc macros
  [RS-BIMP-E15] [RS-BIMP-E14]. It stays local: never run `cargo publish`.
- Out of scope: CI or release config, signing, choosing a new MSRV policy. Release-side
  identity and matrix reviews belong to the build-release reviewer, not this edit.

## 3. Invariant

The crate builds from its own package contents, with no workspace around it, on the toolchain
it declares, and every `Cargo.lock` hunk in the diff is explained by a manifest hunk. Observable
failure: a throwaway consumer crate outside the repository fails to build the dependency; a
build on the declared `rust-version` fails; or a lockfile hunk has no cause. The owner of the
manifest and lockfile edit is this writer; the owner of the MSRV value is the maintainer
[RS-BIMP-E12].

## 4. Decision procedure

1. **Read the declared promises.** Note `rust-version`, the documented features, and whether the
   crate has `path` dependencies. A path dependency without a `version` blocks packaging
   (dev-dependencies are exempt) [RS-BIMP-E15]. Features documented as supported are covered
   by the "complete" expectation: all functionality under every feature on every supported
   toolchain [RS-BIMP-E12].
2. **Snapshot the lockfile.** `git diff --stat -- Cargo.lock` before the edit (should be
   empty), so any later change is yours.
3. **Make the edit** (feature guide or other manifest change), then run `cargo build -p
   <crate> --locked`. `--locked` fails if Cargo would change `Cargo.lock` [RS-BIMP-E10]. If it
   fails, the lockfile needs an update; go to step 6. If it passes, the lockfile is already
   consistent and a hunk-free diff is the expected result.
4. **Build a consumer outside the workspace.** Create a scratch package under the scratchpad
   or a temporary directory outside the repository tree (design judgment: inside the tree a
   parent `[workspace]` can claim it). It depends on the crate by path with the feature set a
   real user would use (section 5 and 6 show the shapes). Build it with its own `--target-dir`.
5. **Run the declared toolchain.** `cargo +<rust-version> build -p <crate> --locked` and the
   same for the consumer, for default and `--no-default-features` [RS-BIMP-E20] [RS-BIMP-E09].
   A failure naming a dependency that needs a newer compiler means the lockfile or version
   requirement exceeds the MSRV; do not silence it with `--ignore-rust-version`, which opts out
   of the guarantee being tested [RS-BIMP-E12].
6. **Explain the lockfile.** Run `git diff -- Cargo.lock`. For each changed package, record the
   manifest line that caused it. A manifest edit that no longer matches a locked version makes
   Cargo re-resolve and record the new version [RS-BIMP-E16]. An unrelated bump with no manifest
   cause means someone ran an update; revert that hunk by restoring the file
   (`git checkout -- Cargo.lock`) and redo the edit with `--locked`.
7. **Stop** when the MSRV build needs a dependency bump or a higher `rust-version`: both change
   the support promise [RS-BIMP-E12]. Report the failing package and the proposed values; do
   not apply them.
8. **Package check.** `cargo package --list -p <crate>` lists contents; `cargo package -p
   <crate> --locked` then rebuilds the extracted crate [RS-BIMP-E15]. If it needs the network
   and none is available, record that and stop.

## 5. Defective case

```toml
# codec/Cargo.toml (after the feature fix)
[package]
name = "codec"
rust-version = "1.70"
[dependencies]
wirefmt = { version = "1", default-features = false, features = ["alloc"] }
core-types = { path = "../core-types" }            # no version key
```

```toml
# consumer/Cargo.toml  (outside the workspace)
[dependencies]
codec = { path = "/tmp/work/repo/codec", default-features = false }
```

```rust
// consumer/src/main.rs
fn main() {
    let f = codec::frame(b"x");
    let _ = codec::encode(&f); // needs codec's wirefmt/alloc request
}
```

Mechanism: the workspace builds because the path dependency resolves locally. The packaged
crate has no `version` on `core-types`, so `cargo package` refuses it [RS-BIMP-E15]. Separately,
`rust-version = "1.70"` was written by hand; nothing built on 1.70, and a dependency edit during
the feature fix moved `Cargo.lock` to a `wirefmt` release that needs a newer compiler. On 1.70
a consumer gets a Cargo error rather than a diagnostic about the code [RS-BIMP-E12]. Detecting
it: `cargo +1.70 build -p codec --locked` fails, `cargo package -p codec --locked` fails, and
`git diff -- Cargo.lock` shows a `wirefmt` bump that no manifest line explains.

## 6. Corrected approach

Change only what breaks the invariant:

```diff
-core-types = { path = "../core-types" }
+core-types = { path = "../core-types", version = "0.3.0" }
```

1. Add the `version` to the path dependency, matching the target crate's current version.
   Cargo ignores `path` for published packages and uses `version` [RS-BIMP-E15]. Do not
   publish or bump versions; only declare the existing one.
2. Restore the lockfile to the pre-edit state and redo only the necessary change with
   `--locked`, so the `wirefmt` bump disappears unless the manifest requires it
   [RS-BIMP-E10] [RS-BIMP-E16].
3. If `Cargo.lock` must change, keep the hunks the manifest explains and write one line per
   hunk in the final report: package, old version, new version, manifest cause.
4. If MSRV fails on a locked dependency, report it (step 7). `incompatible-rust-versions =
   "fallback"` only makes the resolver prefer compatible versions, which is not proof
   [RS-BIMP-E13]; do not add it to `.cargo/config.toml` as a fix (that is configuration the
   maintainer owns).

Cost: one manifest line and one lockfile restore. Assumption: the target crate's current
version is the version consumers will resolve; confirm with `cargo metadata --no-deps`.

## 7. Validation steps and expected behaviour

| Check | Command | Expected |
| --- | --- | --- |
| Lockfile stable | `cargo build -p codec --locked` | succeeds; no `Cargo.lock` change [RS-BIMP-E10] |
| Lock hunks explained | `git diff -- Cargo.lock` | empty, or every hunk maps to a manifest hunk |
| Consumer outside workspace | in `/<tmp>/consumer`: `cargo build --target-dir <tmp>/tgt` | succeeds with defaults; repeat with `default-features = false` |
| Declared MSRV | `cargo +1.70 build -p codec --locked` (and the consumer) | succeeds, or fails naming the dependency that needs a newer toolchain |
| Matrix rows | `--no-default-features`, `--features alloc`, `--all-features` where valid | each builds; invalid pairs fail at `compile_error!` [RS-BIMP-E09] |
| Package contents | `cargo package --list -p codec` | expected files only [RS-BIMP-E15] |
| Package build | `cargo package -p codec --locked` | extracted crate builds; no source modified by a build script |
| Negative probe | drop the `version` key again | `cargo package` fails, proving the check |

Reading a failure: a consumer-only failure means a workspace-relative assumption leaked (path,
inherited field, unlisted file). An MSRV-only failure means an API or dependency newer than the
promise. Limits: a build on one toolchain proves nothing about the next; passing `cargo check`
alone shows type-level success, so the matrix uses `build` for the rows above. No run here
establishes behaviour at runtime or on targets the machine cannot link.

## 8. Valid and ambiguous cases

- **Valid near-neighbour:** a binary-only workspace member with `publish = false` and no
  consumers outside the repo. The consumer probe is skipped; record that it was skipped and
  why.
- **Valid:** a lockfile hunk adding an optional dependency's entry after a new feature.
  The lockfile is resolved as if all features were on, so this follows from the manifest
  [RS-BIMP-E17].
- **Ambiguous:** the declared `rust-version` was never verified before this edit. The resolving
  fact: whether the maintainer's policy treats it as a tested promise [RS-BIMP-E12]. Run the
  MSRV row; if it fails on code you did not touch, report it as pre-existing and stop.
- **Ambiguous:** only one toolchain is available. The MSRV row is unverified; report it as
  unverified, do not substitute `--ignore-rust-version`.

## 9. Recovery implications

- Lockfile rollback is `git checkout -- Cargo.lock`, which restores the pre-edit resolution;
  redo the manifest edit with `--locked` [RS-BIMP-E10].
- Adding a `version` to a path dependency is compatible with in-workspace builds. A later
  version bump of `core-types` needs its own change; reconcile by re-running the matrix.
- If the MSRV check fails and the owner raises `rust-version`, that is a support-promise change
  that consumers on older toolchains feel first [RS-BIMP-E12]; forward repair is a separate,
  maintainer-owned release decision.
- Build scripts ran during every `cargo build` and `cargo package`; treat `target/` and the
  scratch consumer as untrusted output and leave them untracked [RS-BIMP-E14].

## 10. Sources and evidence limits

- `--locked`: [RS-BIMP-E10]. Lock file priority and re-resolution: [RS-BIMP-E16]. All-features
  lock resolution: [RS-BIMP-E17].
- `rust-version`, expectations, errors, `--ignore-rust-version`: [RS-BIMP-E12]. Resolver
  fallback: [RS-BIMP-E13]. Toolchain selection and `--target`: [RS-BIMP-E20]. Feature
  flags: [RS-BIMP-E09].
- Packaging behaviour: [RS-BIMP-E15]. Build-script execution: [RS-BIMP-E14].
- Not established by any source here: that a parent workspace claims a nested scratch crate
  (design judgment, the reason for a temp directory), how a given registry or mirror resolves
  versions, and the behaviour of the dependencies in the example (`wirefmt`, `core-types` are
  invented). Volatile: resolver defaults and `rust-version` handling change by Cargo release;
  re-check against the pinned toolchain.
