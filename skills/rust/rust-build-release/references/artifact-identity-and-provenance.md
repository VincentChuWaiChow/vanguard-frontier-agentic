# Artifact identity and provenance

## 1. Failure this addresses

A release artifact cannot be traced to what produced it, or it can be traced but the trace
proves less than claimed. A team says the build is reproducible because `Cargo.lock` is
committed, yet two builds differ. A verifier accepts provenance because its signature checks
out, without asking who built it, from which repository, with which parameters. A release
signed by the correct CI identity was driven by code a contributor controlled.

Decision supported: **for this release artifact, what links it to source, builder, and
parameters, and is each link verified against an expectation rather than just present?**
Incoming dependency provenance belongs to `rust-supply-chain-trust-agent`. Signing tooling
itself (keys, transparency logs, policy engines) belongs to the sigstore board.

## 2. Applicability

- Any binary, container layer, or `.crate` this project publishes, and the CI that builds it.
- SLSA facts come from SLSA spec v1.2. Cargo facts come from the current Cargo Book (floating).
- CI-provider behaviour (GitHub Actions triggers, cache scoping, token permissions) is
  **design judgment** here. No provider documentation is on this board's allow-list. Ask the
  change owner for the provider's own documentation when a conclusion depends on it.

## 3. Invariant

| Link | Question | Verified by |
|---|---|---|
| Artifact → digest | Is this the artifact the provenance describes? | Subject digest matches [RS-BLD-E13] |
| Digest → builder | Was it built by a builder we trust, at the level we require? | Builder id in the trusted builder map [RS-BLD-E13] |
| Builder → parameters | Did the build run the expected recipe? | `buildType` and `externalParameters` equal expected values; unrecognised parameters SHOULD fail (an ecosystem MAY ignore an approved list) [RS-BLD-E13] |
| Parameters → source | Was it built from the canonical repository, not a fork? | Source repository compared with the expected one [RS-BLD-E13] |
| Build inputs → artifact | Were all inputs pinned, including native ones? | Inventory of non-Cargo inputs; `Cargo.lock` covers Cargo dependencies only |
| Build authority | Could untrusted code influence the build or reach signing material? | Builder isolation and platform-secret handling [RS-BLD-E14]; the project's own signing credential by design judgment |

A valid signature establishes only that a trusted key signed the statement. Every other row
needs its own check.

## 4. Decision procedure

1. **Name the artifact and digest.** No digest, no identity.
2. **Verify provenance by all SLSA checks,** not only the signature: builder identity in the
   trusted map, envelope signature, subject digest, `predicateType`, expected `buildType` and
   `externalParameters`, and the canonical source repository [RS-BLD-E13].
3. **List the build inputs Cargo does not pin.** `--locked` asserts that resolved dependency
   versions match `Cargo.lock` [RS-BLD-E07]. Build scripts run arbitrary code before the
   package builds [RS-BLD-E08]. A `links` package's build script links a native library, and
   `-sys` crates often probe the build machine for it before building from source
   [RS-BLD-E10]. Toolchain version, builder image, system libraries, environment variables,
   and downloaded files are inputs outside the lockfile.
4. **Check incremental-build trust.** `rerun-if-changed` uses file modification times only.
   Without any `rerun-if` instruction, Cargo rescans the package. `OUT_DIR` persists across
   builds [RS-BLD-E09]. A release build that reuses a cache can carry stale or injected
   build-script output.
5. **Check build authority.** Who can trigger the release job? Does contributor-controlled code
   (build scripts, proc macros, test code, workflow files) or third-party CI steps (actions,
   plugins, orbs) run in the job that holds signing material? Is each third-party step
   referenced by an immutable identifier (full commit SHA or content digest) rather than a
   movable tag (design judgment)? Can untrusted runs write cache entries the release run
   restores? SLSA Build L3 requires that build-platform secrets such as the provenance signing key are not accessible
   to user-defined build steps, and that one build cannot influence another or poison a cache
   another build uses [RS-BLD-E14]. Keeping the project's own release-signing credential out of
   contributor-controlled steps is the same principle applied by design judgment; SLSA does not
   require it.
6. **Check package contents.** For a published crate, `cargo package --list` shows the files
   included. `cargo package` rebuilds the extracted `.crate` from a pristine state, and checks
   that build scripts did not modify sources [RS-BLD-E11]. The `.cargo_vcs_info.json` commit is
   not verified provenance [RS-BLD-E12].
7. **State the claim the evidence supports:** "traceable", "reproducible under stated
   inputs", or neither.

## 5. Defective case

**Scenario A — native inputs change, lockfile does not.** The service depends on a `-sys`
crate that links the system TLS library found on the builder. The CI image was rebuilt. The
release notes say "reproducible: Cargo.lock unchanged since 2.3.0". The 2.3.1 binary links a
different library version. `Cargo.lock` never described that input [RS-BLD-E10].

**Scenario B — valid signature, wrong builder.**

```text
signature: OK (key: release-signing)
builder.id: https://ci.example/self-hosted/runner-17      # not in the trusted map
externalParameters.source: https://git.example/someone/fork-of-service
externalParameters.workflow: release.yml
externalParameters.debug_shell: "true"                    # unrecognised
```

**Scenario C — expected signer, compromised build authority** (CI syntax illustrative):

