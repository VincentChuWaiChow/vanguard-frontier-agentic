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
- Theme (R13.8): the application following the OS appearance at startup and
  on a live change is not observed. Three of the 11 listed color pairs are
  below their WCAG bound in Light, and a fourth pair outside the test (the
  focus ring of a selected tab) is derived at about 1.70:1 in Light. All
  four await an owner decision. See "Windows follow-ups (2026-12-22)".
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
- The native race rounds use three fixed foreground orders. Which worker
  takes the engine lock first varies, but it is not controlled. The headless
  race test samples both lock orders over 16 seeds. Both are sampled, not
  exhaustive, so a passing run does not prove every interleaving.
- The `finish_search` query check has no test that fails without it alone;
  it is equivalent unless the load and refresh refusal is also removed (see
  "Staged search interleavings").
- macOS and native Linux: not run. WSL is not native Linux.
