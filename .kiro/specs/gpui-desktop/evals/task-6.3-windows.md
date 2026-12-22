# Task 6.3 on Windows: scoped preparation

Status: scoped preparation implemented and tested on Windows. Task 6.3
stays unchecked. Its dependencies 3.2 and 6.2
are unchecked: 3.2 has engine preparation and an owned-watcher continuation
(`task-3.2.md`, `task-3.2-watcher.md`), and 6.2 has Windows scoped
preparation (`task-6.2-windows.md`).

## Authority

The Windows-first owner ruling (tasks.md, 2026-12-20) authorizes scoped
preparation of 6.1, then 6.2, then 6.3. Each task stays subject to its
applicable dependencies. Acceptance criteria and dependencies are unchanged.

## What 6.3 requires (tasks.md, unchanged)

- Paths: `tools/vfa-desktop/src/catalog/search.rs`,
  `tools/vfa-desktop/src/catalog/filters.rs`,
  `tools/vfa-desktop/src/catalog/freshness.rs`,
  `tools/vfa-desktop/tests/ui/search.rs`.
- Requirements R3.1-R3.7 and R4.1-R4.6; design D2, D3, D4, D10; verification
  V3, V5, V8, V9; checks C3, C4.
- Positive: actual controls drive the shared intersection and ranking,
  Unicode, editing after no match, and an honest reload state with stable
  entity selection.
- Negative: out-of-order results cannot overwrite current state. A deleted
  selection clears. A failed refresh never becomes current-empty and never
  confirms a stale preview.

## Correction to the 6.2 record

The 6.2 record says every list is sorted by ID and calls that design D2's
stable order. For agents and skills that is not D2's rule: D2 delegates
their order to the engine's search module, which ranks them when a query is
entered. With an empty query the shown order does not change, because the
engine's store already loads agents and skills in case-insensitive ID order.
One exception: the store has no exact-ID tiebreak, so two IDs that differ
only in case keep their file order, where the 6.2 Desktop put the
uppercase one first. D2's "then exact ID" tiebreak is therefore not met for
such IDs; this is recorded as an engine gap, not patched in the Desktop.
Only roles, MCP references, rules and integrity entries have case-insensitive
ID order as their rule. In 6.3 every list except Providers comes from the
engine's search result, and the Desktop no longer sorts those lists itself.

## Decision (2026-12-20)

- One search path. The engine's `CatalogController` owns request sequences,
  result acceptance and selection. The Desktop keeps one `Engine` (the
  `SourceSession` and the controller) behind one mutex. A search takes the
  lock to make a request, runs `SearchRequest::execute` on GPUI's background
  executor without the lock, then takes the lock to `accept`. The controller
  rejects any result whose observation, sequence or query is no longer the
  newest. The Desktop also ignores a published sequence older than one it
  has shown.
- Selection follows the engine. Selecting a row calls the controller's
  `select`, which accepts only an ID in the current visible result. A
  filter, reload or deletion that removes the selected entity clears the
  selection; the next row is never selected in its place (R3.6). The
  Providers view is derived by the Desktop from agents and is not an engine
  collection, so it keeps a local selection and has no search. The engine
  holds a selection only while the Desktop shows one: showing another view,
  Providers included, clears the engine's selection too, so it never
  returns later.
- Filters. One text field, one provider choice and one harness choice apply
  to the shown collection. Their choices come from the active data through
  the engine's `provider_names` and `harness_names` (R2.6). Those helpers
  read agents only, so a provider or harness that appears only on a skill,
  MCP reference or rule is not offered. This is recorded as an engine gap,
  not worked around in the Desktop. A chosen value that a reload no longer
  offers is cleared, and a notice says so until the next refresh. Each
  select's first choice, "All providers" or "All harnesses", clears that one
  filter from the keyboard. With no agents loaded there are no choices: both
  selects are disabled and a note says why. Roles carry no provider or
  harness, so an active filter excludes every role (D2). The list says this
  and how to clear it, instead of a bare "no match".
- Freshness. A manual Refresh button calls `SourceSession::refresh`, the
  same reload path D2 gives to watcher events, on the background executor.
  An unchanged refresh keeps the published snapshot and its results. A
  failed refresh publishes the engine's retained data as `STALE` with the
  error, never current-empty data. A refresh that succeeds but leaves a
  file unreadable says so instead of "the catalog changed". The freshness
  line shows the revision, the observation time in UTC, every collection
  that is not current with its first issue, and every other load error
  (such as an optional model-registry file), all as inert text.
- The UI thread never waits on the engine lock while a load or refresh holds
  it (R14.5). Selection, searches and the result of a search that finishes
  during a load or refresh are refused or dropped; the load or refresh
  searches again when it ends. Rows from a previous search that stay in view
  while a new one runs are marked as updating, visibly and in the list's
  accessible name.
- Watcher. Automatic refresh from file notifications is not wired in this
  increment. The engine's `WatchedSourceSession` needs a Tokio runtime,
  which design D3 places on the service host, and the Desktop's session is
  not on that host yet (6.1 decision). Manual refresh uses the same engine
  reload path, so the freshness display does not depend on which trigger
  ran.
- Preview confirmation (R4.6). No Preview exists in the Desktop yet. The
  freshness module provides the gate a Preview must use: confirmation needs
  current data (`is_current_data`) and a current selection. It is
  unit-tested now and wired when a Preview surface exists.

## Implementation

