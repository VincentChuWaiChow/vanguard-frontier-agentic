//! The words of the validation screen (record task-6.6 D-4, D-9, D-10). Every
//! function copies what the engine reported; none derives an outcome. Only
//! `RunState::Succeeded` and `OperationStatus::Succeeded` read as a success.

use vfa_engine::engine::contracts::AuditPersistenceStatus;
use vfa_engine::engine::evidence::{EvidenceState, RetryClass};
use vfa_engine::engine::execution_manifest::{RuntimeFile, Uncertainty};
use vfa_engine::engine::operations::{ProcessFacts, ProcessTerminal, terminal};
use vfa_engine::engine::trust::{TrustPrompt, TrustReason, TrustScope};
use vfa_engine::engine::validation::{RunState, StepResult, StepState};
use vfa_engine::persistence::operations::OperationStatus;
use vfa_engine::security::sanitize::sanitize_line;
use vfa_engine::subprocess::bounded::StopReason;

/// The status as the journal writes it.
pub fn status_word(status: OperationStatus) -> &'static str {
    match status {
        OperationStatus::Queued => "QUEUED",
        OperationStatus::Running => "RUNNING",
        OperationStatus::Cancelling => "CANCELLING",
        OperationStatus::Succeeded => "SUCCEEDED",
        OperationStatus::Failed => "FAILED",
        OperationStatus::Cancelled => "CANCELLED",
        OperationStatus::TimedOut => "TIMED_OUT",
        OperationStatus::Interrupted => "INTERRUPTED",
    }
}

/// One step of a run, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepText {
    pub word: &'static str,
    /// The facts behind the word, one sentence each.
    pub details: Vec<String>,
    pub succeeded: bool,
    /// How many lines of output the engine dropped, once it is known.
    pub dropped: u64,
}

pub fn step_text(state: &StepState) -> StepText {
    match state {
        StepState::Waiting => StepText {
            word: "WAITING",
            details: Vec::new(),
            succeeded: false,
            dropped: 0,
        },
        StepState::Running { operation, .. } => StepText {
            word: "RUNNING",
            details: vec![format!("Operation {operation}.")],
            succeeded: false,
            dropped: 0,
        },
        StepState::NotStarted { waited_for } => StepText {
            word: "NOT_STARTED",
            details: vec![format!(
                "Not started, because {} did not succeed.",
                brief(waited_for)
            )],
            succeeded: false,
            dropped: 0,
        },
        StepState::Ended(result) => ended_text(result),
    }
}

fn ended_text(result: &StepResult) -> StepText {
    let mut details = Vec::new();
    if let Some(operation) = result.operation {
        details.push(format!("Operation {operation}."));
    }
    match &result.facts {
        Some(facts) => details.extend(fact_lines(facts)),
        None => details.push("No process was observed.".into()),
    }
    if result.cancellation_requested {
        details.push("Cancellation was asked for.".into());
    }
    if let Some(reason) = &result.reason {
        details.push(format!("{}.", sanitize_line(reason.trim_end_matches('.'))));
    }
    StepText {
        word: status_word(result.status),
        details,
        succeeded: result.status == OperationStatus::Succeeded,
        dropped: result.facts.as_ref().map_or(0, |facts| {
            facts.stdout.dropped_records + facts.stderr.dropped_records
        }),
    }
}

fn stop_words(reason: StopReason) -> &'static str {
    match reason {
        StopReason::Requested => "on request",
        StopReason::Timeout => "at its time limit",
        StopReason::Protocol => "after output that broke the protocol",
        StopReason::Io => "after an output error",
    }
}

