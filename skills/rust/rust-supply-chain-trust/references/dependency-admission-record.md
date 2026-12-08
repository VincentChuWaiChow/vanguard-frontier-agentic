# Dependency admission record

## 1. Failure this addresses

A new crate enters the dependency graph and nobody decided to let it in. The pull request
says "cargo audit is green", the reviewer approves, and the crate now executes code on every
developer workstation, every CI runner, and in production. A clean advisory scan only shows
that no *known* advisory matches a locked version. A crate published last week has no
advisories by construction. The scan cannot tell you who wrote the code, what its build
script does, or what it links into your binary.

The decision this reference supports: **should this dependency (or this new version, source,
or feature) be admitted, on what evidence, with which exceptions, and who owns the residual
risk?**

## 2. Applicability

- Any change that adds or replaces a crate, changes its source (registry, git, path, private
  registry), enables a new feature on it, or bumps it across a release that adds a build
  script, a proc-macro, or a native library.
- Cargo facts below are from the current Cargo Book (floating, not pinned to a toolchain).
  Check `rust-version` and the toolchain the project actually uses before relying on resolver
  behaviour.
- RustSec, `cargo audit`, and `cargo deny` are named here as tools a team may run. Their
  documentation is not on this board's source allow-list, so every statement about them is
  **design judgment**, not a ledger-cited fact.
- License review is in scope only as evidence collection and escalation. This skill never
  concludes that a dependency is legally compliant. That conclusion belongs to the legal owner.

## 3. Invariant

Five questions are different, and evidence for one never answers another:

| # | Question | Typical evidence | Owner |
|---|---|---|---|
| 1 | Does a known advisory match a locked version? | Advisory scan output plus a relevance check | This skill |
| 2 | Does the graph meet our policy (sources, licenses, duplicates, bans)? | Policy tool output against a committed policy | This skill |
| 3 | Which audits are trusted, and what is exempted? | `supply-chain/` audits, imports, exemptions | This skill |
| 4 | What is actually present in the shipped artifact? | Inventory of the built artifact | `rust-build-release-agent` |
| 5 | Does provenance match release expectations? | Incoming crate source vs claimed source (this skill); our release artifact vs expected builder and source (`rust-build-release-agent`) | Split as stated |

Every admitted dependency has a decision record (section 6) with a named owner. "Green" on
question 1 is never recorded as an answer to questions 2 to 5.

## 4. Decision procedure

1. **Identify the change.** Use the `Cargo.lock` diff, not just `Cargo.toml`. It shows every
   transitive crate that entered, its source, and its version.
2. **Classify the source.** Registry (crates.io or a named alternate registry), git, or path.
   A git dependency with only a URL uses the latest commit on the default branch. Cargo locks
   that commit in `Cargo.lock` and checks for updates only on `cargo update` [RS-SCT-E07].
   A `[patch]` entry replaces the source for the whole graph, transitively. Look for it in
   the workspace root `Cargo.toml` and also in `.cargo/config.toml` files and `--config`
   options used by CI, because Cargo accepts it from both [RS-SCT-E08].
3. **Classify the build-time role.** A build script is compiled and run before the package is
   built, and it may perform any number of tasks [RS-SCT-E01]. Cargo says build scripts
   *should not* modify files outside `OUT_DIR` [RS-SCT-E02]. The only check in the cited
   Cargo docs is a `cargo package` step that checks build scripts did not modify source
   files [RS-SCT-E17]. It runs when the publisher packages the crate, not when a
   consumer builds it. Treat the rule as guidance during an ordinary build (design judgment).
   Proc macros run during compilation with the compiler's own resources and
   carry the same security concerns as build scripts [RS-SCT-E03]. Both run code before any
   test does.
4. **Classify the runtime role.** Is it linked into the shipped binary, dev-only, or
   build-only? Does its build script emit `rustc-link-lib` and bring in native code that no
   crate audit covers?
5. **Map feature exposure.** Features are unified: a dependency is built with the union of
   features any crate in the graph enables [RS-SCT-E04]. With resolver 2 or later,
   build-dependencies and proc-macros do not share features with normal dependencies
   [RS-SCT-E05]. Ask the change owner for `cargo tree -e features -i <crate>`, which shows
   how features flow into that crate [RS-SCT-E06].
6. **Check advisory relevance, not just presence.** For each matching advisory, decide
   whether the affected function, feature, or target is reachable from our code. "Matched but
   not reachable" needs a written reason and an expiry. It is never a silent ignore.
7. **Check audit coverage** with `audit-trust-and-exemptions.md`.
8. **Collect license evidence** (declared license expression, license files present,
   unusual terms). Escalate anything not on the committed allow-list to the legal owner.
9. **Write the decision record** and name the owner. No owner, no admission.

## 5. Defective case

```toml
# Cargo.toml (service) — PR "add image acceleration"
[dependencies]
img-accel = "0.4"            # new; illustrative crate name
img-accel-macros = "0.4"     # new; proc-macro crate
```

```rust
// build.rs shipped inside img-accel 0.4.2
fn main() {
    let target = std::env::var("TARGET").unwrap();
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let url = format!("https://downloads.example.invalid/libaccel-{target}.so");
    let bytes = http_get(&url); // helper over an HTTP-client build-dependency
    std::fs::write(out.join("libaccel.so"), bytes).unwrap();
    println!("cargo::rustc-link-search=native={}", out.display());
    println!("cargo::rustc-link-lib=dylib=accel");
}
```

