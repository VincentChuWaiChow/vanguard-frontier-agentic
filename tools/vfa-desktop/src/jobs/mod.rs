//! The validation screen's state (task 6.6, record evals/task-6.6.md): which
//! gates the checkout defines, one run of the chosen target, its trust
//! question, its output tail and how each step ended.
//!
//! The engine plans, asks for trust, starts, records and classifies (task
//! 5.4). This view asks it and shows its answers; it decides no outcome. Every
//! call that reads files runs on the background executor, one at a time, and
//! holds the source session while it does (D-6).

mod drain;
pub mod tail;
pub mod text;
mod view;

use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::{
    App, Context, DispatchPhase, Div, EventEmitter, FocusHandle, IntoElement, Pixels, ScrollEvent,
    ScrollHandle, Styled as _, Task, canvas, point, px,
};
use vfa_engine::engine::contracts::{Cancellation, ReportOutcome, RequestId};
use vfa_engine::engine::evidence::{EvidenceState, RetryClass};
use vfa_engine::engine::helper_runtime::{HelperSearch, HelperSettings};
use vfa_engine::engine::runtime::{EngineClient, ReportTicket};
use vfa_engine::engine::session::{ContextTag, OperationId, SourceSession};
use vfa_engine::engine::trust::{TrustLedger, TrustPrompt, TrustRefusal};
use vfa_engine::engine::validation::{
    FULL_VALIDATION, NotLost, RunState, StartRefusal, StartedStep, StepState, ValidationPlan,
    ValidationRun, ValidationTarget, gate_definitions,
};

use crate::catalog::search::{self, SharedEngine};
use crate::in_view::InView;
use drain::Drain;
use tail::{Newest, Tail};
use text::{Question, Record, Recording, StepText, recording, step_text};

/// Shown when the operator answers a trust question with no.
pub const NOT_TRUSTED: &str = "You did not trust this step. Nothing was started.";
const NO_ENGINE: &str = "The engine is not available, so nothing can be started.";
const NO_ANSWER: &str =
    "The engine gave no answer for this step. It may still be running; check again.";

/// How many gates the list shows. The checkout decides how many it defines.
pub const GATES_LISTED: usize = 200;

/// One gate the checkout defines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateChoice {
    pub name: String,
    pub description: String,
    pub dependencies: Vec<String>,
}

/// The gate definitions of the loaded checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing {
    NotLoaded,
    Loading,
    Loaded(Vec<GateChoice>),
    Failed(String),
}

/// What the next action on the run is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// No run is chosen.
    Idle,
    /// The engine asks for trust in the next step.
    Question(Box<Question>),
    /// The next step is trusted. Only an explicit Run starts it (R7.6).
    Trusted,
    /// The next step cannot be started now, and why.
    Refused(String),
    Running {
        operation: OperationId,
        request: RequestId,
        /// What came of asking to cancel.
        cancel: Option<String>,
        /// The engine stopped answering for the step.
        unanswered: bool,
    },
    /// No step is left.
    Done,
}

/// One step of the run, as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepLine {
    pub gate: String,
    pub text: StepText,
    pub record: Record,
    request: Option<RequestId>,
}

pub enum JobsEvent {
    /// Whether a step runs, or which one, may have changed.
    Changed,
}

/// The trust decisions and the run. Locked only on background workers, after
/// the source session.
#[derive(Default)]
struct Worker {
    ledger: TrustLedger,
    run: Option<ValidationRun>,
    prompt: Option<TrustPrompt>,
    /// Replaced runs with an ended step whose record is not saved yet. The
    /// host keeps a place for each such step, and has few: they are given
    /// back when the record is saved.
    kept: Vec<ValidationRun>,
}

/// Whether the host still keeps a place for an ended step of `run`.
fn holds_places(run: &ValidationRun, client: Option<&EngineClient>) -> bool {
    let Some(client) = client else {
        return false;
    };
    run.states().iter().any(|state| match state {
        StepState::Ended(result) => result
            .request
            .is_some_and(|request| client.audit(request).is_ok()),
        _ => false,
    })
}

impl Worker {
    /// Drop the run, which has no running step, and its question. What the
    /// host can give back now is given back; the rest is kept for later.
    fn set_aside(&mut self, client: Option<&EngineClient>) {
        if let Some(old) = self.run.take() {
            old.release_saved();
            if holds_places(&old, client) {
                self.kept.push(old);
            }
        }
        self.prompt = None;
    }
}

enum Job {
    List,
    Plan(ValidationTarget),
    Review,
    Trust,
    Distrust,
    Start,
    /// The running step's answer, or `None` when its ticket ended without one.
    Finish(Option<Arc<ReportOutcome>>),
    /// Ask how far the records of ended steps got.
    Settle,
    /// The checkout changed: the run and its question are for another one.
    Forget,
}

struct RunView {
    target: ValidationTarget,
    steps: Vec<(String, StepText, Option<RequestId>)>,
    state: RunState,
    next: Option<String>,
}

/// What one background job found, applied on the foreground.
#[derive(Default)]
struct Report {
    listing: Option<Result<Vec<GateChoice>, String>>,
    /// `Some(None)`: there is no run now.
    run: Option<Option<RunView>>,
    phase: Option<Phase>,
    started: Option<StartedStep>,
    records: Vec<(RequestId, Record)>,
    again: Option<ReportTicket>,
    /// This is the answer to a Run, whatever came of it.
    start: bool,
    /// The run was dropped with its checkout.
    forgotten: bool,
    /// Why the running step's answer could not be taken up.
    stuck: Option<String>,
    /// How many replaced runs still wait for their records to be saved.
    /// `None` when the job could not look: what was known stands.
    kept: Option<usize>,
    /// How many gates the checkout defines beyond the listed ones.
    unlisted: usize,
}