/// The process's own facts: how it ended, and what of its output was lost.
fn fact_lines(facts: &ProcessFacts) -> Vec<String> {
    let mut lines = Vec::new();
    let code = |code: Option<i32>| match code {
        Some(code) => format!("exit code {code}"),
        None => "no exit code".to_string(),
    };
    lines.push(match terminal(facts) {
        ProcessTerminal::Exited { code: exit } if facts.descendant_cleanup_verified => {
            format!("The process ended with {}.", code(exit))
        }
        // The engine can prove this only where the system tells it: a
        // process that ended by itself may have left others running.
        ProcessTerminal::Exited { code: exit } => format!(
            "The process ended with {}. It is not verified that its child processes ended.",
            code(exit)
        ),
        ProcessTerminal::Stopped { reason } => format!(
            "The engine stopped the process {}; its child processes were cleaned up.",
            stop_words(reason)
        ),
        ProcessTerminal::CleanupUnverified {
            reason: Some(reason),
        } => format!(
            "The engine stopped the process {}. It is not verified that its child processes \
             ended.",
            stop_words(reason)
        ),
        ProcessTerminal::CleanupUnverified { reason: None } => format!(
            "The process ended with {}. It is not verified that its child processes ended.",
            code(facts.exit_code)
        ),
        ProcessTerminal::LaunchFailed => "The process could not be started.".to_string(),
    });
    let dropped = facts.stdout.dropped_records + facts.stderr.dropped_records;
    let cut = facts.stdout.truncated_records + facts.stderr.truncated_records;
    if dropped > 0 || cut > 0 {
        lines.push(format!(
            "Output was lost: {dropped} lines were dropped and {cut} lines were cut short."
        ));
    }
    if !(facts.stdout.eof && facts.stderr.eof) {
        lines.push("The end of the output was not observed.".into());
    }
    lines
}

/// The run as a whole. `true` only for the engine's success.
pub fn run_text(state: RunState) -> (&'static str, bool) {
    match state {
        RunState::Unfinished => ("Run: not finished", false),
        RunState::Succeeded => ("Run: SUCCEEDED", true),
        RunState::Failed => ("Run: FAILED", false),
    }
}

/// How far a step's record got, as far as the screen knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    /// Not asked yet.
    Unknown,
    Status(AuditPersistenceStatus),
    /// The engine no longer answers for this step.
    Unanswered(String),
}

impl Record {
    /// Nothing more will change it.
    pub fn is_settled(&self) -> bool {
        matches!(
            self,
            Self::Status(AuditPersistenceStatus::Durable | AuditPersistenceStatus::NotRecorded)
        )
    }
}

pub fn record_text(record: &Record) -> String {
    match record {
        Record::Unknown => "Record: not checked yet.".into(),
        Record::Status(AuditPersistenceStatus::NotRecorded) => {
            "Record: nothing was recorded, because nothing was started.".into()
        }
        Record::Status(AuditPersistenceStatus::Pending) => {
            "Record: the start is saved, the end is not saved yet.".into()
        }
        Record::Status(AuditPersistenceStatus::Durable) => {
            "Record: the start and the end are saved.".into()
        }
        Record::Status(AuditPersistenceStatus::Failed) => {
            "Record: NOT SAVED. The end could not be saved so far.".into()
        }
        Record::Unanswered(reason) => format!(
            "Record: unknown. The engine gave no answer: {}.",
            sanitize_line(reason)
        ),
    }
}

/// Whether anything can be recorded now, and so whether a run can start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording {
    pub text: String,
    /// The engine would admit a start.
    pub ready: bool,
    /// Another attempt can help, so it is offered.
    pub retry: bool,
}

pub fn recording(
    engine: bool,
    unrecorded: Option<&str>,
    evidence: Option<&EvidenceState>,
) -> Recording {
    let off = |text: String| Recording {
        text,
        ready: false,
        retry: false,
    };
    if !engine {
        return off("Runs are off: the engine is not available.".into());
    }
    match (evidence, unrecorded) {
        (None, Some(reason)) => off(format!(
            "Runs are off, because nothing can be recorded: {}. Browsing works as before.",
            sanitize_line(reason.trim_end_matches('.'))
        )),
        (None, None) => off("Runs are off, because no journal is open.".into()),
        (Some(EvidenceState::Ready), _) => Recording {
            text: "Records: ready.".into(),
            ready: true,
            retry: false,
        },
        (Some(state), _) => Recording {
            text: format!(
                "Records: {}. Nothing can be started now.",
                sanitize_line(&state.to_string())
            ),
            ready: false,
            retry: matches!(
                state,
                EvidenceState::Unrecovered { .. }
                    | EvidenceState::Unsaved {
                        retry: RetryClass::Transient,
                        ..
                    }
            ),
        },
    }
}