```yaml
on: [push, pull_request]          # release job also runs for contributor PRs
jobs:
  release:
    steps:
      - uses: actions/cache@v4    # movable tag (deliberate defect, see 6 C); restores caches; scoping is provider-specific
        with: { path: target, key: cargo-${{ hashFiles('Cargo.lock') }} }
      - run: cargo build --release --locked   # runs every build.rs and proc macro
      - run: ./sign.sh target/release/svc     # signing credential in job environment
```

Analysis:

1. **A:** `--locked` asserted dependency versions, nothing more [RS-BLD-E07]. The native
   library changed outside Cargo. The reproducibility claim is rejected. The defensible claim is
   "same Cargo dependency graph".
2. **B:** the signature is valid, but the builder is not trusted, the source is a fork, and an
   unrecognised external parameter is present. Any one of these SHOULD fail verification
   [RS-BLD-E13]. Checking only the signature accepts the wrong build.
3. **C:** the signer is the expected identity, and the provenance would honestly describe this
   job. The primary failure is that the release job, holding the signing credential, runs for
   contributor PRs and for pushes to any branch, so contributor-controlled build scripts and
   proc macros run next to that credential [RS-BLD-E08]. Cache poisoning is conditional: if the
   provider lets untrusted runs write cache entries that the release run restores, injected
   `OUT_DIR` content persists into the release build [RS-BLD-E09]. Whether this YAML allows that
   depends on the provider's cache-scoping rules (design judgment; check the provider's own
   documentation). The release trust failures to name are: contributor-controlled code in the
   signing job; cache trust across trust levels; credential scope and lifetime; who generates
   provenance; and who may publish. SLSA Build L3's analogous platform guarantees are platform
   secrets inaccessible to user-defined steps, no cross-build influence, and no cache poisoning
   [RS-BLD-E14]; applying the same principle to the project's own signing credential is design
   judgment. L3 is also limited to ensuring a well-intentioned build runs securely
   [RS-BLD-E14]. Correct provenance for a malicious build is still correct provenance.

## 6. Corrected approach

Adding a second signature, or signing with a hardware key, does not help. The key was never
the weak link. Instead:

- **A:** record non-Cargo inputs (toolchain, builder image digest, system library versions) in
  the release record. Vendor or statically build native dependencies when reproducibility is
  promised. Otherwise, narrow the claim.
- **B:** verifiers apply every SLSA check with a committed expectation: trusted builder ids,
  canonical repository, expected `buildType`, and an allow-list of `externalParameters`
  [RS-BLD-E13].
- **C:** split building from signing and publishing. Release jobs run only on protected refs.
  The release build does not restore caches written by untrusted builds. Signing material is
  short-lived and unavailable to build steps. Provenance is generated by the platform, not by
  the build script. These are design judgments modelled on SLSA L3's platform requirements
  [RS-BLD-E14], which do not themselves cover the project's own signing credential.
  The CI owner implements them. The sigstore board owns signing-tool configuration.
- **C (third-party steps):** reference third-party CI steps and the builder image by immutable
  identifier (commit SHA or digest) and record them in the release record (builder image digest:
  see A). A movable tag lets whoever controls it change code that runs next to signing material
  (design judgment).

## 7. Validation steps and expected behaviour

Nothing was run by this skill. The release owner runs these in a trusted environment.

| Property | Test / command | Expected |
|---|---|---|
| Provenance fully verified | Verifier configured with expected builder, source, buildType, parameters | Scenario B's statement is rejected; a protected-ref release is accepted |
| Native input inventory | Compare builder image digests and linked library versions across two releases | Differences listed in the release record |
| Independent rebuild | Rebuild the tag on a clean builder with the recorded inputs, compare digests | Match, or the differing input is identified |
| Package contents | `cargo package --list` then `cargo package` [RS-BLD-E11] | Expected files only; clean build succeeds |
| PR cannot reach signing | Open a PR that edits `build.rs` to print environment names | Signing credential is absent from the PR job |

## 8. Valid and ambiguous cases

- **Valid:** a release whose record says "same dependency graph, builder image `sha256:...`,
  not bit-reproducible". That is a narrow, true claim. Accept it.
- **Valid:** a self-hosted builder that *is* in the trusted map, with a recorded level. The
  `self-hosted` label is not a defect in itself.
- **Ambiguous:** a release job triggered by tag push, where it is unknown who may push tags.
  Ask for the repository's ref protection settings. Until then, the publication authority is
  **unknown**.

## 9. Recovery implications

- If Scenario C was exploitable, every artifact signed by that identity since the PR/branch
  trigger, or any cross-trust cache write, was introduced is suspect. Revocation and key
  rotation belong to the signing owner (sigstore board). Rebuilding from a clean, isolated builder gives new artifacts to
  compare against.
- Consumers need the list of affected digests, not just versions.

## 10. Sources and evidence limits

- SLSA verification steps: [RS-BLD-E13]. SLSA L3 isolation, secrets, cache rules, and limits:
  [RS-BLD-E14].
- `--locked` scope: [RS-BLD-E07]. Build scripts, rebuild detection, `OUT_DIR`, and native
  linking: [RS-BLD-E08] [RS-BLD-E09] [RS-BLD-E10]. `cargo package` and VCS info: [RS-BLD-E11]
  [RS-BLD-E12].
- Not established by any source here: that Rust builds are bit-reproducible under any
  settings, CI provider trigger or cache semantics, or the security of any signing tool.
