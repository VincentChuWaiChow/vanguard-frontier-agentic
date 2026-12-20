# Task 6.2 on Windows: scoped preparation

Status: scoped preparation implemented and tested on Windows. Task 6.2 stays
unchecked. Its dependencies 3.1 and 6.1 are unchecked. Native keyboard,
pointer and AT checks have not run, and macOS and native Linux are not
verified.

## Authority

The Windows-first owner ruling (tasks.md, 2026-12-20) authorizes scoped
preparation of 6.1, then 6.2, then 6.3. Each task stays subject to its
applicable dependencies. Acceptance criteria and dependencies are unchanged.
6.1's scoped preparation is committed (`task-6.1-windows.md`).

## What 6.2 requires (tasks.md, unchanged)

- Paths: `tools/vfa-desktop/src/catalog/mod.rs`,
  `tools/vfa-desktop/src/catalog/details.rs`,
  `tools/vfa-desktop/tests/ui/catalog.rs`.
- Requirements R2.1-R2.6 and R15.6; design D2, D4, D10; verification V3, V8,
  V11; check C4.
- Positive: all six collections, with their relationships and metadata, use
  reusable native controls with stable IDs and counts and options taken from
  the data.
- Negative: missing optional fields and failed or empty collections stay
  distinct. External content and links stay inert, and no metadata is
  invented.

## Decision (2026-12-20)

- One source of truth. Rows, counts, statuses and relationships come from the
  engine's `CatalogSnapshot` and `CatalogStore` (`agent_by_id`,
  `roles_containing_agent`, `agents_with_skill`, `agents_by_provider`,
  `provider_names`). The Desktop adds presentation only: it does not parse
  catalog files and has no copy of the engine's validation.
- Providers are derived from agents. The engine has no providers file, so
  the Providers view takes its status from the agents file: if agents fail,
  Providers are `UNAVAILABLE`, not `EMPTY`. A current agents file with no
  providers is `EMPTY`.
- Order. Every list is sorted by ID, ignoring case first and then exactly
  (design D2's stable order). Relations listed by an entity keep the
  catalog's order. Relations the Desktop derives (role and provider
  membership) use the list order.
- Absent and empty stay apart. A field the catalog omits reads "Unavailable
  (not in the catalog)". An empty list reads "None". A relation to an ID the
  target collection does not hold reads "(missing from the catalog)" when the
  target loaded completely. If the target is partial or stale, it reads
  "(not found)" and names the target's status. If the target failed to load,
  the whole relation reads "Unavailable (… did not load from this
  checkout)". The Desktop never states a fact about a file it could not read.
- Inert text. Catalog text is rendered as plain text, never as a link,
  markup or a command. Control characters other than tab, LF and CR are
  shown as visible `\u{..}` codes. So are bidirectional and invisible format
  characters (U+061C, U+200B-U+200F, U+202A-U+202E, U+2060-U+2064,
  U+2066-U+2069, U+FEFF), which could make text read differently from what
  it is. The engine already skips catalog entries that carry other control
  bytes and marks the collection `PARTIAL`; the Desktop keeps that decision.
- Keyboard and AT. The list follows the listbox pattern GPUI supports. The
  list is one Tab stop with the listbox role. Each row is an option with a
  selected state, and the selected option is reported as the active
  descendant while the list has focus. Up, Down, Home and End move the
  selection and keep it in view. Rows are not separate Tab stops, so a long
  list never traps Tab, and rows outside the visible window stay reachable.
  The details panel is its own Tab stop, and Up, Down, Page Up, Page Down,
  Home and End scroll it.
- Rows are GPUI elements, not Kit buttons. gpui-component 0.9.1's `Button`
  does not implement `StatefulInteractiveElement`, so it cannot carry a
  selected state or the active descendant. A row is therefore one reusable
  `option_rows` element with the option role. The collection tabs stay Kit
  buttons that report a pressed state.
- Selection. Selection is cleared when another collection is shown or
  another checkout is loaded (a new epoch). A selection whose entity is gone
  after a reload is dropped.
- What 6.2 does not do. Filters, search, harness choices and refresh
  freshness belong to 6.3. On a fresh load, the "no rows, not empty" text is
  reached only through `STALE`, which only a refresh can produce, so that
  path waits for 6.3. The engine reports zero readable rows with issues as
  `UNAVAILABLE`, never `PARTIAL`.

## Implementation

- `tools/vfa-desktop/src/catalog/mod.rs`: `Collection` (six views, each with
  its key, name and source file), sorted `rows`, the `status` mapping, and
  `CatalogBrowser`, which holds the shown collection, the selection and the
  epoch and revision it is bound to.
- `tools/vfa-desktop/src/catalog/details.rs`: one `details` function per
  collection over a `Resolver` that marks each relation as found or missing
  against the target's status, `Value` (text, unavailable, list, relations),
  and `inert`.