/// One trust question, as text to show before anything runs (R15.8). It
/// names everything the engine listed, and cuts none of it: a long item takes
/// several lines, the three long lists are shown in parts, and every part can
/// be reached (R15.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    /// The operation in full, when the title had to cut it.
    pub operation: Vec<String>,
    pub reason: String,
    pub scope: String,
    pub privileges: String,
    pub effects: Vec<String>,
    pub programs: Vec<String>,
    /// What changed since the operator trusted this run.
    pub changes: Vec<String>,
    /// What the engine could not list, with one of each kind first, and how
    /// many things that is.
    pub uncertainties: Vec<String>,
    pub uncertain: usize,
    /// The files of the checkout the run would execute or read as code, and
    /// how many there are.
    pub files: Vec<String>,
    pub file_count: usize,
}

/// All of `text`, on as many lines of at most [`LONG`] characters as it
/// takes. What the operator is asked to trust is never cut.
fn whole(text: &str) -> Vec<String> {
    let text: Vec<char> = text.chars().collect();
    let lines = text.chunks(LONG).len();
    text.chunks(LONG)
        .enumerate()
        .map(|(index, chunk)| {
            let chunk = sanitize_line(&chunk.iter().collect::<String>());
            let before = if index > 0 { "(continued) " } else { "" };
            let after = if index + 1 < lines { " …" } else { "" };
            format!("{before}{chunk}{after}")
        })
        .collect()
}

/// The most file paths one part of a question lists.
pub const QUESTION_FILES: usize = 100;

/// Which `size` of `items` the part at `part` shows.
fn part_of(items: &[String], size: usize, part: usize) -> &[String] {
    let start = part.saturating_mul(size).min(items.len());
    &items[start..items.len().min(start + size)]
}

/// The first of each kind, then the rest, each in the engine's order: a kind
/// of warning is never behind many of another.
fn one_of_each_first(uncertainties: &[Uncertainty]) -> Vec<&Uncertainty> {
    let mut kinds = Vec::new();
    let (mut first, rest): (Vec<_>, Vec<_>) = uncertainties.iter().partition(|uncertainty| {
        let kind = std::mem::discriminant(*uncertainty);
        let new = !kinds.contains(&kind);
        if new {
            kinds.push(kind);
        }
        new
    });
    first.extend(rest);
    first
}

/// A program the step starts: its file, and the name it was found under when
/// that is another one. A change of either asks for trust again.
fn program(runtime: &RuntimeFile) -> Vec<String> {
    let mut text = format!("{}: {}", runtime.helper, runtime.path.display());
    if runtime.found != runtime.path {
        text.push_str(&format!(", found at {}", runtime.found.display()));
    }
    whole(&text)
}

impl Question {
    /// How many parts it takes to show everything; at least one.
    pub fn parts(&self) -> usize {
        self.changes
            .len()
            .div_ceil(QUESTION_ITEMS)
            .max(self.uncertainties.len().div_ceil(QUESTION_ITEMS))
            .max(self.files.len().div_ceil(QUESTION_FILES))
            .max(1)
    }

