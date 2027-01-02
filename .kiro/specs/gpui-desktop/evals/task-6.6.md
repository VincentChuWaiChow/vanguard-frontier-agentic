# Task 6.6: the validation screen, and the startup it needs (2027-01-01)

Scope: task 6.6 in tasks.md (design D4, D7 and D8; requirements R7.1 to R7.6,
R9.1 to R9.9 and R13.1 to R13.3), and the part of design D8 that no task owns:
the Desktop opens its private profile and journal when it starts.

Authority: on 2026-12-26 the owner chose "Build both parts" for the validation
workflow: task 5.4, then 6.6 with the application startup it needs, as separate
pull requests. Every merge stays the owner's decision. The task stays unchecked
until its dependencies (5.4, 6.1) are.

## Decisions

Made before the code, from the approved design. Each one narrows what the design
leaves open; none changes it.

- **D-1, the profile is opened once, before the window.** The thread that owns
  the engine host resolves the per-user profile, takes its owner lock, opens the
  journal and starts the host with it. The window opens after that. The host
  checks the records of earlier sessions itself, in the background; nothing is
  started before that check has ended.
- **D-2, no journal means browse only, with the reason.** When the profile
  cannot be resolved, is owned by another running Desktop, or its journal cannot
  be opened, the host starts without a journal. The catalog works as before. The
  validation screen says why nothing can be recorded and offers no run. Nothing
  falls back to another directory (D8).
- **D-3, another profile only by an explicit full path.** The command-line
  option `--profile <directory>` names the profile in place of the per-user one
  ("selects another explicit profile", D8). A path the engine refuses, such as a
  relative one, gives D-2 and never the per-user profile. A command line that is
  not understood starts nothing and opens nothing, so a misspelt option cannot
  be read as "the per-user profile". Every automated test that starts the binary
  passes a temporary directory, so no test writes the real profile. (First
  written as an environment variable; changed before the first commit, because
  an argument is explicit on every start and is not inherited by programs the
  Desktop starts, and because the Windows start-up test can pass one.)
- **D-4, the screen asks the engine and decides nothing.** Plans, trust,
  prerequisites, launch, records and outcomes are the engine's (task 5.4). The
  screen copies what the engine reports into text and never derives a success.
  Only `RunState::Succeeded` is shown as a success (R7.5).
- **D-5, one step, three explicit actions.** Choosing a target plans the run and
  reviews its next step. A trust question is answered with "Trust" or "Do not
  trust". A trusted step starts only on "Run" (R7.6). Each later step of the
  same run needs its own review, its own answer where the engine asks, and its
  own "Run".
- **D-6, no file is read on the UI thread.** Gate definitions, plans, reviews
  and starts run on the background executor. While one of them holds the source
  session, the catalog's own actions that would take the session on the UI
  thread wait or are refused, as they are during a load.
- **D-7, a running step locks the checkout.** The operation of a running step is
  one of the application's nonterminal operations, so another checkout cannot be
  loaded until it has ended (R1.6). The screen keeps the run until the engine
  reports an end; it never gives a running step up by itself.
- **D-8, the output is a bounded tail.** The screen keeps the last lines that
  the engine delivers, already redacted by the engine (R15.5), up to a fixed
  number of lines and bytes. It says how many earlier lines it no longer shows,
  and it shows the engine's own counts of dropped and truncated output. Output
  is never called complete when either count is not zero.
- **D-9, the end is the engine's facts, in words.** A step's line gives its
  status word, the exit code when one was observed, whether cancellation was
  asked, whether the cleanup of child processes was verified, and the reason
  when nothing ran or the end is unknown. Status is text; color only repeats it
  (R13.3).
- **D-10, the record is a separate fact.** Whether a step's record is saved is
  shown beside its outcome and never folded into it (D8). "Try to save again"
  is offered only while the engine says another attempt can help.