pub struct Jobs {
    engine: SharedEngine,
    /// True while a background job may hold the source session. The shell
    /// reads it before it would take the session on the UI thread.
    held: Arc<AtomicBool>,
    client: Option<EngineClient>,
    unrecorded: Option<String>,
    worker: Arc<Mutex<Worker>>,
    /// The shell's scrolling area, which shows this surface.
    in_view: InView,
    context: Option<ContextTag>,
    visible: bool,
    listing: Listing,
    target: Option<ValidationTarget>,
    steps: Vec<StepLine>,
    run_state: Option<RunState>,
    next_gate: Option<String>,
    phase: Phase,
    tail: Tail,
    /// The gate whose output the tail holds.
    tail_gate: Option<String>,
    /// Counts started steps, so a late line of an earlier step is not shown.
    step_serial: u64,
    evidence: Option<EvidenceState>,
    /// How often the engine was asked to save its records again.
    #[cfg(test)]
    pub(crate) retries: usize,
    queue: VecDeque<Job>,
    working: bool,
    /// A Run was asked for and its answer has not been applied. Until then
    /// nobody knows whether a step runs.
    starting: bool,
    /// Cancellation was asked for while the Run's answer was still out.
    cancel_wanted: bool,
    /// The host's record state changed while a job ran, so what that job
    /// read about the records may already be old.
    evidence_moved: bool,
    /// The source changed while the gate definitions were being read.
    relist: bool,
    list_if_needed_later: bool,
    /// The list that is drawn may be older than the source. It stays drawn
    /// while it is read again, so its buttons and their focus stay (R13.1).
    stale: bool,
    rereading: bool,
    /// The focus of "Full validation" and of each gate's button, in order,
    /// and which of them had it in the last frame.
    target_focus: Vec<FocusHandle>,
    target_seen: Option<usize>,
    /// How many of those buttons the frame being built draws.
    targets_drawn: Cell<usize>,
    targets_scroll: ScrollHandle,
    /// The output stays at its newest line until the operator scrolls away.
    output_follows: bool,
    /// Lines came since the last frame, so the next one goes to the end, if
    /// the output still follows then: a scroll in between wins.
    output_to_end: bool,
    kept: usize,
    unlisted: usize,
    /// The scroll positions of the two regions that scroll by keyboard.
    question_scroll: ScrollHandle,
    /// Which part of the trust question is shown.
    question_part: usize,
    output_scroll: ScrollHandle,
    /// Where the regions were before the wheel event that is being handled.
    before_wheel: Rc<Cell<[Pixels; 3]>>,
    /// The focus of every control of this surface that comes and goes, by
    /// the indexes above, and which of them the frame being built draws.
    controls: [FocusHandle; CONTROLS],
    drawn: Cell<u16>,
    /// The run pane's own focus, and whether the next frame must look for a
    /// focus that a vanished control left behind (R13.1).
    pane_focus: FocusHandle,
    refocus: bool,
    _work: Option<Task<()>>,
    _wait: Option<Task<()>>,
    _output: Option<Task<()>>,
    _evidence: Option<Task<()>>,
}

impl EventEmitter<JobsEvent> for Jobs {}

// The controls that come and go with the state, as indexes of their focus.
const TRUST: usize = 0;
const DISTRUST: usize = 1;
const REVIEW: usize = 2;
const RUN: usize = 3;
const CANCEL: usize = 4;
const CHECK: usize = 5;
const RETRY: usize = 6;
const QUESTION: usize = 7;
const OUTPUT: usize = 8;
const MORE: usize = 9;
const CONTROLS: usize = 10;

// The regions that scroll, as indexes of `Jobs::regions`.
const TARGETS: usize = 0;
const FACTS: usize = 1;
const LINES: usize = 2;

/// The least time between two batches of one stream: about a frame.
const BATCH_PAUSE: Duration = Duration::from_millis(16);

fn tools() -> (HelperSearch, HelperSettings) {
    (HelperSearch::from_process_path(), HelperSettings::default())
}

fn sentence(error: impl std::fmt::Display) -> String {
    // An error can quote what the checkout wrote, at any length.
    let text = text::at_most(&error.to_string(), text::LONG);
    let mut text = text.trim_end_matches('.').to_string();
    if let Some(first) = text.chars().next() {
        let upper: String = first.to_uppercase().collect();
        text.replace_range(..first.len_utf8(), &upper);
    }
    format!("{text}.")
}

fn view_of(run: &ValidationRun) -> RunView {
    let steps = run
        .plan()
        .steps()
        .iter()
        .zip(run.states())
        .map(|(step, state)| {
            let request = match state {
                StepState::Running { request, .. } => Some(*request),
                StepState::Ended(result) => result.request,
                StepState::Waiting | StepState::NotStarted { .. } => None,
            };
            // The checkout wrote the name and may be quoted in a detail.
            let mut text = step_text(state);
            for detail in &mut text.details {
                *detail = text::at_most(detail, text::LONG);
            }
            (text::brief(&step.gate), text, request)
        })
        .collect();
    RunView {
        target: run.plan().target().clone(),
        steps,
        state: run.state(),
        next: run.next_step().map(|step| text::brief(&step.gate)),
    }
}

