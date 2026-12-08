# Audit trust and exemptions

## 1. Failure this addresses

`cargo vet` passes, and the team reads that as "every dependency has been reviewed". In fact
most crates were exempted on day one, a private fork is treated as trusted first-party code,
and audits imported from another organisation count as if the team had done them. The gate is
green because of what it was told to skip. Nobody can say which dependencies a human actually
reviewed.

Decision supported: **for each dependency, is the audit claim backed by a review we trust,
by an explicit and owned exemption, or by nothing — and is that visible to whoever accepts the
risk?** This skill reports trust gaps. It never certifies an audit it did not perform.

## 2. Applicability

- Projects using `cargo vet` (`supply-chain/config.toml`, `audits.toml`, `imports.lock`). The
  cargo-vet facts below come from Mozilla's current cargo-vet book (floating, not pinned to a
  cargo-vet release). Confirm the version the project runs.
- Also applies, as design judgment, to any audit or allow-list mechanism (for example a
  `cargo deny` configuration). Same question: what was skipped, and who decided?
- Forks via `[patch]`, git dependencies, path dependencies, and private registries are in
  scope, because they change what the audit tool enforces.

## 3. Invariant

Every crate in the resolved graph falls into exactly one row, and the review states which:

| Status | Meaning | What must be recorded |
|---|---|---|
| Audited by us | A per-version or delta audit entry in our `audits.toml` meets the required criteria | Auditor, criteria, version or delta |
| Wildcard audit | A `[[wildcard-audits.<crate>]]` entry certifies any version published by one crates.io account between `start` and `end`. It vouches for that publisher's release process, not for reviewed contents [RS-SCT-E20] | Who certified, the `user-id`, criteria, the `start`/`end` window, and why that release process is trusted |
| Audited by a trusted import | An imported audit meets the criteria | Who decided to trust that source, and when |
| Exempted | Used despite missing required audits [RS-SCT-E13] | Reason, owner, and a plan to reduce it |
| Trusted publisher | A `[[trusted.<crate>]]` entry in our `audits.toml` certifies releases by who published them, not by a code review [RS-SCT-E15] [RS-SCT-E16] | Who added the publisher, the crates.io `user-id`, criteria, and the `start`/`end` window |
| Requirement removed by policy | A `[policy]` entry sets `dependency-criteria` for this dependency to the empty set, so it needs no audit where that crate uses it [RS-SCT-E15] | Reason, owner, and scope; treat it like an exemption |
| Not auditable by the tool | Root, path, git, or non-crates.io registry node [RS-SCT-E12] | Who reviews it instead |

A green `cargo vet` run proves only that each crate falls into one of these rows. It does not
say which row, and only the two audit rows involve a code review. Wildcard audits,
trusted-publisher entries and policy-removed requirements do not: a wildcard audit covers
versions nobody has read yet [RS-SCT-E20]. Wildcard and trusted-publisher entries sit in our own
`audits.toml`, so a count of "entries in `audits.toml`" overstates what was reviewed unless they
are separated.

## 4. Decision procedure

1. **Count the exemptions and date them.** `cargo vet init` adds every existing dependency to
   the exemptions table instead of requiring audits [RS-SCT-E10] [RS-SCT-E11]. Separate the
   initial bulk from exemptions added later. A later exemption is a new risk decision and
   needs an owner and a reason in `notes`. Count `[[trusted.*]]` entries and empty
   `dependency-criteria` overrides the same way: neither involves reading the code
   [RS-SCT-E15] [RS-SCT-E16]. For each trusted publisher, record who added it and check that
   its `start`/`end` window is no wider than the decision behind it.
2. **Check the ratchet.** Ask whether `cargo vet suggest` is run and whether the exemption count
   is going down [RS-SCT-E11]. A count that only grows means audit debt is accumulating.
3. **Find non-auditable nodes.** cargo-vet enforces audits for crates.io dependencies.
   Root crates, path, git, and custom-registry dependencies are generally treated as trusted and
   non-auditable [RS-SCT-E12]. List every such node and name who reviews it instead.
4. **Check `audit-as-crates-io`.** If a first-party or forked crate has the same name and
   version as a crates.io crate, cargo-vet requires a policy entry. `true` brings it under audit
   enforcement. `false` declares it first-party and exempts it from audits [RS-SCT-E12]
   [RS-SCT-E13]. Setting `false` on a fork of third-party code is a trust decision. Treat it
   like an exemption.
5. **Check imports.** Audits from another organisation are fetched only after someone adds it
   to the trusted set [RS-SCT-E10]. Trust is not transitive [RS-SCT-E11]. Criteria the import
   does not map are discarded, and `exclude` can drop entries per crate [RS-SCT-E13]. Record
   who added each import and why.
6. **Check criteria fit.** Build-time crates (build scripts, proc-macros) need at least
   `safe-to-run`, and `safe-to-deploy` when they generate code that ships [RS-SCT-E14]. Runtime
   crates exposed to untrusted input need `safe-to-deploy`, which implies
   `safe-to-run`. Auditors are not required to do a full logic review [RS-SCT-E14].
7. **Check fork provenance.** For a git fork, find the pinned commit in `Cargo.lock`
   [RS-SCT-E07] and the diff against the upstream release it claims to track. A `[patch]`
   replaces the crate for the whole graph [RS-SCT-E08].
8. **Report gaps by row**, with owner and remediation. Never relabel an exemption as an audit.

## 5. Defective case