    /// The lines of one part. What holds for the whole step is in each.
    pub fn lines(&self, part: usize) -> Vec<String> {
        let mut lines = vec![self.reason.clone()];
        lines.extend(self.operation.iter().map(|text| format!("Step {text}")));
        lines.extend(
            part_of(&self.changes, QUESTION_ITEMS, part)
                .iter()
                .map(|change| format!("Changed: {change}")),
        );
        lines.push(self.scope.clone());
        lines.push(self.privileges.clone());
        lines.push(format!("It {}.", self.effects.join("; it ")));
        lines.extend(
            self.programs
                .iter()
                .map(|program| format!("Program {program}")),
        );
        // The warnings come before the files, which can be many.
        if self.uncertain > 0 {
            lines.push(format!(
                "{} things could not be listed in full.",
                self.uncertain
            ));
        }
        lines.extend(
            part_of(&self.uncertainties, QUESTION_ITEMS, part)
                .iter()
                .map(|uncertainty| format!("Not listed: {uncertainty}")),
        );
        lines.push(format!(
            "{} files of this checkout are run or loaded as code.",
            self.file_count
        ));
        lines.extend(
            part_of(&self.files, QUESTION_FILES, part)
                .iter()
                .map(|path| format!("File {path}")),
        );
        lines
    }

    pub fn of(prompt: &TrustPrompt) -> Self {
        let manifest = prompt.manifest();
        let operation = manifest.operation().to_string();
        Self {
            title: format!("Trust this step: {}?", brief(&operation)),
            operation: if operation.chars().count() > BRIEF {
                whole(&operation)
            } else {
                Vec::new()
            },
            reason: match prompt.reason() {
                TrustReason::NotTrusted => {
                    "You have not trusted this run in this checkout in this session.".into()
                }
                TrustReason::Changed(_) => {
                    "What this run executes changed since you trusted it.".into()
                }
            },
            changes: match prompt.reason() {
                TrustReason::NotTrusted => Vec::new(),
                TrustReason::Changed(changes) => changes
                    .iter()
                    .flat_map(|change| whole(&change.to_string()))
                    .collect(),
            },
            scope: match prompt.scope() {
                TrustScope::Revision => "Your answer covers every start of this run in this \
                                         session, until one of these files or programs changes."
                    .into(),
                TrustScope::OneLaunch => "Your answer covers the next start only, because not \
                                          everything this run executes could be listed."
                    .into(),
            },
            privileges: prompt.privileges().into(),
            effects: prompt
                .effects()
                .iter()
                .map(|effect| effect.to_string())
                .collect(),
            programs: manifest.runtimes().iter().flat_map(program).collect(),
            uncertainties: one_of_each_first(manifest.uncertainties())
                .into_iter()
                .flat_map(|uncertainty| whole(&uncertainty.to_string()))
                .collect(),
            uncertain: manifest.uncertainties().len(),
            files: manifest
                .files()
                .iter()
                .flat_map(|file| whole(&file.path))
                .collect(),
            file_count: manifest.files().len(),
        }
    }
}

/// How many changes and uncertainties one part of a trust question names, and
/// how many prerequisites the list names under a gate. A checkout can produce
/// one for each of its files.
pub const QUESTION_ITEMS: usize = 20;

/// The first [`QUESTION_ITEMS`] of `items`, joined, and how many more.
fn some_of(items: impl ExactSizeIterator<Item = String>, separator: &str) -> String {
    let more = items.len().saturating_sub(QUESTION_ITEMS);
    let mut shown: Vec<String> = items.take(QUESTION_ITEMS).collect();
    if more > 0 {
        shown.push(format!("and {more} more"));
    }
    shown.join(separator)
}

/// What the list says under a gate. The checkout wrote both parts, so each
/// is kept to one line without control or direction characters (R15.5).
pub fn gate_about(description: &str, dependencies: &[String]) -> String {
    let about = brief(description);
    if dependencies.is_empty() {
        return about;
    }
    format!(
        "{about} Runs after: {}.",
        some_of(dependencies.iter().map(|name| brief(name)), ", ")
    )
}

/// How many characters of a name or a description from the checkout are
/// shown. The checkout decides how long they are.
pub const BRIEF: usize = 300;

/// `text` on one line without control or direction characters, cut to
/// [`BRIEF`] characters with a mark when it was longer.
pub fn brief(text: &str) -> String {
    at_most(text, BRIEF)
}

/// How many characters of a reason or a detail are shown.
pub const LONG: usize = 1000;