/// Whether a region scrolled to `offset` (zero at the top, negative below)
/// of at most `max` shows its last line. A scroll event can leave the offset
/// past either end until the next layout brings it back: that counts as the
/// end it is past.
fn at_end(offset: Pixels, max: Pixels) -> bool {
    offset.clamp(-max, px(0.)) <= -max + px(1.)
}

/// The step that runs, if one does.
fn running_of(run: &ValidationRun) -> Option<(OperationId, RequestId)> {
    run.states().iter().find_map(|state| match state {
        StepState::Running { operation, request } => Some((*operation, *request)),
        _ => None,
    })
}

/// Ask the engine whether the next step could start, and keep its question.
fn reviewed(worker: &mut Worker, session: &SourceSession) -> Phase {
    let Worker {
        ledger,
        run,
        prompt,
        ..
    } = worker;
    *prompt = None;
    let Some(run) = run else {
        return Phase::Idle;
    };
    if let Some((operation, request)) = running_of(run) {
        return Phase::Running {
            operation,
            request,
            cancel: None,
            unanswered: false,
        };
    }
    let (search, settings) = tools();
    match run.review(session, ledger, &search, &settings) {
        Ok(()) => Phase::Trusted,
        Err(StartRefusal::Trust(TrustRefusal::TrustRequired(asked))) => {
            let question = Box::new(Question::of(&asked));
            *prompt = Some(*asked);
            Phase::Question(question)
        }
        Err(StartRefusal::Finished) => Phase::Done,
        Err(refusal) => Phase::Refused(sentence(refusal)),
    }
}

/// How far the records of the run's ended steps got, as the host says now.
fn records_of(run: &ValidationRun, client: Option<&EngineClient>) -> Vec<(RequestId, Record)> {
    let Some(client) = client else {
        return Vec::new();
    };
    run.states()
        .iter()
        .filter_map(|state| match state {
            StepState::Ended(result) => result.request,
            _ => None,
        })
        .map(|request| {
            let record = match client.audit(request) {
                Ok(status) => Record::Status(status),
                Err(error) => Record::Unanswered(error.to_string()),
            };
            (request, record)
        })
        .collect()
}

/// One job, on a background worker. Takes the session, then the run.
fn perform(
    job: Job,
    engine: &Mutex<search::Engine>,
    worker: &Mutex<Worker>,
    client: Option<&EngineClient>,
) -> Report {
    // A refusal still answers the job: the Run is over, the list has failed.
    // Only a job the operator asked for may change the next action; the
    // jobs that follow a running step leave it running and say why (D-7).
    let (start, list) = (matches!(job, Job::Start), matches!(job, Job::List));
    let asked = matches!(
        job,
        Job::Plan(_) | Job::Review | Job::Trust | Job::Distrust | Job::Start
    );
    let finish = matches!(job, Job::Finish(_));
    let refused = |reason: String| Report {
        listing: list.then(|| Err(reason.clone())),
        phase: asked.then(|| Phase::Refused(reason.clone())),
        stuck: finish.then_some(reason),
        start,
        ..Report::default()
    };
    let mut engine = match search::lock(engine) {
        Ok(engine) => engine,
        Err(reason) => return refused(reason),
    };
    let Ok(mut worker) = worker.lock() else {
        return refused(search::POISONED.into());
    };
    let session = &mut engine.session;
    let mut report = Report::default();
    match job {
        Job::List => {
            report.listing = Some(
                gate_definitions(session)
                    .map(|gates| {
                        // A checkout can define any number of gates: the
                        // list shows the first of them and counts the rest.
                        report.unlisted = gates.len().saturating_sub(GATES_LISTED);
                        gates
                            .into_iter()
                            .take(GATES_LISTED)
                            .map(|gate| GateChoice {
                                name: gate.name,
                                description: gate.description,
                                dependencies: gate.dependencies,
                            })
                            .collect()
                    })
                    .map_err(sentence),
            );
            report.kept = Some(worker.kept.len());
            return report;
        }
        Job::Plan(target) => {
            // A running step keeps its run: nothing replaces it (D-7).
            if worker.run.as_ref().and_then(running_of).is_none() {
                worker.set_aside(client);
                match ValidationPlan::observe(session, target) {
                    Ok(plan) => {
                        worker.run = Some(ValidationRun::new(plan));
                        report.phase = Some(reviewed(&mut worker, session));
                    }
                    Err(error) => report.phase = Some(Phase::Refused(sentence(error))),
                }
            }
        }
        Job::Review => report.phase = Some(reviewed(&mut worker, session)),
        Job::Trust => {
            if let Some(prompt) = worker.prompt.take()
                && let Err(refusal) = worker.ledger.approve(session, prompt)
            {
                report.phase = Some(Phase::Refused(sentence(refusal)));
            } else {
                // The engine's own word that the step is trusted now.
                report.phase = Some(reviewed(&mut worker, session));
            }
        }
        Job::Distrust => {
            worker.prompt = None;
            report.phase = Some(match worker.run {
                Some(_) => Phase::Refused(NOT_TRUSTED.into()),
                None => Phase::Idle,
            });
        }
        Job::Start => {
            report.start = true;
            let Worker {
                ledger,
                run,
                prompt,
                ..
            } = &mut *worker;
            *prompt = None;
            report.phase = Some(match (run, client) {
                (None, _) => Phase::Idle,
                (Some(_), None) => Phase::Refused(NO_ENGINE.into()),
                (Some(run), Some(client)) => {
                    // A start releases the saved steps of this run: read how
                    // far their records got first.
                    report.records = records_of(run, Some(client));
                    let (search, settings) = tools();
                    let environment = std::env::vars_os();
                    let started =
                        run.start(session, ledger, client, &search, &settings, environment);
                    // What the start released, with the audit the engine read
                    // for it then: later than the read above, and the last.
                    report.records.extend(
                        run.take_released()
                            .into_iter()
                            .map(|(request, audit)| (request, Record::Status(audit))),
                    );
                    match started {
                        Ok(started) => {
                            let phase = Phase::Running {
                                operation: started.operation,
                                request: started.ticket.id(),
                                cancel: None,
                                unanswered: false,
                            };
                            report.started = Some(started);
                            phase
                        }
                        Err(StartRefusal::Trust(TrustRefusal::TrustRequired(asked))) => {
                            let question = Box::new(Question::of(&asked));
                            *prompt = Some(*asked);
                            Phase::Question(question)
                        }
                        Err(StartRefusal::Finished) => Phase::Done,
                        Err(refusal) => Phase::Refused(sentence(refusal)),
                    }
                }
            });
        }
        Job::Finish(outcome) => {
            if let Some(run) = worker.run.as_mut() {
                let taken = outcome.is_some_and(|outcome| run.finish(session, &outcome).is_ok());
                let still = !taken && matches!(run.lost(session), Err(NotLost::StillRunning));
                if still && let Some((operation, request)) = running_of(run) {
                    // The host still holds the step: wait for it again, and
                    // say so when even that is refused.
                    report.again = client.and_then(|client| client.observe(request).ok());
                    report.phase = Some(Phase::Running {
                        operation,
                        request,
                        cancel: None,
                        unanswered: report.again.is_none(),
                    });
                } else {
                    report.records = records_of(run, client);
                    report.phase = Some(reviewed(&mut worker, session));
                }
            }
        }
        Job::Settle => {
            if let Some(run) = worker.run.as_ref() {
                report.records = records_of(run, client);
                if run.state() != RunState::Unfinished {
                    // The release's own read is the last word on a record.
                    report.records.extend(
                        run.release_saved()
                            .into_iter()
                            .map(|(request, audit)| (request, Record::Status(audit))),
                    );
                }
            }
            // Runs that were replaced before their records were saved.
            worker.kept.retain(|old| {
                old.release_saved();
                holds_places(old, client)
            });
            report.kept = Some(worker.kept.len());
            return report;
        }
        Job::Forget => {
            if worker.run.as_ref().and_then(running_of).is_none() {
                worker.set_aside(client);
                report.phase = Some(Phase::Idle);
                report.forgotten = true;
            }
        }
    }
    report.run = Some(worker.run.as_ref().map(view_of));
    report.kept = Some(worker.kept.len());
    report
}

