# Task 4.3: evidence-only admission and recovery preparation

Authority/scope: the approved three-slice continuation in
[the shared contract](no-install-continuation.md), including the narrow additive
journal-query extension identified in the assessment. No real helper execution,
native lifecycle completion, schema migration or full-task completion.

Before implementation, require `evidence_recovery` to prove:

- Actual SQL/COMMIT failure yields no start receipt and zero inert action calls.
- Known action success survives terminal persistence failure as success plus audit
  failure; pending evidence remains bounded and blocks further admission.
- Evidence retry preserves identical IDs/sequence/payload, deduplicates committed
  events and never re-invokes the action; conflicts/permanent errors stop retries.
- Bounded nonterminal recovery queries run through the owned journal worker.
  A new exclusive owner classifies old nonterminal records interrupted with
  unknown effects, never successful or replayed; live owners cannot be recovered.
- Real temp SQLite transactions, two-process ownership and owner-death fixtures
  exercise behavior, not fabricated receipts or mock-only persistence assertions.

Keep existing `journal_commits` and `profile_ownership` contracts unchanged.
Parent owns integrated regression/lint/scope checks.

## Observed results

- PASS: initial compiled runtime RED invoked a probe despite start SQL failure;
  the implemented receipt gate leaves the probe count zero. Expanded tests were
  added afterward; no claim that every case had preimplementation runtime RED.
- PASS: sixteen evidence tests in each feature mode, alongside unchanged thirteen
  journal and eight ownership tests; actual SQL and deferred COMMIT failures,
  known outcome/audit independence, retry identity/conflicts and fixed bounds.
- PASS: keyset pages do not skip rows when statuses change. Orphan/corrupt current
  projections fail closed; recovery records unknown effects, never action replay.
- PASS: real process exclusion/owner death and duplicate controllers sharing one
  profile owner. The minimal registry guard remains held through journal join.
- PASS: callback unwind retains bounded unknown evidence without production
  catch_unwind. Strict lint passes after removing a needless test-only borrow.
- UNVERIFIED: real helper/process-tree/native lifecycle integration and full task
  dependencies. Raw journal edits and same-user database editors are not fenced.

`close()` acknowledges worker closure, not an evidence flush; choosing to close
with pending data discards that in-memory observation. Restart can recover only
interrupted/unknown effects. Raw logs: `evidence-red.log`,
`evidence-green-{default,engine}.log` and parent `postreview-*.log` under ignored
`tools/vfa-tui/target/no-install-continuation/`.
Status: READY FOR REVIEW for evidence-only preparation, not the full task.

Note (2026-12-10): when this was recorded, the "fixed bounds" included a cap of
three evidence retries (`MAX_EVIDENCE_RETRIES`, pinned by
`retries_are_bounded_and_never_clear_uncommitted_evidence`) beside the
one-event pending bound (`MAX_PENDING_EVENTS`); "Bounded nonterminal recovery
queries" refers to recovery pages. The 2026-12-10 changes remove the retry cap:
the pending-event bound remains, and retry attempts are not capped. A
pending terminal or recovery event whose append failed with a transient error
(queue full, busy or locked, and for a pending event also disk-full, I/O,
cannot-open or read-only errors) can be retried with `retry_pending` until
persistence recovers. Nothing retries on its own, and a permanent error such
as a conflict stops the retry for operator correction (`engine/evidence.rs`:
`retry_class`, `pending_retry_class`, `retry_pending`; test
`transient_retries_are_unbounded_and_commit_identical_evidence_after_recovery`).

# Task 4.3: recording authorized launches (2026-12-25)

Scope: the rest of task 4.3 in tasks.md. That is design D3, D8, D10 and D11, the
rule of D7 that a stop counts only with a verified cleanup, verification V6 and V7,
and requirements R9.2, R9.8, R10.1, R10.5 and R10.9 to R10.11. Before this,
evidence existed only for inert test probes, so no task could record a real action.

Authority: the owner had been asked whether to start this task and had not
answered when the work began. The owner then merged it from their own account
(pull request 284, 2026-12-26), which accepts the change. The decisions below were
made while building it, and task 4.3 stays unchecked until its dependencies are.