- **D-11, keyboard and pointer use the same controls.** Every action is a Kit
  button with a stable ID and an accessible name, reachable by Tab and activated
  by Enter or Space (R13.1). When the control that was used disappears with a
  change of state, the run's own region takes the focus, so the next Tab reaches
  the next action.
- **D-12, a close waits for the running step (R9.7).** Closing the window while
  a step runs does not close it. The operator chooses: close when the step has
  ended, cancel the step and then close, or keep the window open. Either way the
  window closes only after the engine has reported the step's end. When the step
  ends before a choice is made, nothing closes. A Run whose answer from the
  engine is still out counts as a running step, because it may start one; a
  cancel chosen in that moment is sent as soon as there is a step to name.
- **D-13, review round 1 (2027-01-01).** Text the checkout wrote under a gate
  (its description and the names it runs after) is shown through the engine's
  one-line sanitizer, like every other text from the checkout. A change of the
  host's record state that arrives while a job runs is looked at again when the
  job is done, so a saved end is not left shown as unsaved. A quit that is not
  the window's close asks a running step to stop (see Limits).
- **D-14, review round 2 (2027-01-02).** A search or a row choice the catalog
  makes while a validation job holds the session is done when the job lets go;
  a row chosen in a result that is being replaced is not chosen. The close
  question is drawn above the scrolling area. The trust question's facts and
  the output scroll with the arrow, page, Home and End keys when focused. The
  output goes with the run when another checkout is loaded. A Run or a gate
  list that the engine cannot even take up (a poisoned lock) still ends as an
  answered Run and a failed list. A source change during a read of the gate
  definitions causes one more read.
- **D-15, review round 3 (2027-01-02).** A provider row needs no session and
  is chosen at once. A held row choice is dropped when a load or a refresh
  starts, so it cannot be applied to other data at a later moment.
- **D-16, review round 4 (2027-01-02).** When the engine releases an ended
  step it says which audit it read for it just before, and the screen shows
  that: a save that lands between the screen's own read and the release can no
  longer leave a saved record shown as unknown. A trust question names at most
  20 changes and 20 uncertainties and counts the rest, as it does with files.
  A new question is shown from its first line.
- **D-17, review round 5 (2027-01-02).** What the screen does by itself never
  takes the keyboard focus away. The gate list stays drawn while its
  definitions are read again; each target button has its own focus, and the
  list scrolls to the one that takes it. After an answer to the close question
  the focus is on the bar, and when the bar goes it is on the button of the
  shown surface. The output stays at its newest line until the operator
  scrolls away from it, and follows again from its end.
- **D-18, review round 6 (2027-01-02).** Every control that comes and goes has
  its own focus, and each frame notes which of them it draws: the focus moves
  only from a control that is not drawn any more, so an operator reading the
  output keeps it when the step ends. A run that is replaced while the record
  of one of its ended steps is not saved is kept aside, and its places in the
  host are given back once the record is saved. When the engine cannot take up
  the answer of a running step (a poisoned lock), the step stays running and
  unanswered, with the reason; it is never given up (D-7).
- **D-19, review round 7 (2027-01-02).** The list shows the first 200 gates of
  a checkout and says how many it defines; a name or a description is cut to
  300 characters with a mark, and at most 20 prerequisites are named. A gate
  beyond the first 200 cannot be chosen here; the full validation can.
- **D-20, review round 8 (2027-01-02).** The same holds in the run: a gate's
  name is cut wherever it is shown, a reason or a detail is cut to 1,000
  characters, and of a run with more than 50 steps the 50 rows around the step
  that is next are drawn, with the count of all. No frame copies a name that
  the checkout made long.
- **D-21, review round 9 (2027-01-02).** Where the pointer leaves the output
  decides whether it follows its newest line, after the scroll is applied, so
  a scroll that moved nothing does not stop it. In a trust question the title
  is cut like a name, and each uncertainty, change, program and file like a
  detail; what the operator trusts is the engine's whole manifest, not the cut
  text. A tab in the output is shown as four spaces.