impl Jobs {
    /// `unrecorded` is why the engine host has no journal, when it has none.
    pub fn new(
        engine: SharedEngine,
        held: Arc<AtomicBool>,
        client: Option<EngineClient>,
        unrecorded: Option<String>,
        in_view: InView,
        cx: &mut Context<Self>,
    ) -> Self {
        let feed = client.as_ref().map(EngineClient::evidence_changes);
        let evidence = feed.map(|mut feed| {
            cx.spawn(async move |this, cx| {
                loop {
                    let state = feed.next().await;
                    let ended = state.is_none();
                    let delivered = this.update(cx, |jobs, cx| jobs.evidence_changed(state, cx));
                    if ended || delivered.is_err() {
                        return;
                    }
                }
            })
        });
        Self {
            engine,
            held,
            client,
            unrecorded,
            in_view,
            worker: Arc::default(),
            context: None,
            visible: false,
            listing: Listing::NotLoaded,
            target: None,
            steps: Vec::new(),
            run_state: None,
            next_gate: None,
            phase: Phase::Idle,
            tail: Tail::default(),
            tail_gate: None,
            step_serial: 0,
            evidence: None,
            queue: VecDeque::new(),
            working: false,
            starting: false,
            cancel_wanted: false,
            evidence_moved: false,
            relist: false,
            list_if_needed_later: false,
            kept: 0,
            unlisted: 0,
            stale: false,
            rereading: false,
            target_focus: vec![cx.focus_handle().tab_stop(true)],
            target_seen: None,
            targets_drawn: Cell::new(0),
            targets_scroll: ScrollHandle::new(),
            output_follows: true,
            output_to_end: false,
            question_scroll: ScrollHandle::new(),
            question_part: 0,
            output_scroll: ScrollHandle::new(),
            before_wheel: Rc::default(),
            controls: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            drawn: Cell::new(0),
            // A tracked handle carries its own tab stop.
            pane_focus: cx.focus_handle().tab_stop(true),
            refocus: false,
            _work: None,
            _wait: None,
            _output: None,
            _evidence: evidence,
            #[cfg(test)]
            retries: 0,
        }
    }