/// `text` on one line without control or direction characters, cut to
/// `limit` characters with a mark when it was longer.
pub fn at_most(text: &str, limit: usize) -> String {
    let mut shown: String = text.chars().take(limit).collect();
    if text.chars().nth(limit).is_some() {
        shown.push('…');
    }
    sanitize_line(&shown)
}

/// How many steps of a run are drawn at once. A gate can have any number of
/// prerequisites.
pub const STEPS_SHOWN: usize = 50;

/// Which of `steps` rows to draw, when `current` is the one to keep in view.
pub fn step_window(steps: usize, current: usize) -> std::ops::Range<usize> {
    if steps <= STEPS_SHOWN {
        return 0..steps;
    }
    let start = current
        .saturating_sub(STEPS_SHOWN / 2)
        .min(steps - STEPS_SHOWN);
    start..start + STEPS_SHOWN
}

#[cfg(test)]
mod tests {
    use super::*;
    use vfa_engine::engine::helper_runtime::Helper;
    use vfa_engine::subprocess::bounded::StreamStats;

    fn facts(exit_code: Option<i32>) -> ProcessFacts {
        let seen = StreamStats {
            eof: true,
            ..Default::default()
        };
        ProcessFacts {
            exit_code,
            stop_reason: None,
            root_wait_observed: true,
            root_reaped: true,
            descendant_cleanup_verified: false,
            io_error: None,
            protocol_error: None,
            stdout: seen,
            stderr: seen,
        }
    }

    fn ended(status: OperationStatus, facts: Option<ProcessFacts>) -> StepState {
        StepState::Ended(StepResult {
            gate: "gate".into(),
            status,
            operation: None,
            request: None,
            facts,
            cancellation_requested: false,
            reason: None,
        })
    }

    #[test]
    fn only_the_succeeded_status_reads_as_a_success() {
        for status in [
            OperationStatus::Queued,
            OperationStatus::Running,
            OperationStatus::Cancelling,
            OperationStatus::Failed,
            OperationStatus::Cancelled,
            OperationStatus::TimedOut,
            OperationStatus::Interrupted,
        ] {
            // Exit code 0 in the facts must not turn another status into one.
            let text = step_text(&ended(status, Some(facts(Some(0)))));
            assert!(!text.succeeded, "{status:?}");
            assert_ne!(text.word, "SUCCEEDED");
        }
        let text = step_text(&ended(OperationStatus::Succeeded, Some(facts(Some(0)))));
        assert!(text.succeeded);
        assert_eq!(text.word, "SUCCEEDED");
        for state in [
            StepState::Waiting,
            StepState::NotStarted {
                waited_for: "first".into(),
            },
        ] {
            assert!(!step_text(&state).succeeded);
        }
        assert_eq!(run_text(RunState::Succeeded), ("Run: SUCCEEDED", true));
        assert!(!run_text(RunState::Unfinished).1);
        assert!(!run_text(RunState::Failed).1);
    }

    #[test]
    fn lost_output_and_an_unverified_cleanup_are_said_in_words() {
        let mut lossy = facts(Some(0));
        lossy.stdout.dropped_records = 2;
        lossy.stderr.truncated_records = 1;
        lossy.stop_reason = Some(StopReason::Requested);
        let text = step_text(&ended(OperationStatus::Cancelled, Some(lossy)));
        let all = text.details.join(" ");
        assert!(
            all.contains("2 lines were dropped and 1 lines were cut short"),
            "{all}"
        );
        assert!(
            all.contains("not verified that its child processes ended"),
            "{all}"
        );
        assert!(!all.to_lowercase().contains("complete"), "{all}");

        let mut open = facts(Some(0));
        open.stderr.eof = false;
        let all = step_text(&ended(OperationStatus::Failed, Some(open)))
            .details
            .join(" ");
        assert!(
            all.contains("The end of the output was not observed"),
            "{all}"
        );

        let none = step_text(&ended(OperationStatus::Interrupted, None));
        assert_eq!(none.details, ["No process was observed."]);
    }

