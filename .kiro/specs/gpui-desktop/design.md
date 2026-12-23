# Design Document: GPUI Desktop

## Overview

Status: APPROVED for task breakdown on 2026-11-10. The amendments made since (D6
exporter; D2 search matching and order; D3 client submission; D8 Linux XDG data
root; D9 stderr order) were re-approved on 2026-12-10, the D6 "Modes" amendment on
2026-12-11, the D1 three-crate packaging amendment on 2026-12-13 and the D1/D13
shared-workspace amendment on 2026-12-22 (record:
workflow state and tasks.md). This document is a technical proposal, not an implementation or proof
of native compatibility.

The user explicitly approved the revised requirements and authorized design.
Approved requirements SHA-256:
`490b95ba21dcf9d6ec6ca803586afd785f1803287c38f0193bed053701e31160`.
Those bytes are frozen; their earlier review-status prose predates the approval
record in the workflow state. Design approval and task breakdown were separate
later gates (see the status above). All requirements, including native Windows
and populated governance workflows, remain in scope. No application files were
changed in the design phase.

Share presentation-free domain logic through one `vfa-engine` crate
(`tools/vfa-engine`) consumed by `vfa-tui` and by a new native GPUI application,
`tools/vfa-desktop/`; neither application depends on the other. Existing scripts
remain authoritative. Do not introduce a server, RPC transport, browser shell,
cloud connector or additional business-rule implementation.

### Research and evidence

- Baseline source and limitations: [research.md](research.md). Important additional
  seams: `headless/reporter.rs:33,115` consumes `Cli`, which imports UI theme types
  (`cli.rs:25`); report serialization actually uses a `data` envelope and caller
  package version (`headless/reporter.rs:475–487`). Both must survive separation.