    pub fn listing(&self) -> &Listing {
        &self.listing
    }
    pub fn target(&self) -> Option<&ValidationTarget> {
        self.target.as_ref()
    }
    pub fn steps(&self) -> &[StepLine] {
        &self.steps
    }
    pub fn run_state(&self) -> Option<RunState> {
        self.run_state
    }
    pub fn phase(&self) -> &Phase {
        &self.phase
    }
    pub fn tail(&self) -> &Tail {
        &self.tail
    }
    /// How many gates the checkout defines beyond the listed ones.
    pub fn unlisted(&self) -> usize {
        self.unlisted
    }

    /// The gate the next Run would start.
    pub fn next_gate(&self) -> Option<&str> {
        self.next_gate.as_deref()
    }

    /// Whether anything can be recorded, and so started, now.
    pub fn recording(&self) -> Recording {
        recording(
            self.client.is_some(),
            self.unrecorded.as_deref(),
            self.evidence.as_ref(),
        )
    }

    /// A background job runs or waits. The operator's actions wait for it.
    pub fn is_working(&self) -> bool {
        self.working || !self.queue.is_empty()
    }

    /// The operation of the step that runs. While there is one, the checkout
    /// cannot be replaced (D-7).
    pub fn running_operation(&self) -> Option<OperationId> {
        match self.phase {
            Phase::Running { operation, .. } => Some(operation),
            _ => None,
        }
    }

    /// The focus of `control`, which the frame being built draws.
    fn held(&self, control: usize) -> &FocusHandle {
        self.drawn.set(self.drawn.get() | 1 << control);
        &self.controls[control]
    }

    /// `element`, which has the focus of `control`: it comes into view when the
    /// keyboard moves there.
    fn seen(&self, control: usize, element: impl IntoElement) -> Div {
        self.in_view.around(&self.controls[control], element)
    }

    /// A Run was asked for and it is not known yet whether a step started.
    pub fn is_starting(&self) -> bool {
        self.starting
    }

    /// A step runs, or a Run may still start one.
    pub fn is_active(&self) -> bool {
        self.starting || self.running_operation().is_some()
    }

    /// A step is shown as running and the engine gives no answer for it.
    pub fn is_unanswered(&self) -> bool {
        matches!(
            self.phase,
            Phase::Running {
                unanswered: true,
                ..
            }
        )
    }

    /// The record of an ended step is not saved and may still be. A record the
    /// host answers nothing for any more is not waited for.
    pub fn has_unsaved_records(&self) -> bool {
        self.kept > 0
            || self.steps.iter().any(|line| {
                line.request.is_some()
                    && line.text.word != "RUNNING"
                    && !line.record.is_settled()
                    && !matches!(line.record, Record::Unanswered(_))
            })
    }

    /// The journal refuses for good: another attempt would change nothing.
    pub fn cannot_save(&self) -> bool {
        matches!(
            self.evidence,
            Some(
                EvidenceState::Blocked { .. }
                    | EvidenceState::Unsaved {
                        retry: RetryClass::Permanent,
                        ..
                    }
            )
        )
    }

    /// As if a step printed `count` lines.
    #[cfg(test)]
    pub(crate) fn print(&mut self, count: usize, cx: &mut Context<Self>) {
        self.tail_gate = Some("gate".into());
        let mut newest = Newest::default();
        for index in 0..count {
            newest.push(tail::Line::new(
                tail::Stream::Out,
                &format!("line {index}"),
                false,
            ));
        }
        self.arrived(newest, cx);
    }

    /// As if `kept` replaced runs still waited for their records.
    #[cfg(test)]
    pub(crate) fn set_kept(&mut self, kept: usize, cx: &mut Context<Self>) {
        self.kept = kept;
        cx.emit(JobsEvent::Changed);
    }

    /// A record of an ended step, shown or of a replaced run, may change.
    fn unsettled(&self) -> bool {
        self.kept > 0
            || self.steps.iter().any(|line| {
                line.request.is_some() && line.text.word != "RUNNING" && !line.record.is_settled()
            })
    }

    fn enqueue(&mut self, job: Job, cx: &mut Context<Self>) {
        self.queue.push_back(job);
        self.pump(cx);
    }

    fn pump(&mut self, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        let Some(job) = self.queue.pop_front() else {
            self.held.store(false, Ordering::Release);
            cx.emit(JobsEvent::Changed);
            cx.notify();
            return;
        };
        self.working = true;
        self.held.store(true, Ordering::Release);
        let (engine, worker) = (Arc::clone(&self.engine), Arc::clone(&self.worker));
        let client = self.client.clone();
        let work = cx
            .background_executor()
            .spawn(async move { perform(job, &engine, &worker, client.as_ref()) });
        self._work = Some(cx.spawn(async move |this, cx| {
            let report = work.await;
            let _ = this.update(cx, |jobs, cx| jobs.apply(report, cx));
        }));
        cx.emit(JobsEvent::Changed);
        cx.notify();
    }