- **D-22, review round 10 (2027-01-02).** The list of gates is read again each
  time the surface is shown: the engine's watch covers `catalog/` and
  `package.json`, not `gates.toml`, so an edit there brings no refresh. A step
  whose process could not be started says so, through the engine's reason. A
  scroll past either end of the output counts as being at that end.
- **D-23, review round 11 (2027-01-02).** A long trust question is shown in
  parts of at most 20 changes, 20 uncertainties and 100 files, and a button
  shows the next part, so nothing the engine listed is out of reach (R15.9;
  this replaces the counting of D-16). The warnings come before the files, with
  one of each kind first. The answer can be given from any part. When the
  engine gives no answer for a running step, the close question offers to ask
  the engine to stop it and to close at once; only then does the window close
  before the step's end is known. A process that ended by itself is said to
  have unverified children wherever the engine could not verify them, which on
  Linux and macOS is always. The button of a gate that is no longer listed
  passes its focus to the first button of the list.
- **D-24, review round 12 (2027-01-02).** Nothing in a trust question is cut but
  the operation in its title, which then follows in full: a command, a change, a
  program or a path longer than 1,000 characters goes on over more lines, so
  its end cannot be hidden by its length (this replaces the cut of D-21). A
  window that waits for a step closes only when the step's record is saved,
  because an application on macOS does not wait for the engine host after it
  quits. A close with no running step waits for an unsaved record too. Where
  neither the record nor the answer comes, closing now asks the host to stop
  and waits for that. The arrow keys in the catalog go on
  from the row that a job holds back.
- **D-25, review round 13 (2027-01-02).** A job that could not look at the runs
  leaves the count of unsaved records as it was; it does not read as none.
- **D-26, review round 14 (2027-01-02).** The output says that the engine
  replaces the secrets whose form it knows and that others can remain; the
  heading no longer reads as if the output were clean.
- **D-27, review round 15 (2027-01-02).** While the operator has scrolled up in
  the output, its lines stay as they are. The newer ones wait under the same
  bounds, the note counts them, and they join when the output is at its end
  again; lines that went meanwhile are counted, and what is shown has no gap.
- **D-28, review round 16 (2027-01-02).** The UI takes output over with a pause
  of 16 ms between two batches, so a step that prints without a pause cannot
  take the UI thread from Cancel (R14.5). A scroll between an arrival and the
  next frame wins over following.
- **D-29, review round 17 (2027-01-02).** The engine drops the newest lines of a
  stream when its queue of 1,024 is full, which would be the summary at the end
  of a burst. So each stream is emptied on a thread of its own, which keeps the
  newest lines for the UI. When the engine dropped lines all the same, the
  output says so and that the last lines can be among them. A window that waits
  for a record asks the engine to save it, at once and then every two seconds,
  and says when the journal refuses for good.
- **D-30, review round 18 (2027-01-02).** A program in a trust question is shown
  with the name it was found under when that differs from its file, because a
  change of either asks again. A window that closes at once stays until the
  engine has stopped, and says after ten seconds that it has not: a Desktop
  without a window would keep the profile, or on macOS leave the step running.
- **D-31, review round 19 (2027-01-02).** A quarter of both bounds of the kept
  output is each stream's own, so much normal output cannot push out the last
  lines of the error stream, in whatever order the two pipes are read. What is
  kept of each stream is one unbroken piece of it (this replaces "no gap" in
  D-27); the order between the streams is about the order of arrival. The
  wheel moves the region under the pointer, and the surface only from the
  region's end on. The details of the catalog, which are older than this task,
  still move together with the surface.