- `tools/vfa-desktop/src/app.rs`: the catalog surface under the context bar.
  It has six collection tabs (`collection-<key>`, named
  "<Name>: <count>, <STATUS>"), the entity list (`entity-list-region`, a
  virtualized `uniform_list` of rows `row-<key>-<id>`), and the details panel
  (`entity-details`, with fields `detail-<label>` named "<Label>: <value>").
  The theme ring shows focus, and the selected option uses Kit's accent
  colors.
- `tools/vfa-desktop/src/lib.rs`: the window now carries the title
  "Vanguard Frontier Agentic"; the 6.1 launch probe found it empty.
- `tools/vfa-desktop/tests/ui/catalog.rs`, registered from `tests/ui.rs`:
  twelve tests. Eleven use Kit's harness over real engine loads of the
  engine's compatibility fixture, and one is a unit test of `inert`.

## Independent review

A seven-agent review workflow (spec, UI and test lenses, each finding
adversarially verified) confirmed these defects in the first draft. All are
fixed, and each fix has a test:

- relations ignored a failed target and reported IDs as missing;
- optional skill and MCP fields were not shown;
- `STALE` with no rows was shown as `EMPTY`;
- lists were in catalog order, not the stable ID order;
- a selection survived a change of collection;
- `inert` escaped tab and line breaks but not bidirectional characters;
- rows beyond the visible window could not be reached by keyboard;
- the selected state was not reported to AT;
- the details panel could not be scrolled by keyboard.

The headless keyboard test then found one more bug: GPUI ignores an
element's `tab_index` once an explicit focus handle is tracked, so the list
and the details panel were not Tab stops at all. Their handles now carry
the tab stop. Writing this record also corrected a claim in its first
draft: it said Kit offers no listbox role. GPUI does (`Role::ListBox`,
`Role::ListBoxOption`, `aria_selected`, `aria_active_descendant`), and the
list now uses that pattern instead of pressed buttons.

## Evidence (Windows 11 reference host, Desktop lock `f8becddc...`)

- Headless (Kit harness, real engine loads on temporary copies of the
  fixture). All 21 `ui` tests pass (bootstrap 1, 6.1 8, 6.2 12). The Desktop suite
  passes (bridge 8, engine_contracts 7, process_contracts 5, ui 21). The 6.2
  tests cover:
  - six collections with counts and statuses from the data, and counts that
    change with the data (an added agent with a new provider gives 4 agents
    and 3 providers);
  - stable ID order, and each collection lists its own rows;
  - every agent field, with present values and omitted ones shown as
    unavailable, and empty lists shown as `None`;
  - skill fields where absent, empty and present stay apart, and relations
    to IDs not in the catalog marked as missing;
  - role, provider, MCP reference and rule details, with found and missing
    relations;
  - a failed skills file: `Skills: 0, UNAVAILABLE`, its explanation, agents
    still browsable, and a skill relation that reads unavailable;
  - failed agents and roles files: Providers and Install roles
    `UNAVAILABLE`, and agent relations from a skill unavailable;
  - an empty rules file is `EMPTY`; agents that are all tainted are
    `UNAVAILABLE`;
  - hostile text (a link, a shell command, markup, a bidirectional override)
    is shown as plain text and visible codes, and a tainted entry is not
    shown;
  - keyboard only: Tab reaches the list (rows are not Tab stops); Down,
    Down, End, Up and Home move the selection; Tab reaches the details panel;
  - the list has the listbox role, the selected row is an option with a
    selected state, other rows are not selected, the shown tab reports
    pressed, and switching the collection or the checkout clears the
    selection.
- Mutants, each applied alone and reverted:
  - Providers sourced from another file;
  - relations always marked found;
  - absent optional lists shown as empty;
  - absent optional relations shown as empty;
  - selection kept on a change of collection;
  - text not passed through `inert`;
  - the list handle without a tab stop;
  - options that never report selected;
  - the list given the group role instead of listbox.

  All nine fail at least one test. A tenth mutant, Down that never
  advances from a selection, first survived. The keyboard test was
  strengthened with a second Down, and the mutant now fails it.
- Native: `native_smoke --scenario shell --backend windows` passes 3 of 3
  with the final 6.2 `app.rs` (hash `88b87c9b...`, recorded in the
  evidence). This
  scenario draws the real window, which now includes the catalog surface. It
  asserts the 6.1 shell states only. No native scenario selects or reads a
  catalog entry. Evidence was written to `%TEMP%\vfa-win-shell62-<stamp>` and
  is not committed.
- Gates: Desktop fmt, check, both clippy runs and tests pass.

## Still unverified

- Native keyboard and pointer use of the lists and details. What a screen
  reader (Narrator, NVDA) announces for the listbox, its options and the
  active descendant. 200% scale (R13.6). Light and dark readability by
  inspection. The headless tests read GPUI's accessibility snapshot, which
  is not native AT evidence.
- Keyboard scrolling of the details panel: the key handler exists, but no
  test fixture overflows the panel, so it is not observed.
- The `STALE` path and selection across a revision change: these need the
  6.3 refresh.
- Harness choices (R2.6) appear only as per-entity values. Harness and
  provider filters are part of 6.3.
- macOS and native Linux: not run. WSL is not native Linux.