    fn apply(&mut self, report: Report, cx: &mut Context<Self>) {
        self.working = false;
        if let Some(listing) = report.listing {
            self.listing = match listing {
                Ok(gates) => {
                    self.keep_target_focus(&gates, cx);
                    Listing::Loaded(gates)
                }
                Err(reason) => Listing::Failed(reason),
            };
            self.unlisted = report.unlisted;
            self.rereading = false;
            // The source changed while this was read: read it again.
            if std::mem::take(&mut self.relist) {
                self.stale = true;
                self.list_if_needed_later = true;
            }
        }
        self.kept = report.kept.unwrap_or(self.kept);
        if let Some(reason) = report.stuck
            && let Phase::Running {
                cancel, unanswered, ..
            } = &mut self.phase
        {
            // The step is not given up: it stays running, unanswered.
            *unanswered = true;
            *cancel = Some(reason);
        }
        if report.forgotten {
            // The output belonged to the run, and no late line joins it.
            self.tail.clear();
            self.tail_gate = None;
            self.step_serial += 1;
        }
        if let Some(run) = report.run {
            let mut known = std::mem::take(&mut self.steps);
            match run {
                Some(run) => {
                    self.steps = run
                        .steps
                        .into_iter()
                        .map(|(gate, text, request)| {
                            // A record belongs to its request, not to its row.
                            let record = known
                                .iter_mut()
                                .find(|line| line.request.is_some() && line.request == request)
                                .map_or(Record::Unknown, |line| {
                                    std::mem::replace(&mut line.record, Record::Unknown)
                                });
                            StepLine {
                                gate,
                                text,
                                record,
                                request,
                            }
                        })
                        .collect();
                    self.run_state = Some(run.state);
                    self.next_gate = run.next;
                    self.target = Some(run.target);
                }
                None => {
                    self.run_state = None;
                    self.next_gate = None;
                    self.target = None;
                }
            }
        }
        for (request, record) in report.records {
            if let Some(line) = self
                .steps
                .iter_mut()
                .find(|line| line.request == Some(request))
                // The host forgets a saved step once it is released: what was
                // read before that stands.
                && !line.record.is_settled()
            {
                line.record = record;
            }
        }
        if let Some(phase) = report.phase {
            // The control that was used may be gone with the old phase.
            self.refocus |= phase != self.phase;
            if matches!(phase, Phase::Question(_)) {
                // A question is read from its first line, wherever the last
                // one was left.
                self.question_scroll.set_offset(point(px(0.), px(0.)));
                self.question_part = 0;
            }
            self.phase = phase;
        }
        if let Some(started) = report.started {
            self.follow(started, cx);
        }
        if let Some(ticket) = report.again {
            self.wait_for(ticket, cx);
        }
        if report.start {
            self.starting = false;
            // Asked for while the answer was out: ask the engine now that
            // there is a step to name. Nothing started: nothing to cancel.
            if std::mem::take(&mut self.cancel_wanted) {
                self.cancel(cx);
            }
        }
        // The host's records moved while this job ran: what it read about
        // them may be old, and no further change need follow.
        if std::mem::take(&mut self.evidence_moved) && self.unsettled() {
            self.queue.push_back(Job::Settle);
        }
        if std::mem::take(&mut self.list_if_needed_later) && self.wants_listing() {
            self.queue.push_back(Job::List);
        }
        self.pump(cx);
        cx.emit(JobsEvent::Changed);
        cx.notify();
    }

    /// One handle for each button, by the gate's name: a list that is read
    /// again can have other gates in front of the focused one. The handles of
    /// gates that are gone come last, so the next frame can see that one had
    /// the focus and pass it on; that frame drops them.
    fn keep_target_focus(&mut self, gates: &[GateChoice], cx: &mut Context<Self>) {
        let mut names: Vec<Option<String>> = match &self.listing {
            Listing::Loaded(known) => known.iter().map(|gate| Some(gate.name.clone())).collect(),
            _ => Vec::new(),
        };
        // The first is the full validation's.
        let mut known = self.target_focus.split_off(1);
        names.resize(known.len(), None);
        for gate in gates {
            let place = names
                .iter()
                .position(|name| name.as_ref() == Some(&gate.name));
            self.target_focus.push(match place {
                Some(place) => {
                    names.remove(place);
                    known.remove(place)
                }
                None => cx.focus_handle().tab_stop(true),
            });
        }
        self.target_focus.append(&mut known);
    }

    /// Follow a started step: its output, then its answer.
    fn follow(&mut self, started: StartedStep, cx: &mut Context<Self>) {
        let StartedStep { ticket, output, .. } = started;
        self.step_serial += 1;
        let serial = self.step_serial;
        self.tail.clear();
        self.output_follows = true;
        self.tail_gate = self
            .steps
            .iter()
            .find(|line| line.request == Some(ticket.id()))
            .map(|line| line.gate.clone());
        self._output = Some(cx.spawn(async move |this, cx| {
            // `None`: nothing was launched, so there is no output to show.
            let Some(streams) = output.streams().await else {
                return;
            };
            let mut drain = Drain::new(streams);
            while let Some(newest) = drain.next().await {
                let shown = this.update(cx, |jobs, cx| {
                    if jobs.step_serial == serial {
                        jobs.arrived(newest, cx);
                    }
                });
                if shown.is_err() {
                    return;
                }
                // A step that prints without a pause leaves the UI thread
                // free for input and frames between two batches (R14.5).
                cx.background_executor().timer(BATCH_PAUSE).await;
            }
        }));
        self.wait_for(ticket, cx);
    }

    /// The newest lines of the running step, as the engine delivered them.
    fn arrived(&mut self, newest: Newest, cx: &mut Context<Self>) {
        self.tail.take_over(newest);
        self.output_to_end = true;
        cx.notify();
    }

    fn wait_for(&mut self, ticket: ReportTicket, cx: &mut Context<Self>) {
        self._wait = Some(cx.spawn(async move |this, cx| {
            let outcome = ticket.wait().await.ok();
            let _ = this.update(cx, |jobs, cx| jobs.enqueue(Job::Finish(outcome), cx));
        }));
    }