- **D-32, review round 20 (2027-01-02).** A control that the keyboard moves to
  comes into view, by the least scrolling that shows it, once per move of the
  focus; GPUI does not do that. A focus set by the pointer moves nothing. Page
  Up and Page Down scroll the surface unless the focused region takes them, so
  text that nothing focuses can be read too. This covers this screen and the
  Refresh button above it, not the catalog's own controls. Steps of a trackpad
  below one pixel count as steps, and any step up in the output stops the
  following.
- **D-33, review round 21 (2027-01-02).** How far a wheel moved a region is the
  difference between its places before and after the event. It was worked out
  from the event, which is wrong for a mouse wheel: that counts in lines, and
  the lines of the output are lower than those of the window.
- **D-34, review round 22 (2027-01-02).** The focus in the gate list belongs to
  the gate's name, not to its place, so a list that is read again cannot put
  Enter on another gate. The close question shows a border while it has the
  focus (R13.2); no test looks at the border.
- **D-35, review round 23 (2027-01-02).** While the engine stops, a second use
  of the window's close button does not close the window either, also when the
  last record was saved meanwhile.
- **D-36, review round 24 (2027-01-02).** A quit that cannot be refused waits
  up to five seconds, on the UI thread, for a running step to stop and its end
  to be saved. The engine's selection is cleared when a provider was chosen
  while a job held the session.

## Observable checks defined before implementation

1. With a journal, a full run started by pointer ends as the engine reports it:
   the step and the run show success only after exit code 0, and the journal
   holds the start and the end.
2. The same by keyboard alone.
3. Nothing starts without "Run": after choosing a target and after "Trust", no
   process has run.
4. "Do not trust" starts nothing, and the run can be reviewed again.
5. A failing script shows FAILED with its exit code, and the run is not a
   success.
6. A gate with a prerequisite: the second step needs its own review and its own
   "Run". When the first fails, the second is shown as not started, with the
   gate it waited for.
7. "Cancel" on a running step ends it as the engine reports (not a success),
   and the line says that cancellation was asked.
8. While a step runs, loading another checkout is refused. After it has ended,
   it is possible.
9. Output lines appear while the step runs. More lines than the tail keeps are
   reported as not shown. A token-shaped value in the output is not shown.
10. Without a journal the screen says why and has no "Run". The catalog works.
11. A second owner of the same profile gives check 10 with the "already owned"
    reason, and changes nothing in the first owner's journal.
12. A gate that is not a package script, and a script that `package.json` lacks,
    are refused by name and start nothing.
13. Output loss and unverified cleanup reported by the engine are shown in
    words, and the step's text never says "complete output".
14. A relative `--profile` path gives check 10. A command line with anything
    else than one `--profile <directory>` is refused.
15. Closing the window while a step runs asks for the choice of D-12. Neither
    choice closes the window before the step has ended; "keep open" changes
    nothing; a close with no running step closes at once.

## Graders

Code graders only: the headless GPUI tests in `tools/vfa-desktop/tests/ui/jobs.rs`
(real engine host with a journal in a temporary profile, real `npm` in a
temporary checkout), unit tests of the wording, and the engine's own tests for
what the screen relies on. No native acceptance: see Limits.

## Built

- `tools/vfa-desktop/src/engine_start.rs`: reads the command line, opens the
  profile and the journal on the thread that owns the host, and starts the host
  with the journal or, when that fails, without one and with the reason.
- `tools/vfa-desktop/src/jobs/`: the Validation surface. `mod.rs` holds the
  state and sends each question to the engine from a background worker, one at a
  time; `text.rs` words the engine's reports; `tail.rs` is the bounded output;
  `view.rs` draws it.
- `tools/vfa-desktop/src/app.rs`: the Catalog and Validation buttons in the
  sidebar, the refusal to load or refresh while a step runs, and the choice on
  close (D-12).
- `tools/vfa-engine`: `EvidenceController::new_session` (the session identity is
  made in the engine, so the Desktop needs no identifier library of its own) and
  two names for the output streams a started step returns.
  `ValidationRun::release_saved` now returns what it released with the audit it
  read, and `take_released` hands over what a start released (D-16). Nothing
  else in the engine changed.