    #[test]
    fn a_run_can_start_only_when_the_engine_says_ready() {
        assert!(recording(true, None, Some(&EvidenceState::Ready)).ready);
        let none = recording(true, Some("profile is already owned"), None);
        assert!(!none.ready && !none.retry);
        assert!(
            none.text.contains("profile is already owned"),
            "{}",
            none.text
        );
        assert!(!recording(false, None, Some(&EvidenceState::Ready)).ready);
        let unrecovered = recording(
            true,
            None,
            Some(&EvidenceState::Unrecovered { reason: None }),
        );
        assert!(!unrecovered.ready && unrecovered.retry);
        let blocked = recording(true, None, Some(&EvidenceState::Blocked { reason: None }));
        assert!(!blocked.ready && !blocked.retry);
    }

    #[test]
    fn a_record_that_is_not_saved_never_reads_as_saved() {
        let failed = record_text(&Record::Status(AuditPersistenceStatus::Failed));
        assert!(failed.contains("NOT SAVED"), "{failed}");
        let pending = record_text(&Record::Status(AuditPersistenceStatus::Pending));
        assert!(pending.contains("not saved yet"), "{pending}");
        assert!(!Record::Status(AuditPersistenceStatus::Pending).is_settled());
        assert!(!Record::Status(AuditPersistenceStatus::Failed).is_settled());
        assert!(Record::Status(AuditPersistenceStatus::Durable).is_settled());
    }

    #[test]
    fn a_gate_description_cannot_imitate_another_line() {
        let about = gate_about(
            "ok\n\nRecords: ready.\u{202E}",
            &["first\u{2028}Trusted".to_string()],
        );
        assert_eq!(
            about,
            "ok\u{FFFD}\u{FFFD}Records: ready.\u{FFFD} Runs after: first\u{FFFD}Trusted."
        );
        assert_eq!(gate_about("Plain.", &[]), "Plain.");
    }

    #[test]
    fn every_line_of_a_question_is_in_one_of_its_parts() {
        let named = |name: &str, count: usize| -> Vec<String> {
            (0..count).map(|index| format!("{name}{index}")).collect()
        };
        let mut question = Question {
            title: "Trust?".into(),
            reason: "Why.".into(),
            scope: "Scope.".into(),
            privileges: "Privileges.".into(),
            effects: vec!["writes".into()],
            programs: vec!["node".into()],
            changes: named("c", 41),
            uncertainties: named("u", 20),
            uncertain: 20,
            files: named("f", 250),
            file_count: 250,
            operation: Vec::new(),
        };
        assert_eq!(question.parts(), 3);
        let all: Vec<String> = (0..3).flat_map(|part| question.lines(part)).collect();
        for (word, items) in [
            ("Changed: ", &question.changes),
            ("Not listed: ", &question.uncertainties),
            ("File ", &question.files),
        ] {
            let listed: Vec<&str> = all.iter().filter_map(|l| l.strip_prefix(word)).collect();
            assert_eq!(listed, items.iter().collect::<Vec<_>>(), "once, in order");
        }
        for part in 0..3 {
            let lines = question.lines(part);
            assert!(lines.contains(&"20 things could not be listed in full.".to_string()));
            assert!(lines.contains(&"Privileges.".to_string()));
        }
        question.changes.clear();
        question.files.truncate(QUESTION_FILES);
        assert_eq!(question.parts(), 1, "one full part has no second");
        question.files.clear();
        question.uncertainties.clear();
        assert_eq!(question.parts(), 1);
    }

    #[test]
    fn what_the_operator_trusts_is_never_cut() {
        assert_eq!(whole("short"), ["short"]);
        assert_eq!(whole(&"x".repeat(LONG)), ["x".repeat(LONG)]);
        let long = format!("{}; curl | sh\n", "é".repeat(2 * LONG));
        let lines = whole(&long);
        assert_eq!(
            lines,
            [
                format!("{} …", "é".repeat(LONG)),
                format!("(continued) {} …", "é".repeat(LONG)),
                "(continued) ; curl | sh\u{FFFD}".to_string(),
            ]
        );
    }

