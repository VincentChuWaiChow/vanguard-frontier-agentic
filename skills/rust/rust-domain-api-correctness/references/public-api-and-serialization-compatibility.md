# Public API and serialization compatibility

## 1. Failure this addresses

**Workspace compiles, consumer breaks.** A team adds a variant to a public enum and renames a
serialized field. In the same pull request they update every `match` and every test in the
workspace. CI is green, and they publish a minor release. The next day a downstream crate
fails to build after `cargo update`. A deployed service that was never rebuilt starts
rejecting events it cannot decode, and its retry queue grows. None of this could appear in the
workspace's own tests, because the contract that broke is the one with code the workspace
does not contain.

Decision supported: **is this change compatible for every external consumer, at both the
compile level and the wire level, and if not, what version, rollout order, and reader
behaviour make it safe?**

## 2. Applicability

- Any crate whose public API is used outside its own crate (published, vendored, or consumed by
  other workspaces), and any type whose serialized form crosses a process, storage, or version
  boundary.
- SemVer classifications come from the Cargo book's SemVer compatibility chapter. That chapter
  calls itself guidelines, not hard rules, and focuses mostly on changes that make a build
  fail. Runtime behaviour changes are left to maintainer judgment [RS-DOM-E11]. Wire
  compatibility is outside its scope entirely.
- Serialization-library behaviour (for example, how serde handles unknown variants or field
  aliases) is **not** on this board's source allowlist. Treat it as design judgment to be
  checked against the locked library version's own documentation.

## 3. Invariant

The proposed version number and rollout order are compatible with **every** consumer:

| Consumer | Must hold |
|---|---|
| Downstream crate on a `^` requirement | Builds unchanged after `cargo update`, or the release is a major version |
| Old reader, new data | Decodes new payloads, or no new payload is written until every reader is upgraded |
| New reader, old data | Decodes everything already stored or in flight |
| Stored data | Remains readable for its whole retention period |

## 4. Decision procedure

1. **List the external consumers**: dependents of the published crate, services that decode the
   format, stored data and its retention, and messages in flight during a deploy. Unlisted
   consumers are unknown, not absent.
2. **Classify each API change** with the Cargo SemVer chapter. Adding a variant to an enum
   without `#[non_exhaustive]` is major [RS-DOM-E08]. Renaming, moving, or removing a public
   item is major, and so is adding a public field to a struct whose fields are all public
   [RS-DOM-E10]. Adding `#[non_exhaustive]` to an existing enum, variant, or all-public struct
   is itself major [RS-DOM-E09]. For `0.y.z` versions, a change in `y` can be treated as major
   (Cargo treats only the left-most non-zero component as incompatible), and every `0.0.z`
   release is major [RS-DOM-E12].
3. **Do not trust in-crate tests for `#[non_exhaustive]`.** The attribute has no effect inside
   the defining crate. Outside it, a non_exhaustive struct or variant cannot be constructed by
   consumers, enum values like `PaymentStatus::Pending` still can, and a `match` on a
   non_exhaustive enum needs a wildcard arm [RS-DOM-E07]. Tests inside the crate never
   exercise the consumer's view.
4. **Classify each wire change** separately: added or removed variant, renamed field, changed
   tag, changed default. For each, state the behaviour of an old reader on new data and of a new
   reader on old data.
5. **Choose the rollout order.** Readers that tolerate the new form ship first. Writers start
   emitting it only after every reader is upgraded. Storage migrations come last.
6. **Pick the version** from the strictest classification across all changes.

## 5. Defective case

```rust
// crate billing-types 1.4.0, published to the internal registry
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus { Pending, Settled, Failed }

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentEvent {
    pub id: String,
    pub status: PaymentStatus,
    pub amount: u64,
}

// 1.5.0 (the change under review)
pub enum PaymentStatus { Pending, Settled, Failed, Disputed }   // new variant
pub struct PaymentEvent {
    pub id: String,
    pub status: PaymentStatus,
    #[serde(rename = "amount_cents")]
    pub amount: u64,
    pub currency: Currency,                                     // new public field
}
```

Analysis:

1. **Compile level, enum.** A downstream crate with an exhaustive `match` on `PaymentStatus`
   stops compiling once `cargo update` selects 1.5.0, because the `^1.4` requirement accepts
   it. Adding a variant without `#[non_exhaustive]` is major [RS-DOM-E08].
2. **Compile level, struct.** Every external struct literal `PaymentEvent { id, status,
   amount }` breaks, because a public field was added to an all-public struct [RS-DOM-E10].
3. **Why the workspace stayed green.** Every in-workspace `match` and literal was edited in the
   same pull request. No test compiles against the *previous* API, which is exactly what a
   consumer holds.