The Desktop decides nothing about a run. Which gates exist, their order, what a
step's program and files are, whether it may start, how it ended and whether
its record is saved all come from the engine. The Desktop holds the answers and
draws them.

## Limits

- Headless evidence on Linux x86_64 only, plus what GitHub's Linux, Windows and
  macOS jobs compile and run. No native acceptance: no real window, no screen
  reader, no keyboard on a real desktop (R13.4 and R13.7 stay open).
- `tests/native_smoke.rs` was changed for the new sidebar buttons and the
  `--profile` argument and cannot run in the container that wrote it. (The
  Windows start-up test in `tests/startup.rs`, changed for `--profile` too, ran
  and passed on GitHub's Windows runner.) That the sidebar entries are
  reported to assistive technology as buttons named "Catalog, current surface"
  and "Validation" is an inference: the scenarios that check it (`a11y` and
  `app_launch`) run in no CI job. The Windows and macOS probes run only
  `bootstrap`, so their success says nothing about it. It needs one run of both
  scenarios on a Windows machine.
- The window's close hook is registered in `open_desktop_recording`; the
  headless harness cannot close a window, so the tests call the same decision
  (`should_close`) directly. That the platform calls the hook is not shown here.
- A quit that does not go through the window's close (the Dock or the
  application menu on macOS) cannot be refused: GPUI 0.9.1 gives its quit
  observers 200 ms and no veto. No wait-or-cancel choice is shown on that path,
  so R9.7 is not met there. The running step is asked to stop, and the quit
  waits up to five seconds for its end (D-36). When that is not enough, the
  next start finds the step's start without an end in the journal. Not
  exercised on a Mac. Here a step stops faster than GPUI's own 200 ms, so the
  wait is tested by itself, and that the quit uses it is not forced by a test.
- The engine finds `node` only on the `PATH` of the Desktop process, and the
  Desktop has no setting for another place (the preferences writer is task
  4.6). Started from Finder or a desktop launcher, every step may be refused as
  "not found". The README says to start from a shell until then.
- The second look at the records after a job (D-13) has no deterministic test:
  it needs the host to save between two reads of one background job. Nor has
  the second read of the gate definitions (D-14). Of the answers to a poisoned
  lock only the one for a running step is tested (D-23). Keyboard scrolling is
  tested on the output only; the trust question uses the same function. What a
  release read is tested in the engine; that the screen shows it is not forced by a test.
- A step whose process never ends, even after a cancel, keeps a window that was
  asked to close open, for as long as the engine still answers for the step.
- Opening the profile happens before the window, on the host's thread. A slow
  disk delays the window; nothing shows progress for it.
- An edit of `gates.toml` while the surface is shown appears only when the
  surface is shown again or the sources are refreshed. A plan made before is
  unaffected by what is listed: the engine reads the definitions itself.
- A process of the step that cannot be ended at all keeps the window open; only
  ending the Desktop by force helps then.
- On a machine too busy to run the reading thread, a burst can still outrun the
  engine's queue and lose its last lines; the output says it after the step.
- Nothing makes the operator open every part of a long trust question before
  the answer; the screen says which part of how many is shown.
- On Linux and macOS the engine reports a cancelled step as FAILED with
  "cleanup not verified", because it cannot prove that every child process has
  gone. The screen repeats that; it does not say CANCELLED there.
- Two guards have no deterministic test: the refusal of the pointer-thread
  actions that need the engine while a background worker holds it, and the
  read of the step's record state just before a start.
- A replaced run whose record is never saved keeps its places in the host
  until the Desktop closes (D-18 gives them back only after the save). The
  keeping aside has no test: it needs a journal that refuses a save, which
  these tests cannot arrange.
- Task 6.6 stays unchecked: it depends on 6.1, which is unchecked, and on the
  native evidence above.