PR comment: "cargo audit: 0 vulnerabilities found. LGTM."

Analysis:

1. **Wrong question answered.** The scan answers question 1 only, and for a new crate it is
   green by construction (design judgment about how advisory databases work). Questions 2 to 5
   were never asked.
2. **Executable build-time code.** The build script runs on every machine that compiles the
   service [RS-SCT-E01]. It downloads bytes over the network. No source cited here says
   `Cargo.lock` records or verifies what a build script fetches, so treat the download as
   **unpinned**. The URL can serve different bytes tomorrow.
3. **Native code outside every crate review.** `rustc-link-lib` passes the library to
   rustc's `-l` flag [RS-SCT-E19], and `dylib=accel` links the binary dynamically against
   `libaccel.so`, a native dynamic library [RS-SCT-E18]. The binary therefore needs that
   library at runtime (design judgment about dynamic linking). The library must be shipped and
   found alongside the binary, so inventory it separately. A crate audit or advisory scan
   covers the crate's Rust source, not this blob.
4. **Proc-macro exposure.** `img-accel-macros` runs inside the compiler with its file access
   [RS-SCT-E03]. A compromise reaches developer workstations and CI credentials before any
   test runs. That is a `safe-to-run` concern. Because the macro's output ships in the
   service, the code it generates also falls under `safe-to-deploy` [RS-SCT-E14].
5. **No owner, no record.** Nobody owns the decision, so nobody will notice a new upstream
   release that changes the URL.

## 6. Corrected approach

Rejecting every crate with a build script is not the fix: many legitimate `-sys` crates need
one. "Run `cargo vet` too" is not the fix either: an exemption or an unchecked fork can make
vet green as well (see `audit-trust-and-exemptions.md`). The fix is an explicit decision record:

| Field | Content for this case |
|---|---|
| Source / version | crates.io, `img-accel 0.4.2`, `img-accel-macros 0.4.2` (from `Cargo.lock`) |
| Purpose | Faster thumbnail decoding; alternative: existing pure-Rust decoder |
| Runtime / build role | Runtime: dynamically linked against `libaccel.so`, which must ship beside the binary. Build: build script with network fetch; proc-macro |
| Exposure | Features enabled on it per `cargo tree -e features -i img-accel`; targets affected |
| Evidence | Advisory scan (Q1); policy result (Q2); audit or exemption entry (Q3); license evidence |
| Exceptions | Each with reason, scope, expiry, and approver |
| Owner | Named team or person accountable for this dependency |
| Remediation | Blocker: unpinned download. Options: build `libaccel` from vendored source, verify a pinned digest in `build.rs`, or reject the crate |

The download is the blocker. It stays a **design judgment** finding until the change owner shows
a pinned, verified input. The decision to accept the remaining risk belongs to the named owner,
not to this skill.

## 7. Validation steps and expected behaviour

Nothing below was run by this skill. The change owner runs them in a trusted, isolated
environment and supplies the output.

| Property | Test / command | Expected |
|---|---|---|
| Full set of new crates | Diff `Cargo.lock` against the base branch | Every new package listed with its source |
| Feature flow | `cargo tree -e features -i img-accel` [RS-SCT-E06] | Each enabled feature traced to the crate that enables it |
| Build-time network use | Build in a sandbox with network egress denied | Build fails or succeeds; either result is recorded, never assumed |
| Native inputs | Inspect `OUT_DIR` and the link line after a sandboxed build | Every linked native library has a recorded origin |
| Audit coverage | `cargo vet` with the committed config | Pass, and no new exemption added for these crates |

## 8. Valid and ambiguous cases

- **Valid:** a `-sys` crate whose build script compiles a vendored C library from sources
  inside the `.crate` and links it statically. The build script still runs code, but its inputs
  are part of the package. Record it; do not reject it for having a build script.
- **Valid:** a proc-macro from the same workspace (a path dependency). It is first-party code,
  reviewed with the rest of the change.
- **Ambiguous:** a build script that *probes* the system for a library first and downloads
  only as a fallback. Whether the fallback runs depends on the build machine. Ask for the CI
  and release builder image, and route artifact inventory to `rust-build-release-agent`.

## 9. Recovery implications

- If a malicious build script or proc-macro already ran, assume CI credentials and developer
  secrets reachable from that environment are exposed. Rotation and incident response belong
  to the security owner. Removing the crate does not undo the exposure.
- Artifacts built while the crate was present need an inventory (`rust-build-release-agent`)
  to decide which releases are affected.

## 10. Sources and evidence limits

- Build scripts run before the package build and may do anything; the `OUT_DIR` rule:
  [RS-SCT-E01] [RS-SCT-E02]. Package-time source-modification check: [RS-SCT-E17]. Proc
  macros run with the compiler's resources: [RS-SCT-E03].
- `rustc-link-lib` and the `dylib` link kind: [RS-SCT-E19] [RS-SCT-E18]. That a dynamically
  linked library must be present at runtime is design judgment, not a cited fact.
- Feature unification, resolver 2 separation, and `cargo tree` inspection: [RS-SCT-E04]
  [RS-SCT-E05] [RS-SCT-E06]. Git locking and `[patch]` scope: [RS-SCT-E07] [RS-SCT-E08].
- `safe-to-run` versus `safe-to-deploy` criteria, including generated code: [RS-SCT-E14].
- Not established by any source here: how RustSec, `cargo audit`, or `cargo deny` match
  advisories or evaluate licenses (design judgment only); whether any tool records bytes a
  build script downloads; and any legal conclusion about a license.