- `tools/vfa-desktop/src/catalog/search.rs`: `Engine` (the session and the
  controller behind one mutex), `request` (made on the UI thread in input
  order), `complete` (execute without the lock, then accept), `select`, and
  `refresh` (the engine's manual reload, then `synchronize`).
- `tools/vfa-desktop/src/catalog/filters.rs`: `Filters` (text kept as typed,
  provider, harness), `Options` from the engine's helpers, clearing of a
  choice the data no longer offers, and the no-match text.
- `tools/vfa-desktop/src/catalog/freshness.rs`: the revision and UTC
  observation line, the list of files that are not current with their first
  issue as inert text, and the Preview confirmation gate.
- `tools/vfa-desktop/src/catalog/mod.rs`: `CatalogBrowser` now shows the
  engine's accepted result in the engine's order, mirrors the engine's
  selection, and refuses a result older than the one shown.
- `tools/vfa-desktop/src/app.rs`: the search field (`catalog-search`), the
  provider and harness selects (`filter-provider`, `filter-harness`, Kit
  `Select`), `clear-filters`, `refresh-catalog`, `catalog-freshness`,
  `catalog-problems` and `refresh-note`. Searches wait while a load or
  refresh holds the engine, and both search again when they finish. A load
  is refused while a refresh runs. The main area cannot grow wider than the
  window.
- `tools/vfa-desktop/tests/ui/search.rs`, registered from `tests/ui.rs`.
- `tools/vfa-engine/src/engine/catalog.rs`: `CatalogController::clear_selection`,
  which drops only the selection (sequences and the visible result are
  kept), with an engine test in `tools/vfa-engine/tests/catalog_session.rs`.
  This is the one engine change. It is shared by every adapter, not a
  Desktop-only path.

## Independent review

An eight-agent review workflow (spec, concurrency, UI and test lenses, each
finding adversarially verified) reported 24 findings. Verification refuted
3 and left 1 uncertain. All 20 confirmed findings and the uncertain one are
fixed:

- A search, filter or tab change made during a load that then failed never
  ran, so the list stayed on "Searching" or stopped matching the field
  (found by three lenses). A finished load now searches whenever a context
  is shown.
- An empty result for another collection could be shown, because the
  collection check passed trivially on an empty list. A published result
  now carries its query, and the Desktop applies it only when that query
  still matches the shown collection and filters.
- A selection taken on the worker at accept time could overwrite a newer
  selection made on the UI thread. The result no longer carries a
  selection; the UI thread reads the engine's selection when it applies a
  result.
- The keyboard could not clear one filter: the select's clear button is
  not a Tab stop. Each select now has an "All" first choice.
- Empty provider and harness selects opened an empty menu. They are now
  disabled with a note.
- A failed optional file left "not all collections are current" with no
  reason. Its error is now listed, and the line says "catalog data".
- Every refresh cleared the Providers selection; it is now kept.
- The engine kept an agent selection that the Desktop had cleared, and it
  came back after a visit to Providers. It is now cleared in the engine.
- The no-match text turned ZWNJ and ZWJ into visible codes. `inert` no
  longer escapes those two joiners; it still escapes U+200B, the
  bidirectional marks and the other disguising characters.
- A dropped-filter notice stayed after later refreshes; a refresh now
  clears it.
- The uncertain finding: a failed refresh whose data did not change (a
  poisoned lock) claimed the data was "marked STALE". That sentence now
  appears only when the engine published retained stale data.
- Test gaps: ranking was only tested with queries the engine scores as
  ties; R3.6 only with an empty list; the load error, observation time,
  `STALE` no-match suffix, "Searching" state, disabled Providers controls
  and a dropped harness filter were unchecked. Each now has an assertion.

The refuted findings: a narrow window pushing the filter bar out of view,
and a per-file failure reported as an engine failure. A third, that the
keystroke test passes through task cancellation rather than result
rejection, was refuted in the first review and confirmed in the second
(below): it holds.

A second review workflow (concurrency, UI, and tests-and-record lenses,
each verified) checked these fixes and this record. It confirmed:

- `finish_search` took the engine lock on the UI thread even while a load
  or refresh worker held it, which could freeze the window for a whole
  re-read. It now drops the result in that state without locking.
- The engine kept an agent selection while Providers was shown, against
  the Decision above. Showing Providers now clears it.
- The poisoned-lock refresh note showed a double period and cleared the
  selection; both are fixed.
- After the whole checkout failed, the problems list repeated the failure
  as a parse error of the checkout folder. It is now listed once per
  collection.
- Record corrections: the keystroke test covers only task replacement
  (the engine's and the sequence's rejection of an older result is covered
  by `an_older_result_is_rejected_and_never_shown`); the search coverage
  claimed for MCP references, roles and name-only matches had no test
  (tests added); and the correction to the 6.2 record missed IDs that
  differ only in case (qualified above).
- Uncertain, fixed anyway: old rows stayed in view during a new search with
  nothing marking them, and arrow keys scrolled even when the engine
  refused the move.

## Evidence (Windows 11 reference host, Desktop lock `f8becddc...`)

- Headless (Kit harness, real engine loads and refreshes on temporary
  copies of the fixture). All 41 `ui` tests pass (bootstrap 1, 6.1 8,
  6.2 12, 6.3 20). The Desktop suite passes (bridge 8,
  engine_contracts 7, process_contracts 5, ui 41). The 6.3 tests
  cover:
  - (the keystroke test shows that only the last of several keystrokes
    is published, through task replacement; result rejection is the
    separate older-result test)
  - typed queries give the engine's own result and order, checked against
    an independent session, with two queries the engine ranks out of ID
    order;
  - provider and harness choices from the active data, and their
    intersection with the query; "All" clears one filter and keeps the
    others;
  - `café`, `東京`, ZWNJ and ZWJ in queries; a no-match keeps the field
    focused and editable;
  - rules match ID, name (a name-only match included) and summary in ID
    order; MCP references and roles answer text queries as the engine
    does; a provider filter on roles explains why no role matches;
    Providers disables the search controls;
  - a filter or query that drops the selection clears it, with or without
    other rows left, and no other row is selected in its place;
  - only the newest of several keystrokes is shown; an older result is
    rejected by the engine and by sequence; an empty result of another
    collection is refused;
  - an unchanged refresh keeps the revision and selection; a changed one
    publishes a new revision and freshness line; a deleted selection
    clears;
  - a broken or removed file is `STALE` with its last good records and its
    file named; a refresh that leaves it so says so; the whole checkout
    gone gives "Refresh failed" and `STALE`; Refresh stays in view with a
    long issue path;
  - a failed optional file is named as a load error;
  - a chosen provider or harness the data drops is cleared with a notice,
    and the notice goes at the next refresh;
  - no agents: both selects disabled with a note;
  - a search held during a failed load runs after it; "Searching" shows
    until a result arrives;
  - a Providers selection survives refresh; showing Providers clears the
    engine's agent selection, and it does not return;
  - rows from the previous search are marked as updating until the new
    result arrives;
  - the confirmation gate needs current data and a current selection.
- Mutants, each applied alone and reverted: twenty-one mutants of the fixed and earlier
  behaviour. Seventeen fail at least one test:
  - a failed load that does not search again;
  - a result applied to another collection;
  - the Providers selection replaced by a refresh;
  - the engine selection kept after the Desktop cleared it, and kept while
    Providers is shown;
  - ZWNJ and ZWJ escaped again;
  - the dropped-filter notice kept;
  - the "All" choice treated as a filter value;
  - empty selects left enabled;
  - a per-file failure announced as "the catalog changed";
  - optional-file load errors hidden, and a source failure repeated as a
    load error;
  - no "updating" mark on previous rows;
  - a result older than the one shown accepted;
  - the provider dropped from the query;
  - confirmation always allowed;
  - no search after a refresh.

  Four survive, and each is recorded below as untested: the
  `finish_search` refusal during a load or refresh, its query check, the
  poisoned-lock branch keeping the selection, and an equivalent mutant (a
  redundant clause, since removed). The twelve mutants of the first draft
  were also killed before the review.
- Native: `native_smoke --scenario shell --backend windows` passes 4 of 4
  (three planned runs and one rerun to read the output) with the final
  6.3 `app.rs` (hash `0653d833...`). It draws the real
  window, which now includes the filter bar and freshness row, and asserts
  the 6.1 shell states only. The catalog scenario below is the native run
  that types queries, chooses filters and refreshes. Evidence was written to
  `%TEMP%\vfa-win-shell63-<stamp>` and is not committed.
- Gates: Desktop fmt, check, both clippy runs and tests pass. The engine
  change passes `cargo fmt --all --check`, clippy and `cargo test` in
  `tools/vfa-tui`.

## Native catalog scenario (2026-12-20, after `71fbf298`)

`native_smoke --scenario catalog` (x11, wayland or windows) runs the real
shell in a real window on the Windows reference host, on a copy of the
fixture with one more agent. Input is GPUI-level dispatch into the native
window's own dispatch tree, through the same Kit calls the headless tests
use. It is not OS input. Each shown list is compared with a second,
independent engine session's result for the filters the Desktop shows. That
oracle shares the engine's matcher and ranker, so it checks the Desktop's
path from the field to the list. The parent process judges:

- `gamma` and `東京` show only `gamma-agent`. `ga` matches every agent,
  and its order is pinned (`gamma-agent`, `Beta-agent`, `zeta-agent`,
  `alpha-agent`). That order is neither ID order nor the order of
  `agents.json`.
- With `ga` typed, choosing provider `aws` and harness `cursor` by keys
  leaves `Beta-agent` and `gamma-agent`, as the engine does, and keeps the
  text.
- 21 rounds type `g`, then `amma`, around a refresh, in three fixed orders:
  refresh while the `g` search runs; `g` settled first; typing after the
  refresh ends. The `g` result differs from the `gamma` result, so showing
  the prefix's list under the full text fails a round. Four rounds first
  add or remove a second gamma agent. Each of those must advance the
  revision, and an added agent must appear. After each round the text is
  cleared and that list is judged too.
- A changed refresh advances the revision, keeps the selection, shows the
  new agent in the engine's list and freshness line, and gives the note
  "Refreshed: the catalog changed."
- After a file breaks, Skills are `STALE` with their record, the problem
  names `skills.json`, the note says not all data is current, and the
  agents list is still the engine's.
- Refresh stays inside the viewport. The window's scale factor and
  appearance are recorded, not judged. On this host they were 1.5 (150%)
  and Dark, with a 1536 x 1067 logical viewport.
  Note (2026-12-22): "Dark" here is the OS window appearance. The frame was
  drawn in Kit's Light theme, because the probe does not sync the theme with
  the OS; see "Windows follow-ups (2026-12-22)".

Results with the final code: PASS 3 of 3, about 6 s each, written to
`%TEMP%\vfa-win-catalog63-<stamp>` and not committed. Negative probes, each
applied alone to the Desktop source and reverted, make the native run FAIL:

- the provider dropped from the query (the intersection checks);
- the harness dropped from the query (the intersection checks);
- a per-file failure announced as a change (the partial-refresh note);
- no search after a refresh (the run never settles and records no result).

Two earlier probes passed the native run, as expected from the headless
record: the `finish_search` refusal during a load or refresh, and its query
check. Neither changes a settled list. Removing the main area's minimum width
also passed natively. The 1536-pixel viewport fits the problem text that
overflowed the 1280-pixel headless window.

A review workflow (judge and harness lenses, each verified) checked the
first version of this scenario. It confirmed, and the version above fixes:

- the ranking check could pass with no ranking at all;
- the refreshed lists were not compared with the engine, although the
  README said they were;
- the race rounds repeated one fixed order;
- the catalog edits in the race changed nothing the judge compared;
- clearing the text was never judged;
- the harness filter was never driven;
- refresh notes were recorded verbatim, and a failure note can carry the
  temporary checkout path, which includes the user name. They are now
  recorded as matches, and a failure names only the check.

It also noted that real OS input reaches the window during the run. The
README says not to use the keyboard or mouse then, and the record keeps
whether the window was active at the end.

## Accessibility remediation (2026-12-20, owner ruling)

Authority. The owner ruling on desktop automation safety of 2026-12-20
(recorded once in CLAUDE.md, "Operating stance") orders this remediation. It
forbids OS-level input on this host and allows read-only Windows UI
Automation (UIA), scoped to the launched process and its window. Native
keyboard and screen-reader acceptance stay UNVERIFIED (R13.7).

What was wrong. A read-only UIA reading of the Desktop after `615cbb02` showed
the inputs, buttons, selects and list, but none of the shell's status lines:
the checkout path and status, the notice, the freshness, the problems, the
refresh note, the filter note, the empty states, the updating line, or any
details text. The collection tabs were plain buttons with no tab role and no
selected state. Cause, from the pinned sources: GPUI builds an AccessKit node
only for an element that has an id and a role, and these elements had a
label but no role. Kit's headless snapshot builds its own node for every
registered element whether or not it has a role, so the headless tests read
those labels and passed. The gap could not be seen headlessly.

Decision. Each named element now has a role:

| Element | Role | UIA control type |
| --- | --- | --- |
| Checkout status, freshness, empty state, updating line, notice, successful refresh note | Status | StatusBar |
| Unavailable-checkout notice, catalog problems, failed refresh note | Alert | Text |
| Checkout path, loaded context, filter note, placeholder, detail rows, current surface | Label (text in the value) | Text |
| Entry title | Heading | Text |
| Details panel | Region | Group |
| Sidebar | Navigation | Group |
| Collection strip | TabList named "Collections" | Tab |
| Each collection | Tab with a selected state and its position in the set | TabItem |

Kit's styled Button cannot carry a selected state, so each tab is Kit's
unstyled Button (`gpui_kit::base::Button`) with the tab role, styled like
the small ghost button it replaces. It keeps the Button's focus, its Tab
stop and Enter and Space activation, so the Tab order is unchanged. A
Label's name comes from its value on Windows, so static text sets the value,
not the label.

Focus after a checkout load. The hypothesis was that disabling the path
field during the load drops its focus. The evidence refutes it. Headless,
the field keeps focus while loading and after a load, after a failed load,
and the Load button keeps focus through a load it started. Natively, the
`a11y` scenario below types the path and presses Enter in the real window
through GPUI dispatch. GPUI reports the field focused while loading and
after, and UIA reports keyboard focus on the Edit "Checkout folder path"
while the window was active (3 of 3 runs). The incident's loss of the
foreground to another application (windows-field-notes.md) is therefore
not explained by the Desktop and was not reproduced. Its cause is unknown.
That script itself set UIA focus and sent OS keystrokes, and investigating
that further would need OS input, which is forbidden on this host.

Tests. `tests/ui/a11y.rs` adds five headless tests that reuse Kit's harness.
They check that every visible named element has a native role, in the
launch, loaded, Providers, problem and empty states and for an unavailable
checkout; that the tabs are tabs with one selected, reached and activated by
Tab and Enter; and focus through keyboard and pointer loads. Before the fix,
the role test failed and named five unexposed elements at launch. The
existing tab check moved from the toggled state to the selected state.

Native scenario. `native_smoke --scenario a11y --backend windows` (Windows
only) opens the shell titled as in production and types a checkout path with
Enter through GPUI dispatch, not OS input. It selects an entry and holds the
window open. The parent then starts the in-box Windows PowerShell 5.1 with
`tests/uia_probe.ps1`. The reader starts from the window handle the child
reported, never from a desktop search. Before reading anything it checks
that the window belongs to the launched child's process ID, that the process
is a child of the harness and runs the harness executable, and the handle
and title. Every element read must have that process ID; any mismatch or
error aborts the read. It reads properties only: no input, focus change,
pattern invocation, clipboard or foreground change. Checkout paths are
redacted in the evidence. The parent judges that UIA exposes these elements:

- the path as Text and the status as StatusBar;
- the freshness StatusBar;
- the TabList with six TabItems, only Agents selected;
- the List with three ListItems, only the chosen entry selected;
- the details Group with its heading and rows as Text;
- the Edit, Button and ComboBox controls by name.

Result: PASS 3 of 3 on the reference host; the window was active in every
run, so keyboard focus was judged. Six native mutants each fail the run:

- the status role dropped;
- the tabs' selected state dropped;
- a detail row's text set as a label instead of a value;
- the reader given the harness's own process ID;
- the reader given a wrong parent;
- the reader given a wrong title.

The `catalog` and `shell` scenarios still pass with the new tabs.

Window icon (2026-12-20, after the logo was embedded at `a24b3a6a`). GPUI
registers its window class with icon resource 1 of the running executable
(`LoadImageW` in `gpui-pre-windows` 0.3.12, `platform.rs`) and never sends
`WM_SETICON`. Microsoft's "About Window Classes" (Class Icons) says the large
class icon shows in Alt+Tab and the large icon views of the taskbar, and the
small one in the title bar and the small icon views. `build.rs` now links
the icon into test binaries as well as the application binary, so the `a11y`
child's window has it. On the same validated handle, the reader takes the
class icon with `GetClassLongPtrW` and loads icon resource 1 of the
application binary (`CARGO_BIN_EXE_vfa-desktop`, mapped with
`LoadLibraryExW` as a data file) at the same size. It compares colour and
mask pixels. It sends no message or input to the window and reads no screen
content. The C# reader is `tests/uia_icon_reader.cs`; it travels in an
environment variable because the encoded command line had no room for it
(the first run failed with Windows error 206, filename too long).

Result: PASS 3 of 3 on the reference host at 150% scale. The class icon is 48 by 48
pixels, a small class icon exists (it is not compared), and the pixels equal
the image of the same size in the application binary's icon. Two native mutants each fail the run:

- test binaries linked with a badge-only icon: only "the window icon is the
  application binary's icon resource 1" fails;
- no icon linked into test binaries: the three icon checks fail.

Note (2026-12-22): the small icon must now also be at least 16 px, and its
pixels are compared and recorded, not judged; see "Windows follow-ups
(2026-12-22)".

This shows the class icon Windows uses for the taskbar, not the rendered
taskbar button, which belongs to Explorer and was not read. The sidebar mark
was not looked at either; it is decorative, so it is not in the UIA tree,
and Windows has no offscreen pixels here.

Still open from this remediation:

- No live regions: GPUI has no API to mark a node live, so a changed status
  line is not announced. A screen reader user must move to it.
- No screen reader (Narrator or NVDA) was run, and no OS keyboard input was
  sent. A UIA tree reading is not keyboard or screen-reader acceptance
  (R13.7).
- The tabs are six Tab stops, as before, and the arrow keys do not move
  between them.

## Staged search interleavings (2026-12-21, test code only)

Correction to the record: the earlier text here said the interleavings that
reach the `finish_search` refusal and its query check cannot be staged
because the headless executor runs on one thread, and that the arrow-key
guard and the poisoned-lock note had no test. Both claims were wrong. The
gpui test scheduler can run background work alone
(`TestAppContext::dispatcher`, `TestDispatcher::tick(true)`, doc-hidden
gpui-pre 0.3.12 API), so a search worker can finish while the UI task that
applies its result stays queued. The private engine lock and list scroll
handle are reachable from an in-crate `#[cfg(test)]` module. No production
code changed: `src/app.rs` above the new test module is byte-identical to
`e277f9b7`.

Tests added:

- `tests/ui/search.rs`:
  - a positive control: a staged result is applied when nothing holds the
    engine;
  - a result finishing during a refresh, and during a load, is not shown;
  - a result for filters typed since ("g", then "amma") is not shown;
  - typing during a refresh never shows the earlier query;
  - a search racing a refresh that changes the data never shows stale rows,
    run with `#[gpui_kit::test(iterations = 16)]`.
- `src/app.rs`, test module:
  - a refresh on a poisoned engine lock (poisoned by a joined panicking
    thread, no panic hook) keeps the selection and shows "Refresh failed:
    The engine stopped after an earlier failure. Restart the Desktop." as
    an alert;
  - arrow keys do not scroll while the engine refuses the move during a
    pending search, with `End` after settling as the positive control.

Mutants, each applied by an implementer, again by an independent refuter,
and again by the orchestrator:

| Mutant | Result |
|---|---|
| Refusal during a load or refresh removed (`if false`) | Killed: the refresh, load and race tests fail; the positive control passes |
| Same, race test per seed (`SEED=s ITERATIONS=1`, 16 seeds) | Fails on 8 seeds and passes on 8, so both lock orders are sampled |
| Kept selection on a poisoned refresh (`if usable` to `if true`) | Killed |
| Poisoned note text changed, or its role changed to status | Killed |
| Arrow-key scroll guard removed | Killed |
| Query check removed from `finish_search` | Survives: equivalent on its own |

Why the query-check mutant is equivalent: `start_search` replaces
`_search`, which drops and cancels the older task, so a result for an older
query never reaches `finish_search`. The only filter change that starts no
new search is inside a load or refresh, where the refusal already drops the
result. With the refusal also removed, the typing-during-a-refresh test
fails, so the check is a tested backstop, not a decider. Removing it would
be a production change and was not made.

The ui tests (53) and lib tests (3) passed three times in a row with no
flaky result. This is headless evidence only: the native race still runs on
real executors with no control over which worker takes the lock first.

## 200% reflow (2026-12-21, R13.6 headless proxy)

A headless test found a real defect. R13.6 asks that critical controls stay
reachable at 200% text or UI scale in a 1280×800 window. GPUI lays out in
logical pixels, so the scale factor alone moves nothing; the test reads the
requirement two ways instead: a 640×400 logical window at scale 2.0 (a
1280×800 window at 200%), and 1280×800 with the theme text size doubled
(rem 32). With a catalog loaded, both failed on `e277f9b7`'s layout:

- the freshness text pushed `refresh-catalog` off the right edge;
- the filter bar's fixed widths overflowed, so `clear-filters` was cut off;
- the details pane overflowed while the list shrank to 2 px, so rows could
  not be clicked;
- `catalog-search` was squeezed to 18 px and could not take focus;
- the main area never scrolled: the catalog surface was `flex_1().min_h_0()`
  and clipped its content instead.

It also found, at the default 1280×800, a search field 86 px wide (18 px in
the Providers view), selects 426 px wide, a Providers filter note running to
x 1471, and a long checkout path pushing `checkout-status` off the window.

Fix, layout only in `src/app.rs` (no state, engine, search, refresh,
selection, id, role or label change):

- sizes are in rems, so they grow with text size;
- the list and details stack when the main area is narrower than 39.5 rem;
- the catalog surface keeps its content height and the panes a 7.5 rem
  minimum, so a short window scrolls the main area instead of clipping;
- the filter bar and the path row wrap; long text truncates (the path from
  its start) instead of pushing buttons out;
- each Select sits in a width wrapper, because Kit's Select outer element
  is `size_full`.

At 1280×800 and default text size the layout is unchanged except for the
filter bar fixes above and the long-path fix (checked by a before/after
dump of 27 ids in six views).

Tests in `tests/ui/scale.rs` require every critical control to be inside
the viewport or brought there by a real wheel event on the main area, and
to be usable: fields and selects at least 120 px wide, buttons at their
intrinsic width, list and details at least 160×96 px, rows at least 160 px
wide. The loaded-catalog walks refresh, search, clear the filters, open both
selects, click every tab and select a row. A sweep runs 120 cases: widths
600 to 1280, heights 400 to 800, rem 16, 24 and 32, in the Agents and
Providers views, limited to windows at least 25 rem tall.

Mutants applied by the implementer, two independent reviewers and the
orchestrator (restoring the old surface, removing the pane minimum, the
filter-bar wrap, the freshness `min_w_0`, the path truncation, the
stacking, and narrowing the search or a select) each fail a test. Five
styles survive mutation: four look redundant and one (`min_w_0` on a
detail value cell) is untested. A reviewer's 360-case probe of other sizes
and views found no failure inside the domain.

Domain limit, recorded as found: below 25 rem of window height (rem 24
under 600 px, rem 32 under 800 px) the stacked list (12 rem) and details
(16 rem) are each taller than the main area and cannot be wholly in view.
That is beyond 200%.

Native run on the reference host at its real 150% (scale factor 1.5
recorded): `shell`, `catalog` and `a11y` each PASS with the new layout.
Evidence was written to `%TEMP%\vfa-win-scale-<stamp>` and is not committed.

This is headless evidence. It does not cover DirectX rasterization, a real
DPI change, the Windows text-size setting, or assistive technology, so R13.6
stays UNVERIFIED natively.

## Automatic refresh (2026-12-21, owner decision)

Correction to "Decision" above: the watcher is now wired. That section
recorded it as not wired in that increment; this one supersedes it.

Owner decision (2026-12-21): wire automatic refresh through the engine host.
The owner accepts that, on Windows, the checkout root cannot be renamed while
it is watched.

What changed:

- Engine. The `EngineHost` runs a watch supervisor on its Tokio runtime. A
  client asks it to watch one context (`watch_source`), to stop
  (`unwatch_source`), and reads the latest status through a coalescing feed
  (`source_changes`). The status is `Idle`, `Arming`, `Armed` or
  `Failed(reason)`, tagged with the context and a sequence number. Shutdown
  clears the request, and the host joins the supervisor before it drops the
  runtime. A teardown failure makes the stop unclean
  (`EngineError::WatchCleanup`).
- Desktop. `main` starts the host on its own thread before the GPUI
  application and joins it after `run()` returns. The window asks the host
  to watch the loaded checkout. A reported change refreshes that checkout
  through the same reload path as Refresh. A change that arrives during a
  load, refresh or search is kept and replayed once, or dropped when another
  checkout replaced it. A status line (`auto-refresh`, role Status) says
  whether automatic refresh is on, starting, off with the reason, or
  unavailable.

Deviations from the design, recorded rather than hidden:

1. Design D3 sketches a queued `Refresh(ContextId)` command. The host keeps a
   latest-wins watch slot instead: one requested context, replaced by each
   new request. Only the newest checkout matters, so queueing older requests
   would refresh checkouts that are no longer shown.
2. The application asks the host to stop (`Wait`) from an App-level quit
   hook. Under LastWindowClosed GPUI releases the view before quit observers
   run, so a hook on the view does not fire. GPUI polls quit hooks for at
   most 200 ms; on Windows the owner thread's join after `run()` is what
   proves the stop.
3. `Idle` names no context. Once the host or its supervisor stops, the feed
   ends, and the line now says "unavailable: the engine stopped watching the
   checkout. Use Refresh." Before this fix it kept saying "on". Refresh keeps
   working through the Desktop's own session and asks the stopped host
   nothing.

Tests:

- Engine: 6 in-crate tests in `tools/vfa-engine/src/engine/runtime.rs` and
  one real-filesystem test in `tools/vfa-engine/tests/runtime_bridge.rs`. A reviewer's 8 mutants were
  all killed; dropping the teardown is caught only because the test hangs.
- Desktop: `tests/ui/watch.rs` (14 tests, real and staged hosts), a
  real-notify test in `tests/bridge.rs`, and an in-crate test in which a
  poisoned engine lock stops automatic refresh with one alert. Of the
  reviewer's 10 Desktop mutants, 9 were killed; the one left (skipping the
  `skipped` branch) changes no behaviour. Two later reviewer mutants
  survive: a poisoned lock that keeps the watch, and a status accepted for
  any context. The stopped-host fix was checked by removing the change that
  marks the watch ended: the stopped-host test then fails.
