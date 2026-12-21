# Packet: writer topic guides and evidence ledgers (common spec)

Each writer skill lives at `skills/rust/<skill-id>/` and is exported alone: no link to a
sibling skill's files, every relative link resolves inside the skill. You write only
`references/<guide>.md` files and `references/evidence-ledger.md` for the skills you are
assigned. Generated files (SKILL.md, implementation-contract.md, host-policy.md,
metadata.json) are not yours; do not create or edit them.

## A guide (each at least 80 lines, at most ~190)

Exactly these ten headings, in this order, each followed by substantive text:

```
# <Title>
## 1. Failure this addresses      (affected actor, concrete loss, the misleading success signal)
## 2. Applicability               (Rust/std/Cargo version assumptions, target, features, deployment, trigger, exclusion)
## 3. Invariant                   (one property, its observable failure condition, the responsible owner)
## 4. Decision procedure          (ordered evidence checks, branches, stop conditions, missing evidence)
## 5. Defective case              (minimal synthetic snippet or diff in a ```rust block; name the failure mechanism)
## 6. Corrected approach          (change only the decisive property; cost; remaining assumptions)
## 7. Validation steps and expected behaviour   (reproducible local check, expected observation, how to read a failure, limits)
## 8. Valid and ambiguous cases   (a safe near-neighbour, and the one fact that resolves an ambiguous case)
## 9. Recovery implications       (containment, compatibility limits, rollback or forward repair, reconciliation)
## 10. Sources and evidence limits (claim IDs to the local ledger; volatile details; open questions)
```

These are WRITER guides: each must teach (a) how to apply the patch step by step in a
workspace (concrete edit steps), (b) how to detect a bad implementation (symptoms, a check
that fails on it), (c) how to verify the corrected one (commands and expected results).
Write for an agent that edits code and runs only `cargo test|fmt|clippy|check|build|tree|metadata`
and `git status|diff`. Never instruct committing, pushing, publishing, deploying, running a
live migration or contacting a live service.

No padding: no boilerplate paragraph repeated across guides, no generic safety sermon (the
skill's SKILL.md and generated contract carry safeguards). Two guides of one skill must not
restate the same decision procedure. Do not copy text from existing guides under
`skills/rust/*/references/`; you may read them to avoid overlap.

## The ledger

Format exactly like `skills/rust/rust-domain-api-correctness/references/evidence-ledger.md`
(read it): a short preamble, then the table `| ID | Claim | Source | Section | Retrieved | Status |`.
IDs `RS-<PREFIX>-E01`, `E02`, ... with the prefix assigned to your skill. Cite in guides as
`[RS-<PREFIX>-Exx]`. Every row must be cited by at least one guide in the same skill and every
citation must have a row (a gate checks both). Sources only on these allowlisted hosts/paths:
`https://doc.rust-lang.org/{reference,std,core,cargo,nomicon,edition-guide,rustc}/...`,
`https://docs.rs/{tokio,tokio-util,loom}/...`, `https://github.com/rust-lang/...`.
Anything else (serde, AWS, blogs, RustSec, fuzz book) may inform design but never enters the
ledger; label such content "design judgment" in the guide.

Verification: for every row, fetch the page yourself (WebFetch, or the web-fetch agent) and
confirm the section supports the claim as worded; record today's date 2026-12-18 as Retrieved
and `VERIFIED`. For Cargo behaviour also query Context7 (`/rust-lang/cargo`) one narrow
question at a time, and note requested versus served version in your report. If you cannot
verify a claim, drop it from the guide (or rephrase as design judgment) — never invent a
retrieval. Record what you could not verify.

Do NOT: edit any file outside the skill directories you are assigned; run npm, cargo in the
repository, git add/commit. Report: files written with line counts, every ledger row's
verification (URL fetched, passage found yes/no), Context7 library and versions, and anything
dropped.