    fn evidence_changed(&mut self, state: Option<EvidenceState>, cx: &mut Context<Self>) {
        self.evidence = state;
        if self.is_working() {
            // The rows are as the last job left them: decide when it is done.
            self.evidence_moved = true;
        } else if self.unsettled() {
            self.enqueue(Job::Settle, cx);
        }
        cx.notify();
    }

    /// Arrow, page, Home and End keys scroll a focused region (R13.1).
    /// Returns whether the region is at its end afterwards, or `None` for a
    /// key that scrolls nothing.
    fn scroll_key(handle: &ScrollHandle, key: &str, cx: &mut Context<Self>) -> Option<bool> {
        let offset = handle.offset();
        let max = handle.max_offset().y;
        let page = (handle.bounds().size.height - px(24.)).max(px(24.));
        let y = match key {
            "down" => offset.y - px(24.),
            "up" => offset.y + px(24.),
            "pagedown" => offset.y - page,
            "pageup" => offset.y + page,
            "home" => px(0.),
            "end" => -max,
            _ => return None,
        };
        let y = y.clamp(-max, px(0.));
        handle.set_offset(point(offset.x, y));
        cx.stop_propagation();
        cx.notify();
        Some(at_end(y, max))
    }

    /// A key in the output: it follows its newest line only while at its end.
    fn output_key(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(at_end) = Self::scroll_key(&self.output_scroll.clone(), key, cx) {
            self.set_follows(at_end, cx);
        }
    }

    /// The regions of this surface that scroll, in the order of their constants.
    fn regions(&self) -> [&ScrollHandle; 3] {
        [
            &self.targets_scroll,
            &self.question_scroll,
            &self.output_scroll,
        ]
    }

    /// The pointer scrolled over `region`, which has moved already, maybe past
    /// an end. While it had room to move the event is its own; at an end the
    /// surface around it scrolls on. Without this both would move at once.
    /// Returns whether it moved up.
    fn wheel(&self, region: usize, cx: &mut App) -> bool {
        let handle = self.regions()[region];
        let offset = handle.offset();
        let y = offset.y.clamp(-handle.max_offset().y, px(0.));
        handle.set_offset(point(offset.x, y));
        // However little it is: a trackpad sends steps of less than a pixel.
        let moved = y - self.before_wheel.get()[region];
        if moved.abs() > px(0.01) {
            cx.stop_propagation();
        }
        moved > px(0.01)
    }