- Selected toolkit candidate: `gpui-kit = "=0.9.1"`, release commit
  [`39ab849a93b5f15507b969164d49891db8d5b470`](https://github.com/longbridge/gpui-kit/commit/39ab849a93b5f15507b969164d49891db8d5b470).
  The [release manifest](https://github.com/longbridge/gpui-kit/blob/39ab849a93b5f15507b969164d49891db8d5b470/crates/kit/Cargo.toml)
  declares `component`, `assets` defaults and separate `test-support`. Matching
  GPUI snapshots are `0.3.12`; optional GPUI Fast is not selected.
- Context7 and primary [task](https://gpui-kit.com/docs/task/) and
  [testing](https://gpui-kit.com/docs/test/) guides corroborate foreground entity
  ownership and interaction-test boundaries. Indexed/mutable documentation must
  not override the selected source revision. Its crate archive checksum remains
  unverified until registry resolution and lockfile capture.
- Tokio documentation retrieved through Context7 warns that started
  [`spawn_blocking` tasks cannot be aborted](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html).
  Moving a blocking operation off the UI thread is not a cancellation strategy.

GPUI/Tokio integration, native process ownership, packaging and throughput below
are architectural decisions that require prototypes. Upstream CI is not evidence
that this repository's application passes them.

## Architecture

### D1: Package boundary and compatibility

Exactly three Rust crates (amended 2026-12-13, superseding the feature-gated library
inside `vfa-tui`: Desktop must publish with loose coupling, and a dependency on
0.0.x `vfa-tui`, whose library carries no semver promise, would force lockstep
releases):

- `vfa-engine` (`tools/vfa-engine`, 0.1.0) is the single source of shared,
  presentation-free domain logic: models, errors, catalog/search, federation,
  policy, security, workspace, gates, subprocess, persistence and pure report
  services, with their tests, fixtures and shared contract cases. It has no GPUI,
  terminal or windowing dependency. Opt-in feature `report-cache` builds the
  legacy CLI cache writer; only the `vfa-tui` terminal feature enables it.
- `vfa-tui` keeps its published crate name, location, default behavior, binary,
  flags, report producer and release lifecycle. Default feature `terminal` enables
  optional ratatui, crossterm, terminal-light, clap and adapter-owned logging;
  `[[bin]]` requires it. It depends on `vfa-engine` by version and path and
  re-exports the engine modules under their previous public paths. Keep the
  existing `TuiError` name.
- `vfa-desktop` (0.1.0-alpha.1) is the GPUI application with its own toolchain,
  committed lockfile, CI and release lifecycle. It depends on `vfa-engine` with
  `default-features = false`, never on `vfa-tui`, and stays `publish = false`
  until its publication prerequisites, including `vfa-engine` on crates.io, are met.

Split `HeadlessReporter` orchestration into transport-neutral `ReportRequest` and
`ReportService`; retain its `Cli`-taking wrapper on default builds. Pass producer
name/version explicitly so the legacy report producer stays `vfa-tui`. The
operation journal's producer is `vfa-engine/<version>`; stores require only a
non-empty producer, so existing journals stay valid.

`vfa-engine` and `vfa-tui` share one virtual Cargo workspace rooted at
`tools/Cargo.toml`, not the repository root, with one lockfile (`tools/Cargo.lock`)
and one target directory (`tools/target/`). Amended 2026-12-22: the root was
`tools/vfa-tui/Cargo.toml`, where release-plz 0.4.3 and 0.5.0 failed on `vfa-engine`
because that crate lay outside the root; no crate moved. Desktop stays outside the
workspace (`exclude`). `cargo check`, `clippy` and `test` select both shared crates
when given the workspace manifest. Given one crate's own manifest they select only
that crate, so `cargo test` skips the other crate's tests.
Verify shared code under both resolved graphs; two lockfiles are deliberate
isolation, not proof of parity.

Desktop dependencies:

```toml
[dependencies]
gpui-kit = { version = "=0.9.1", default-features = false, features = ["component", "assets"] }
vfa-engine = { version = "0.1.0", path = "../vfa-engine", default-features = false }

[dev-dependencies]
gpui-kit = { version = "=0.9.1", default-features = false, features = ["component", "assets", "test-support"] }
```

Do not add standalone GPUI snapshots, Fast, shell, WebView, speech, profiler or
language-server/editor packages. Keep the consumer's test-support feature out of
normal release builds. The first `vfa-engine` release is published by hand from
reviewed, merged `develop` after `cargo publish --dry-run`. The stable release-plz
flow on `master` releases `vfa-engine` before `vfa-tui` (tag
`vfa-engine-v<version>`, no GitHub Release). Package assembly, semver and
dependency-closure checks remain required.

### D2: Data flow and ownership

```mermaid
flowchart LR
    T[Existing terminal and CLI adapters] --> C[Shared vfa_tui services]
    G[GPUI views on foreground thread] --> B[Typed command/result bridge]
    B --> C
    C --> L[Catalog and governance loaders]
    C --> J[Operation journal and legacy index services]
    C --> P[Owned native process backend]
    P --> N[Authoritative Node/Python helpers]
    C --> S[Immutable snapshots and operation events]
    S --> B
```

Existing module APIs remain the implementation of catalog, ranking, coverage,
drift, policy, dependency graphs and integrity. Add a thin `engine` module for
session/context coordination and typed operations, not a parallel domain model.
TUI/headless compatibility adapters call these same services; only presentation,
CLI serialization and the caller's existing persistence policy differ.

The session owns the active Catalog Checkout identity, source epoch, catalog
snapshot, trust grants, previews and operations. A context uses canonical path
plus native filesystem identity, not path text alone. Persist paths, never trust
grants or confirmation tokens. On startup validate the saved source without
executing it; invalid sources lead to the picker, not an implicit CWD fallback.

`CatalogStore::load/reload_file` remains authoritative. Publish immutable,
reference-counted snapshots after background loading; rebuild changed data/index
once per content revision, not on every paint. Data revisions advance on changed
content; a separate event sequence covers freshness/errors without pretending
unchanged bytes became a new content generation. Manual refresh and watcher
events use one reload path; deletion/read failure marks last-good data stale.

Search results carry checkout/source epoch, content revision and query request
sequence. Only a matching latest result can update the visible collection.
Selection is `(entity_kind, stable_id)`, never list index. Agent and skill
searches delegate to the existing search module and its provider/harness filter
intersection. Roles, MCP references, rules and integrity entries use one unranked
case-insensitive substring match over ID, name and summary (roles: label and
description; integrity: path and file name), ordered by case-insensitive ID then
exact ID. Roles and integrity entries carry no provider or harness, so an active
provider/harness filter excludes them. Empty/no-match/Unicode behavior follows
the approved requirements.

Source switching is rejected while any operation is queued, running or cancelling.
Otherwise it clears selections, previews and trust before loading a new context.
Obsolete data events may be discarded from the active view; operation/audit
events remain attached to their original context and are never silently dropped.

## Components and Interfaces

### D3: GPUI to Tokio runtime bridge

The GPUI application owns the native main thread and view entities. A dedicated
service host thread owns a long-lived multithread Tokio runtime with its I/O/time
drivers enabled. Existing asynchronous subprocess/persistence tasks start only
inside that runtime. The application receives a lightweight `EngineClient`; no
Tokio runtime is created per click and none is dropped in a GPUI callback.

Proposed API sketch; names are design interfaces, not currently compiled symbols:

```rust
struct EngineClient { /* bounded command sender; event subscriptions */ }
enum EngineCommand {
    SelectCheckout(CheckoutRequest), Search(SearchRequest), Refresh(ContextId),
    Scan(ScanRequest), VerifyIntegrity(ContextId), RunGate(GateRequest),
    PrepareExport(ExportRequest), ConfirmExport(PreviewId), Cancel(OperationId),
    ChangeRegistry(ConfirmedRegistryChange), BuildReport(ReportRequest),
    ExportReport(ConfirmedReportDestination), Shutdown(ShutdownChoice),
}
struct RequestTag { context: ContextId, data_revision: u64, request_seq: u64 }
```

Client submission never waits for queue space or for work (only, briefly, for
the engine's short registry critical sections) and reports `BUSY` for a full
normal-command queue. Cancellation/shutdown has an independent control path so
output/search traffic cannot starve it. Run at most one target-mutating job per
session; scans and searches use bounded workers. Coalesce obsolete searches,
never confirmations or terminal events. Completed state lives in the
engine/journal; a UI subscription can resynchronize after a dropped frame rather
than require an unbounded event log.

GPUI foreground tasks await runtime-neutral result/channel futures and apply
owned results to a weak view handle on the foreground. Keep subscription/task
handles in application state until explicit shutdown; no detached view mutations.
Parsing, hashing, scanning, formatting and SQLite calls stay off render/input.

Blocking scans check cooperative cancellation between files/workspaces. SQLite
work uses its owning worker with bounded busy wait and explicit interruption
where supported. A started blocking call is not deemed stopped because its future
was dropped. Closing with jobs offers Wait or Cancel; reaping/terminal evidence
and writer drain finish before the service runtime is joined off the UI thread.
Only after a shutdown acknowledgment does the window exit. A crash leaves pending
journal operations interrupted on restart, never replayed.

### D4: Native desktop presentation

Start with Kit's documented application/assets initialization and Root-wrapped
window entry point; verify exact imports on the pinned release during the first
compile probe. Root owns overlay/dialog/focus facilities. Application state is a
view model over engine snapshots, not `vfa_tui::App` or terminal widget state.

| View | Content and operations | Interaction contract |
| --- | --- | --- |
| Checkout picker/context bar | Selected canonical checkout, validity, freshness | Mouse/keyboard picker or editable path; never auto-trust |
| Catalog | Agents, skills, roles, providers, MCP references, rules; shared filters and details | Virtualized list/table, stable row IDs, editable no-match state, optional fields labeled unavailable |
| Relationships/integrity | Edges, missing references/cycles, verified/missing/mismatched assets | Selectable accessible lists/detail panels; no requirement for a bespoke graphical graph canvas |
| Workspaces/governance | Registry controls, coverage, drift, policy findings and input status | Real computed data, per-workspace provenance, explicit partial/not-configured states |
| Validation/jobs | Approved gates, full validation, redacted output, cancellation and terminal evidence | Run confirmation after trust, keyboard-accessible output/tail controls; no fake success |
| Export | Selection, platform, destination, authoritative plan/conflicts, confirmation | No default-confirm action; stale preview disabled; partial effects remain visible |
| Audit/reports/preferences | Persisted operation history, existing report projections, local theme/path settings | Confirm file writes/overwrites; system/light/dark, remembered non-secret preferences |

Use standard release-supported Kit controls instead of interactive custom `div`
widgets. Register stable IDs and accessible names explicitly; labels near inputs
are not assumed associations. Use action/key bindings for Enter/Escape/Tab and
platform primary modifiers, not injected text. Return focus to the invoking
control after a modal; a global quit key must not silently bypass active jobs.

Layouts scroll/reflow at 200% text/UI scale and 1280×800 logical pixels. Focus and
error/status meaning are visible without color alone. Standard native text
editing must preserve Unicode and composition; test OS IME/clipboard separately
from headless input simulation. Default appearance tracks the OS, with a persisted
override. No remote images, active catalog HTML, automatic links or embedded
WebView: ordinary catalog text remains inert and assets are bundled locally.

Selected-facility matrix for Kit `0.9.1` / GPUI snapshot `0.3.12`:

| Facility / selected release evidence | Linux X11 | Linux Wayland | macOS ARM64 | Windows x64 | Acceptance distinction |
| --- | --- | --- | --- | --- | --- |
| Native application/Root, `component` + `assets` in pinned Kit manifest | UNVERIFIED app | UNVERIFIED app | UNVERIFIED app | UNVERIFIED app | Compile bootstrap and real-window launch in V8/V10; manifest features alone prove no runtime behavior |
| Standard input/select/button and list/table controls; release-labeled component/testing guides | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Verify chosen component API, virtualization, keyboard and application effects in V8; no framework-level support inference |
| Dialog/focus/appearance facilities; release-labeled accessibility/testing guides | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | V8 tests modal scope/restoration, AT and 200% scaling in real windows |
| Kit `test-support` interaction harness, explicitly declared by pinned manifest | UNVERIFIED local | UNVERIFIED local | UNVERIFIED local | UNVERIFIED local | In-process event/state assertions, not packaged launch, native AT or pixels |
| Offscreen pixel renderer; live `0.3.12` testing guide | Documented WGPU; UNVERIFIED local | Documented WGPU; UNVERIFIED local | Documented Metal; UNVERIFIED local | Documented unavailable | Explicit renderer target plus native visual evidence; Windows skip is not PASS |
| Native AT/IME/clipboard and application shutdown | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Separate native tests; headless input metadata is not this evidence |
| Embedded WebView / GPUI Fast / JS shell | NOT SELECTED | NOT SELECTED | NOT SELECTED | NOT SELECTED | WebView's documented X11/XWayland limitation does not constrain the chosen no-WebView UI |

This is the current release-specific evidence/status record, not a certified
support matrix. Source-labeled guides must be reconciled with the pinned commit
during V10; unavailable source/API verification remains UNVERIFIED. Populate
actual component/test outcomes per backend rather than replace these cells with
the general “cross-platform” statement from upstream.

### D5: Execution provenance, trust and launch plans

Only typed requests reach execution. Resolve helper paths and read metadata
without spawning on browse. Missing helper information does not block catalog
use. A user-requested Preview/Run initiates trust/preflight; even version probes
are helper execution, not a hidden browse-time check.

For known operations build an `ExecutionManifest` over canonical checkout/native
identity, package.json and lockfile bytes, invoked script and recursively loaded
local code/config dependencies, and resolved runtime executable identities. For
validation include the package pipeline and every invoked validation/generator
script/config; for export include the exporter and modules/data it reads. Record
the inventoried path/hash list, not only a digest. Do not infer dependencies by
executing untrusted code. If a complete inventory cannot be established (dynamic
imports, external command configuration, mutable installed dependencies), mark
it incomplete and require execution-specific trust with that uncertainty; never
reuse it as a complete revision grant. Revalidate before every helper launch.

The session grant is for this manifest revision and disclosed operation effects,
not all future code at the same path. Changed identity or content invalidates it.
The trust dialog states that trusted helpers have the user's ordinary local
permissions, may write/read outside the GUI's display context and may use network
as disclosed. This is not a sandbox. No elevation, credentials, downloads or cloud
mutation is introduced by the application.

`ProgramSpec` uses a resolved executable plus `OsString` arguments, cwd and an
allowlisted/redacted environment. Validate identifiers/options separately from
native paths; Windows separators are not shell injection. Preserve native path
identity; reject unrepresentable JSON paths explicitly rather than lossy conversion.
Retain existing secret-variable filtering/redaction and sanitize control sequences
before presentation/persistence. This is pattern-based protection, not full DLP.

For all OSes launch installed Node plus an explicitly resolved `npm-cli.js` to run
an approved package script; do not construct `cmd /c`, PowerShell or shell strings
from UI/catalog text. Keep `npm run validate` pipeline order/semantics rather than
replacing it with an inferred parallel DAG. Trusted npm scripts may themselves
use their configured shell: disclose that execution, do not claim it is sandboxed.
Resolve/check `python3` required by this repository's scripts on Windows as a
separate prerequisite; do not silently rewrite script commands or install an alias.
If Node/npm CLI/Python cannot be resolved, present corrective settings/install
instructions without downloading anything. Explicit custom gate execution still
uses existing gate definitions, dependency rules and failure propagation.

### D6: Authoritative exporter plan and result contract

Extend `scripts/export-marketplace-agents.mjs` backward-compatibly. Existing flags,
textual dry-run and normal export behavior remain supported. One Node planning
function computes selection, destination mapping, companion skills and collisions;
both legacy execution and new planning/apply modes consume it. Rust never
recomputes export policy or path destinations.

Proposed additional modes: `--plan-json` and `--apply-plan <file>`. Their versioned
protocol is `vfa-export/1`. Precise flags/schema become a tested script contract,
not guessed stable upstream APIs. The plan includes source identity/manifest,
selection/platform/options, canonical destination, per-file source hashes,
destination identity/existence/hash expectations, create/overwrite/skip action,
transformation identity/options, expected final-content hashes, conflict reasons
and a digest over Node's defined canonical serialization.
Plans with unknown/invalid effects cannot be confirmed. Existing destination
without force is explicitly skipped or rejected according to the same exporter
rules, never represented as a write that did not occur.

Source bytes are not always final bytes: Codex currently rewrites skill paths
after copying (`scripts/export-marketplace-agents.mjs:432–442,665–668`). Extract a
single authoritative Node artifact renderer used by planning, apply and legacy
modes. It binds destination-dependent transformations and expected final bytes,
including encoding/newline/permission behavior, without a second Rust renderer.
Apply derives/verifies final bytes before writing them, avoiding an intermediate
unrewritten Codex file. V5 compares destination-dependent final content, not just
source-file hashes.

Prepare sequence:

1. User asks Preview; establish current execution trust and acknowledged audit
   start record before launching the dry-run helper.
2. Parse a bounded, versioned plan; validate source/context, all relative-path
   containment (path components split by the platform's own separators, so a
   backslash is a filename character on POSIX), canonical/native identities and
   protocol fields. A valid dry-run
   does not authorize apply. It performs no target writes, including lock files.
3. Show actual plan, conflicts, force/no-skills behavior and residual concurrency
   limits. Store plan/digest in app-private storage; mint a single-use preview ID.
4. Confirmation atomically consumes that preview ID; recheck current source,
   freshness, execution manifest, target parent chain and fingerprints. A changed
   request is rejected, never silently replanned then executed under old approval.
5. Commit the confirmation/start event and invoke apply exactly once for its
   operation ID. Node verifies plan schema/digest and recomputes the authoritative
   current plan before the first write; mismatch rejects without writing. Node
   reads the plan file through the links in its directory's path, resolved once
   as the destination root is (R15.4; on macOS `/tmp` and `/var/folders` are such
   links), after making the path absolute as text, so a `..` in it is applied to
   the text, as for `--repo`. It refuses a path that names no file in a directory
   (a root, or on Windows a share), and a plan file that is a link, a hard-linked
   alias or not a regular file; it never waits on a FIFO.

Before each file write Node verifies relevant source/destination state, uses the
verified final rendered bytes, and stops on detected changes. Apply emits ordered file
outcomes and a final summary as bounded JSON lines; unstructured diagnostics use
redacted stderr. The engine verifies paths/counts/terminal summary against the
approved plan and child exit status. Exit zero without a complete valid summary
is protocol failure, not verified full success. Oversized plan/result payloads
produce an explicit `PLAN_LIMIT`/`PROTOCOL_LIMIT` error, never truncation-as-success.
A plan binds each existing destination directory once, in one table
(`destination.directories`), rather than once per file. The root still appears in each
file's destination path, in each table entry at or below the root, in three header fields
(`root`, `requested`, `anchor.path`) and, for a Codex agent file, again in
`transformation.options.targetRoot`; without `--force` each conflict message carries it
once more, so a long root reaches the bound sooner. A full-install refresh with `--force`
fits at ordinary roots; the largest, Kiro with skills, is refused with
`PLAN_LIMIT: export plan exceeds 8 MiB.` from a root of about 199 characters. A full
refresh with skills but without `--force` lists one conflict per existing file. It exceeds
the bound from a root of about 86 to 90 characters on every platform, and on Kiro at any
ordinary root.
Before each file write, apply re-checks every bound directory and every directory it
has created, so its time grows with files times directories.

Protocol stdout is not lossy display text. The engine incrementally parses bounded
raw records before display dropping, control sanitization or redaction can alter
them. Validate version/sequence/paths/digests and retain observed effects in the
operation state/journal independently of the UI tail. Only derived display/audit
projections are redacted; protocol fields used for plan validation remain intact
inside the engine. Parser/framing buffers count toward the same 8 MiB raw-output
budget. On protocol overflow, loss or an evidence-path failure, stop the export,
continue safe draining/cleanup and report partial/unknown effects, retaining every
already validated outcome. Never continue writing while quietly discarding
authoritative outcome records or parse a truncated display tail as protocol.

No multi-file atomicity is promised. If cancelled, timed out, interrupted or
failed after any writes, show known completed paths and an explicit uncertain
remainder. An absent file outcome cannot prove no write occurred. No automatic
retry, deletion of existing target content or rollback. Any safe cleanup is limited
to that operation's own uncommitted temporary files; uncertain remnants are shown.
Preflight/per-write checks do not prevent a
malicious same-user actor racing filesystem changes; operators must not edit
inputs/targets concurrently under the approved concurrency boundary.

Legacy-mode differences from develop: textual dry-run and normal export keep
develop's flags, output lines, refusal texts and file modes, except as follows.

- **Selection**
  - `--agents` needs non-empty, unique ids. An empty, blank or duplicate id is refused as `--agents requires non-empty, unique comma-separated agent
    ids.` in every mode, after the ids are trimmed (`"A, A"` is refused too), and nothing is written. Develop dropped empty ids and refused an empty
    list as `No agents selected. Use --agents, --role, --provider, or --all.`. It exported a duplicate id twice: without `--force` it installed the
    first copy and refused the second, with `--force` it wrote the file twice and exited 0, and `--dry-run` listed it twice.
  - Only one selector form (`--agents`, `--role [--provider]`, `--provider [--all]` or `--all`) is accepted. Any other mix is refused as `Ambiguous
    selection: use --agents, --role [--provider], --provider [--all], or --all.`. Develop silently dropped a selector given beside another (`--agents`
    beside `--role`, `--provider` or `--all`, and `--all` beside `--role --provider`), and given `--role` with `--all` exported the role's agents with
    every skill in the catalog, which no accepted form selects. `--provider` with `--all` is accepted, as in develop.
  - An empty `--role` counts as given. Alone or with `--provider` it is refused as `Unknown role: "". Valid roles: ...`, and beside `--agents` or
    `--all` it is ambiguous. Develop ignored it.
  - The selector checks run while arguments are parsed, before the listing modes and the platform check. They also fail `--list`, `--list-roles` and
    `--list-providers` and replace develop's usage text and platform refusal, where develop exited 0 for the listing modes.
  - A role whose agent list repeats an id is refused as `Malformed role metadata: <role>` in an export, with `--force` and with `--dry-run`;
    `--list-roles` still exits 0. Develop exported the agent twice.
- **Checks before writing**
  - Every check runs while planning, before the first write, and `--dry-run` runs the same checks as an export, so an export refused while planning
    writes nothing. Develop, given `--force`, installed the agent and any earlier skill trees before refusing a link in a later one, and its
    `--dry-run --force` exited 0. A failure while writing, such as a raw `EACCES` creating a directory, still leaves the files written before it, as
    in develop.
  - `--plan-json` and `--apply-plan` check more: a role that names an agent id missing from the catalog is refused (`Role '<role>' references unknown
    agent id: <id>. Run npm run validate to check catalog integrity.`) even when `--provider` filters that id out, where an export and `--dry-run` go
    on as develop did. Without `--provider` every mode refuses it with that text, as develop did.
  - Agent metadata is checked as the catalog loads, so malformed or duplicate metadata (`Malformed agent metadata: <path>`, `Duplicate agent id in
    metadata.`) in an agent that was not selected also fails `--list`, `--list-roles`, `--list-providers`, `--dry-run` and every export. Develop
    exited 0, crashed only in `--list` (metadata that is an array, a number or has no id), or crashed in every mode with `Cannot read properties of
    null (reading 'id')` (metadata that is `null`). Agent metadata without `harness_variants` is still listed and skipped in a bulk export with
    develop's notice; `null`, an array or a scalar there is malformed. Agent metadata that is not valid JSON fails with the raw JSON error, as in develop.
  - Skill metadata is checked for every skill in the catalog whenever skills are bundled, so a skill `metadata.json` that is not a JSON object with a
    valid provider is refused as `Malformed skill metadata: <path>`, and two skills with one name as `Duplicate skill name: <name>`, even when neither
    skill is selected. Develop silently took the provider from the directory name and kept one of the two. `--no-skills` skips these checks, as it
    skipped the skill catalog in develop.
  - An unreadable `metadata.json`, or a skill directory the runner cannot search, fails `--dry-run` and every export that bundles skills with a raw
    `EACCES`, even when that skill is not selected. Develop exited 0. `--no-skills` and the listing modes are not affected.
  - A skill source file the runner cannot read fails while planning with a raw `EACCES` that names `open` and the file, `--dry-run` included, and
    nothing is written. Develop's `copyFileSync` failed with an `EACCES` that named `copyfile`, after it had written the agent and any earlier skills,
    and its `--dry-run` exited 0. A directory in a selected skill's tree that the runner cannot search, such as its `references/`, fails with a raw
    `EACCES` naming `scandir`, as develop's did, `--dry-run` included, but nothing is written where develop's export first wrote the agent and any
    earlier skills.
  - Develop's `--dry-run` checked only for existing destinations, so it exited 0 for a target the export then refused: a file or link in place of a
    destination directory (`Refusing to write file destination: path ancestor '<path>' is not a directory.`, `Refusing to write file destination:
    symbolic link ancestor '<path>' would redirect writes outside '<root>'. Remove the symlink and retry.`, and the same with `Refusing to write skill
    tree destination` for a skill tree), an unreadable skill source file, or a `--repo` below a directory the runner cannot search. The integrated
    `--dry-run` refuses these with the export's text. Below an unsearchable directory the raw `EACCES` names the `--repo` itself (`lstat '<repo>'`)
    where develop named `<repo>/.claude`.
  - Develop's `--dry-run --force` skipped develop's pre-write walk of skill trees and destinations, so it exited 0 for a link in a skill tree, a
    hard-linked destination, a directory, a FIFO, or an unreadable or write-only destination, which a real run refused or failed on. The integrated
    `--dry-run --force` refuses each of them.
- **Links and non-regular sources**
  - A link below a selected skill's directory keeps develop's text, `Refusing to copy symbolic link in skill tree: <path>`, in an export, `--dry-run`
    and `--plan-json`. Develop refused such a link at the skill's own `SKILL.md` or `metadata.json` or below them, in an export and in `--dry-run`;
    given `--force` it first wrote the agent and the skill's other files.
  - A link at a skill's own `SKILL.md` or `metadata.json` is refused as the skill catalog loads (`Refusing to read skill source: symbolic link
    <path>`, `Refusing to read skill metadata: symbolic link <path>`), and a FIFO there as `Refusing to read skill source: non-regular file <path>` or
    `Refusing to read skill metadata: non-regular file <path>`. This holds for every skill, selected or not, so it fails `--dry-run` and every export
    that bundles skills, where develop exited 0 for a skill it did not bundle and waited forever on a FIFO at any skill's `metadata.json`. For a
    selected skill's `SKILL.md` develop skipped a FIFO and wrote the other files. `--no-skills`, `--list` and `--list-roles` do not read skills.
  - A FIFO below the skill directory is refused as `Refusing non-regular file in skill tree: <path>`, where develop skipped it.
  - A linked `skills/<provider>` or `skills/<provider>/<skill>` directory is still skipped, as develop skipped it; `--plan-json` refuses it (`Refusing
    symbolic link in skill source: <path>`). A linked `skills` directory is refused by every export that bundles skills (`Refusing to read skill
    directory: symbolic link <path>`), where develop followed it.
  - A symlinked `agents/` is refused by every mode, the listing modes included (`Refusing to read source directory: symbolic link <path>`). A
    symlinked `catalog/` is refused by an export, `--dry-run`, `--no-skills`, a `--role` export and `--plan-json` (`Refusing to read source: symbolic
    link ancestor <path>`), and by `--list-roles` (`Refusing to read roles metadata: symbolic link ancestor <path>`); `--list` still exits 0. Develop
    followed each link.
  - A symlink anywhere under `agents/` is refused as the catalog loads (`Refusing symbolic link in source tree: <path>`), so one in an agent that was
    not selected also fails `--list`, `--list-roles`, `--list-providers`, `--dry-run` and every export, where develop exited 0 (a linked agent or
    provider directory silently dropped out of develop's `--list`).
  - A symlinked harness source of a selected agent is refused the same way, in `--dry-run` too (`Refusing to read source: symbolic link <path>` for a
    harness path outside `agents/`). Develop refused it only when it wrote (`Refusing to copy symbolic link as harness source: <path>`), after
    installing any agent before it; its `--dry-run` read through the link and exited 0.
  - A missing harness source is refused as `Missing source file: <path>` instead of a raw `ENOENT`; a dangling link as harness source gets the
    source-tree link refusal.
  - A harness source that is a FIFO or a directory is refused as `Refusing to read source: non-regular file <path>`, in `--dry-run` and `--no-skills`
    too. Develop waited forever on a FIFO, in `--dry-run` and `--no-skills` too, and failed on a directory with a raw `EISDIR`.
  - A link, FIFO or directory at `catalog/harness-profiles.json` is refused by every export (`Refusing to read source: symbolic link <path>` or
    `Refusing to read source: non-regular file <path>`); `--list` and `--list-roles` still exit 0. Develop followed a link, waited forever on a FIFO
    and crashed on a directory with an uncaught `EISDIR`, in the listing modes too.
  - A link, FIFO or directory at `catalog/install-roles.json` fails `--list-roles` and `--role` with `Refusing to read roles metadata: symbolic link
    <path>` or `Refusing to read roles metadata: non-regular file <path>`; `--agents` exports, `--dry-run`, `--no-skills` and `--list` are not
    affected. Develop followed a link, waited forever on a FIFO and failed on a directory with a raw `EISDIR`.
  - Under `--no-skills`, develop wrapped an error reading a harness source as `<agent> (<harness>): <error>. Nothing was written.`. The integrated
    exporter prints the error alone, as develop did without `--no-skills`; the wrapper stays only on the Kiro resource refusals.
- **Destination root**
  - A symlinked `--repo` is resolved once, so plan paths, refusals, the Codex `[[skills.config]]` path and the outside-the-working-directory warning
    (tested against the physical working directory) name the real root. Develop named the link as given.
  - The warning now appears or disappears for linked paths, not only changes its spelling: a `--repo` link inside the working directory that leads
    outside it warns, and a link spelling of a directory inside the working directory no longer warns.
  - The Codex path keeps the root as it is where develop's skill-reference rewrite also changed a segment of it spelling a bundled skill's catalog
    path after a space or other punctuation (`Team skills/rust/rust-maestro/repo` became `Team .codex/skills/rust-maestro/repo`).
  - On Linux and macOS the root is resolved by the C library's realpath, in the kernel's order, so a link whose target climbs with `..` out of another
    link names the directory develop wrote into; Windows keeps Node's own resolution (not run here).
  - A dangling link, at the root or above it, is refused as `Refusing to use destination root: '<link>' is a dangling symbolic link (its target does
    not exist). Remove or fix the symlink and retry.` instead of a raw `ENOENT`, `--dry-run` included, where develop's `--dry-run` exited 0.
  - A `--repo` that is a file, or a link to a file, or that has one above it, is refused as `Refusing to use destination root: non-directory path
    <file>`, naming the file (the link's target for a link). A link through a file or a link loop, at the root or above it, is refused as `Refusing to
    use destination root: '<link>' is a symbolic link through a non-directory. Remove or fix the symlink and retry.` or `Refusing to use destination
    root: '<link>' is a symbolic link loop. Remove or fix the symlink and retry.`. Develop failed with a raw `ENOTDIR` or `ELOOP`. Develop's
    `--dry-run` only checked whether each destination existed, so it exited 0 for each of them.
  - A link whose target's name is not valid UTF-8 (Linux allows one) is refused as `Refusing to use destination root: '<link>' leads to a directory
    whose path cannot be spelled as UTF-8 text, or it changed while it was resolved. Rename that directory or retry.`. A link to a directory whose
    full path is longer than the system allows is refused as `Refusing to use destination root: '<link>' leads to a directory whose full path is
    longer than this system allows. Use a shorter path and retry.`. Both refusals come in `--dry-run` too. Develop wrote through the link, and its
    `--dry-run` exited 0.
  - When the root cannot be resolved and lies outside the working directory, the two outside-root warning lines naming `--repo` as given come before
    the refusal, as they came before develop's plan lines.
  - The working directory, which is the default root and which the outside-root warning compares with, is resolved the same way when its spelling
    names it. For an ordinary working directory reached through a link this changes nothing: develop also used its physical path. A working directory
    whose full path is longer than the system allows fails with a raw `ERANGE`, as in develop, before any option is read, `--list` included.
  - Started in a directory whose name is not valid UTF-8, the exporter lists, and exports to another absolute `--repo`, as develop did, and the
    outside-root warning compares with the working directory as reported, as develop's did. That directory reads back with U+FFFD in its name, a
    spelling that names nothing, another directory or a link, so the default root and a relative `--repo` are refused with the UTF-8 refusal above
    (`Refusing to use destination root: '<path>' leads to a directory whose path cannot be spelled as UTF-8 text, ...`); develop wrote to whatever the
    spelling named, often a new directory beside the working directory. A relative `--apply-plan` path is spelled through the working directory too,
    so it is refused there with `PLAN_INVALID` (`Refusing to read approved plan: '<path>' leads to a directory whose path cannot be spelled as UTF-8
    text, ...`). A missing directory whose name holds U+FFFD, which is how a `--repo` whose name is not valid UTF-8 arrives, is refused in one line
    for the same reason; an existing file, directory or link of that spelling is resolved as any `--repo` is, because the exporter does not compare
    it with the raw bytes the user typed.
  - A working directory below a directory the runner cannot search fails `--dry-run` and every export with the raw `EACCES` that names it (`lstat
    '<path>'`), as a `--repo` there does, and `--list` still runs.
  - A `--repo` with a component longer than the longest file name the system allows fails with a raw `ENAMETOOLONG`, `--dry-run` included, where
    develop's `--dry-run` exited 0. The message names the over-long path itself (`lstat '<repo>'`), where develop's export named `<repo>/.claude` below it.
- **Destinations**
  - A directory or FIFO at a file destination is refused as a non-regular file (`Refusing to write file destination: non-regular file <path>` for an
    agent, `Refusing to write skill tree destination: non-regular file <path>` for a skill file) in every mode, with nothing written. Develop listed
    it among the collisions without `--force`; with `--force` it failed on a directory with a raw `EISDIR` (naming `open` for an agent and `copyfile`
    for a skill file) or waited forever on the FIFO, after the agent had been written when the file was a skill file.
  - A link at a destination from the start is refused with `Refusing to write to symbolic link destination: <path>. Remove the symlink and retry.`
    (`... destination in skill tree: <path>. ...` for a skill file), instead of the collision list without `--force`. Develop, given the same file from the
    start, listed any existing destination among the collisions without `--force` (`Refusing to install: <N> destination(s) already exist and --force was not given.
    Nothing was written.`), and with `--force` refused only a link, failed on a directory with a raw `EISDIR`, waited forever on a FIFO and wrote
    through a hard link to both names; its skill-file failures came after the agent file had been written.
  - A hard-linked destination is refused as `Destination collision: aliased hard-link file <path>` with and without `--force` and with `--dry-run
    --force`. Develop without `--force` listed it among the collisions; with `--force` it wrote through the link to both names, and its `--dry-run
    --force` exited 0.
  - A regular file at a destination gives the same collision list as develop without `--force` and is overwritten with `--force`.
  - Planning reads every existing destination to bind its content, so one the runner cannot read fails with a raw `EACCES` where develop listed it
    among the collisions without `--force`; with `--force` develop overwrote a write-only file, giving a skill file its source mode, and failed on an
    unreadable, unwritable one with a raw `EACCES` that names `open` for an agent and `copyfile` for a skill file. The integrated exporter fails with
    `EACCES: permission denied, open '<path>'` in every mode, `--dry-run` included, writes nothing and leaves the file unchanged.
  - A skill file that cannot be opened for writing fails with an `EACCES` that names `open` where develop's named `copyfile`; the agent is written
    first on both sides.
  - When an existing destination meets another conflict, that conflict's text replaces the collision list; only the first problem in plan order is
    reported. Develop listed the odd file among the collisions.
  - A destination that changes between planning and its write-time check is refused before it is written: a link with develop's link refusal, a
    directory or FIFO as a non-regular file, a hard link as an aliased hard-link collision, and a regular file that appears, changes or goes as
    changed. After that check, the re-check before the open still refuses a link, directory or FIFO. Nothing after the check catches a new hard link,
    a change or a removal under `--force`: the file is written through the link to both names, overwritten or recreated, and the run exits 0. In the
    instant before the open, a link fails with a raw `ELOOP`, a directory with a raw `EISDIR`, and a FIFO is waited on forever. A file planned as new
    fails with a raw `EEXIST` whatever appears there.
- **Escaping**
  - A `--role` value outside the role-id pattern is shown JSON-quoted, with every character outside printable ASCII escaped, and stderr shows every
    other control character except tab and newline, and every bidirectional formatting character, as `\uXXXX`, so a path reached through a link cannot
    put terminal escapes on screen; develop printed them raw.
  - A newline in a name still ends the line, so a name can imitate a message line, and a backslash is shown as it is, so an escape cannot be told from
    the same six characters in a name. Develop printed both raw.
- **Usage**
  - The usage text adds the `--apply-plan` and `--plan-json` lines, and a near miss of either flag gets develop's `Did you mean` line naming it.
    Develop gave `Unknown option '<flag>'` and the usage text, with no suggestion.
- **Modes**
  - An overwritten agent file keeps its mode without setuid/setgid bits. Where the write leaves one (a runner with `CAP_FSETID`, or setgid without
    group-execute written by a member of the file's group), develop kept the bit. Removing it is an fchmod, which needs the file's owner or
    `CAP_FOWNER`. A runner with neither, such as a group member writing a setgid file or root with `CAP_FOWNER` dropped, writes the new bytes, keeps
    the bit and stops with a raw `EPERM: operation not permitted, fchmod` before any later file, where develop wrote everything and exited 0. A runner
    that owns the file or holds `CAP_FOWNER`, root included, gets the bit removed and exits 0 where develop kept it.
  - A skill file is chmodded only when its mode differs from its source's. One the runner may write but neither owns nor holds `CAP_FOWNER` for is
    overwritten when the modes match. Otherwise it gets the new bytes, then fails with `EPERM: operation not permitted, fchmod` before any later file.
    Develop's `copyFileSync` failed with `EPERM: operation not permitted, copyfile` either way, when it copied the source's timestamps, and removed
    the truncated file. A runner that owns the file or holds `CAP_FOWNER`, root included, gets the source's mode and exits 0 on both sides.
  - Develop also gave a created or overwritten skill file the source's owner and group (as root); the integrated
    exporter leaves a created file owned by the runner and keeps an overwritten file's own owner and group.
  - A new agent file is created as develop created it: opened with mode 0o666, which the umask or the directory's default ACL narrows, and never
    chmodded.
  - An approved plan records 0o666 less the previewing umask. `--apply-plan` creates a new file (agent or skill, not on Windows) with that mode under
    umask 0 for that one `open`, so its own umask never narrows it. A directory's default ACL can still narrow it, because the kernel then applies the
    ACL in place of the umask, and the planner cannot read ACLs. Reaching the recorded mode would then take an fchmod that sets the ACL mask and other
    entry from the mode, widening named users, groups and others beyond what the ACL gave. So when the created file's permission bits differ from the
    recorded mode, the run refuses before writing any content: it leaves the empty file in place with the ACL's mode, names the file and both modes
    on stderr, and stops with `WRITE_FAILED`, the failed index and `uncertain: true` (R8.7). A later apply of the same plan is `PLAN_STALE`.
  - An approved plan never widens an existing file either. An overwritten agent file records and keeps its own mode. A skill overwrite records
    its source's mode, and where that mode adds a permission bit the existing file lacks, an fchmod to it would also set an access ACL's mask and
    other entry from the mode. So `--apply-plan` refuses such an overwrite before opening the file: its bytes, mode and ACL stay as they were,
    stderr names it with both modes and the added bits, and the run stops with `WRITE_FAILED` as above. A skill overwrite whose source mode keeps
    or narrows the existing mode still takes the source mode. This also refuses a plain widening with no ACL, such as a 0o644 destination of a
    0o755 skill script; a legacy run, which keeps develop's `copyFileSync` modes, still widens it. (Both bullets amended 2026-12-11 by the owner's
    A9 decision and the owner-account review of `4f207681`; before that, `--apply-plan` set the recorded mode with fchmod on a created file under
    a default ACL and on a skill overwrite, and could widen either.)
  - No file gets its source's setuid or setgid bit, since a plan mode is at most 0o1777. Develop's `copyFileSync` gave a skill file its source's
    setuid and setgid bits.
- **Limits**
  - Size and count limits refuse before any write, in an export and in `--dry-run`: a source file over 64 MiB (`PLAN_LIMIT: source file exceeds 64
    MiB: <path>`), an existing destination over 256 MiB (`PLAN_LIMIT: destination file exceeds 256 MiB: <path>`, even with `--force`, and in place of
    the collision list without it), rendered output over 256 MiB in all (`PLAN_LIMIT: rendered artifacts exceed 256 MiB.`) and more than 10000 files
    (`PLAN_LIMIT: export exceeds 10000 files.`). Develop wrote or overwrote each of them. A catalog of more than 10000 source inputs, such as agent
    metadata files, fails every mode, `--list` included, with `PLAN_LIMIT: source manifest exceeds 10000 inputs.`, where develop listed and exported
    it. The real catalog fits.
- Probed on Linux only; Windows and macOS were not run.

### D7: Native jobs, process ownership and output bounds

`ProcessBackend` accepts `ProgramSpec`, timeout and operation ID; it exposes
separate bounded output, reliable status and cancellation paths. `OperationRecord`
owns all native handles until cleanup is observed. Exactly one terminal execution
outcome is selected by an engine state transition; exit/cancel/timeout races
cannot each produce a terminal record. Once terminal, later notifications update
cleanup/evidence diagnostics, not a second outcome. Child exit alone is not tree
cleanup; cleanup failures are errors, not successful cancellation.

| Backend | Ownership and cleanup design | Required feasibility probe |
| --- | --- | --- |
| Linux/macOS | Reuse Tokio spawning with an owned process group; TERM, bounded grace, then KILL; wait for root and observe remaining owned descendants. Never signal an unrelated reused PID | Parent/child/grandchild, root-exits-first, repeated cancel, timeout, detached-descendant/cleanup-failure detection; no required cleanup assertion may be silently skipped |
| Windows | Native backend owns a kill-on-close Job Object with breakaway disabled and process/pipe handles. Use a create-in-job facility where available, otherwise suspended-create/assign/resume with failure cleanup. Do not assume direct-child kill or a plain Tokio Child covers descendants | Required native MSVC probe under normal and inherited job contexts, assignment failure, root-exits-first, Unicode argv, process creation crash window and handle/pipe cleanup |

Windows design is grounded in Microsoft's
[Job Object documentation](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects).
An OS-specific launcher may use native handles and dedicated I/O workers rather
than pretending it can manufacture a Tokio Child from unsupported raw handles.
Verify API/binding versions before implementation. A backend unable to meet
R9.3/R14.4 blocks target acceptance; feature disablement or WSL is not a substitute.
Unix process groups are not containment against deliberately escaping helpers;
the detached-descendant probe must establish the supported helper contract or
identify the missing process-ownership mechanism before the target can pass.

Read both pipes continuously in fixed-size byte chunks, never `lines()` with an
unbounded partial line. Enforce one per-job 8 MiB raw-output budget across reader
buffers, queued chunks and display tail. Reserve room for both streams; truncate
individual display records at a UTF-8 boundary, emit dropped-byte/line counters,
and continue draining when the UI is slow. Protocol parsing precedes this display
path as specified in D6. Redaction uses bounded recognizer state, not merely a
fixed overlapping text window: recognized PEM/key spans suppress content until
their ending delimiter, including across lines, arbitrarily long spans, EOF or
cancellation. Finite patterns retain only bounded unresolved prefixes; oversized
ambiguous candidates are conservatively suppressed/truncated with a marker until
a delimiter rather than emit possible credential bytes to stay under the cap.
Do not buffer an entire secret awaiting its closing marker. Tests include secrets
longer than the carry size, multiline/unterminated PEM and boundary-split tokens.
Persist bounded redacted excerpts, not an unbounded raw log. Terminal/status
events never share a lossy output queue. UI rendering processes bounded batches
per frame, preserving cancellation/navigation latency under output pressure.

### D8: Operation evidence and safe persistence

Preserve existing legacy index/audit schemas, paths and report side effects for
the TUI/headless compatibility adapter. Do not silently migrate, import, reset or
prune existing user databases just to launch Desktop. Desktop has its own per-user
profile and a new `operations.sqlite` journal; existing catalog/index services can
use a separate Desktop-local legacy-format index. Both are shared engine services,
not GUI calculations. An explicit user-supplied legacy path is not permission to
replace it with the new journal schema.

Use OS per-user configuration/data APIs (XDG on Linux: an absolute
`XDG_DATA_HOME`, otherwise `$HOME/.local/share` as the XDG Base Directory
specification defines, when `HOME` is the effective user's existing directory;
Application Support on macOS; appropriate AppData locations on Windows). No
`HOME`/`/tmp` fallback when a private data root cannot be established: `HOME`
itself, a temporary directory or an in-memory profile never stands in for it.
Browse remains available without the journal; helper execution/writes are
disabled until required audit access works.

Before recovery, opening a writer or updating profile/preferences, acquire an
OS-backed exclusive owner lock for the canonical Desktop profile. Keep its handle
for the entire session; a PID file is not ownership proof. A second instance
cannot recover/mark interrupted jobs owned by the live first instance: it reports
the busy profile and remains browse/read-only or selects another explicit profile.
Only after exclusive ownership is established and the former owner's OS lock is
released may startup classify that profile's persisted nonterminal records as
interrupted. Events record the owning session ID. All new journal writers honor
this lock; it is not protection against a malicious same-user database editor.
Do not unlink/recreate an active lock file and accidentally create two owners.

The new `OperationJournal` uses an application/schema identity distinct from the
legacy v4 index and forward-only, transactional migrations. Proposed initial data:

| Table | Key / content | Invariant |
| --- | --- | --- |
| journal_meta | Application ID, schema version, producer | Refuse foreign/newer schema; never reset data |
| operations | Unique operation ID, kind, source/destination identity, manifest/preview digest, current projection | One action instance; no restart replay |
| operation_events | Unique `(operation_id, sequence)`, event kind, observed time, bounded redacted payload | Retry-idempotent evidence; append order established by writer |

The single writer owns its SQLite connection on a dedicated worker. A mutation
reply contains `Result<CommitReceipt, JournalError>` and is sent only after SQL
execution and COMMIT succeed. Enqueue/Flush is not durable acknowledgment. Begin
execution only after the start/confirmation event is committed. Use a transaction
for event insert and projection update; duplicate sequence with different payload
is a conflict, not a successful retry. Do not reuse the legacy writer's ignored
SQL-result behavior. Existing legacy chain data is preserved; no new immutable or
tamper-proof claim is made about either store.

Observed execution outcome and evidence status are independent. If a terminal
commit fails after a known child success, UI shows `SUCCEEDED` plus audit `FAILED`
and evidence-incomplete warning, not `INTERRUPTED`. Block new helper executions/
writes; allow browsing, cleanup and evidence recovery. Keep pending events for
currently admitted jobs bounded; retry only those event writes with the same IDs.
Permanent foreign-schema/invalid-data errors require operator correction, not a
retry loop. If the app dies before pending terminal evidence is saved, next
startup classifies persisted nonterminal operations interrupted/unknown-effects;
it cannot reconstruct an unrecorded success or re-execute the action.

Registry/preferences/report writes use explicit confirmations as required, safe
write-to-temp/rename where appropriate, and operation evidence. Report-file and
audit-file destinations include overwrite behavior. No retention/deletion policy
or destructive migration is introduced. Query APIs return errors/status rather
than silently convert a locked/corrupt store into an empty healthy result.

### D9: Governance and report services

Reuse registry/scanner, CoverageEngine, drift detection, PolicyEngine, dependency
graph and integrity implementations. Each result carries workspace/source/input
provenance, scan revision and per-input status. Unregistered registry is
`NOT_CONFIGURED`; missing policy configuration is likewise `NOT_CONFIGURED` for
policy only; invalid/unreadable policy is `UNAVAILABLE`. Neither is zero violations.
Successful empty findings remain `CURRENT` with an empty result, not a failed load.

Mixed-success aggregation is explicitly `PARTIAL`, with expected/successful input
counts and every exclusion reason. Scores apply only to their named successful
subset; do not display a complete-health score over missing inputs. Catalog,
workspace or policy changes invalidate dependent governance snapshots. Last-good
data stays visible as `STALE`, with original provenance, until recomputed. No
coverage, violations, audit or settings view is backed by placeholder collections.

`ReportRequest` contains report type/format, explicit registry/policy/index paths,
workspace selection and caller producer identity. `ReportService` returns owned
report data and quality/provenance, without printing, reading Cli or installing a
global tracing subscriber. The legacy wrapper preserves actual executable JSON
`data` envelopes, stdout/stderr, flags, producer version, exit codes and documented
persistence side effects. One stderr difference is known: the wrapper prints its
`[vfa-tui]` diagnostics after `ReportService` returns, in their original relative
order, so tracing warnings emitted during the scan now come before them. Desktop
renders the same report calculations with quality annotations. Its new export
envelope is explicitly versioned and distinct from existing CLI output; it wraps
the existing report payload plus status and provenance, never silently changes
the legacy machine-readable schema.

## Data Models

### D10: Typed contracts and state transitions

Reuse existing serde models and strict unknown-field behavior. New DTOs are
engine-owned, with no GPUI entities, terminal geometry, Cli or UI theme objects.
Sketch of additional contracts:

```rust
struct ContextId { checkout: CheckoutIdentity, epoch: u64 }
struct Snapshot<T> { context: ContextId, revision: u64, data: T, quality: Quality }
struct Quality { status: DataStatus, observed_at: String, issues: Vec<InputIssue> }
struct ExportPreview { id: PreviewId, plan_digest: String, context: ContextId }
struct OperationRecord {
    id: OperationId, context: ContextId, state: OperationState,
    evidence: AuditPersistenceStatus, effects: EffectsKnowledge,
}
enum EffectsKnowledge { NoneVerified, KnownPaths(Vec<Effect>), PotentiallyPartial }
```

- `LOADING`, `CURRENT`, `EMPTY`, `PARTIAL`, `STALE`, `UNAVAILABLE`,
  `NOT_CONFIGURED` are data states, never process outcomes. A result also records
  source hashes and input issues; clocks describe observations, not cache validity.
- Operations progress `QUEUED → RUNNING → [CANCELLING] → terminal`. Preflight or
  audit rejection may fail from queued without spawning. Cancellation requested
  before child launch means no launch. The controller serializes competing events.
- Terminal outcomes are exactly those in requirements. An already observed exit
  outcome wins over a late cancel request; cancellation/timeout is only confirmed
  after cleanup. Unobserved completion on restart is interrupted.
- Preview IDs/confirmations are session-local, single use and not rehydrated after
  restart. An operation ID persists; duplicate delivery cannot start another child.
- Unknown required fields, wrong protocol versions, invalid path encodings,
  duplicate entity IDs or stale identity are named errors; never normalize them
  into current empty data. All catalog totals/options come from active data.

## Error Handling

### D11: Failure, recovery and user-visible evidence

| Error class | Visible result | Recovery / forbidden behavior |
| --- | --- | --- |
| Invalid/missing checkout or catalog collection | Picker or per-collection unavailable; valid independent collections usable | Explicit reselect/refresh; no source code execution |
| Reload/scan/policy failure | Stale last-good or unavailable input; aggregate partial | Correct input then refresh; never healthy zero fallback |
| Runtime/helper missing, untrusted or manifest changed | Action blocked with specific prerequisite/trust context | User configures installed runtime or grants current trust; no install/elevation |
| Preview/protocol/path/fingerprint conflict | Confirmation disabled or apply rejected; source/destination shown | New preview/confirmation; no implicit replanning under old permit |
| Cancel/timeout/child nonzero/cleanup failure | Actual terminal outcome, exit/cleanup diagnostics and partial/unknown effects | No automatic target retry or rollback; cleanup failure blocks target acceptance |
| Output loss | Explicit bounded-loss counter, unaffected exit evidence | Continue drain; never pretend tail is the complete output |
| Journal start failure | No child or write; browsing remains available | Correct store; successful commit receipt required to retry a new action |
| Journal terminal failure | Known execution result plus failed evidence status | Retry evidence only with same IDs; no action replay |
| Foreign/newer/corrupt DB | Store unavailable with preservation warning | Refuse reset/downgrade; backup/forward plan requires separate review |
| Native renderer/platform unsupported | Actionable startup diagnostic or matrix failure | No compile-only/WSL/skip substituted for native support |

Known credential patterns are redacted from errors and audit payloads too. Do not
turn generic I/O failures into misleading LogDestination/catalog errors. Adapters
translate engine errors into existing legacy behavior where required; corrections
have paired legacy/new regression cases, not silent compatibility exceptions.

## Testing Strategy

### D12: Observable acceptance and regression gates

Tests below are planned files/commands, NOT files already implemented or passing.
The current phase executes only spec graders, source checks and repository gates.
Fixtures must be present or tests fail; no early-return fixture skips. Golden
expectations come from reviewed fixed inputs/baseline executions, not production
code computing its own expected values. Native evidence records source/lockfile
hashes, OS/backend, toolchain, hardware and actual results.

#### V1: Presentation-free engine and package compatibility

Add `tools/vfa-engine/tests/core_contracts.rs`; build/test library without default
features and inspect normal dependency closure for terminal/GPUI packages.
Compile existing public import paths and legacy/default tests. Run
`cargo check --manifest-path tools/Cargo.toml --no-default-features --lib --locked`
and corresponding core-contract tests; run default fmt/clippy/test and package
assembly checks. Desktop's locked dependency graph receives its own check. Cargo
tree is evidence of dependency resolution, not runtime non-execution proof.

#### V2: Existing CLI/headless contract preservation

Extend existing headless integration fixtures to assert actual `data` envelope,
flags, producer identity, exit codes/stdout/stderr and persistence behavior.
Normalize only declared volatile observation fields in reviewed golden fixtures.
Core request service and CLI wrapper must return the same fixture calculation.
Do not use the unused report struct as the baseline schema.

#### V3: Catalog, search, context and reload

Core-contract fixtures check every entity/detail, optional metadata, intersection
filters, Unicode/ties, empty/no-match, stable selection and invalid reload retaining
last-good data. Queue old-query/source events deliberately; verify stale display
events are rejected while terminal/audit events remain retained. Exercise all
nonterminal source-switch cases, not only running.

#### V4: Real governance, relationships and reports

Two managed-workspace fixtures provide known installed/missing/changed assets,
dependency cycles, hash mismatch and policy violations. Assert populated views
and exact per-workspace results; mix an unreadable workspace and invalid/absent
policy. Verify partial denominators/provenance and stale propagation. Report data
matches engine results rather than just a nonempty rendered widget.

#### V5: Export plan/apply compatibility and effects

Node fixtures exercise both unchanged legacy modes and `vfa-export/1`, including
companion skills, platform mapping, collisions, force/skip, source/target changes,
symlink replacement detected preflight, malformed/oversized plans, duplicate
confirmation and cancellation after first write. Snapshot target trees before and
after preview to assert zero target writes. Apply assertions compare exact
per-file contents/effects with the authoritative plan. Missing summary/exit-zero
and partial-effect uncertainty must fail verified-success assertions.
Cover Codex destination-dependent transforms and final-content hashes; interrupt
before/after final-byte publication. A slow UI must not lose protocol effects:
parsed outcomes survive display-tail loss, while protocol overflow stops apply
with partial/unknown effects rather than successful truncation.

#### V6: Runtime/process/output lifecycle

Use a portable Rust helper under `tools/vfa-engine/tests/support/` for descendants,
controlled exit, stdout/stderr pressure, long no-newline output and handle cleanup.
Drive services through the actual GPUI bridge, not just isolated Tokio unit tests.
Record root and descendant exit acknowledgments; verify timeout/cancel races,
root-exits-first and platform cleanup failures. Run the 64 MiB unterminated-stream
case before newline, measuring all raw buffers against the 8 MiB limit, including
slow/disconnected UI and redaction patterns split across chunks. No `abort()`-only
assertion proves a blocking scan/SQLite worker has stopped.
Test long recognized secrets exceeding the recognizer carry size, multiline PEM,
missing closing delimiter, EOF and cancellation without disclosing buffered bytes.

#### V7: Journal acknowledgments and data preservation

Tests force SQL/commit failure before launch (zero action calls), after observed
success (`SUCCEEDED` plus audit `FAILED`), and recovery (same evidence written
once, action never replayed). Test duplicate IDs/conflicting payloads, pending-job
restart, disk/lock/schema failures and unknown-effect reporting. Hash legacy v4
database fixtures before/after opening Desktop: they must remain unchanged. Test
new-journal forward migrations transactionally and refuse foreign/newer schemas.
Run a two-process same-profile test: second instance neither mutates the journal
nor marks the first instance's running jobs interrupted; after owner death only
the new exclusive owner performs recovery. Test lock release after crashes too.

#### V8: Native UI, accessibility and interaction semantics

Proposed `tools/vfa-desktop/tests/ui.rs` uses same-version Kit test-support, stable
IDs, real pointer/key events and actual application outcomes. A disconnected
callback with unchanged metadata must fail. Headless focus/layout/accessibility
assertions supplement, never replace, native visual/AT/IME/clipboard checks.
Real-window native smoke runs on Linux X11 and Wayland, macOS Apple Silicon and
Windows x86_64 MSVC. AT checks use the platform's actual screen reader (for
example Orca, VoiceOver and NVDA), recording versions and announcement/focus/action
results. Verify 200% scale, themes, modal focus and all approved keyboard flows.

#### V9: Fixed performance protocol

Implement the exact approved 10,000-entity corpus, query distribution/pacing,
scan/output pressure, raw samples and nearest-rank percentiles. No shorter fixture,
excluded slow samples or synthetic “visible=true” timing. Verify pressure overlap,
5-second startup, 250-ms search, 100-ms navigation and 10-second cleanup budgets
on recorded reference configurations for every required target. Missing evidence
is unverified/incomplete, not extrapolated from Linux.

#### V10: Native packaging and release provenance

Capture selected crate/source checksums and both lockfiles; compile the exact Kit
bootstrap and its test imports before UI construction. Match release-specific
component/test support. Explicit upstream rendering targets are not automatically
run by ordinary cargo test; Windows headless pixels may be unavailable, requiring
native visual evidence rather than a passed skip. Unpack artifacts on clean target
machines and launch from unrelated CWD against a selected checkout. Check assets,
licenses, notices, checksums and helper diagnostics. No signing/security bypass
or publication occurs without separate authorization.

#### V11: Trust, privacy and native path/runtime safety

Opening/browsing calls no helper/network/target writer. Changed manifest content
invalidates reusable trust before gate and preview execution. Injection-like IDs,
links, control sequences, environment credentials and quoted/Unicode/Windows
paths are fixtures; structured arguments retain intended identities. Run actual
native Node/npm/Python prerequisites on Windows. Unknown inventory requires
execution-specific trust, not a silent reusable path grant. Logs test documented
redaction limits, not an unsupported complete-secret-detection claim.

#### V12: Specification and regression suite

`python3 .kiro/specs/gpui-desktop/verify.py --design --self-test` checks approved
criteria coverage and references; removing a row/section must fail. It does not
prove architecture correctness. Independently refute the design, run
`npm run validate`, diff/scope/link checks and available spell/Markdown lint.
Implementation must additionally run all affected default/no-default Rust gates
and native acceptance suites. No criterion becomes PASS merely because its test
name or design section exists.

## Delivery and Migration

### D13: Incremental rollout without scope reduction

First verify the engine crate boundary, exact Kit bootstrap/test imports,
runtime bridge and native process ownership on the complete target matrix. These
are architecture feasibility gates before extensive UI construction, not a
smaller replacement product. If a required target fails, repair or explicitly
review an architecture change; do not delete the target/requirement to go green.

Then connect real catalog/navigation, governance/report services and the durable
job/export flow. Every completed slice retains its positive/negative regression
evidence; placeholder tabs and static mock data are not completed slices.

Keep existing TUI release workflows/package identity and no-GPU targets intact.
New desktop CI must watch its own paths, the shared `tools/vfa-engine/**` and
`tools/vfa-tui/**` paths, and the shared workspace's `tools/Cargo.toml` and
`tools/Cargo.lock`, plus exporter/script/schema inputs; shared changes must also
exercise the consumer graph. Proposed local commands before packaging include:

```sh
cargo fmt --manifest-path tools/Cargo.toml --all --check
cargo clippy --manifest-path tools/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path tools/Cargo.toml --locked
cargo test --manifest-path tools/Cargo.toml --no-default-features --lib --locked
cargo fmt --manifest-path tools/vfa-desktop/Cargo.toml --check
cargo clippy --manifest-path tools/vfa-desktop/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path tools/vfa-desktop/Cargo.toml --locked
```

The first four commands cover both shared crates. Keep `--all` on the first, as CI
does: without it, `cargo fmt` from Rust 1.97 finds no targets in that manifest and
fails (observed 2026-12-22). Checks that belong to one crate keep that crate's
manifest: the feature-boundary check and the TUI's cargo-deny run against
`tools/vfa-tui/Cargo.toml`.

The desktop manifest/tests do not yet exist. Native backends/rendering/AT and
package runs require additional explicit test targets/evidence, not this command
list alone. Verify the existing `cargo package`/publication-dry-run and semver
gates. release-plz reads the shared workspace from `tools/Cargo.toml`; no other
change to its topology should be needed. Desktop-specific
license/source/target scanning must not weaken TUI deny policy globally.

Propose per-target private artifacts: relocatable Linux directory/tar with stated
system dependencies, macOS application bundle, Windows application directory/ZIP.
These are not app-store packages or proof of a complete installer. Preserve local
checkout-backed operation, expose missing helper prerequisites, and include
checksums and third-party notices/fonts/icons actually redistributed. Unsigned or
unnotarized status is explicit; no normal-path instruction disables OS security.
Public uploads, signing credentials, external CI actions and push remain separate
approval boundaries.

Toolkit source identity is verified; its archive checksum and final consumer
lock/toolchain floor are not. Use a pinned toolchain established by compiling the
locked graph on required targets; do not change the TUI's declared MSRV based only
on the Desktop toolkit's documented development floor. Do not assert either
manifest's Rust version has been tested until that test exists.

## Decisions and Alternatives

| Decision | Alternatives considered | Choice, reason and consequence |
| --- | --- | --- |
| Engine packaging | Separate published engine crate; raw whole-TUI dependency; feature-gated existing library | Separate `vfa-engine` crate (amended 2026-12-13, superseding the feature-gated library): Desktop needs a loosely coupled, independently publishable dependency, which 0.0.x `vfa-tui` cannot give. Dependency and test guards still prove no presentation leakage |
| Event/runtime model | Replace Tokio with GPUI executor; one runtime per action; persistent engine host | Persistent Tokio host plus typed foreground bridge preserves existing async services and explicit ownership; requires a real integration/shutdown probe |
| Persistence | Auto-migrate/share legacy DB; new GUI-owned calculations; isolated operation journal with shared legacy services | Separate Desktop journal/profile preserves existing user stores and compatibility. It deliberately does not import legacy audit history or change retention policy |
| Export planning | Derive paths in GUI; parse existing human dry-run; one authoritative Node plan/apply contract | Backward-compatible structured Node protocol provides real effects/conflicts without business-rule duplication; compatibility and race/partial-effect tests are mandatory |
| UI delivery | Browser/WebView shell; alternate toolkit; native GPUI Kit | Explicitly requested Kit with native controls, no WebView dependency that would complicate native Wayland acceptance; exact component APIs remain compile-verified gates |

## Requirement Traceability

Each range expands inclusively to the approved criterion IDs. Design anchors D1–D13
and verification groups V1–V12 are defined above; the structural grader rejects
unknown, duplicated or missing criterion coverage. This maps planned obligations,
not implemented functionality.

| Criteria | Design anchors | Verification groups |
| --- | --- | --- |
| R1.1-R1.6 | D2, D3, D4, D10 | V3, V8 |
| R2.1-R2.6 | D2, D4, D10 | V3, V8 |
| R3.1-R3.7 | D2, D4, D10 | V3, V8, V9 |
| R4.1-R4.6 | D2, D3, D6, D10 | V3, V5 |
| R5.1-R5.5 | D4, D9, D11 | V4, V8 |
| R6.1-R6.10 | D4, D8, D9, D11 | V4, V7, V8 |
| R7.1-R7.6 | D3, D5, D7, D8 | V6, V7, V11 |
| R8.1-R8.10 | D5, D6, D7, D8 | V5, V6, V7 |
| R9.1-R9.9 | D2, D3, D7, D8, D10 | V6, V7, V9 |
| R10.1-R10.11 | D8, D9, D10, D11 | V2, V7, V11 |
| R11.1-R11.6 | D1, D2, D9, D13 | V1, V2, V4 |
| R12.1-R12.6 | D1, D4, D5, D7, D13 | V1, V6, V8, V10, V11 |
| R13.1-R13.9 | D4, D11, D12 | V8, V9 |
| R14.1-R14.6 | D2, D3, D7, D12 | V6, V8, V9 |
| R15.1-R15.9 | D2, D4, D5, D6, D8 | V3, V5, V7, V11 |
| R16.1-R16.9 | D1, D12, D13 | V1, V2, V8, V10, V12 |

## Approval and Remaining Probes

Design review must challenge the engine crate boundary, report compatibility,
bounded bridge/job lifetime, authoritative export semantics, trust inventory and
durable evidence failures. High-severity contradictions must be repaired before
requesting approval. Native compilation, API imports, checksum/toolchain capture,
process-tree guarantees, AT/performance and clean-machine packaging are mandatory
implementation probes, all currently UNVERIFIED. Their absence is not converted
into a design-time runtime-success claim.

After independent review and structural/repository checks, obtain explicit user
design approval, then load `task-breakdown` and create dependency-ordered tasks
with exact owned files, acceptance commands and traceability. This document is
not permission to implement, publish, push or skip that phase.