- Native: `native_smoke --scenario catalog_watch` PASS on the reference
  host. In a real window, a real file write was seen and refreshed in
  526 ms (armed in 56 ms). The refreshed catalog matched the engine, listed
  the new agent (`delta-agent`) and kept the selected agent (`gamma-agent`).
  Correction: the first version of this record (`e9eefd45`) said the new
  agent was selected; the scenario requires the opposite. A broken file
  showed stale data. Renaming the
  watched root was refused, as the owner accepted. After a Wait shutdown the
  feed ended with `Idle`. `shell`, `catalog` and `a11y` also PASS. Evidence:
  `%TEMP%\vfa-win-watch-<stamp>`, not committed.

Follow-ups, not done:

- A queue of terminal transitions. The feed coalesces, so a short `Failed`
  followed by `Armed` can reach the window as `Armed` alone.
- R14 timing under automatic refresh is not measured (task 7.3).
- The notify burst bound: the engine test
  `a_burst_of_catalog_writes_is_a_bounded_number_of_reloads` failed once
  with 6 reloads (bound 5) and passed 12 of 12 on rerun. The test file was
  not changed by this work. It is a timing flake on real notifications, and
  it is not fixed.
  Correction (2026-12-22): it was not a random flake. The bound was a
  wall-clock assumption and the test was replaced; see "Windows follow-ups
  (2026-12-22)".
- Engine N1: if the supervisor has already gone after a panic,
  `watch_source` can return `Ok` although nothing will watch. The window
  then waits on "starting" until the feed ends, which now turns the line to
  "unavailable".
- macOS: application shutdown with the host was not run.

## Screenshots and the drawn sidebar mark (2026-12-21)

Correction to the "Window icon" paragraph of "Accessibility remediation"
above, which says Windows has no offscreen pixels here and that the sidebar
mark was not looked at. The headless
offscreen renderer is still unavailable on Windows. However, GPUI's
`Window::render_to_image` draws a real window's scene into that window's own
D3D11 target and reads it back in the same process, without presenting it.
The owner allowed this in-process route on 2026-12-21 and refused every
out-of-process pixel read.

`native_smoke --scenario screenshots` uses it, on Windows only:

- It draws four views of the real shell in windows shown without activation:
  an empty start, Agents with one agent selected, a search with a provider
  chosen, and a 640x400 window whose panes stack. Since this change the
  windows run with a real engine host, as the shipped binary does, and the
  scenario waits until the line says "Automatic refresh: on". It then
  stops the host (Wait) and joins it off the foreground. With the host
  removed, the run fails: the line never says "on" (negative probe,
  2026-12-21).
- Before anything is written, it masks every element whose label, value or
  painted text holds the checkout, temporary or home directory or the user
  name. `checkout-path` and `context-identity` must be among the masks
  whenever a checkout is loaded. Every masked pixel is checked, and the PNG
  bytes are checked to be free of those strings. A separate scan of every
  changed file and image, in UTF-8 and UTF-16LE, found no user name or home
  path.
- It compares the sidebar mark in the drawn frame with the embedded
  `favicon.svg` drawn at the same device size: a mean difference of 6.16
  and 1.6% outlier pixels, against bounds of 9 and 3%. An empty region
  (211.7, 96.4%) and the mark without its chevron (11.5, 5.8%) are both
  rejected. The bounds were measured on the RTX 5080 path only.

Result: PASS on the reference host at 150%. The images are published in
`static/img/desktop/` for the README and the docs site. Evidence:
`%TEMP%\vfa-win-shots-<stamp>`, not committed.

This is GPUI's drawn frame, not what the compositor displayed: not the
window frame, the taskbar button, DirectComposition output or a screen read.
It is not the native visual audit of tasks 7.4 and 7.5.

## Windows follow-ups (2026-12-22)

Test code, one native scenario and records. No production line of the engine
or the Desktop changed. Commits `0d986e9c` (engine tests), `8073e23a`
(Desktop tests and scenario) and `62539ced` (limit on the contrast findings
table, sorted comparison). Reference host: Windows 11 at 150%, rustc
1.100.1, Desktop lock `33e01290...`. The orchestrator's runs were made on
the working tree that became the first two commits, with no other build
known to be running; host load was not recorded. Evidence of its native
runs: `%TEMP%\vfa-win-bootstrap-20261222-b`, not committed. Results marked
"reported" come from the implementing agents and were not rerun.

### The notify burst test

Correction to "Automatic refresh", follow-ups: the failure is explained by
the test's bound, not by a random flake. The test
`a_burst_of_catalog_writes_is_a_bounded_number_of_reloads` allowed 1 to 5
reloads for 50 writes. While a burst is still arriving, the number of
reloads grows with how long the writes take. With 25 ms between the writes
(a temporary edit, reverted; run by the orchestrator earlier that day, output
not kept in the evidence directory) the test failed 5 of 5 runs, each with
6 reloads. The timing of the original failing runs was not captured, so
their cause is inferred from this reproduction. The bound was a wall-clock
assumption. No requirement bounds the reloads of a burst in flight, so the
replacement tests drop the fixed bound instead of raising it. Whether a
burst in flight should have a bound, and which one, is left to the owner.

Note (2026-12-22, fifth round): the owner decided that there is no limit,
as today. See "Owner decisions, second set, and fifth round (2026-12-22)".

Two tests replace it:

- `a_queued_burst_is_exactly_one_reload_and_then_pending`, a unit test in
  `tools/vfa-engine/src/engine/session.rs`. It queues 50 events before the
  first poll, with no notify backend and no clock. It asserts exactly one
  reload, an empty queue and a pending `next_change`.
- `a_delivered_burst_of_catalog_writes_is_coalesced_and_the_last_write_is_seen`
  in `tools/vfa-engine/tests/catalog_session.rs`, the old test renamed. It
  writes 50 files and then `catalog/agents.json`, waits until the watcher log
  shows the burst delivered, and only then polls. It asserts at least one
  reload, no more reloads than the events delivered after that point plus
  two, and that the last write is observed.

Results on this host:

- Both pass in the full engine suite: `cargo test --locked` in
  `tools/vfa-tui`, 1548 passed, 0 failed and 1 ignored, one run. `cargo fmt --all
  --check` and `cargo clippy --all-targets --locked -- -D warnings` are
  clean.
- Reported: the unit test 30 of 30 alone, the integration test 30 of 30
  alone and 15 of 15 in runs of the whole `catalog_session` binary.
- Reported mutants: deleting the drain loop (`session.rs:364`) and draining
  one event only each fail both tests, 5 of 5. Making the callback's delivery
  (`watcher.rs:296`) unreachable fails the integration test.

Limits:

- The reload count of a burst still in flight is no longer asserted. It was
  seen only as 6 (one suite run under load, and the 5 runs with 25 ms
  between the writes); how it grows with load or write time was not
  measured. Only a burst already queued or delivered is asserted.
- `DEBOUNCE_TIMEOUT` cut from 500 ms to 1 ms (`watcher.rs:38`) survives both
  new tests. Run alone, it also survived the old test and
  `e2e_debounce_rapid_writes_do_not_flood`, 5 of 5 each (reported). No test
  shows that debouncing works or that 500 ms is right. This gap is older
  than this change.
- The `+ 2` allows for one event logged but not yet sent. With a full
  256-slot channel there could be a second, so the bound is not proven for
  every event count.
- The integration test reads the watcher's debug log lines (`watcher.rs:293`
  and `:434`). Rewording either makes it fail at its 30 s deadline.
- Its rescan path was not exercised: no rescan line appeared in the runs.
- Linux and macOS were not run here. CI on the commit has to show them.
- Nothing here bounds the Desktop's own refresh count, which drains in
  `runtime.rs`.

### Theme: what was drawn

Correction to this file and to evals/windows-unverified.md: where a record
says the window was "Dark", that is the OS window appearance
(`Window::appearance`), not the theme of the drawn frame. Kit's
`gpui_kit::init` sets the Light theme, and only `vfa_desktop::run()` then
follows the OS (`tools/vfa-desktop/src/lib.rs:143-145`). The headless tests
and the native scenarios call `init` and not `run()`. So every headless
test at its start, every native scenario except the new `appearance` and the
four published screenshots draw Light, on a host whose OS appearance is
Dark. That the
shipped binary shows Dark on this host follows from the code path
(`src/lib.rs:143-145`); it was not observed.

New headless tests in `tools/vfa-desktop/tests/ui/theme.rs`:

- `every_ui_test_starts_in_light`: a window opened by the tests' `open`
  helper is in Light.
- `changing_the_mode_applies_its_colors`: `Theme::change` gives a background
  of relative luminance above 0.8 in Light and below 0.2 in Dark.
- `the_loaded_shell_is_the_same_and_operable_in_dark`: the loaded shell has
  the same observed elements, text, states and bounds in Dark as in Light,
  and Refresh, search and selection still work in Dark.
- `token_contrast_meets_wcag_except_the_recorded_findings`: the WCAG 2.x
  contrast of 11 color pairs that `src/app.rs` paints, in both modes.

Findings awaiting an owner decision, not accepted exceptions. Three pairs are
below their bound, all in Light:

| Pair (Light) | Measured | Bound | Painted at |
| --- | --- | --- | --- |
| `muted_foreground` on `secondary` | 3.76:1 | 4.5:1 (text, SC 1.4.3) | `app.rs:939`, the "Checkout" caption |
| `ring` on `background` | 2.52:1 | 3:1 (non-text, SC 1.4.11) | `app.rs:1309`, `:1459`, `:1617` |
| `ring` on `secondary` | 2.00:1 | 3:1 (non-text, SC 1.4.11) | `app.rs:977`, Kit's Input in the context bar |

The test holds them as a ratchet. Each must stay below its bound at the
recorded ratio, the table may hold at most three entries (a limit added in
`62539ced`), and any other listed pair below its bound fails. Setting that limit to two fails the test
with "KNOWN_BELOW_BOUND may only shrink" (one run). A fourth pair is derived
by arithmetic and is not in the test: the ring of a focused, selected tab
against `secondary_active` (`app.rs:1307`, `:1309`), about 1.70:1 in Light
and 3.40:1 in Dark (reported). In Light it is below the 3:1 bound and is the
lowest of the four, so it awaits the same owner decision.

Note (2026-12-22, fourth round): the owner decided to fix all four. They
now meet their bounds in Light, and the test and ratchet named here were
replaced. See "The Light colours now meet their bounds".

Results: `cargo +1.100.1 test --locked` for the Desktop passes, 106 tests
with 78 in the `ui` target, one run; fmt and both clippy runs are clean.
After `62539ced` only fmt, `clippy --all-targets` and the four theme tests
were rerun; they pass.
Reported: five mutants each fail the intended test.

Limits:

- Token arithmetic and test-platform layout, not Windows pixels. Fonts are
  the test platform's synthetic metrics, so equal layout in both modes says
  nothing about real fonts.
- The pair list is copied by hand from `src/app.rs`. A new or changed color
  there is not noticed, and the line numbers can go stale.
- Colors Kit paints itself (placeholder, buttons, disabled controls, menus)
  are not measured, apart from the ring.
- The first test covers the `open` helper only. The test platform always
  reports Light, so an application that followed the OS would also pass.
- Dark is covered in one state at 1280x800: a loaded checkout, Agents and
  one selection.
- Not R13.8 acceptance, and task 6.9 is not done.

### A Dark frame: the `appearance` scenario

`native_smoke --scenario appearance --backend windows` is new and Windows
only. It opens the loaded shell in one window shown without activation and
captures it twice in process with `Window::render_to_image`: pass A in the
mode Kit's `sync_system_appearance` takes from the OS, pass B after
`Theme::change` to the other mode. It uses no OS input, foreground change,
clipboard, screen read or system setting. The two images stay in the
evidence directory.

