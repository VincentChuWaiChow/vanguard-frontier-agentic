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
- Commands the writer runs: `cargo build|check|test|tree|metadata` and `git status|diff`, the
  ones its host policy allows. The consumer build, the declared-toolchain build
  (`cargo +<version>`, which needs rustup [RS-BIMP-E20]) and `cargo package` are outside that
  policy, and a consumer outside the workspace is a write outside it. The writer hands those
  checks to the owner as exact commands marked NOT RUN; it never builds a scratch or consumer
  crate inside the workspace instead, and never tries another route to the same command.
  `cargo package` extracts the crate and rebuilds it, which runs build scripts and proc macros
  [RS-BIMP-E15] [RS-BIMP-E14]; it stays local and nobody runs `cargo publish` from here.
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
4. **Check what a lone consumer gets, then hand over the consumer build.** Run
   `cargo build -p <crate> --locked`, with and without `--no-default-features`: building one
   package resolves only the features that package asks for, so it catches the failure that a
   workspace-wide build hides [RS-BIMP-E09]. Report it as a per-package build, not as the
   consumer build. Then write, for the owner, a consumer outside the repository tree (inside
   the tree a parent `[workspace]` can claim it; design judgment) that depends on the crate by
   path with the feature set a real user would use (sections 5 and 6 show the shapes), and the
   command that builds it with its own `--target-dir`. Mark it NOT RUN.
5. **Hand over the declared toolchain.** Write `cargo +<rust-version> build -p <crate> --locked`
   and the same for the consumer, for default and `--no-default-features`, as owner checks
   marked NOT RUN [RS-BIMP-E20] [RS-BIMP-E09]. When the owner runs them, a failure naming a
   dependency that needs a newer compiler means the lockfile or version requirement exceeds the
   MSRV; it is not silenced with `--ignore-rust-version`, which opts out of the guarantee being
   tested [RS-BIMP-E12].
6. **Explain the lockfile.** Run `git diff -- Cargo.lock`. For each changed package, record the
   manifest line that caused it. A manifest edit that no longer matches a locked version makes
   Cargo re-resolve and record the new version [RS-BIMP-E16]. An unrelated bump with no manifest
   cause means someone ran an update; reverse that hunk with Edit, using the `git diff` output
   as the record of the old lines (the host policy denies `git checkout`), then rebuild with
   `--locked`.
7. **Stop** when the MSRV build needs a dependency bump or a higher `rust-version`: both change
   the support promise [RS-BIMP-E12]. Report the failing package and the proposed values; do
   not apply them.
8. **Hand over the package check.** Write `cargo package --list -p <crate>`, which lists
   contents, and `cargo package -p <crate> --locked`, which rebuilds the extracted crate
   [RS-BIMP-E15], as owner checks marked NOT RUN. If they need the network, say so beside them.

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
2. Reverse the unexplained lockfile hunks (step 6) and redo only the necessary change with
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

| Check | Run by | Command | Expected |
| --- | --- | --- | --- |
| Lockfile stable | writer | `cargo build -p codec --locked` | succeeds; no `Cargo.lock` change [RS-BIMP-E10] |
| Lock hunks explained | writer | `git diff -- Cargo.lock` | empty, or every hunk maps to a manifest hunk |
| Matrix rows | writer | `cargo build -p codec` with `--no-default-features`, `--features alloc`, `--all-features` where valid | each builds; invalid pairs fail at `compile_error!` [RS-BIMP-E09] |
| Consumer outside workspace | owner | in `/<tmp>/consumer`: `cargo build --target-dir <tmp>/tgt` | succeeds with defaults; repeat with `default-features = false` |
| Declared MSRV | owner | `cargo +1.70 build -p codec --locked` (and the consumer) | succeeds, or fails naming the dependency that needs a newer toolchain |
| Package contents | owner | `cargo package --list -p codec` | expected files only [RS-BIMP-E15] |
| Package build | owner | `cargo package -p codec --locked` | extracted crate builds; no source modified by a build script |
| Negative probe | owner | drop the `version` key again | `cargo package` fails, proving the check |

The writer reports every owner row with its exact command and NOT RUN; it does not claim the
consumer, MSRV or packaging property until the owner's run comes back.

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
  fact: whether the maintainer's policy treats it as a tested promise [RS-BIMP-E12]. Hand the
  MSRV row to the owner; if their run fails on code you did not touch, it is pre-existing.
- **Ambiguous:** only one toolchain is available. The MSRV row is unverified; report it as
  unverified, do not substitute `--ignore-rust-version`.

## 9. Recovery implications

- Lockfile rollback restores the pre-edit resolution; the writer reverses its own hunks with
  Edit, and the owner can restore the file from version control. Redo the manifest edit with
  `--locked` [RS-BIMP-E10].
- Adding a `version` to a path dependency is compatible with in-workspace builds. A later
  version bump of `core-types` needs its own change; reconcile by re-running the matrix.
- If the MSRV check fails and the owner raises `rust-version`, that is a support-promise change
  that consumers on older toolchains feel first [RS-BIMP-E12]; forward repair is a separate,
  maintainer-owned release decision.
- Build scripts ran during every `cargo build` and `cargo package`; treat `target/` and the
  owner's consumer as untrusted output and leave them untracked [RS-BIMP-E14].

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