```toml
# Cargo.toml (workspace root)
[patch.crates-io]
fast-json = { git = "https://git.internal.example/forks/fast-json", branch = "perf" }

# supply-chain/config.toml
[imports.partner]
url = "https://audits.partner.example/audits.toml"

[policy.fast-json]
audit-as-crates-io = false          # added in the same PR as the patch

[[exemptions.chrono]]
version = "0.4.38"
criteria = "safe-to-deploy"         # one of 212 entries, most from `cargo vet init`

[[exemptions.img-accel]]
version = "0.4.2"
criteria = "safe-to-deploy"         # added last week, no notes
```

CI log: `Vetting Succeeded`. PR description: "all dependencies vetted".

Analysis:

1. **Green by exemption.** Most of the 212 entries came from `init`, which exempts existing
   dependencies to reach green quickly [RS-SCT-E10] [RS-SCT-E11]. "All dependencies vetted"
   is false. Most were never reviewed.
2. **New exemption without an owner.** `img-accel` was added after init, with no `notes`. It is
   a new crate admitted without review (see `dependency-admission-record.md`).
3. **Fork treated as first-party.** `fast-json` is now a git source. cargo-vet treats git nodes
   as trusted and non-auditable [RS-SCT-E12]. `audit-as-crates-io = false` confirms the opt-out.
   Third-party code, plus whatever the `perf` branch added, is now unreviewed. The patch
   applies across the whole graph [RS-SCT-E08].
4. **Floating branch.** `branch = "perf"` is locked to a commit only in `Cargo.lock`, and
   `cargo update` moves it [RS-SCT-E07]. A lockfile update can bring in new unreviewed code
   with no `Cargo.toml` change.
5. **Imported trust nobody owns.** The `partner` import makes their audits count for us
   [RS-SCT-E10]. Nobody recorded why that organisation's criteria match ours.

## 6. Corrected approach

Deleting the exemptions to force red is not the fix. It blocks every release without adding a
single review. Neither is setting `audit-as-crates-io = true` and immediately exempting the
fork: that only moves the gap. Instead:

- Report the gap table from section 3 with counts per row, and the post-init exemptions with
  their owners. That is the honest state.
- Fork: set `audit-as-crates-io = true` and audit the fork, starting from its diff against the
  upstream release, or record a named first-party reviewer for that diff. Pin `rev` rather than `branch`
  (design judgment), so moves show up as `Cargo.toml` diffs.
- Exemptions added after init require `notes`, an owner, and a target date. Ratchet with
  `cargo vet suggest` [RS-SCT-E11].
- Imports: record the decision, its owner, and the criteria mapping. Use `exclude` for crates
  whose imported audits you do not accept [RS-SCT-E13].

## 7. Validation steps and expected behaviour

Nothing was run by this skill. The change owner runs these and supplies the output.

| Property | Test / command | Expected |
|---|---|---|
| Exemption trend | Count `[[exemptions.*]]` at base and head | Not increased without an owned reason |
| Unreviewed certifications | Count `[[trusted.*]]` entries and empty `dependency-criteria` overrides at base and head [RS-SCT-E15] | Each new one has an owner, a reason, and (for publishers) a `start`/`end` window no wider than the decision behind it [RS-SCT-E16] |
| Non-auditable nodes | `Cargo.lock` sources that are git, path, or non-crates.io registry | Each has a named reviewer |
| Fork delta | Diff the locked fork commit against its upstream tag | Delta reviewed and recorded |
| Fork under audit | `cargo vet` after setting `audit-as-crates-io = true` | Fails until the delta is audited; never resolved by a new exemption alone |
| Import scope | Review `[imports]` and `imports.lock` diff | Every import has a recorded decision |

## 8. Valid and ambiguous cases

- **Valid:** a fresh `cargo vet init` with a large exemptions table, a written plan to
  ratchet, and no post-init exemptions without notes. That is an honest starting point.
- **Valid:** `audit-as-crates-io = false` for a crate that really is first-party and only
  shares a name by coincidence, with first-party review applied.
- **Ambiguous:** a crates.io release whose `.cargo_vcs_info.json` names a commit in the
  upstream repository. Cargo states that this provenance is not verified and the tarball may
  not match it [RS-SCT-E09]. The commit is a lead, not evidence. Audit the published source.

## 9. Recovery implications

- If an exempted or non-audited crate turns out to be malicious, every build since it entered
  is suspect. Find that window from `Cargo.lock` history. Then hand the list of affected
  releases to `rust-build-release-agent`.
- Revoking an import does not retract decisions already made on its audits. Re-run the review
  for the crates that relied on it.

## 10. Sources and evidence limits

- Init exemptions, explicit import trust, ratcheting, no transitive trust: [RS-SCT-E10]
  [RS-SCT-E11]. Non-auditable node classes and `audit-as-crates-io`: [RS-SCT-E12].
  Exemptions, policy, and import `exclude`: [RS-SCT-E13]. Criteria: [RS-SCT-E14].
  Trusted-publisher entries and `dependency-criteria` overrides: [RS-SCT-E15] [RS-SCT-E16].
  Wildcard audits certify a publisher account's releases, not reviewed contents: [RS-SCT-E20].
- Git locking and `[patch]` scope: [RS-SCT-E07] [RS-SCT-E08]. Unverified VCS info: [RS-SCT-E09].
- Not established by any source here: whether any specific audit was competent, the quality of
  a partner's review process, or behaviour of cargo-vet versions other than the current book.
  A passing `cargo vet` run is evidence about recorded entries, not proof of review.