## Evidence (Linux x86_64 container, 2027-01-01)

- Desktop: `cargo fmt --all --check`, `cargo check --locked --all-targets`,
  `cargo clippy --locked --all-targets -- -D warnings` and the `native_smoke`
  lint pass. `cargo test --locked`: 32 unit tests and 109 headless tests pass
  (27 of them in `tests/ui/jobs.rs`), with the other targets.
- GitHub, commit `3dba803f`: the headless Desktop tests pass on Linux, Windows
  and macOS, all of `tests/ui/jobs.rs` with real `npm` among them, and so does
  cargo-deny. Later commits are judged by their own runs.
- Engine workspace: format and lint pass; every test passes except the two
  `governance_contracts` tests that fail only because the container runs as
  root.
- Deliberate faults: 25 single faults were put into the new code one at a
  time, each a way the screen could lie or overstep (a start without Run, a
  trust that also starts, a failure worded as success, a hidden loss of output,
  an unsaved record worded as saved, a close that does not wait, an ignored
  argument, and the like). A test failed for each of the 25. A 26th, a trust
  question that leaves out its file list, could not be planted by the script
  and is covered by the assertions on the question's content only. Four more
  faults were planted in the fixes of review round 1 (a close that ignores a
  pending Run, a dropped pending cancel, a quit that never cancels, unsanitized
  gate text) and four in those of round 2 (a held search lost, a held row
  choice lost, old output kept, keys that do not scroll) and two in those of
  round 3 (a provider choice held and lost, a held choice that outlives a
  refresh) and five in those of round 5 (a list removed by a refresh, a focused
  gate left out of view, output that does not follow, a close bar that loses
  the focus, a focus left nowhere when the bar goes) and four in those of
  round 6 (the output losing the focus at a step's end, a vanished button
  keeping it, and the two hand-overs of the close bar) and two in those of
  round 10 (a list not read again when shown, a scroll past the top that stops
  the following) and five in those of round 11 (a vanished gate keeping the
  focus, a part that never changes, a kind of warning left behind another, an
  unverified cleanup not said, no way to close without an answer) and four in
  those of round 12 (a long warning cut, keys that forget the held row, a close
  with an unsaved record, a close before the record is saved) and one in that of
  round 13 (an unsaved record forgotten by a refused job) and one in that of
  round 15 (output that moves while it is read); a test failed for each. Of
  the two in those of round 16, a jump back to the end failed its test, and
  without the pause between batches the flood test did not end in 150 seconds.
  Of round 17, a slow reading thread and a record never asked for again each
  failed a test. Of round 19, ten did: the wheel not kept from the surface, kept
  from it at the end too, or past the end; the list or the question left out of
  it; a question not read from its first line; three ways one stream loses its
  last lines to the other; the error stream not read. One of the ten was missed
  at first, and the test then sent two wheel steps within one frame. Of round
  20, eight did: small steps not counted, or not leaving the end; a control not
  brought into view, brought there again and again, or by the pointer too; a
  focus not noticed; no page keys; a control higher than the window shown from
  its middle. The one about the pointer was missed until the test pressed a
  region and not a button, because Kit's buttons take no focus from a press. Of
  round 21, two did: a movement measured wrong for the output alone, and places
  not noted before the event; the older wheel faults were planted again in the
  changed code and failed again. Of round 22, two did: a focus that stays at
  its place in the list, and the focus of a vanished gate dropped. Of round 23,
  a second close that is not held back while the engine stops did. Of round 24,
  a selection left in the engine did; a quit that does not wait did not (see the
  limits).
- Checks 1 to 15 map to the tests in `tests/ui/jobs.rs` and the unit tests in
  `src/jobs/text.rs`, `src/jobs/tail.rs` and `src/engine_start.rs`. Check 13's
  wording is tested on the engine's facts directly, not by making a real
  process lose output.