Files outside the task's Paths, for the owner to accept: `engine/runtime.rs` and
`engine/contracts.rs` (the host is what starts a process, so "durable start gates
action" can only be enforced there), `engine/trust.rs` and `engine/session.rs`
(small additions so that a record can name what was trusted and which operation
it is), `engine/profile.rs`, `security/redact.rs` and `security/sanitize.rs` (what
hides a credential in a record, and older faults, see Built), one comment in
`engine/operations.rs`, and two test files, `tests/streaming_redaction.rs` and
`tests/support/process_helper.rs`.

## Decisions

Made before the code, from the approved design. Each one narrows what the
design leaves open; none changes it.

- **D-1, what can be recorded.** An action's record is built only from an
  `AuthorizedLaunch`, the result of the trust check in task 4.5. There is no way
  to hand in free text and call it authorized.
- **D-2, what a record says.** Two events: `action.started` and
  `action.finished`. Both carry the same description: the operation, the
  checkout by path and native file ID, the program and script by path, the
  options, and the trust that allowed it (revision and reach). A restart that
  finds an unfinished action copies the description into its own event, so the
  newest event of an operation always says what it was.
- **D-3, two steps.** The start is saved first and returns a token. The token is
  needed to record the end, once. While it exists, nothing else is admitted. If
  it is lost, the record ends as `INTERRUPTED` with unknown effects.
- **D-4, status.** Exit code 0 is `SUCCEEDED` when the output could be read and
  kept to its protocol. Any other end of its own is `FAILED`. A cancel is
  `CANCELLED` and a timeout `TIMED_OUT` only when the cleanup of the whole
  process tree was verified. Without that it is `FAILED`, with the reason of the
  stop beside it. Linux and macOS cannot verify it before task 2.2, so a
  cancelled run is `FAILED` there today. An end that nobody observed is
  `INTERRUPTED`.
- **D-5, effects.** Nothing started means `none_verified`. Anything that was
  started has `unknown` effects. Naming the written files is task 5.3.
- **D-6, outcome before record.** The host publishes the outcome first and saves
  its record after that. The two are separate facts (R9.2), and a slow disk must
  not hide an outcome that is known. The status of the record is asked for
  separately: not recorded, pending, durable or failed.
- **D-7, no waiting in line.** A trust check is only as fresh as the moment it
  was made. So an authorized launch is refused as busy while other work is
  queued or running, and never waits behind it.
- **D-8, no way around.** A host that owns a journal starts no process without a
  record: `start_process` is refused there. A host without a journal starts no
  authorized launch.
- **D-9, retries.** Only evidence is retried, never the action. A retry happens
  when it is asked for, and once more when the host shuts down. If that one
  fails too, the shutdown reports the operation and is not clean.
- **D-10, one outcome.** The journal itself refuses an event that would change a
  terminal status, whoever writes it.
- **D-11, private data.** Options go through the documented credential patterns.
  Paths that identify something are checked name by name, because a whole
  ordinary path looks like base64 to those patterns. Line breaks and invisible
  characters are replaced. A description that is too long loses options from the
  end, with a count, and never a path: if the paths alone do not fit, nothing
  starts.

## Observable checks defined before implementation

1. When the start cannot be saved, because of an SQL error, a failed commit or a
   locked journal, there is no token and nothing is started. After a lock,
   nothing was written and the same operation can be tried again. After an error
   that may have written something, the controller refuses everything until it
   is reopened.
2. The start is in the database before the program runs, and its description
   matches a hand-written expectation: operation, checkout path and native ID,
   program, script, options, trust revision and reach.
3. The start, the end and a restart carry an identical description.
4. A credential in an option is not in the database, and neither is a line break
   or an invisible character. The path of an ordinary deep checkout is there in
   full. A very long option list stays under the journal's limit, also when it
   consists of quotes and backslashes, and says how many options are missing.
   Paths that do not fit refuse the start.
5. While an action runs, a second one is refused, a retry is refused, and
   nothing is reported as pending. A lost token becomes one pending
   `INTERRUPTED` event with unknown effects, which a retry saves.
6. A success whose end cannot be saved stays a success, with the record marked
   as failed. New actions are refused and reports still work. A retry saves the
   identical event once, and the program does not run again.
7. The journal refuses a second outcome and a return from an ended operation to
   a running one. It still accepts a later note with the same status, and an
   identical repeat still returns the first receipt.
8. Every end that a process can have maps to the status and effects of D-4 and
   D-5, in one table.
9. Through the host: the outcome can be read while the save of its record is
   held back, and the record is then saved without changing the outcome.
10. A cancel between the saved start and the launch starts nothing and is
    recorded as `CANCELLED`. A cancel and a timeout of a running program stop it,
    also while the journal is locked.
11. A repeated operation ID is refused and starts nothing. An authorized launch
    beside other work is refused as busy.
12. A host without a journal refuses an authorized launch, and a host with one
    refuses a process without a record.
13. A failed output supervisor, which fails the host, still leaves an
    `INTERRUPTED` record.
14. A shutdown that waits ends after the record is saved. A shutdown with an
    unsaved record saves it if the journal works again. If not, its result names
    the operation, and the next start classifies it as `INTERRUPTED`.
15. The real exporter runs through trust, journal and host with the installed
    Node, and its plan arrives without a write to the target.

## Graders

From `tools`: `cargo test --locked -p vfa-engine --test evidence_recovery`, the
unit tests in `evidence.rs` and `runtime.rs`, the checks C3 and C6 with and
without default features, the Desktop target `engine_contracts`, then the full
gates in CLAUDE.md. Each refusal is also checked by breaking the code it depends
on and seeing a test fail. Linux results do not stand in for Windows or macOS.

## Built (2026-12-25)

- `engine/evidence.rs`: `ActionRecord`, `EvidenceController::admit` and `finish`
  around one `Admission`, and `ActionEnd` with the one table of D-4 and D-5.
  `EvidenceState` says what the journal can take next and what holds it up.
- `engine/runtime.rs` and `engine/contracts.rs`: `EngineClient::start_authorized`,
  `audit`, `evidence`, `evidence_changes` and `retry_evidence`, with
  `AuditPersistenceStatus` and `EngineError::StartNotRecorded`. The journal is
  written on blocking threads beside the active request, one write at a time.
- `persistence/operations.rs`: the refusal of D-10.
- `engine/trust.rs` and `engine/session.rs`: a launch shows the program it starts,
  and an operation ID has a text form.
- `engine/profile.rs`, in a commit of its own: an older fault. The lock on a
  profile lasted until the last copy of its handle was closed. On Unix, a program
  that another thread was just starting had such a copy, so a profile could stay
  "already owned" for a moment after its owner was gone. The owner now unlocks
  first. The new tests start more programs at the same time and showed it: 4 of 12
  runs of `evidence_recovery` failed beside busy loops. On the code before this
  task, 1 of 40 runs of the host tests failed the same way.
- `security/redact.rs`: `redact_recorded`, the documented credential patterns for a
  text of a record, where no invisible character can split a credential.
- `security/redact.rs` and `security/sanitize.rs`, in two commits of their own:
  another older fault, found in the review. An escape byte directly before a wide
  character, such as é, took the first byte of that character with it. The
  clean-up of a script's output then panicked. The functions that hide credentials
  could also miss one beside it, although no program showed one that way. The
  character is now kept, as in a terminal.

## Changed after the code review (2026-12-25)

Seven rounds of review of the code followed, from the fourth one on over the whole
change. They reported 5, 3, 3, 1, 2, 2 and 0 findings. This change had caused 11 of
them, and each one is fixed with a test. The other five are older. Two of those are
fixed too, and the other three are two gaps that Open names.

An eighth round, over this record, led to one more change. An exception for
ordinary names had come in after the first round, and what it could let through was
not all written down. It is gone (see Open). A ninth round, over the whole change
without it, found nothing.

After that, each statement of this record was checked against the code. The code
stayed as it was, but some limits were missing here and are added below. One gap was
also put in the wrong place: an escape byte directly before a key does not leave that
key readable in the logs, as an earlier version said (see Open).

The decisions above stay as they were made. These parts of them changed, or hold
only within a limit:

- **D-1, what can be recorded.** This holds for the evidence controller and the
  host. The journal's own `append` still takes an event from any caller.
- **D-4, status.** On Windows the engine looks after every run for processes that
  it left behind. If it cannot stop them, or cannot see that none is left, the
  record says `FAILED`, also after exit code 0.
- **D-5, effects.** A launch that failed has `unknown` effects as well. Its error
  can come after the program was started, so only an action that the engine never
  tried to start keeps `none_verified`.
- **D-9, retries.** One attempt runs at a time. Requests that come meanwhile
  together ask for one more. A request says whether an attempt could change
  anything, and each accepted one is answered with a state, even when that is the
  same as before.
- **D-9 and check 14, which errors.** Only a passing error is tried again: a full
  queue, a lock, a full disk, or an I/O, open or read-only error. After any other
  error nothing is tried again, not on request and not at shutdown, even if the
  journal was repaired by then. The shutdown names the operation, and the next
  start records it as `INTERRUPTED`.
- **D-11, options.** They are whole if they all fit. If not, each one over 1,000
  bytes becomes its start and its length. Only if that is not enough are the last
  ones counted instead.
- **D-11, paths.** In the options, only an absolute path after `--repo` or
  `--apply-plan` is checked name by name. Everything else is checked as one text.
- **D-11, terminal sequences.** A text with an escape byte, or with one of the
  control characters U+0080 to U+009F, shows as `[REDACTED]` as a whole. The
  hidden part of a sequence could split a credential.

One rule is new. The end of a launch is recorded only for its own request. Before
that, a launch whose start was refused could end the record of the next one while
its program was still running. A real host did not show it in 9,000 tries, but
nothing ruled it out.

## Evidence (Linux x86_64)

- New tests: 15 in `tests/evidence_recovery.rs`, 12 in `runtime.rs`, 5 in
  `evidence.rs`, 3 in `redact.rs`, and 1 each in `sanitize.rs` and `profile.rs`. All
  pass, and so do the older ones.
- After the fix of the profile lock, 30 runs of `evidence_recovery` and 40 runs of
  the engine's unit tests passed beside 8 busy loops on 4 processors.
- Deliberate breaks of the code, one at a time: 40 before the review and 109 during
  it. Four survived at first. For one of them (a host that does not wait for a save
  when it stops) a test was extended, and the code of the other three is gone. After
  the seventh round, the 106 that still fitted ran once more. The tests noticed 105.
  The last one, a host that ignores a failed save, slipped through a test that
  depended on timing. That test was changed and noticed it 8 times of 8 after that.
  On `36edf89c`, 62 ran: that one, all that still fit outside the host, whose code
  had not changed since, and four new ones about hiding a credential. The tests
  noticed every one.
- Check 6 says that the program does not run again, and no test had counted that.
  Two do now: it ran once, also after a retry and after the last attempt at a
  shutdown. A host that was made to run it again in one of these places failed the
  test for it.
- The full gates in CLAUDE.md, the checks without default features, and the lints
  for `x86_64-pc-windows-gnu` pass. Two `governance_contracts` tests refuse to run
  as root, as on develop, and pass as an ordinary user.
- Windows and macOS: GitHub's jobs ran the headless tests on `36edf89c`, the last
  commit that changed more than tests and text, and all passed: 1,623 and 1,614 for
  the engine and the terminal UI, 114 and 112 for Desktop. That is not native
  acceptance.

## Open

- Nothing in Desktop uses this yet. The host that Desktop starts today has no
  journal, so `start_process` still starts any `ProgramSpec` there. Tasks 5.3 and
  5.4 have to open the journal, recover it and start the host with it.
- A refused start uses up a trust that covers one launch. A caller should look at
  `evidence()` before it asks for an authorization.
- After the last launch, a caller has to wait until the evidence is `Ready`
  before the next one, or is told that the engine is busy. A scan has to end or be
  cancelled first too.
- The record has no destination and no plan digest. A preview's target is in it only
  as an option. The record of an export that writes names only the plan file, not the
  target. Both come with task 5.3.
- A record keeps no output of the program, only counts. Design D7 also wants bounded,
  redacted excerpts saved. No task names them.
- A record can hide something harmless. A relative path with more than 40 letters,
  digits and slashes in a row shows as `[REDACTED]`. An ordinary name that a
  documented pattern matches is hidden in part, such as the end of
  `task-management-platform-service`. In today's catalog that is so for one agent
  and for no skill. An exception for names would be one to R15.5, and a random key
  can pass for a name, so there is none.
- A record can show something secret: a key in base64 that starts like an absolute
  path and is given as the export folder.
- Older, and not changed here: an escape byte directly before a key takes the key's
  first letter with it, as in a terminal. The rest stays readable in the output view
  of the terminal app and in live output.
- Older, and not changed here, in texts that nothing hands over today:
  `redact_secrets` misses a key inside a terminal string, such as a window title, or
  behind one without an end. A script's output reaches it only after such strings are
  removed. In a log line an escape byte is already written as text. A key behind it
  is found there, but a colour code in the middle of a key splits it, and the parts
  stay readable. No script's output goes into a log line.
- The approval itself is not an event. The record carries the revision that was
  trusted and whether the trust covered one launch or the session.
- The host does not check that the operation ID and the launch come from the same
  checkout, and the journal's session ID is not the source session's.
- An `AuthorizedLaunch` that a caller keeps has no age limit.
- The output of a launch reaches a caller as display text only, redacted and cut
  at 4,096 bytes a line. A plan as data needs more in task 5.3.
- A journal that failed in a way that may have saved something stays blocked
  until the host is started again. There is no way to reopen it in place.
- A launch that was cancelled while its start was being saved shows as started
  and then cancelled, with `none_verified`.
- On Linux and macOS, a cancelled or timed out run is `FAILED` until task 2.2 can
  verify the cleanup (D-4).
- Task 4.3 stays unchecked: so are 1.5 and 2.6, which it depends on, and the owner
  has not accepted it.