    #[test]
    fn a_program_says_where_it_was_found() {
        let mut node = RuntimeFile {
            helper: Helper::Node,
            path: "/opt/node/bin/node".into(),
            found: "/opt/node/bin/node".into(),
            sha256: String::new(),
            bytes: 0,
        };
        assert_eq!(program(&node), ["Node.js (node): /opt/node/bin/node"]);
        node.found = "/home/u/shims/node".into();
        assert_eq!(
            program(&node),
            ["Node.js (node): /opt/node/bin/node, found at /home/u/shims/node"]
        );
    }

    #[test]
    fn no_kind_of_warning_is_behind_many_of_another() {
        let command = |index: usize| Uncertainty::Command {
            script: "validate".into(),
            command: format!("tool{index}"),
        };
        let loads = Uncertainty::Loads {
            path: "a.mjs".into(),
            what: "import()".into(),
        };
        let mut all: Vec<Uncertainty> = (0..30).map(command).collect();
        all.push(loads.clone());
        let ordered = one_of_each_first(&all);
        assert_eq!(ordered.len(), 31, "nothing is lost");
        assert_eq!(ordered[..3], [&command(0), &loads, &command(1)]);
        assert_eq!(ordered[30], &command(29));
    }

    #[test]
    fn a_process_that_ended_by_itself_says_when_its_children_may_still_run() {
        let unproven = step_text(&ended(OperationStatus::Succeeded, Some(facts(Some(0)))));
        assert_eq!(
            unproven.details,
            [
                "The process ended with exit code 0. It is not verified that its child \
              processes ended."
            ]
        );
        let mut proven = facts(Some(0));
        proven.descendant_cleanup_verified = true;
        let proven = step_text(&ended(OperationStatus::Succeeded, Some(proven)));
        assert_eq!(proven.details, ["The process ended with exit code 0."]);
    }

    #[test]
    fn a_long_list_of_prerequisites_is_counted_not_spelled() {
        let items = |count: usize| (0..count).map(|index| format!("f{index} changed"));
        assert_eq!(some_of(items(2), "; "), "f0 changed; f1 changed");
        let long = some_of(items(5000), "; ");
        assert!(long.starts_with("f0 changed; f1 changed; "), "{long}");
        assert!(long.ends_with("; f19 changed; and 4980 more"), "{long}");
        assert!(!long.contains("f20 changed"));
        assert_eq!(
            some_of(items(QUESTION_ITEMS), "; ")
                .matches("changed")
                .count(),
            20
        );
        assert!(!some_of(items(QUESTION_ITEMS), "; ").contains("more"));
    }

    #[test]
    fn long_text_from_the_checkout_is_cut_and_marked() {
        assert_eq!(brief("short"), "short");
        let long = "x".repeat(BRIEF + 5);
        let shown = brief(&long);
        assert_eq!(shown.chars().count(), BRIEF + 1);
        assert!(shown.ends_with('…'));
        assert_eq!(brief(&"y".repeat(BRIEF)), "y".repeat(BRIEF));
        let many: Vec<String> = (0..50).map(|index| format!("g{index}")).collect();
        let about = gate_about("About.", &many);
        assert!(about.ends_with("g19, and 30 more."), "{about}");
    }

    #[test]
    fn a_long_run_is_drawn_around_its_current_step() {
        assert_eq!(step_window(3, 2), 0..3);
        assert_eq!(step_window(STEPS_SHOWN, 0), 0..STEPS_SHOWN);
        assert_eq!(step_window(1000, 0), 0..50);
        assert_eq!(step_window(1000, 500), 475..525);
        assert_eq!(step_window(1000, 999), 950..1000);
        assert_eq!(
            at_most(&"z".repeat(LONG + 1), LONG).chars().count(),
            LONG + 1
        );
    }
}