Result with the final code: PASS, one run by the orchestrator (8.5 s of a
45 s budget). Reported: three more passes, 8.9 to 12.9 s. Pass A: OS
appearance Dark, theme mode dark, luminance of the sidebar stretch 0.003.
Pass B: theme mode light, luminance 1.0. This is the first recorded Dark
frame of the shell. The sidebar mark meets the unchanged tolerances of the
`screenshots` scenario in Dark: mean difference 4.70 and 1.6% outliers,
against limits of 9 and 3%. The mark without its chevron is rejected at
10.05 and 5.8%, which is close on the mean.

Reported mutants: pass B without `Theme::change`, pass B with the mode flag
set but no colors loaded, and `Theme::change` in the same update as the
capture with no render between each fail the run. Removing the explicit
redraw calls does not: the window had already redrawn. `--backend x11` is
refused.

Limits:

- GPUI's own frame, not the compositor's output.
- Pass A makes Kit's sync call itself, so the application's startup sync
  (`src/lib.rs:143-145`) is not tested. Deleting that line would not fail
  this run, and a probe that hard-coded Dark would pass on this Dark host.
- Pass B is an in-process override. An OS set to Light and a live appearance
  change were not observed.
- The measured stretch is the window background. Text contrast, hover and
  focus rings are not judged. In both images the path field shows a thick
  border that looks like a focus ring, although the window was never
  activated. It is recorded, not judged and not explained.
- 150% only. Not R13.8 acceptance.

### The small window icon

The `a11y` scenario now also judges that the window class has a small icon
of at least 16 px. It records, without judging, whether that icon's pixels
equal the image of the same size in icon resource 1.

Finding: at 150% the small class icon is 24x24 and differs from the
resource's 24 px image in 201 of 576 pixels. It equals the 48 px image scaled
to 24 px with Windows `CopyImage` by the reader, with 0 differing pixels. So the hand-made
24 px image in `brand/vfa.ico` is not what this window class carries as its
small icon. That Windows itself calls `CopyImage` is not shown; only the
pixels are identical. The icon was read on the window of the `native_smoke`
test binary, not of `vfa-desktop.exe`; the registration path is the same.

The new judged checks add little. Only a binary with no icon fails them, and
older checks already fail there. A 24 px image replaced by solid magenta
passes with the same recorded values (reported mutant). An exact check is
possible, that the small icon is the large icon's image scaled; whether to
judge it is left to the owner.

An intermittent failure that this change does not cause: the check "UIA
focus is on the path field" failed in three reported runs on 2026-12-22, one
of them a copy of `6f9cc19f` without this change, while other work was
running on the host. In all three failing records GPUI reported the window
active and the path field focused, and UI Automation reported focus on no
element. Three later reported runs passed while other builds were still
running, and so did one run of the final code by the orchestrator with no
known build running (2.9 s). Neither the cause nor a link to load is
established, so the `a11y` scenario is not reliably green on this host.

### Timing samples (not an R14 measurement)

Twenty-one `catalog_watch` runs and twenty `admission` runs, one after the
other, with no other build known to be running. All PASS; no run of these
two series is excluded. The single gate run of each scenario just before
them is not in the sample: also PASS, `changed_wait_ms` 534.7,
`cancel_to_terminal_ms` 2.4 and 2063.9 for the timeout step. Times are in
milliseconds as the child process reports them. p95 is nearest rank.

| Value | n | Min | Median | p95 | Max |
| --- | --- | --- | --- | --- | --- |
| `catalog_watch`: from the file write returning to the new revision in the application's state, polled every 10 ms, painting not included (`changed_wait_ms`) | 21 | 516.2 | 520.9 | 534.0 | 537.9 |
| The same without the first run | 20 | 516.2 | 520.9 | 534.0 | 537.9 |
| `catalog_watch`: wait for "Automatic refresh: on" after the load (`armed_wait_ms`) | 21 | 51.4 | 64.3 | 115.1 | 131.3 |
| `admission`: cancel request to terminal (`cancel_to_terminal_ms`) | 20 | 1.9 | 2.3 | 2.7 | 2.7 |
| `admission`: the timeout step, start request to terminal, with a 2000 ms timeout (launch time included) | 20 | 2063.5 | 2079.9 | 2091.6 | 2103.7 |

Raw `changed_wait_ms` in run order: 523.3, 518.0, 517.2, 523.7, 521.6,
527.2, 518.9, 516.2, 520.4, 537.9, 521.9, 527.0, 516.7, 534.0, 517.4, 533.5,
518.3, 520.9, 522.8, 520.8, 519.0.

Raw `cancel_to_terminal_ms` in run order: 2.3, 2.1, 2.0, 2.6, 2.3, 2.3, 2.0,
1.9, 2.2, 2.3, 2.1, 2.4, 2.7, 2.4, 2.1, 2.1, 2.5, 2.7, 2.2, 2.1.

What these do and do not show:

- The watcher debounces for 500 ms (`watcher.rs:38`). So the 516 to 538 ms
  mostly restate that constant; the rest is 16 to 38 ms, which includes up
  to one 10 ms poll step.
- The fixture holds 4 agents (the compatibility fixture plus one). The build
  is the unoptimized test profile, not the release build R14.1 requires.
  One host, idle. There is no R14.1 report.
- R14 has no criterion for refresh latency. R14.2, R14.3 and R14.5 need the
  fixed protocol and fixtures of task 7.3 (the 10,000-entity corpus and, for
  R14.5, the scan and output pressure setup), which is not started.
- The cancel and timeout values are the kind R14.4 bounds at 10 s, and every
  sample is far inside that. They are not R14.4 acceptance: self-reported by
  the child, a debug build, no load and no R14.1 report. The timeout value
  starts at the start request, not at the deadline as the protocol requires.
- Windows performance acceptance stays UNVERIFIED (R14.6).

## Windows follow-ups, second round (2026-12-22)

