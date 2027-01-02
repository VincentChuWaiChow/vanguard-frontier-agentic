//! The words of the validation screen (record task-6.6 D-4, D-9, D-10). Every
//! function copies what the engine reported; none derives an outcome. Only
//! `RunState::Succeeded` and `OperationStatus::Succeeded` read as a success.

use vfa_engine::engine::contracts::AuditPersistenceStatus;
use vfa_engine::engine::evidence::{EvidenceState, RetryClass};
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
}

pub fn step_text(state: &StepState) -> StepText {
    match state {
        StepState::Waiting => StepText {
            word: "WAITING",
            details: Vec::new(),
            succeeded: false,
        },
        StepState::Running { operation, .. } => StepText {
            word: "RUNNING",
            details: vec![format!("Operation {operation}.")],
            succeeded: false,
        },
        StepState::NotStarted { waited_for } => StepText {
            word: "NOT_STARTED",
            details: vec![format!(
                "Not started, because {} did not succeed.",
                brief(waited_for)
            )],
            succeeded: false,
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
        ProcessTerminal::Exited { code: exit } => format!("The process ended with {}.", code(exit)),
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

/// One trust question, as text to show before anything runs (R15.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    pub reason: String,
    pub scope: String,
    pub privileges: String,
    pub effects: Vec<String>,
    pub programs: Vec<String>,
    pub uncertainties: Vec<String>,
    /// How many files of the checkout the run would execute or read as code.
    pub files: usize,
    /// The first of them, by path.
    pub first_files: Vec<String>,
}

/// The most file paths a question lists; the rest are counted.
pub const QUESTION_FILES: usize = 100;

impl Question {
    pub fn of(prompt: &TrustPrompt) -> Self {
        let manifest = prompt.manifest();
        Self {
            title: format!(
                "Trust this step: {}?",
                brief(&manifest.operation().to_string())
            ),
            reason: match prompt.reason() {
                TrustReason::NotTrusted => {
                    "You have not trusted this run in this checkout in this session.".into()
                }
                TrustReason::Changed(changes) => format!(
                    "What this run executes changed since you trusted it: {}.",
                    some_of(
                        changes
                            .iter()
                            .map(|change| at_most(&change.to_string(), LONG)),
                        "; "
                    )
                ),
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
            programs: manifest
                .runtimes()
                .iter()
                .map(|runtime| {
                    format!(
                        "{}: {}",
                        runtime.helper,
                        at_most(&runtime.path.display().to_string(), LONG)
                    )
                })
                .collect(),
            uncertainties: {
                let all = manifest.uncertainties();
                let mut shown: Vec<String> = all
                    .iter()
                    .take(QUESTION_ITEMS)
                    .map(|uncertainty| at_most(&uncertainty.to_string(), LONG))
                    .collect();
                if all.len() > QUESTION_ITEMS {
                    shown.push(format!("and {} more", all.len() - QUESTION_ITEMS));
                }
                shown
            },
            files: manifest.files().len(),
            first_files: manifest
                .files()
                .iter()
                .take(QUESTION_FILES)
                .map(|file| at_most(&file.path, LONG))
                .collect(),
        }
    }
}

/// How many changes or uncertainties a trust question names before it
/// counts the rest. A checkout can produce one for each of its files.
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
    fn a_long_list_in_the_question_is_counted_not_spelled() {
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