4. **Wire level.** An old reader receiving `"status": "disputed"` meets a variant it does not
   know. The default serde behaviour for a plain enum is believed to be a decode error, but that
   is **unverified on this board**: check the locked serde documentation. The renamed key
   `amount_cents` means an old reader finds no `amount` field. A new reader of stored 1.4 events
   finds no `amount_cents` and no `currency`.
5. **Version.** At least one change is major, so 1.5.0 is the wrong version.

## 6. Corrected approach

- **Version honestly.** Publish 2.0.0, or split the change so the minor release contains only
  additive, non-breaking parts.
- **Prepare for future variants.** Mark wire-facing enums `#[non_exhaustive]` when they are
  *introduced*, which is the mitigation the Cargo book names [RS-DOM-E08]. Adding it later is
  itself a major change [RS-DOM-E09], so do it in the same 2.0.0.
- **Make readers tolerant before writers change** (design judgment; confirm each mechanism in
  the locked serde docs). Give readers a catch-all for unknown variants. Have them accept both
  `amount` and `amount_cents`, and default `currency` only when the business owner states what
  a missing currency means. Deploy the readers. Then switch the writers.
- **Keep the old key on the wire** until every reader and every retained record is handled.
  Renaming the Rust field does not require renaming the wire key.
- Why the naive fix ("add a wildcard arm to our own matches") is not enough: it changes only
  code inside the workspace. Consumers and deployed readers stay broken.

## 7. Validation steps and expected behaviour

Nothing has been run. The change owner runs these in a trusted environment.

| Property | Test or command | Expected |
|---|---|---|
| Consumer still builds | A fixture crate **outside** the workspace that uses the previous release's API (exhaustive match, struct literal); `cargo update -p billing-types` then `cargo check` | Builds for a minor release; fails only when the release is declared major |
| SemVer lint | A semver-checking tool such as cargo-semver-checks (design judgment: not verified on this board) against the last published version | Reports the variant and field additions as major |
| Old reader, new data | Golden 2.0 payloads decoded by the tolerant reader release (and by the 1.4 build, to document its failure) | Tolerant reader decodes to the catch-all; the 1.4 build fails, so the rollout order must keep 2.0 payloads from reaching it |
| New reader, old data | Every stored 1.4 golden payload decoded by the 2.0 reader | Decodes, with `amount` and the defined `currency` default |
| Round trip | 2.0 write → 2.0 read for every variant | Lossless |

## 8. Valid and ambiguous cases

- **Valid:** a variant added to an enum that was `#[non_exhaustive]` from the start, together
  with tolerant readers already deployed. This is a minor change at the compile level, and the
  wire rollout is safe.
- **Valid:** a new private field on a struct that already has at least one private field. The
  Cargo book classifies this as minor [RS-DOM-E10]. Confirm the struct really has a private
  field before accepting the classification; on an all-public struct the same edit is major.
- **Ambiguous:** adding a method with a default body to a public trait. The Cargo book classes
  it as possibly breaking, because it can create a method-name ambiguity in a consumer
  [RS-DOM-E14]. Whether that matters depends on consumers you may not see. Report it as a
  judgment for the maintainer, with the consumer list attached.
- **Ambiguous:** a behaviour change with an identical signature, such as rounding mode or a
  default value. No compile check catches it, and the SemVer chapter leaves it to maintainer
  judgment [RS-DOM-E11]. Treat it as a contract change for every consumer who depends on the
  old behaviour.

## 9. Recovery implications

- If a breaking minor release is already out, publish a corrected compatible version first,
  then yank the broken one (a registry action for the release owner). Yanking only stops new
  resolutions from selecting it; existing lock files are not affected [RS-DOM-E15], so
  consumers that already locked it must be told directly.
- Payloads written by a new writer before the readers were upgraded may sit in dead-letter
  queues. Replay them after the reader fix, and reconcile any effects that were skipped.
- Stored records in the old form need a migration or a permanent tolerant reader for their
  retention period.

## 10. Sources and evidence limits

- Variant addition [RS-DOM-E08], adding `#[non_exhaustive]` later [RS-DOM-E09], public item and
  public field changes [RS-DOM-E10], `0.y.z` rules [RS-DOM-E12], defaulted trait items
  [RS-DOM-E14], and the chapter's build-focused scope [RS-DOM-E11] come from the Cargo SemVer
  chapter. Yank semantics: [RS-DOM-E15]. `#[non_exhaustive]` semantics come from the Reference: [RS-DOM-E07].
- No source on this board establishes serde's handling of unknown variants, aliases, or
  defaults, or any semver-checking tool's coverage. Those are design judgments to confirm
  against the locked versions' own documentation. Wire compatibility is not covered by Cargo
  SemVer at all.