    /// Notes where the regions are before a wheel moves one of them. What an
    /// event adds depends on the line height inside the region, so it is not
    /// worked out from the event afterwards.
    fn wheel_watch(&self) -> impl IntoElement {
        let regions = self.regions().map(Clone::clone);
        let before = Rc::clone(&self.before_wheel);
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
                    if phase == DispatchPhase::Capture {
                        before.set([0, 1, 2].map(|region| regions[region].offset().y));
                    }
                });
            },
        )
        .absolute()
    }

    /// The pointer scrolled over the output: it follows its newest line while
    /// it is at its end, which output that fits always is. Any step up leaves
    /// the end, or the next lines would undo slow ones one by one.
    fn output_wheel(&mut self, cx: &mut Context<Self>) {
        let up = self.wheel(LINES, cx);
        let region = &self.output_scroll;
        let at_end = at_end(region.offset().y, region.max_offset().y);
        self.set_follows(at_end && !up, cx);
    }

    /// While the output does not follow, its lines stay as they are, so what
    /// the operator reads does not move; the newer ones join at the end.
    fn set_follows(&mut self, follows: bool, cx: &mut Context<Self>) {
        self.output_follows = follows;
        self.output_to_end |= self.tail.hold(!follows);
        cx.notify();
    }

    /// How far the trust question and the output are scrolled, downwards.
    pub fn scrolled(&self) -> (f32, f32) {
        let down = |handle: &ScrollHandle| f32::from(-handle.offset().y);
        (down(&self.question_scroll), down(&self.output_scroll))
    }

    /// The shell shows or hides this surface. Each time it is shown it reads
    /// the gate definitions again: the engine's watch does not cover
    /// `gates.toml`, so an edit there brings no refresh by itself.
    pub fn set_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        if visible && !self.visible {
            self.outdated();
        }
        self.visible = visible;
        self.list_if_needed(cx);
    }

    /// The gate definitions may have changed since they were read.
    fn outdated(&mut self) {
        if self.listing == Listing::Loading || self.rereading {
            // The read in flight may have seen them before they changed.
            self.relist = true;
        } else {
            self.stale = true;
        }
    }

    /// Whether the gate definitions must be read now, noted as being read.
    /// A list that is drawn stays drawn until the new one replaces it.
    fn wants_listing(&mut self) -> bool {
        if !self.visible || self.context.is_none() || self.rereading {
            return false;
        }
        match self.listing {
            Listing::Loading => false,
            Listing::NotLoaded => {
                self.listing = Listing::Loading;
                self.stale = false;
                true
            }
            Listing::Loaded(_) | Listing::Failed(_) => {
                self.rereading = std::mem::take(&mut self.stale);
                self.rereading
            }
        }
    }

    fn list_if_needed(&mut self, cx: &mut Context<Self>) {
        if self.wants_listing() {
            self.enqueue(Job::List, cx);
        }
    }

    /// The shell published a snapshot of `context`, or has none. A run and a
    /// question belong to one checkout; the gate definitions are read again
    /// after every change.
    pub fn source_observed(&mut self, context: Option<&ContextTag>, cx: &mut Context<Self>) {
        if self.context.as_ref() != context {
            self.context = context.cloned();
            self.enqueue(Job::Forget, cx);
            // Another checkout's gates are not offered for this one.
            if self.listing != Listing::Loading {
                self.listing = Listing::NotLoaded;
            }
        }
        self.outdated();
        self.list_if_needed(cx);
        cx.notify();
    }

    /// The operator's actions wait for the job that runs.
    fn ready_for_action(&self) -> bool {
        !self.is_working() && self.context.is_some()
    }

    /// [`Self::choose`] for the listed gate at `index`.
    pub fn choose_listed(&mut self, index: usize, cx: &mut Context<Self>) {
        let Listing::Loaded(gates) = &self.listing else {
            return;
        };
        if let Some(gate) = gates.get(index) {
            self.choose(ValidationTarget::Gate(gate.name.clone()), cx);
        }
    }

    /// Plan a run of `target` and review its first step. Starts nothing.
    pub fn choose(&mut self, target: ValidationTarget, cx: &mut Context<Self>) {
        if self.ready_for_action() && self.running_operation().is_none() {
            self.tail.clear();
            self.tail_gate = None;
            self.enqueue(Job::Plan(target), cx);
        }
    }

    /// Ask the engine again whether the next step could start.
    pub fn review(&mut self, cx: &mut Context<Self>) {
        if self.ready_for_action() && matches!(self.phase, Phase::Refused(_) | Phase::Trusted) {
            self.enqueue(Job::Review, cx);
        }
    }

    /// The operator trusts exactly what the question showed. Starts nothing.
    pub fn trust(&mut self, cx: &mut Context<Self>) {
        if self.ready_for_action() && matches!(self.phase, Phase::Question(_)) {
            self.enqueue(Job::Trust, cx);
        }
    }

    /// Show the next part of the question, after the last one the first.
    pub fn next_part(&mut self, cx: &mut Context<Self>) {
        if let Phase::Question(question) = &self.phase {
            self.question_part = (self.question_part + 1) % question.parts();
            self.question_scroll.set_offset(point(px(0.), px(0.)));
            cx.notify();
        }
    }

    pub fn distrust(&mut self, cx: &mut Context<Self>) {
        if self.ready_for_action() && matches!(self.phase, Phase::Question(_)) {
            self.enqueue(Job::Distrust, cx);
        }
    }

    /// The explicit Run (R7.6): start the trusted next step.
    pub fn run(&mut self, cx: &mut Context<Self>) {
        if self.ready_for_action() && self.phase == Phase::Trusted && self.recording().ready {
            self.starting = true;
            self.cancel_wanted = false;
            self.enqueue(Job::Start, cx);
        }
    }

    /// Ask the engine to cancel the running step. Its end is the engine's.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        let Phase::Running {
            request, cancel, ..
        } = &mut self.phase
        else {
            // No step to name yet: remembered for the Run's answer.
            self.cancel_wanted = self.starting;
            return;
        };
        let asked = match self.client.as_ref().map(|client| client.cancel(*request)) {
            Some(Ok(Cancellation::PreventedLaunch)) => {
                "Cancellation was asked for before the process started.".to_string()
            }
            Some(Ok(Cancellation::RequestedForStartedWork)) => {
                "Cancellation was asked for. Waiting for the process to stop.".to_string()
            }
            Some(Ok(Cancellation::AlreadyTerminal)) => {
                "The step had already ended when cancellation was asked for.".to_string()
            }
            Some(Err(error)) => format!("Cancellation could not be asked for: {}", sentence(error)),
            None => NO_ENGINE.to_string(),
        };
        *cancel = Some(asked);
        cx.notify();
    }

    /// The engine stopped answering for the running step: ask once more.
    pub fn check(&mut self, cx: &mut Context<Self>) {
        if !self.is_working() && self.is_unanswered() {
            self.enqueue(Job::Finish(None), cx);
        }
    }

    /// Ask the engine for another attempt to save or check its records.
    pub fn retry_records(&mut self, cx: &mut Context<Self>) {
        #[cfg(test)]
        {
            self.retries += 1;
        }
        if let Some(client) = &self.client {
            client.retry_evidence();
        }
        cx.notify();
    }

    /// What to say while the engine gives no answer for the running step.
    pub fn unanswered_text() -> &'static str {
        NO_ANSWER
    }

    fn gate_label(name: &str) -> String {
        format!("Gate {}", text::brief(name))
    }

    /// The label of the target, as the list and the run show it.
    pub fn target_name(target: &ValidationTarget) -> String {
        match target {
            ValidationTarget::Full => format!("Full validation (npm run {FULL_VALIDATION})"),
            ValidationTarget::Gate(name) => Self::gate_label(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_that_fits_or_is_at_its_end_follows_the_newest_line() {
        assert!(at_end(px(0.), px(0.)), "it fits: nothing can be scrolled");
        assert!(at_end(px(-400.), px(400.)));
        assert!(!at_end(px(-300.), px(400.)), "scrolled away");
        assert!(!at_end(px(0.), px(400.)));
        // Past an end, before the next layout brings the offset back.
        assert!(at_end(px(50.), px(0.)), "up, over output that fits");
        assert!(at_end(px(-450.), px(400.)));
        assert!(!at_end(px(50.), px(400.)), "past the top of long output");
    }
}