One production change (`src/lib.rs`), two native scenarios, a performance
target and records. Commits `e0241155` (startup `init` and its headless
tests), `cc516f3d` (`app_launch`, `reflow`, the `appearance` changes and
the shared reachability predicates), `f8ab1efc` (performance target) and
`6e2d002f` (a fix to that target's self-test). Reference host: Windows 11
at 150%, OS appearance Dark, rustc 1.100.1. Unless a subsection says
otherwise, the orchestrator's native runs were made on the clean tree at
`f8ab1efc`, and the performance results cited below on the clean tree at
`6e2d002f`. The gates and the mutants ran on the working tree before the
commits. The native runs had no other build running; host load was not
recorded. Evidence of its runs: `%TEMP%\vfa-win-bootstrap-20261222-c`, not
committed. Results marked "reported" come from the implementing agents or
their reviewers and were not rerun.

### Startup `init` and the window appearance

Correction to "Theme: what was drawn" and "A Dark frame" above: "only
`vfa_desktop::run()` then follows the OS" and "the application's startup
sync (`src/lib.rs:143-145`) is not tested" no longer hold. Kit's `init` and
the startup sync moved from `run()` into one public function,
`vfa_desktop::init` (`src/lib.rs`), which `run()` and the `appearance` and
`reflow` scenarios call. Three more statements there are superseded:
`reflow` also draws in the OS mode, so `appearance` is no longer the only
native scenario that does not draw Light; pass A of `appearance` no longer
makes Kit's sync call itself; and deleting the startup sync now fails that
scenario on this Dark host (reported).

Finding: until `e0241155` the Desktop did not follow a live OS light/dark
change. Kit's sync is one-shot, and neither Kit's `Root` nor the
application observed the window appearance (reported from the pinned
sources; no `observe_window_appearance` call existed in this crate). That
was a gap against R13.8 and design D4. `init` now subscribes to the
appearance of every window as its `Root` is created and syncs the theme
again when GPUI reports it. GPUI reports it once just after a window opens
and on a live OS change. Two consequences: the theme is synced again
shortly after each window opens, and a mode chosen any other way is
replaced at that point. No operator override exists yet; when one does, it
has to be honoured there.

Coverage:

- Headless (`tests/ui/theme.rs`): with `vfa_desktop::init`, a theme changed
  to Dark returns to the Light the test platform reports when the shell's
  window opens; with Kit's `init` alone it stays Dark. A handler registered
  after the application's sets Dark as the `Root` is created, so a sync
  made once at creation, with no subscription, ends Dark. That mutant was
  run by the orchestrator and fails the first test ("the theme takes the
  mode the window reports", left Dark, right Light). A changed OS value
  cannot be simulated: GPUI keeps its test window private to its crate.
- Native (`appearance`): the mode before any window opens must be the OS
  appearance's, and after pass B the opening of a second window must
  return the first window to the OS mode. PASS once at `f8ab1efc`, 7.6 s of
  45 s. Reported: 3 of 3 on the implementer's tree, 13.6 to 21.8 s;
  earlier versions of the change took up to 36.1 s of the 45 s budget. The
  cause of that spread was not found.
- Reported mutants: removing the subscription, and removing both it and
  the startup sync, fail headless and natively. Removing the startup sync
  alone passes the headless suite, whose platform always reports Light,
  and fails only the native scenario on a Dark host, so no CI run would
  notice its loss. A mode fixed to Dark fails headless but passes natively
  on this Dark host; a mode fixed to Light would pass headless.

Not shown:

- A live OS appearance change, and an OS set to Light. Both are system
  settings, which this work may not change. R13.8 is not accepted.
- `run()`'s own call to `init`. Reported: `run()` calling Kit's `init`
  instead passes every test, and `app_launch` below starts `run()` but
  cannot see the theme.

### The application binary: the `app_launch` scenario

The first automated native run of the application's own entry point on
Windows. Every other scenario builds its application inside the test
binary. See the README for what the scenario does and judges.

`app_launch` passed 3 of 3 at `f8ab1efc` (2.2, 2.2 and 4.4 s in total, of a
75 s budget). The empty start was readable 872, 886 and 2,913 ms after the
spawn, polled with 50 ms pauses: one debug-build sample each, an upper
bound, not an R14.2 measurement. The reader found nine UI Automation
elements, the same in each run: the window "Vanguard Frontier Agentic",
"Checkout: none selected", "Status: NOT_CONFIGURED", the edit field
"Checkout folder path", the buttons "Load path" and "Choose folder…", the
group "Surfaces", "Catalog, current surface" and the status "No checkout
selected. Choose a folder to load its catalog." The large class icon is 48
by 48 and equals icon resource 1 of the binary; the nine images stored in
the binary equal `brand/vfa.ico` at each size (0 differing pixels each).
After the kill the process had ended and no window was left.

Correction to "The small window icon" above: that finding holds for the
window of the `native_smoke` test binary only, and its remark that "the
registration path is the same" does not carry it over to the application.
On the window of
`vfa-desktop.exe` the small class icon at 150% is 24 by 24 and equals the
24 px image of `brand/vfa.ico` (0 differing pixels; 201 against the 48 px
image scaled). Why the two windows differ is not known.

Reported: fifteen mutants fail. Ten fail one to four named checks; the
five identity and no-window mutants fail through the reader's abort, which
fails 25 or 26 checks at once, so the evidence there is the reader's
error. Two pass and mark what the scenario cannot see: `run()` without the application's theme
initialisation, and `run()` with a failed engine host.

Limits: UI Automation tree evidence only, not keyboard or screen-reader
acceptance (R13.7). The theme and pixels of that window are not observed
(out-of-process pixel reads are refused). No checkout can be loaded without
input. The end is a kill, so closing the window and the application's own
shutdown through this binary stay unverified. The reader reported no
element with keyboard focus in any of the three runs; that is recorded, not
judged. A debug build started by Cargo, not a packaged launch (V10).

### Reflow with real fonts: the `reflow` scenario

Test code only; `src/app.rs` is unchanged.

Correction to "200% reflow" above: the headless proxy rests on the test
platform's text system, whose synthetic metrics give every character the
same width (reported as 0.6 em). That limit was not stated there, and the
sweep ran at scale factor 1.0 only. The sweep in `tests/ui/scale.rs` now
runs its 120 cases at 1.0, 1.5 and 2.0, 360 in total, and passes in the
headless suite. Reported by the reviewer: at each scale factor only 1 of
the 120 cases overflows, so the overflow counter rests on one case.

`reflow` passed 3 of 3 at `f8ab1efc`: 12.2, 11.9 and 12.3 s of a 60 s
budget, at scale factor 1.5, with no window active when its facts were
recorded. Seventeen critical controls were judged in each of four layouts:

| Layout | Viewport, rem | Panes | Reached by the wheel |
| --- | --- | --- | --- |
| default | 1280x800, 16 | side by side | none |
| doubled text | 1280x800, 32 | stacked | the list and the details, one step each |
| 640x400 | 640x400, 16 | stacked | the list and the details, one step each |
| short | 860x360, 16 | side by side | the list, one step |

The child decides reachability with the shared predicates. The parent now
also checks that each recorded rectangle lies inside its region. With every
recorded rectangle shifted by 2,000 px the run fails on 76 checks
("recorded inside its region"); run by the orchestrator. Reported: each
mutant of "200% reflow" that was rerun fails the native scenario too, and
removing the pane minimum fails only the short 860x360 window.

Open defect, reported by the implementing agent, confirmed by its reviewer
and seen in the doubled-text images of the orchestrator's runs: at doubled
text the product name in the sidebar is wider than the 168 px sidebar
(`NAV_WIDTH`, `src/app.rs:59`). It is painted across the sidebar border
and about 20 logical px into the main area, up to the harness's own
privacy mask over the checkout line. In the image it seems to stop at
"Vanguar", but that is where the mask begins; the mask hides the rest, so
how far the name runs and whether it covers checkout text was not
determined. The scenario passes, because the name is not a critical
control and overlap and overpainting are not judged. What the sidebar
should do at doubled text is a design decision for the owner.

Superseded the same day: the overpainting is fixed and checked, and the
"about 20 logical px" above is corrected. See "Windows follow-ups, third
round (2026-12-22)".

Correction to an earlier reading in this session: the orchestrator first
took the name to be cut at the sidebar's edge. The pixels say otherwise;
the cut is the mask.

Limits: 150%, not 200%; a display scale of 200% is a system setting this
work may not change. Doubled text is a rem override in process, not the
Windows text-size setting and not a DPI change. The child calls
`vfa_desktop::init`, so on this host the layouts were drawn in Dark; no
native run drew them in Light. The facts are GPUI's layout and its own
frame, not the compositor's output. One row is clicked; the other controls
are shown to be reachable, not to work. A control partly clipped by a
container nested inside the main area is not noticed. Not R13.6 acceptance.

### The `a11y` focus check failed nine times in a row

The earlier record calls this failure intermittent. Over the day it still
is, but it can also persist: nine runs in a row failed, with no other
build running. At `f8ab1efc` the orchestrator ran `a11y` six times, 12:51 to 12:53 local
time: 0 of 6 passed. Each failed on one check only, "UIA focus is on the
path field". GPUI reported the window active before and after the read and
the path field focused; the reader found no element with keyboard focus
among 49. Every other check passed. The scenario and reader files of the
previous commit (`src/`, `tests/native_smoke.rs` and the two reader files
at `507d7f12`, restored afterwards) failed the same way, 0 of 3, at 12:54.
So the changes of this round are not needed for the failure.

Earlier the same day an implementing agent's runs failed on the same check
at 11:32 and 11:34, then passed twice, and then sixteen in a row passed
from 11:43 to 11:45, eight with the previous harness files and eight with
the new ones (records on disk, not rerun). What changed on the host in
between is not known. The session was not locked (no `LogonUI`
process). Which window held the OS foreground was not read: the owner
ruling limits UI Automation to the launched process. The cause is not
established.

The third round departs from this: it reads whether the window being read
is the foreground window, on a reading of the ruling the owner has not
confirmed. See "The OS foreground answer beside the `a11y` focus check".
The owner confirmed that reading later the same day, and the failure
then recurred with the answer "no" (fourth round).

One more run at 13:06, after the performance runs and on the same scenario
code, passed, focus check included. So the state that fails the check
comes and goes on this host, on unchanged code.

What this means: GPUI can report the window active and the path field
focused while UI Automation reports focus on no element, so the scenario's
guard does not catch this state. One possible explanation is that the
window did not hold the OS keyboard focus; that was not read. A PASS of
the focus check depends on something the harness neither controls nor
records. R13.7 stays UNVERIFIED either way.

### Performance harness (task 7.3 preparation, not acceptance)

Correction to "Timing samples" above: it says the protocol and fixtures of
task 7.3 are "not started". A scoped Windows preparation now exists; task
7.3 stays open.

A new test target, `performance` (`tests/performance.rs` with
`tests/fixtures/performance/`), the paths task 7.3 names. The README
section "Performance measurement" says how to run it. Its dependencies 6.6
and 6.9 are not built, so this is scoped preparation.

Results of the orchestrator's runs at `6e2d002f`: release build, clean
tree, one run of each scenario, no other build running and no orchestrator
work on the host during the runs. Host load was not recorded, and whether
the machine was otherwise in use is not known.

| Scenario | Result |
| --- | --- |
| `fixture` | PASS, 1.9 s. 10,000 distinct IDs loaded, every collection CURRENT, 100 corpus entries, 11 of 11 negative controls refused |
| `startup` | PASS. 20 of 20 samples; p95 (rank 19) 802.8 ms against 5,000 ms; min 531.0, median 672.2, max 850.8 ms. Three untimed warm-ups: 745, 699 and 548 ms |
| `search` | PASS. 100 of 100 samples; p95 (rank 95) 110.3 ms against 250 ms; min 15.0, median 25.9, max 209.2 ms |

Sorted startup samples, ms: 531, 558, 579, 612, 616, 616, 634, 648, 656,
669, 676, 688, 688, 706, 712, 731, 740, 767, 803, 851. The search record
holds all 100 raw samples; 87 are under 50 ms and the slowest five are 113,
121, 136, 153 and 209 ms.

As the records state it (R14.1): Windows build 10.0.26300, x86_64; 32
logical cores (AMD Ryzen 9 8940HX); 63.2 GiB of RAM; NVIDIA GeForce RTX
5080 Laptop GPU, not software-emulated; disk type not recorded; display
scale 1.5; rustc 1.100.1; Desktop lock `33e01290...`; commit `6e2d002f`,
not dirty; release profile.

Facts of the two timed runs:

- Startup: the clock runs in the parent from just before the spawn to the
  line the child writes once a frame GPUI drew by itself shows the loaded
  corpus (the Agents tab CURRENT with 5,000, the list's count, the first
  rows). In every launch a row click selected the row afterwards, untimed.
- Search: the clock runs in the child from the dispatch of an entry's
  final input event to the first look at which no search is pending, the
  list state is the oracle's whole answer and the drawn frame shows it.
  The bound on how late a look can be was 6.5 ms at the median and 31.6 ms
  at most. First input events were 1,000.1 to 1,006.3 ms apart; final
  input events were 640.1 to 1,272.7 ms apart. The untimed warm-up pass
  over the 100 entries took 20.7 s.
- No window was active in any child record or search sample.

Earlier runs, kept as they were:

- At `f8ab1efc`, with the tree dirty (the orchestrator was editing these
  records during the runs, so they cannot be cited as clean): `fixture`
  FAILED with "the search judge refuses a good frame: the window was
  active during the sample". The cause was the orchestrator's own change
  in `f8ab1efc`: it made the search judge refuse a sample taken in an
  active window, and the frame the self-test builds carried no such fact.
  `6e2d002f` fixes the frame and adds an active window as an eleventh
  negative control. In the same session `startup` passed with a p95 of
  791.4 ms (502.4 to 903.1) and `search` with a p95 of 93.2 ms (14.4 to
  154.7).
- Reported by the implementing agent, on its own worktree at another
  commit while other agents were building on the host: 8 of 9 release
  runs passed. Startup p95 was 1,747.4, 4,707.9 and 3,125.8 ms, and two of
  those runs each had one launch over 5,000 ms. Search p95 was 171.5 ms
  (PASS), 519.3 ms (FAIL; that run also missed the pace) and 104.0 ms
  (PASS). Those records name another commit and cannot be cited for this
  branch, but they show that an earlier version of this harness on a
  busy host came close to the startup bound and exceeded the search
  bound. That load caused it is the agent's guess: no record holds the
  host's load.

Limits. Most are also in the record's own `limits` text; that the child
draws Light, that R14.4 is not measured, how far this host is above the
floor, and the R16.6 point are stated only here:

- A measurement on one host, not performance acceptance (R14.6 for
  Windows stays UNVERIFIED). The reference machine is not approved. The
  host is far above the floor R14 names (4 cores, 16 GiB), so these
  numbers say little about a floor machine. The disk type is not recorded.
  Note (2026-12-22, fifth round): the owner has approved this host as
  the reference machine for the Windows numbers. See
  "Owner decisions, second set, and fifth round (2026-12-22)".
- The timed child is the harness, not `vfa-desktop.exe`. The shipped
  binary has no saved-source store and cannot start into a populated
  browse. The child uses Kit's `init`, so it draws Light.
- Startup stops at the first populated frame. That the frame takes input
  at that moment is not shown, so the "interactive" of R14.2 is only
  partly covered.
- Input is in-process GPUI dispatch: the OS input path and IME are not
  included. A frame is GPUI's own drawn frame, not what the compositor
  displays. The window is not activated; GPUI may hold an inactive
  window's frames to one per 33.3 ms, and which pace applied to a sample
  is not recorded. Whether the window is active is sampled, not watched:
  in `search` at the look that ends each sample and once at the end, in
  `startup` once per launch after the timed interval.
  The records at `6e2d002f` say "a run in which it is active fails",
  which overstates this; the `limits` text was corrected afterwards, in
  a commit that changes that text only, and the runs were not repeated.
- Search covers the Agents collection, 5,000 of the 10,000 entities.
- R14.4 (cancellation) is not measured by this harness, and R14.5
  (navigation under scan and output pressure) is refused as not
  implemented: its surfaces are not built.
- The fixture is generated by `generator.rs` and checked against
  committed hashes; the 10,000 entities themselves are not committed.
  Note (2026-12-22, fifth round): the owner approved this as "version
  and commit the fixture". See
  "Owner decisions, second set, and fifth round (2026-12-22)".
- The target is not compiled or linted in CI. Adding a CI step is an
  external CI change, which R16.6 reserves for a separate authorization.
  Note (2026-12-22, fifth round): the owner authorized the step, and CI
  now lints the target by name and does not run it. See
  "Owner decisions, second set, and fifth round (2026-12-22)".
- The `.log` file beside a record is the child's raw stderr, not
  redacted.

Reported and not rerun: the implementing agent's mutants of the judges,
and the reviewer's finding that the first draft overstated "interactive"
and the frame pacing; the texts above are the corrected ones.

Owner decisions this leaves open: whether a generator with committed
hashes satisfies "version and commit the fixture"; which event the
one-query-per-second pace counts from (first events are 1 s apart here,
final events are not); the reference machine; and whether CI should lint
the `performance` target.

Note (2026-12-22, fifth round): the owner has answered all four, each
with approval. See "Owner decisions, second set, and fifth round (2026-12-22)".

### Gates and mutants of this round (orchestrator)

On the tree that became `f8ab1efc`, with rustc 1.100.1: `fmt --check`,
`check --locked --all-targets`, `clippy --locked --all-targets`, `clippy
--locked --test native_smoke` and `clippy --locked --test performance`
exit 0. `cargo test --locked` passes 108 tests (80 in `ui`).
`check_bootstrap.py --self-test` and `validate:gpui-ci` pass. The engine
was not touched and its gates were not rerun. For `6e2d002f`, which
changes `tests/performance.rs` only, `fmt --check` and `clippy --locked
--test performance` were rerun and exit 0; no other gate compiles that
file.

Three mutants were run by the orchestrator, each restored afterwards: the
sync made once at creation (fails one theme test), the shifted rectangles
(fails `reflow`) and a child that reports its window active (fails a debug
`startup` run on all 23 launches, with the verdict "not judged: 23 failed
checks").

All ten earlier native scenarios were run once at `f8ab1efc`. Nine passed:
bootstrap 0.8 s, bridge 0.8, admission 3.0, worker_shutdown 0.8, shell
0.9, catalog 7.0, catalog_watch 2.0, screenshots 10.5 of 60 and appearance
7.6 of 45. `a11y` failed, as described above.

## Windows follow-ups, third round (2026-12-22)

Scope: the brand row in `src/app.rs`, the `reflow` and `a11y` scenarios,
the UIA reader and the headless scale tests. No task box changes. The
orchestrator made the changes and ran everything in this section. Two
independent reviewers read the first version of the change without
building or running anything; what they found is marked "review".
Evidence, not committed: `%TEMP%\vfa-win-bootstrap-20261222-d`, `-d2`,
`-e`, `-f`, `-g` and `-h` (the final tree), with mutants in `-d-mutants`,
`-e-mutants`, `-f-mutants` and `-h-mutants`. Windows 11 at 150%, OS
appearance Dark.

### The sidebar name at larger text

This supersedes "Open defect" in the second round's reflow section. The
overpainting is fixed; what remains is a design choice.

Note (2026-12-22, fourth round): the owner made that choice. The name
wraps onto two lines and is no longer cut, so the truncation, its checks
and its mutants below describe a version that no longer exists. See "The
sidebar name wraps onto two lines".

Correction to that section: it says the name ran "about 20 logical px
into the main area". That was the part visible before the mask. With the
fix removed, the name's box at doubled text is 232 px wide from x = 80, so
the name ran 144 px past the 168 px edge.

The fix, in `src/app.rs`: the name has an element ID (`brand-name`) and
`.min_w_0().truncate()`, so it is cut with an ellipsis inside the sidebar
instead of painting over the main area, and the brand row lost its right
padding (`pl_1` for `px_1`). In the `reflow` images the three layouts at
the default text size show "Vanguard Frontier" whole, and the doubled-text
layout shows the mark and "Va…".

Truncation is the orchestrator's default, not an owner decision. "Va…"
does not name the product; the window title still does. Wrapping the
name, hiding it when it does not fit and a sidebar sized in rems are the
alternatives, and the choice is the owner's.

Measured by `reflow` on the final tree (DirectWrite, 150%):

| Layout | Shaped name | Box of the name | Strip right of the sidebar |
| --- | --- | --- | --- |
| default, 640x400 and short (rem 16) | 115.9 px | 116.0 px | 18 device px wide, one colour |
| doubled text (rem 32) | 231.8 px | 71.3 px | 36 device px wide, one colour |

What is checked now:

- Headless (`tests/ui/scale.rs`): the name's box is inside the sidebar at
  the default and the doubled text size, and in each of the sweep's 360
  cases. Box only. By the reviewer's arithmetic the test platform's text
  (0.6 em a character, about 143 px for the name) is wider than the row's
  119 px even at the default size, so the headless cases all judge a cut
  name; derived, not observed.
- `reflow`, in each of the four layouts: the box is inside the sidebar
  (the child's verdict, and the parent on the recorded rectangle), and the
  raw frame, before masking, is one colour between the sidebar's edge and
  the main area's content over the name's height, so no glyph was painted
  past the edge there.
- `reflow`, in the three layouts at the default text size: the box is at
  least as wide as the name shaped by the window's text system in the
  theme's font at the sidebar's size and weight.

The frame check and the width check came from the review: a box inside
the sidebar says nothing about text whose clip was lost, and nothing
about a name cut at the default size.

| Mutant of `src/app.rs` | Result |
| --- | --- |
| `.min_w_0().truncate()` removed (the state before the fix) | The headless test fails (a 143 px box from x = 40). `reflow` FAIL at doubled text on "the sidebar name stays inside the sidebar" (a 232 px box). Run before the frame and width checks existed |
| `.truncate()` replaced by `.whitespace_nowrap()`: the box still shrinks, the clip is gone | `reflow` FAIL at doubled text on "nothing is painted between the sidebar and the main area's content", and on nothing else. The headless tests were not run on it; they judge the box only |
| the row's right padding restored (`px_1`) | `reflow` FAIL in the three default-size layouts on the width check: the box is 115.3 px, 0.6 px short of the shaped name. The image still shows the whole name without an ellipsis, so the check is stricter than the eye |
| the row narrowed further (`pr_4` added) | `reflow` FAIL on the same check: the box is 103.3 px and the image shows the name cut with an ellipsis after twelve characters |

So the first version of this fix, which kept the right padding, left the
name's box 0.6 px short at the default size. The name was not visibly cut
on this host. The margin is now about 3 px.

The mutants ran before the last edits to `tests/native_smoke.rs`, which
renamed the width check and changed comments. In their records the check
is called "the sidebar name is shown in full at the default text size".
The right-padding mutant was rerun on the final tree and fails in the
same three layouts on the check's final name, "the box of the sidebar
name is as wide as the shaped name at the default text size".

Limits: 150% with this host's fonts, not 200%. With another font or scale
the 3 px margin may not hold, and only `reflow` on Windows would notice.
The strip is the main area's left padding over the name's height: text
painted past the sidebar's edge has to cross it, but overpainting
anywhere else is still not judged. What an ellipsis leaves of the name at
doubled text is not judged. Not R13.6 acceptance.

### The OS foreground answer beside the `a11y` focus check

What changed:

- The reader (`tests/uia_probe.ps1` with `tests/uia_icon_reader.cs`) says
  whether the window it reads is the OS foreground window, before and
  after the read. It calls `GetForegroundWindow` and compares the result
  with the handle being read. Only the yes or no leaves the function.
- `a11y` requires both answers to be present and records them
  (`uia.foreground`). `app_launch` records them and does not judge them.
- The focus check is as strict as before: whenever GPUI reports the
  window active before and after the read, UIA focus must be on the path
  field. If the window was not in the foreground throughout, the failed
  check says so. The failure is not excused.
- New, wherever the window is: UIA may report focus on no element, but
  never on an element other than the path field.
- When GPUI reports the window inactive, the focus check is not made.
  That skip is older than this round. The result now names the check in a
  new top-level `not_judged` field and the parent prints one line, so such
  a PASS cannot be read as one that judged focus.

An intermediate version skipped the focus check whenever the window was
not in the foreground. The review showed what that does: it turns the
nine failures of the second round into passes, on a hypothesis nobody has
observed. It was withdrawn before any commit. The foreground answer is a
diagnosis, not an excuse.

On the owner ruling: this departs from the second round. That round did
not read the foreground and gave the ruling as its reason. This round
reads one thing: whether the window being read is the foreground window.
UI Automation stays scoped to the launched process and its window. The
new call names no other application, and its result is compared and
dropped: the foreground handle is not kept, reported or queried, and
nothing changes the foreground. The ruling says never to touch the
foreground. That this read is allowed is the orchestrator's reading, which
the owner has not confirmed and may overrule.

Note (2026-12-22, fourth round): the owner confirmed it ("Allowed, keep
it").

Observed: eleven `a11y` runs without a mutant (13:38 to 14:10)
had the window in the foreground before and after the read, GPUI active
and UIA focus on the path field. All passed. Five `app_launch` runs had
both answers yes and reported keyboard focus, which none of the second
round's three runs did.

Not observed: the failing state. No record without a mutant has a
foreground answer of no, so the cause of the nine failures is still not
established. A possible mechanism, read from the pinned sources by the
reviewers, with the cited lines checked by the orchestrator: the flag
GPUI reports as "active" is a cached value, seeded when the window is
created (`gpui-pre` 0.3.12 `src/window.rs:1716`) from `GetActiveWindow`,
the thread's active window (`gpui-pre-windows` 0.3.12
`src/window.rs:893`). UIA focus comes from AccessKit, which reports it
only while it holds the window to be focused (`accesskit_consumer` 0.38.0
`src/tree.rs:541`); that flag is seeded from `GetForegroundWindow() ==
hwnd` (`gpui-pre-windows` `src/window.rs:1084`). Both are then updated on
`WM_ACTIVATE` (`gpui-pre` `src/window.rs:2186`, `gpui-pre-windows`
`src/events.rs:806`). So the two can disagree from their seeds until the
next `WM_ACTIVATE`, and also when AccessKit's update is skipped, which
the code does without a trace while its state is borrowed. Either would
give "GPUI active, UIA no focus". Derived from source, not observed. The
next failure will carry the foreground answer.

Note (2026-12-22, fourth round): it did. The failing state came back
from 15:00, ten runs in a row, each with the foreground answer no. See
"The failing `a11y` state came back, with the foreground answer "no"".

| Mutant | Result |
| --- | --- |
| The reader answers no before the read; focus is where it should be | PASS, nothing under `not_judged` |
| The reader answers no and reports focus on no element (the supposed state of the nine failures) | FAIL on "UIA focus is on the path field (the window was not the OS foreground window throughout: before the read false, after it true)" |
| The reader answers no and reports focus on the Load path button | FAIL on that check and on "UIA reports focus on no element other than the path field" |
| The reader gives no answer before the read | FAIL on "the reader says whether the window was the OS foreground window" |
| The child reports its window inactive and the reader reports no focus | PASS, with the focus check under `not_judged` and one line printed |

Limits: the reader's two answers are two instants, not a watch over the
read. The mutants change what the reader or the child reports, not the
desktop: no run had the window really in the background. Every scenario's
result carries `not_judged`, but only this conditional focus check can
appear in it; facts a scenario always records without judging, such as
`app_launch`'s foreground answers, are not listed there. R13.7 stays
UNVERIFIED.

### The reader's command line (review)

Found by the review, not by a run. The reader script travels as one
`-EncodedCommand` argument, and Windows refuses a command line over
32,767 characters. Before this round the encoded script was 29,344
characters with LF line ends. The lines added in the first version of
this round's change, code and comments in about equal parts, brought it
to 32,016 with LF and 32,756 with CRLF, before the shell's path and the
other arguments (about 130 more). A CRLF checkout would have been over
the limit, and `.gitattributes` does not pin the file. This checkout is
LF, so every run passed. The file as committed, comments included, would
need 32,260 with LF and 33,008 with CRLF, so the filter below is what
keeps a CRLF checkout working. Sizes computed from the files, by the
orchestrator and again by a reviewer.

The scenario now sends the script without its comment lines and with LF
line ends, 22,920 characters encoded. It refuses a script with a
here-string or a block comment, which the filter could not tell from
code, and it fails with a message when the encoded script exceeds 31,000
characters. With the file rewritten to CRLF, `a11y` passes. With the
limit set to 20,000 it fails closed, and the record says "needs 22920
characters of command line; 20000 are allowed". The spawn failure itself
was not reproduced.

### Gates and runs of this round (orchestrator)

With rustc 1.100.1: `fmt --check`, `check --locked --all-targets`, `clippy
--locked --all-targets`, `clippy --locked --test native_smoke` and `clippy
--locked --test performance` exit 0. `cargo test --locked` passes 109
tests (81 in `ui`). `check_bootstrap.py --self-test` and
`validate:gpui-ci` pass. `tests/native_smoke.rs`, comments in
`tests/uia_probe.ps1` and one comment in `tests/uia_icon_reader.cs`
changed again after `cargo test`, `check`, `clippy --all-targets`, `clippy
--test performance` and the two scripts ran; none of those compiles or
reads the three files. `fmt --check` and `clippy --test native_smoke` ran
after the last change. The engine was not touched and its gates were not
rerun.

All twelve native scenarios ran once on the final tree, 14:09 to 14:10,
with no other build running, and passed with nothing under `not_judged`:
bootstrap 1.1 s, bridge 0.9, admission 3.2, worker_shutdown 0.8, shell
0.9, catalog 7.0, catalog_watch 2.2, a11y 2.5, screenshots 10.4 of 60,
appearance 7.2 of 45, app_launch 2.7 of 75 and reflow 11.5 of 60. The
same twelve had passed at 14:00 to 14:02, before the last comment edits,
and `a11y` 3 of 3 at 13:57 on the same focus rule.

Not rerun: the performance scenarios. Their numbers in the second round
were measured before this change to `src/app.rs`.

## Owner decisions and fourth round (2026-12-22)

Scope: the brand row in `src/app.rs`, a Light colour override in
`src/lib.rs`, `tests/ui/theme.rs`, `tests/ui/scale.rs`,
`tests/support/reachability.rs`, the `reflow` and `screenshots` scenarios
and the four published images. No task box changes. The orchestrator made
the changes and ran everything in this section. A read-only workflow of
three agents mapped the colour pairs, proposed values and rechecked the
arithmetic; two independent reviewers then read the combined change
without building or running anything. What they found is marked "review".
Evidence, not committed: `%TEMP%\vfa-win-bootstrap-20261222-i`, `-j`,
`-k` and `-l` (the final tree), with mutants in `-i-mutants` and
`-k-mutants`, and `%TEMP%\vfa-win-shots-20261222` for the published
images. Windows 11 at 150%, OS appearance Dark.

### What the owner decided

The orchestrator put four questions to the owner on 2026-12-22. The
answers:

| Question | Answer |
| --- | --- |
| PR #271, whose only red workflow is a macOS job GitHub never started | Leave it as is: no rerun of that job, no merge |
| The sidebar name at doubled text | Wrap to two lines (not truncation with an ellipsis, the orchestrator's default in the third round) |
| The reader's comparison of `GetForegroundWindow` with the handle being read | Allowed, keep it |
| The four Light colour pairs below their WCAG bound | Fix them now |

So the sentence in the third round that the foreground read is "the
orchestrator's reading, which the owner has not confirmed and may
overrule" no longer holds: the owner confirmed it. The read is unchanged.

### The sidebar name wraps onto two lines

This supersedes "The sidebar name at larger text" in the third round: the
name is no longer cut with an ellipsis, and the checks and mutants that
section lists for the truncating version no longer exist in that form.

The brand row (`src/app.rs`) is now a wrapping row. The mark sits in a box
of its own (`brand-mark`). The name (`brand-name`) is a wrapping row of
two boxes, one per word (`brand-name-first`, `brand-name-second`), 4 px
apart. It may shrink to the row and clips whatever does not fit. Where
the name does not fit beside the mark it moves below it, and where it
does not fit on one line there either, the second word moves under the
first.

Why two boxes and not one text: GPUI breaks a wrapped line before the
space that does not fit, so a single text "Vanguard Frontier" drew the
second line indented by that space (seen in the frame of
`-i\reflow-1`). The word boxes do not shrink, so a word wider than the
row is cut at the name's edge, not squeezed.

Measured by `reflow` on the final tree (`-l`), logical pixels:

| Layout | Mark | Name | First word | Second word |
| --- | --- | --- | --- | --- |
| Default text (rem 16), three window sizes | 20x20 at 12, 76.67 | 117.33x22.67 at 40, 75.33 | 62.00 wide at 40, 75.33 | 51.33 wide at 106, 75.33 |
| Doubled text (rem 32) | 40x40 at 24, 150 | 127.33x90.67 at 24, 206 | 124.00 wide at 24, 206 | 101.33 wide at 24, 251.33 |

The words shaped in the theme's font are 61.99 and 50.08 px at rem 16,
123.98 and 100.16 px at rem 32. The orchestrator looked at the frames of
an earlier run of the same layout (`-i\reflow-2`): at doubled text the
mark, then "Vanguard" and "Frontier" on two left-aligned lines; at the
default size one line beside the mark.

What `reflow` now checks for the name, in every layout unless it says
otherwise:

- "the sidebar name stays inside the sidebar" and "nothing is painted
  between the sidebar and the main area's content", as before;
- "each word of the sidebar name is whole: inside the name's box and as
  wide as the shaped word": each word's box lies in the name's box, is at
  least as wide as the shaped word and at most 2 px wider (GPUI rounds
  the word up to a whole logical pixel and then to a device pixel, so
  the box is up to 1.3 px wider on this host; a space is 3.8 px);
- "the sidebar mark is drawn in its box" (new, review): the mark's pixels
  are compared as in the `screenshots` scenario, which `reflow` recorded
  before and did not judge. The tolerances were measured at 150%; a
  reviewer's simulation, not a run, expects the smaller mark of a 100%
  display to miss them;
- at the default size: "the box of the sidebar name is as wide as the
  shaped name" and "the sidebar name is on one line beside the mark";
- at doubled text: "the sidebar name is below the mark" and "the two
  words of the sidebar name are one above the other".

The headless test
`the_sidebar_name_stays_inside_the_sidebar_at_default_and_doubled_text`
also asks, at doubled text, that the name is below the mark and the
second word under the first (`name_not_stacked` in
`tests/support/reachability.rs`; the `reflow` child records the same
predicate's verdict). That test sees the test platform's synthetic text,
which is wider than a real font's: there the name is below the mark even
at the default size, and at doubled text each word is 135 px in a 127 px
box. So the headless test judges boxes only, and whether a word is whole
is judged natively.

Mutants of `src/app.rs` on the final checks (`-k-mutants`), each restored
afterwards and the file compared with its copy:

| Mutant | Headless test | `reflow` |
| --- | --- | --- |
| The outer row does not wrap | FAIL, name not below the mark | FAIL at doubled text: words not whole, name not below the mark, words not one above the other |
| The name's row does not wrap | FAIL, second word not under the first | FAIL at doubled text: words not whole, words not one above the other |
| The second word is " Frontier", with a leading space | PASS | FAIL in all four layouts on the word check, and on "one line beside the mark" at the default size |
| `px_1` in place of `pl_1` (4 px less room) | PASS | FAIL on "one line beside the mark" in the three default-size layouts, and on the word check at doubled text |
| The name's row neither wraps nor clips | FAIL, second word not under the first | FAIL at doubled text: the strip check, the word check, words not one above the other |
| The mark's image replaced by an empty box of the same size | PASS | FAIL in all four layouts on "the sidebar mark is drawn in its box" |

Review, and what was done:

- The first version of this change judged two lines by the height of the
  name's box against the default layout's. A reviewer showed from the
  sources that a single wrapped text with an indented second line would
  have passed it (derived, not run). That check is gone; the word boxes
  replace it, and the leading-space mutant above is the nearest case that
  can still be built.
- No headless test guarded the decision: both headless checks compared
  only the name's box with the sidebar. The stacking check was added.
- `reflow` recorded the mark's pixel comparison and never judged it. It
  judges it now.
- A comment said a narrow box "breaks" a word; it is cut. Fixed.

Limits. Only rem 16 and rem 32 are judged natively. Derived from the
measured widths and not run: just above the default size the name moves
below the mark and stays on one line, it wraps from about rem 19.5, and
above about rem 32.5 the first word no longer fits and is cut (at rem 32
it has 3.3 px to spare). The drawn words are not read: the checks use
boxes and shaped widths, and the strip check sees only text painted past
the sidebar's edge. A word cut by less than half a pixel is not noticed.
All of this is at 150% with one font. Not R13.6 acceptance.

The first version's four mutants (`-i-mutants`) were run against the
height-ratio check and say nothing about the final checks.

### The Light colours now meet their bounds

This supersedes "Findings awaiting an owner decision" under "Theme: what
was drawn": the four pairs are fixed in Light, and the ratchet that held
them is gone.

`vfa_desktop::apply_light_contrast` (`src/lib.rs`), which `init` calls
between Kit's `init` and the first sync with the OS appearance, changes
two colours of Kit's Light theme: the focus ring from `#a3a3a3` to
`#737373`, the grey of Kit's `neutral-500`, which its Dark theme uses for
the ring too, and muted text from `#737373` to `#656565`. It edits the Light theme Kit holds and
reloads on every change of mode, not the live colours, which that reload
replaces. It gives the edited theme a name of its own, because Kit's
theme registry puts back any theme it knows by name when it changes. Dark
is not touched.

| Pair (Light) | Before | Now | Bound |
| --- | --- | --- | --- |
| `muted_foreground` on `secondary` (the "Checkout" caption) | 3.76:1 | 4.63:1 | 4.5:1 |
| `ring` on `background` | 2.52:1 | 4.74:1 | 3:1 |
| `ring` on `secondary` (Kit's Input in the context bar) | 2.00:1 | 3.76:1 | 3:1 |
| `ring` on `secondary_active` (a focused, selected tab) | 1.70:1 | 3.20:1 | 3:1 |
| `ring` on the tab hover fill (a focused tab under the pointer) | 2.32:1 | 4.35:1 | 3:1 |
| `muted_foreground` on `background` | 4.74:1 | 5.83:1 | 4.5:1 |

The fifth row was in no record: the mapping agent found it. The "Before"
figures are what the test printed with the override removed, and "Now"
what it prints on the final tree. In Dark the same pairs measure 6.00,
4.18, 3.19, 3.40, 3.75 and 7.85, as before the change. The margins are
thin by intent, so that Light changes as little as possible: `#787878`
for the ring gives 2.98:1 on a selected tab and `#676767` for muted text
gives 4.49:1 in the context bar (both run as mutants below).

`tests/ui/theme.rs`:

- `token_contrast_meets_wcag` replaces
  `token_contrast_meets_wcag_except_the_recorded_findings`. It runs
  through `vfa_desktop::init`, lists 13 pairs (the 11 of before, the
  selected-tab ring and the hovered-tab ring), visits Light, Dark and
  Light again, and allows no exception. The table of known failures, its
  size limit and its drift tolerance are removed.
- `the_light_contrast_override_changes_only_ring_and_muted_text_in_light`
  compares every colour of the theme by name with Kit's stock themes:
  just after the override, after Dark and back, and after a change to
  Kit's theme registry. Four Light colours differ and no Dark one: the
  ring, muted text and two colours Kit derives from muted text, the table
  footer text and the description-list label text. The shell paints
  neither of those two.

Correction to the mapping agents: they reported that only the table
footer text follows muted text. The test showed the description-list
label text does too. A reviewer then found why: Kit's Light theme file
writes that colour under a key its schema does not read, so the value is
dropped and the fallback applies. If Kit corrects the key, this test will
say so.

Mutants of `src/lib.rs`, each restored afterwards:

| Mutant | Result |
| --- | --- |
| `init` does not call the override | contrast test FAIL on the five Light pairs at their "Before" ratios |
| The live colours are edited, not the theme | both tests FAIL: the next load of the mode puts Kit's colours back |
| The edited theme keeps Kit's name | override test FAIL after the registry change, the ring back at Kit's value |
| Ring `#787878` | both FAIL; 2.98:1 on a selected tab |
| Muted text `#676767` | both FAIL; 4.49:1 in the context bar |

Still open, found by the review and not part of the owner's decision.
Around a focused control Kit draws a 3 px band in the ring colour at half
opacity, and gives a 1 px border in the ring colour only to controls
that have a border. "Choose folder" (primary) and "Clear filters" (ghost)
have none, so the band is their only focus indicator. The orchestrator
read this in the pinned source (`gpui-component` 0.9.1
`src/styled.rs:256-263`, `src/button/button.rs:724-729`) and recomputed
the band: 1.96:1 on the window background and 1.80:1 in the context bar
in Light (1.53 and 1.38 before the change), 1.87:1 and 1.78:1 in Dark.
All are below 3:1. It is colour arithmetic, not a look at the drawn
frame. Whether the band itself must reach 3:1 is a reading of SC 1.4.11
left to the owner; no ring grey lighter than about `#2a2a2a` on the
window background, or about `#212121` in the context bar, would bring a
half-opacity band there, so the ring colour alone is not the fix.

Note (2026-12-22, fifth round): the owner chose to try both fixes and
then decide. Nothing is kept until then and the finding stays open. See
"Owner decisions, second set, and fifth round (2026-12-22)".

Other limits. The ratios are computed from the theme's colours; no drawn
pixel is measured, and a 1 px ring at 150% may be anti-aliased. The
darker ring would have 3.78:1 against the primary button's fill where it
had 7.11:1, but no ring is drawn on that button. The pairs are still
copied by hand from `src/app.rs`. Every headless test and native child
that starts from Kit's `init` without calling the override draws Kit's
stock Light; `reflow` and `appearance` use the application's `init`, and
`screenshots` now calls the override, so the four published images were
drawn again with the application's Light colours
(`VFA_SCREENSHOT_DIR=static/img/desktop`, PASS, 11.3 s of 60). R13.8
stays UNVERIFIED: this is arithmetic and in-process drawing.

### The failing `a11y` state came back, with the foreground answer "no"

This contradicts the third round, which says the failing state did not
recur and that no record without a mutant has a foreground answer of no.

From 15:00 to 15:26 local time `a11y` failed ten times out of ten, on
the one check "UIA focus is on the path field (the window was not the OS
foreground window throughout: before the read false, after it false)".
In each run GPUI reported the window active before and after the read and
the path field focused; the reader said the window was not the OS
foreground window at either instant. Eight runs were on this round's
working tree, the last at 15:26 after the review's comment changes. Two
were a control on the committed tree `98c4bb31`, with
this round's changes set aside and restored afterwards; that tree had
passed at 14:09 with both answers yes. So the failure does not come from
this round's changes. Two `app_launch` runs between 15:00 and 15:15
passed with both foreground answers no and no keyboard focus
reported.

What is now observed: in every run without a mutant that has a
foreground answer, twenty-one `a11y` runs on this host on 2026-12-22,
"yes" came with UIA focus on the path field (eleven runs) and "no" with
focus on no element (ten runs), while GPUI reported its window active in all
of them. That fits the mechanism read from the sources in the third
round. It is a correlation over one afternoon on one host, not a proof
of cause.

Not known: why the window was not the foreground window when it was
read in those twenty-six minutes. The reader samples two instants, so
whether the window ever held the foreground in a run is not known
either. Which window held it was not read, by the owner ruling. The harness may not bring its window forward
either, so it cannot make the check pass, and the check is not weakened:
`a11y` is a FAIL in the final run of this round. R13.7 stays UNVERIFIED.

### Gates and runs of this round (orchestrator)

With rustc 1.100.1, on the final code: `fmt --check`, `check --locked
--all-targets`, `clippy --locked --all-targets`, `clippy --locked --test
native_smoke` and `clippy --locked --test performance` exit 0. `cargo
test --locked` passes 110 tests (82 in `ui`). `check_bootstrap.py
--self-test` and `validate:gpui-ci` pass. The engine was not touched and
its gates were not rerun.

All twelve native scenarios ran once on the final tree, 15:13 to 15:14.
Eleven passed with nothing under `not_judged`: bootstrap 0.7 s, bridge
0.8, admission 3.0, worker_shutdown 0.8, shell 0.9, catalog 7.9,
catalog_watch 2.0, screenshots 11.3 of 60, appearance 8.2 of 45,
app_launch 4.2 of 75 and reflow 11.8 of 60. `a11y` failed, as described
above.

Not rerun: the performance scenarios. Their numbers in the second round
were measured before these changes to `src/app.rs` and `src/lib.rs`.

PR #271 stays open and unmerged by the owner's decision. At `98c4bb31`
ten of eleven workflows had passed; the eleventh is red only because
GitHub never started `Engine + TUI macos-latest`.

## Owner decisions, second set, and fifth round (2026-12-22)

### What the owner decided

After the fourth round was pushed (`0b610e68`), the owner answered four
more questions on 2026-12-22:

- The focus indicator of the two buttons without a border ("Choose
  folder" and "Clear filters"), Kit's half-opacity band below 3:1: try
  both fixes, then decide. The first turns Kit's soft band off for the
  whole application, so a focused control gets a solid line instead. The
  second gives only those two buttons a border, which takes the ring
  colour on focus. Both are to be built as prototypes, measured and
  shown, and nothing is kept until the owner chooses. The finding stays
  open.
- A reload bound for a burst of file notifications still in flight: no
  limit, as today. This closes the question left open in "The notify
  burst test" and in the matching bullet under "Still unverified".
- The Windows icon: keep the full badge at 256 px; the small sizes show
  the footer-free mark. No change. This is not the older question, in
  "The small window icon", of whether to judge an exact check of the small
  class icon. That question was not asked and stays open.
- The performance protocol (R14), all four points approved:
  1. A generator with committed hashes satisfies "version and commit the
     fixture".
  2. The pace of one query per second is counted between the first input
     events of the queries.
  3. The Windows 11 reference host is the reference machine for the
     Windows numbers.
  4. A CI step that compiles and lints the `performance` target is
     authorized. This is the separate authorization R16.6 requires for an
     external CI change.

### CI now lints the `performance` target

This supersedes the statements above that no CI job compiles or lints the
target. The change is commit `4995e8bf`.

- `.github/workflows/gpui-desktop-ci.yml`, the Linux x64 job: a new step
  "Clippy (performance by name, not run)", directly after the
  `native_smoke` lint.
- `.github/workflows/cross-platform-ci.yml`, the Desktop job: a new step
  "Clippy (performance by name, Windows only, not run)", with the
  condition `runner.os == 'Windows'`, directly after the all-targets
  clippy. It does not run on macOS. It exists because
  `tests/performance.rs` has a Windows-only module that the Linux job does
  not compile.
- `tests/gpui-ci-contracts.test.mjs`: the Linux step is in the exact list
  of allowed steps, and a small new contract pins the Windows step, its
  condition, the job's condition, its matrix with the Windows leg, its
  `bash` shell and no `continue-on-error`. The orchestrator ran it: 80
  tests, 80 pass (60 before). Of the 20 new tests, 19 are rejected
  mutations (5 for the Linux step, 14 for the cross-platform job) and 1 is
  the positive test of the new contract.
- Review: an independent read-only review of the first version found that
  the new contract accepted a Desktop job without a Windows leg, pinned to
  macOS, never run, or with another default shell. The pins for that
  and five mutants (those four and a job that continues on error) were
  added afterwards.
- `tools/vfa-desktop/tests/performance.rs`: only the text of `LIMITS`
  changed. It now states the approvals of the reference machine, the
  pace and the fixture with their date, and that CI lints the target by
  name and never runs it.
  Records made from now on carry the new text; earlier records carry the
  old one. The harness still says it is not performance acceptance, still
  does not judge the floor of 4 cores, 16 GiB and an SSD, and still
  records the disk type as "not recorded".
- `tools/vfa-desktop/README.md`: the two statements that no CI job
  compiles or lints the target, and the three limits marked as owner
  decisions, were corrected.
- `catalog/asset-integrity.json` was refreshed, because the contract
  test is in the hashed `tests/` tree at the repository root.

On this host, with rustc 1.100.1, `clippy --locked --test performance`
with `-D warnings` exits 0 in both flag orders the workflows use. The
Linux lint of this target had never been run anywhere before the push.
CI on `4995e8bf` then ran both new steps, and both passed: "Clippy
(performance by name, not run)" in the Linux x64 job and "Clippy
(performance by name, Windows only, not run)" in the Windows leg of the
Desktop job. Neither job runs the target. This is lint evidence, not a
measurement.

### What the performance approvals change and what they do not

Verified facts. The orchestrator read the reference host on 2026-12-22
with read-only queries outside the harness (`Get-CimInstance` of
`Win32_Processor` and `Win32_ComputerSystem`, and `Get-PhysicalDisk`): 16
cores and 32 logical processors, 63.2 GiB of memory, and one disk reported
as an SSD on an NVMe bus. That is above the protocol's floor of four
logical cores, 16 GiB and an SSD. The harness does not read the disk type,
so no performance record carries it. The last clean release runs are at
`6e2d002f`, and `tools/vfa-desktop/src` changed after that (`d93bb716`,
`7529b754`, `58a3cbe2`).

Judgment (the orchestrator's):

- The approvals remove four stated caveats. They do not make R14.2 or
  R14.3 verified on Windows.
- R14.2 also stays open for two reasons the approvals do not touch. The
  startup clock stops at the first populated frame, which is not shown to
  take input (the "interactive" of R14.2), and the timed child is the
  harness, not `vfa-desktop.exe`.
- For R14.3 the stated limits remain: the harness child and not the
  shipped binary, the Agents collection only, in-process input, and GPUI's
  drawn frame, not the compositor's.
- Task 7.3 stays open and no task box changes.

Unknowns. R14.4 and R14.5 are not measured. R13.7 stays UNVERIFIED. macOS
stays deferred.

### Performance rerun on the approved protocol

Run by the orchestrator on 2026-12-22, 17:38 to 17:44 local time, at
`92637712` with a clean tree, as a release build with rustc 1.100.1.
Evidence: `%TEMP%\vfa-win-perf-20261222-ref`, not committed. These are
the first runs after the owner's approvals and after the source changes
of the third and fourth rounds. No build, agent or other scenario was
running; a CI poll was asleep in WSL. The harness does not record the
host's load.

| Run | Outcome | Samples | p95 | min | max | Budget |
| --- | --- | --- | --- | --- | --- | --- |
| `fixture` | PASS | none (no timing) | | | | |
| `startup`, first | PASS | 20 | 869.9 ms | 581.3 ms | 877.0 ms | 5,000 ms |
| `search`, first | PASS | 100 | 133.6 ms | 18.1 ms | 193.7 ms | 250 ms |
| `startup`, second | PASS | 20 | 775.1 ms | 561.2 ms | 796.6 ms | 5,000 ms |
| `search`, second | PASS | 100 | 136.6 ms | 18.2 ms | 389.8 ms | 250 ms |

Verified in the five records: no failed check; the commit with
`"dirty": false`; one binary for all five; the profile directory
`release` with debug assertions off; the fixture hashes; the lockfile
hash; OS build 10.0.26300; the CPU with 32 logical cores; 67,833,212,928
bytes of memory; the GPU and its driver in the four runs that open a
window; the method. Those are the fields R14.1 names. The disk type is
"not recorded" in every record; it was read outside the harness (see
above). The p95 is the nearest rank: sample 19 of 20 and sample 95 of
100, with no sample excluded.

One sample of the second `search` run took 389.8 ms, above the 250 ms
budget. It is in the record and in the list below. The criterion is the
95th percentile, which is 136.6 ms in that run.

The pace: first input events were 1,000.1 to 1,006.7 ms apart in both
`search` runs, which is the reading the owner approved. Final input
events were 551.2 to 1,408.5 ms apart in the first run and 754.0 to
1,215.8 ms in the second.

Judgment (the orchestrator's). On the approved reference machine and
under the approved readings, search stayed within the 250 ms of R14.3
twice, and the populated frame of startup came within the 5,000 ms of
R14.2 twice. Neither criterion is recorded as verified. Each record
still says it is not performance acceptance, and the limits above
stand: the timed child is the harness and not `vfa-desktop.exe`, the
startup clock stops at a frame that is not shown to take input, search
covers the Agents collection, input is dispatched in process, and a
frame is GPUI's drawn frame. Acceptance belongs to task 7.3, which
depends on tasks 6.6 and 6.9.

For comparison, the last clean runs before this round, at `6e2d002f`:
802.8 ms and 110.3 ms.

Raw samples, as the protocol asks, rounded to 0.1 ms; the records hold
them in full:

First `search` run, 100 samples in run order, ms:

```text
28.7, 31.0, 34.5, 33.6, 32.3, 31.0, 31.5, 28.8, 27.4, 32.2, 25.7, 23.6,
30.1, 35.0, 32.4, 28.2, 31.8, 28.0, 26.7, 28.1, 29.6, 38.7, 30.0, 30.8,
36.9, 47.4, 35.2, 44.8, 25.2, 36.2, 30.5, 35.1, 34.3, 21.6, 145.5, 85.8,
193.7, 18.1, 165.4, 116.8, 134.0, 19.6, 141.0, 91.1, 107.8, 18.6, 115.3,
103.3, 133.6, 23.3, 32.3, 27.1, 47.3, 35.8, 38.4, 35.3, 35.7, 29.4,
25.6, 35.6, 35.6, 33.8, 30.1, 36.5, 37.5, 31.7, 35.2, 34.8, 30.5, 37.7,
28.3, 30.7, 33.4, 30.8, 32.1, 27.3, 32.9, 26.7, 24.2, 33.8, 28.3, 34.7,
39.2, 30.5, 33.5, 31.6, 31.6, 26.1, 29.2, 31.6, 23.3, 20.6, 20.7, 23.2,
26.2, 19.7, 18.8, 20.8, 19.6, 21.2
```

First `startup` run, 20 samples in run order, ms:

```text
714.9, 747.6, 770.0, 828.0, 767.4, 750.0, 745.0, 696.4, 686.4, 735.4,
858.3, 869.9, 877.0, 794.9, 786.7, 759.7, 752.5, 581.3, 727.2, 710.6
```

Second `search` run, 100 samples in run order, ms:

```text
31.5, 33.6, 30.4, 30.0, 26.3, 44.6, 35.2, 32.0, 65.9, 32.1, 29.6, 30.6,
28.3, 27.5, 33.2, 30.5, 32.4, 29.9, 36.8, 29.7, 28.8, 29.6, 36.4, 32.9,
29.8, 34.3, 36.8, 45.2, 35.7, 34.8, 31.6, 37.7, 41.4, 20.0, 389.8, 84.5,
161.7, 18.2, 178.4, 140.2, 148.4, 20.1, 132.5, 99.1, 119.2, 28.6, 136.6,
105.5, 126.5, 24.5, 35.6, 30.3, 32.1, 26.7, 35.0, 30.1, 29.1, 32.9,
32.0, 29.8, 41.2, 46.0, 30.5, 33.7, 31.0, 59.1, 38.2, 41.0, 35.6, 31.9,
31.7, 33.5, 27.3, 29.9, 28.2, 37.8, 27.4, 37.7, 30.2, 29.0, 33.3, 31.8,
38.0, 27.5, 29.6, 29.1, 31.4, 136.3, 97.4, 34.1, 21.2, 20.5, 21.2, 24.0,
22.8, 33.8, 24.3, 19.7, 20.9, 20.6
```

Second `startup` run, 20 samples in run order, ms:

```text
755.4, 729.7, 757.8, 761.7, 774.4, 718.9, 774.0, 579.4, 796.6, 741.0,
704.5, 731.0, 748.7, 706.7, 775.1, 561.2, 751.5, 580.1, 743.3, 750.7
```

### Focus indicator prototypes (not kept)

Built by the orchestrator in a scratch worktree at `4995e8bf`, with a
temporary patch that is not committed and not in the tree. Evidence:
`%TEMP%\vfa-win-focus-proto-20261222`, one directory each for today's
look, the first fix and the second fix; not committed. Windows 11 at
150%, so 1 logical px is 1.5 device px.

Method. The child of `native_smoke --scenario screenshots` moved the
focus to each button with Tab, sent through GPUI's own key dispatch in
the process, switched the theme to Light and to Dark, and read back the
drawn frame (`Window::render_to_image`). The colours below are pixels
of that frame, read along a row across the button's left edge and a
column across its top edge. They are not screen pixels, and the frame
was not presented. In every capture GPUI reported the button focused
and the window not active. The three runs passed the scenario's own
checks on its four views. No OS input, no foreground change.

The two fixes as built:

- First fix: `Theme::focus_ring` is set to false, for the whole
  application.
- Second fix: `.border_1()` on the two buttons. Kit gives a button with
  a border the ring colour on focus and keeps the band.

What was drawn, and its contrast against the colour beside it (bound
3:1):

| Button, mode | Today | First fix | Second fix |
| --- | --- | --- | --- |
| Choose folder, Light | band `#acacac`, 4 px, on the bar `#e5e5e5`: 1.80:1 | line `#9f9f9f`, 1 px, inside the fill `#171717`: 6.77:1 | line `#737373`, 1 px, at the edge: 3.76:1 against the bar, 3.78:1 against the fill; band as today |
| Choose folder, Dark | band `#4c4c4c` on `#262626`: 1.76:1 | line `#727272` inside the fill `#fafafa`: 4.61:1 | line `#737373`: 3.19:1 against the bar, 4.54:1 against the fill; band as today |
| Clear filters, Light | band `#b9b9b9` on `#ffffff`: 1.96:1 | line `#737373`, 1 px, at the edge: 4.74:1 | line `#737373`, 1 px, at the edge: 4.74:1; band as today |
| Clear filters, Dark | band `#3e3e3e` on `#0a0a0a`: 1.85:1 | line `#737373`: 4.18:1 | line `#737373`: 4.18:1; band as today |

Widths are device pixels. The drawn band matches the colour arithmetic
of the fourth round within 0.02 (1.80, 1.78, 1.96 and 1.87 there). On
"Choose folder" the band also touches the button's own fill, against
which it has 7.90:1 in Light and 8.23:1 in Dark; the ratios in the
table are against the bar, which is what the band changes.

Observed differences between the fixes:

- First fix: the band is gone. On "Choose folder" the line is 3 device
  px inside the edge of the fill. The scenario's four views change too,
  because the path field, focused at start, loses its band.
- Second fix: the line sits at the button's edge, then 1 device px of
  the surface, then today's band. Each of the two buttons is 2 device px
  wider. At rest the two buttons look as today in the scenario's views
  (looked at, at the published size; not compared pixel by pixel).
- With either fix the four published images would have to be drawn
  again.

Read from Kit's source and not drawn here:

- First fix: every bordered control (the "Load path" and "Refresh"
  buttons, the two text fields, the two selects) loses the band and
  keeps a border in the ring colour. A focused bordered button under
  the pointer takes its hover border colour, so it would show no focus
  indicator; today the band still shows there.
- Second fix: the border colour of a focused button under the pointer
  goes back to its rest colour, and the band is left, as today.
- A disabled button that still has the focus was not looked at in
  either fix.

Not judged: whether a line of 1 device px is thick enough. SC 1.4.11
sets a contrast, not a thickness. No existing test fails with or
without either fix, so whichever the owner chooses needs its own pairs
in the contrast test and a drawn-pixel check. The choice is the
owner's; the finding stays open until then.

### The owner chose the second fix

Shown the two prototypes, the owner chose the second fix on 2026-12-22:
a border on the two buttons, with Kit's band kept. This supersedes "the
finding stays open until then" above for these two buttons.

What changed:

- `src/app.rs`: `.border_1()` on "Choose folder" and "Clear filters".
  The border is not seen at rest and takes the ring colour on focus.
- `tests/ui/theme.rs`: a new pair, the ring on the primary button's
  fill (3.78:1 in Light, 4.54:1 in Dark, as the test prints them);
  the pairs "ring on background" and "ring on secondary" now name the
  two buttons. The contrast test lists 14 pairs with no exception.
- `tests/native_smoke.rs`, scenario `screenshots`: after the images, Tab
  dispatched in process moves the focus to each of the two buttons, and
  the drawn frame must show the ring colour at the middle of the button's
  left and top edges. Light only, since that child draws Light.
- The four published images were drawn again: each of the two buttons is
  2 device px wider.

Runs, by the orchestrator, 17:55 to 17:56, evidence
`%TEMP%\vfa-win-bootstrap-20261222-p` (not committed):

- `screenshots`: PASS. Both buttons were reached by Tab and focused,
  and the pixel on each edge was `#737373`, the ring colour.
- `reflow`: PASS.
- Mutant, restored afterwards: without the border on "Clear filters",
  `screenshots` fails only on "clear-filters: the ring color is drawn on
  its left and top edges when focused".

Limits. The native check reads Light at 150% and looks for the colour,
not for a thickness or a contrast. Dark rests on the prototype's capture
and on colour arithmetic: 3.19:1 at its weakest, the ring on the context
bar. The line is 1 device px at 150%; whether that is thick enough is
not judged. Kit's band is still below 3:1, and a focused button under
the pointer shows only that band (read from Kit's source, not drawn).
A disabled button that keeps the focus was not looked at. This change
was not reviewed by an independent agent: the owner asked to stop
further review rounds.

Note (2026-12-22, sixth round): Dark no longer rests on colour arithmetic.
`appearance` reads the ring colour on both focused buttons in a drawn Dark
frame at 150%, and `appearance` and `screenshots` also judge that neither
button shows the ring colour at rest. The Dark contrast computed from the
drawn pixels equals the arithmetic (3.19:1 at its weakest); thickness and
contrast are recorded, not judged. See
evals/windows-native-continuation.md,
"Sixth round on 1.100.1 (2026-12-22)".

## Still unverified

- Automatic refresh under the R14 bounds: wired since 2026-12-21 (see
  "Automatic refresh"), but its timing is recorded once, not measured
  against R14. A burst of notifications on Windows is not bounded by a
  passing test: one engine run saw 6 reloads where the test allows 5.
  Note (2026-12-22): the timing is now 21 samples, still not an R14
  measurement. The replacement tests drop the fixed bound of 5 as a
  wall-clock assumption; whether a burst in flight should have a bound is
  left to the owner. A burst already queued or delivered is asserted as
  coalesced; the reload count of a burst still in flight is not asserted,
  and was seen only as 6 in a few runs. See "Windows follow-ups
  (2026-12-22)".
  Note (2026-12-22, fifth round): the owner decided that there is no
  limit, as today. See
  "Owner decisions, second set, and fifth round (2026-12-22)".
- Theme (R13.8): the application following the OS appearance at startup and
  on a live change is not observed. Three of the 11 listed color pairs are
  below their WCAG bound in Light, and a fourth pair outside the test (the
  focus ring of a selected tab) is derived at about 1.70:1 in Light. All
  four await an owner decision. See "Windows follow-ups (2026-12-22)".
  Note (2026-12-22, fourth round): the owner decided to fix them, and all
  four now meet their bounds in Light, by colour arithmetic. Still open in
  both modes: Kit's half-opacity focus band, the only focus indicator of
  the two buttons without a border, is below 3:1. Drawn pixels are not
  measured.
  Note (2026-12-22, fifth round): for the focus band the owner chose to
  try both fixes and then decide. The finding stays open. See
  "Owner decisions, second set, and fifth round (2026-12-22)".
  Note (2026-12-22, fifth round, later): the owner chose a border on
  the two buttons, and it is built and checked in the drawn frame in
  Light. See "The owner chose the second fix".
  Note (2026-12-22, second round): the startup sync and a subscription to
  the window appearance are now in `vfa_desktop::init` and tested in
  process. A live OS change, an OS set to Light and the theme of the
  launched binary's window are still not observed. See "Windows
  follow-ups, second round (2026-12-22)".
- Provider and harness choices read agents only, so a value that appears
  only on a skill, MCP reference or rule is not offered. The choices are
  the catalog `provider` field, not the folder an item sits in; the two
  differ for 17 agents and 49 skills (2026-12-21). Owner decision
  (2026-12-21): keep the provider field of agents, unchanged.
- No Preview surface exists, so R4.6 is a unit-tested gate, not an
  observed refusal in the UI.
- OS-level keyboard and pointer input (the native scenarios dispatch
  inside GPUI, not through the OS; the owner ruling forbids OS input on
  this host). What a screen reader announces: the `a11y` scenario reads the
  UIA tree only, which is not screen-reader acceptance (R13.7), and status
  changes are not announced (no live regions). Native 200% scale (R13.6):
  the host runs at 150%, and changing the display scale is a system setting
  this work may not change. The headless proxy in "200% reflow" below is not
  native acceptance.
  Note (2026-12-22, second round): `native_smoke --scenario reflow` now
  judges the 200% geometry and doubled text in real windows with real
  font metrics, at 150%. That narrows the gap and is not native 200%. The
  `a11y` focus check failed nine times in a row in that round and passed
  once later, cause not established. `app_launch` reads the launched binary's UIA tree, which is
  not keyboard or screen-reader acceptance either.
  Note (2026-12-22, third round): the reader now says whether the window
  was the OS foreground window, and a focus failure in the background says
  so. The check is as strict as before. Eleven runs passed with the window in
  the foreground; the failing state did not recur, so its cause is still
  not established.
  Note (2026-12-22, fourth round): it recurred. Ten runs in a row failed
  the focus check, each with the foreground answer no, two of them on the
  committed tree that had passed an hour earlier. In all twenty-one runs with
  an answer, "yes" came with UIA focus on the path field and "no" with
  none. Why the window was not in the foreground is not known, and the harness
  may not change it. `a11y` is a FAIL in the last run of that round.
- At doubled text the product name in the sidebar does not fit the 168 px
  sidebar and is painted over its border into the main area (found
  2026-12-22, second round). No check judges it. Open; a design decision.
  Note (2026-12-22, third round): no longer open as a defect. The name is
  cut with an ellipsis inside the sidebar, and `reflow` checks its box, the
  drawn frame right of the sidebar's edge and, at the default text size,
  the box against the shaped name. Still open: what the sidebar should show
  at doubled text, where "Va…" is all that is left of the name. Truncation
  is a default, not an owner decision.
  Note (2026-12-22, fourth round): decided by the owner. The name wraps
  onto two lines below the mark and is not cut; `reflow` checks each
  word's box, and a headless test checks the stacking. Judged at the
  default and the doubled text size only, at 150%.
- Windows performance (R14): a harness now measures startup and search on
  this host, following the protocol except where "Performance harness"
  says otherwise (a populated, not proven interactive, startup frame; the
  pace counted from first input events; a generated fixture with only its
  hashes committed). It is a measurement, not acceptance; R14.4 and R14.5
  are not measured and the reference machine is not approved. Windows
  performance stays UNVERIFIED (R14.6).
  Note (2026-12-22, fifth round): the owner approved the reference
  machine, counting the pace from first input events and the generated
  fixture with committed hashes, and authorized the CI lint. Windows
  performance stays UNVERIFIED. See
  "Owner decisions, second set, and fifth round (2026-12-22)".
- The native race rounds use three fixed foreground orders. Which worker
  takes the engine lock first varies, but it is not controlled. The headless
  race test samples both lock orders over 16 seeds. Both are sampled, not
  exhaustive, so a passing run does not prove every interleaving.
- The `finish_search` query check has no test that fails without it alone;
  it is equivalent unless the load and refresh refusal is also removed (see
  "Staged search interleavings").
- macOS and native Linux: not run. WSL is not native Linux.
