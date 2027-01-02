//! Trusted runs of the checkout's own validation (design D5, task 5.4).
//!
//! Nothing here judges a catalog. A [`ValidationPlan`] names the package
//! scripts that the existing gate definitions call, and a [`ValidationRun`]
//! takes them one at a time through the trust check ([`TrustLedger`]) and a
//! recorded launch ([`EngineClient::start_authorized`]). The full run is the
//! one script `validate`, as `npm run validate` runs it: its pipeline is npm's
//! and is never rebuilt here.
//!
//! The order per step is fixed: [`ValidationRun::review`] returns the trust
//! question, the caller records the user's answer with
//! [`TrustLedger::approve`], [`ValidationRun::start`] starts the step, and
//! [`ValidationRun::finish`] or [`ValidationRun::lost`] takes its end. A run
//! has succeeded only when every step did.
//!
//! Keep a run until its running step has ended: the step holds an operation in
//! the session, and only `finish` or `lost` gives it back. The host keeps the
//! request of an ended step until [`ValidationRun::release_saved`] releases it.
//! A run remembers the host that took its last start and ends the step there.

use std::ffi::OsString;
use std::time::Duration;

use super::contracts::{
    AuditPersistenceStatus, EngineError, ReportCompletion, ReportOutcome, RequestId, StartRecord,
};
use super::evidence::{ActionEnd, EvidenceState};
use super::execution_manifest::HelperOperation;
use super::helper_runtime::{validate_script_name, HelperSearch, HelperSettings};
use super::operations::{ProcessFacts, ProcessOutput, ProcessTerminal};
use super::runtime::{EngineClient, ReportTicket};
use super::session::{ContextTag, OperationId, SessionError, SourceSession};
use super::trust::{TrustLedger, TrustRefusal};
use crate::error::TuiError;
use crate::gates::dag::{build_dag, observe_gates};
use crate::models::gate::GateDefinition;
use crate::persistence::operations::OperationStatus;
use crate::security::sanitize::sanitize_line;
use crate::subprocess::bounded::OutputProtocol;

/// The package script that is the repository's full validation.
pub const FULL_VALIDATION: &str = "validate";

/// The time limit of the full run. A gate has the one of its definition.
pub const FULL_VALIDATION_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// What to validate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationTarget {
    /// `npm run validate`, as one launch.
    Full,
    /// One gate by its name, after the gates it depends on.
    Gate(String),
}

/// Why no plan could be made. Nothing was asked or started.
#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("select a checkout first")]
    NoSource,
    #[error("the gate definitions cannot be used: {}", sanitize_line(.0))]
    Definitions(String),
    #[error("there is no gate named {}", sanitize_line(.0))]
    UnknownGate(String),
    #[error(
        "the gate {} runs `{}`, and only `npm run <script>` can be run from here",
        sanitize_line(gate),
        sanitize_line(command)
    )]
    Unsupported { gate: String, command: String },
    #[error(
        "the gate {} runs the package script {}, which package.json does not have",
        sanitize_line(gate),
        sanitize_line(script)
    )]
    NoScript { gate: String, script: String },
}

/// One launch of a run: a gate, and the package script that is it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationStep {
    /// The gate's name, or [`FULL_VALIDATION`] for the full run.
    pub gate: String,
    pub operation: HelperOperation,
    pub timeout: Duration,
    /// The gates of this plan that must have succeeded first.
    pub dependencies: Vec<String>,
}

/// The steps of one target in one selected checkout, in the order they run.
#[derive(Debug, Clone)]
pub struct ValidationPlan {
    context: ContextTag,
    target: ValidationTarget,
    steps: Vec<ValidationStep>,
}

/// The gate definitions of the selected checkout: `gates.toml`, or else the
/// `validate:*` scripts of its `package.json`. Reads those two files and
/// starts nothing.
pub fn gate_definitions(session: &SourceSession) -> Result<Vec<GateDefinition>, ValidationError> {
    let snapshot = session.snapshot().ok_or(ValidationError::NoSource)?;
    let root = snapshot.context().source().root();
    let observed = observe_gates(Some(&root.join("gates.toml")), root);
    let unusable = |error: TuiError| ValidationError::Definitions(error.to_string());
    // An unreadable package.json is not a checkout without gates.
    if let Some(error) = observed.inference_error {
        return Err(unusable(error));
    }
    observed.definitions.map_err(unusable)
}

impl ValidationPlan {
    /// Plan `target` for the checkout that `session` has selected.
    pub fn observe(
        session: &SourceSession,
        target: ValidationTarget,
    ) -> Result<Self, ValidationError> {
        let snapshot = session.snapshot().ok_or(ValidationError::NoSource)?;
        let steps = match &target {
            ValidationTarget::Full => vec![ValidationStep {
                gate: FULL_VALIDATION.into(),
                operation: HelperOperation::PackageScript(FULL_VALIDATION.into()),
                timeout: FULL_VALIDATION_TIMEOUT,
                dependencies: Vec::new(),
            }],
            ValidationTarget::Gate(name) => gate_steps(gate_definitions(session)?, name)?,
        };
        // Before anything is asked or started: a later step that could never
        // run must not be found after the earlier ones ran.
        let scripts = package_scripts(snapshot.context().source().root())?;
        for step in &steps {
            let HelperOperation::PackageScript(script) = &step.operation else {
                continue;
            };
            if validate_script_name(script).is_err() || !scripts.contains(script) {
                return Err(ValidationError::NoScript {
                    gate: step.gate.clone(),
                    script: script.clone(),
                });
            }
        }
        Ok(Self {
            context: snapshot.context().clone(),
            target,
            steps,
        })
    }

    pub fn context(&self) -> &ContextTag {
        &self.context
    }
    pub fn target(&self) -> &ValidationTarget {
        &self.target
    }
    pub fn steps(&self) -> &[ValidationStep] {
        &self.steps
    }
}

/// The names of the scripts of the checkout's `package.json`.
fn package_scripts(root: &std::path::Path) -> Result<Vec<String>, ValidationError> {
    let unusable = |detail: String| ValidationError::Definitions(format!("package.json: {detail}"));
    // The bounded reader of the gate definitions: a regular file of limited size.
    let bytes = crate::catalog::loader::read_catalog_bytes(&root.join("package.json"))
        .map_err(|error| unusable(error.to_string()))?;
    let package: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|error| unusable(error.to_string()))?;
    // Only text can be run: the trust check refuses any other entry.
    let scripts = package
        .get("scripts")
        .and_then(|scripts| scripts.as_object());
    let runnable = scripts.into_iter().flatten();
    Ok(runnable
        .filter(|(_, command)| command.is_string())
        .map(|(name, _)| name.clone())
        .collect())
}

/// `name` and everything it depends on, prerequisites first, in the order of
/// the existing dependency graph.
fn gate_steps(
    definitions: Vec<GateDefinition>,
    name: &str,
) -> Result<Vec<ValidationStep>, ValidationError> {
    let dag =
        build_dag(definitions).map_err(|error| ValidationError::Definitions(error.to_string()))?;
    let definition = |gate: &str| dag.gates.iter().find(|known| known.name == gate);
    if definition(name).is_none() {
        return Err(ValidationError::UnknownGate(name.into()));
    }
    let mut needed = vec![name.to_owned()];
    let mut next = 0;
    while let Some(gate) = needed.get(next).cloned() {
        // `build_dag` refused a dependency that is not defined.
        for dependency in definition(&gate).map_or(&[][..], |known| &known.dependencies) {
            if !needed.contains(dependency) {
                needed.push(dependency.clone());
            }
        }
        next += 1;
    }
    dag.execution_order
        .iter()
        .flatten()
        .filter(|gate| needed.contains(gate))
        .filter_map(|gate| definition(gate))
        .map(|gate| {
            // The name is shown beside results: it must read as written.
            if sanitize_line(&gate.name) != gate.name {
                let detail = format!("the gate name {} cannot be shown as written", gate.name);
                return Err(ValidationError::Definitions(detail));
            }
            let script = match (gate.command.as_str(), gate.args.as_slice()) {
                ("npm", [run, script]) if run == "run" => script.clone(),
                _ => {
                    let mut command = vec![gate.command.clone()];
                    command.extend(gate.args.iter().cloned());
                    return Err(ValidationError::Unsupported {
                        gate: gate.name.clone(),
                        command: command.join(" "),
                    });
                }
            };
            Ok(ValidationStep {
                gate: gate.name.clone(),
                operation: HelperOperation::PackageScript(script),
                timeout: gate.timeout,
                dependencies: gate.dependencies.clone(),
            })
        })
        .collect()
}

/// Why a step was not started. The run is unchanged, so the same step can be
/// reviewed and started again; [`ValidationRun::abandon`] gives it up.
#[derive(Debug, thiserror::Error)]
pub enum StartRefusal {
    #[error("this run has no step left to start")]
    Finished,
    #[error("a step of this run is still running")]
    Active,
    #[error("this run was planned for a checkout that is no longer selected")]
    StaleContext,
    /// The gate definitions no longer give the steps of this run.
    #[error("the gate definitions changed after this run was planned; plan it again")]
    PlanChanged,
    #[error(transparent)]
    Definitions(#[from] ValidationError),
    /// Asked before the trust, so that a refusal does not use an approval up.
    #[error("nothing can be recorded now, so nothing is started: {0}")]
    Evidence(String),
    #[error(transparent)]
    Trust(#[from] TrustRefusal),
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error(transparent)]
    Engine(#[from] EngineError),
}

/// A step that the host admitted. Wait for `ticket` and hand its answer to
/// [`ValidationRun::finish`], or its error to [`ValidationRun::lost`].
pub struct StartedStep {
    pub operation: OperationId,
    pub ticket: ReportTicket,
    pub output: ProcessOutput,
}

/// How one step ended, as it was observed.
#[derive(Debug, Clone)]
pub struct StepResult {
    pub gate: String,
    /// The status that the journal records for the same end.
    pub status: OperationStatus,
    /// The operation in the session and in the journal. `None` when the step
    /// was given up before a start was admitted.
    pub operation: Option<OperationId>,
    /// Ask [`EngineClient::audit`] with it for how far the record got. The
    /// host keeps it until [`ValidationRun::release_saved`] or
    /// [`EngineClient::release`] releases it, and it keeps only a few.
    pub request: Option<RequestId>,
    /// The process's own facts: exit code, cleanup and output loss. `None`
    /// when no process was observed.
    pub facts: Option<ProcessFacts>,
    pub cancellation_requested: bool,
    /// Why nothing ran, or why the end is not known.
    pub reason: Option<String>,
}

/// The state of one step of a run.
#[derive(Debug, Clone)]
pub enum StepState {
    Waiting,
    Running {
        operation: OperationId,
        request: RequestId,
    },
    Ended(StepResult),
    /// Not started, because this gate did not succeed.
    NotStarted {
        waited_for: String,
    },
}

/// The run as a whole. Only `Succeeded` is a success (R7.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Unfinished,
    Succeeded,
    Failed,
}

/// The result does not belong to the step that is running.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("this result does not belong to the running step")]
pub struct NotThisStep;

/// Why a step is not given up as lost.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotLost {
    #[error("no step of this run is running")]
    NoRunningStep,
    /// The host still runs the step, or has not answered yet: wait for it.
    #[error("the engine still runs this step")]
    StillRunning,
}

/// One run of a plan. It starts one step at a time and never a step whose
/// prerequisites did not all succeed.
pub struct ValidationRun {
    plan: ValidationPlan,
    states: Vec<StepState>,
    /// The host that took the last start. A step ends where it started, so
    /// nobody can end it with the answers of another host.
    host: Option<EngineClient>,
    /// What [`Self::start`] released and the audit it read for each, until
    /// [`Self::take_released`] hands it over.
    released: Vec<(RequestId, AuditPersistenceStatus)>,
}

impl std::fmt::Debug for ValidationRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ValidationRun")
            .field("plan", &self.plan)
            .field("states", &self.states)
            .finish_non_exhaustive()
    }
}

impl ValidationRun {
    pub fn new(plan: ValidationPlan) -> Self {
        let states = plan.steps.iter().map(|_| StepState::Waiting).collect();
        Self {
            plan,
            states,
            host: None,
            released: Vec::new(),
        }
    }

    pub fn plan(&self) -> &ValidationPlan {
        &self.plan
    }

    /// One state per step of the plan, in its order.
    pub fn states(&self) -> &[StepState] {
        &self.states
    }

    pub fn state(&self) -> RunState {
        let succeeded = |state: &StepState| matches!(state, StepState::Ended(result) if result.status == OperationStatus::Succeeded);
        let open =
            |state: &StepState| matches!(state, StepState::Waiting | StepState::Running { .. });
        if self.states.iter().all(succeeded) {
            RunState::Succeeded
        } else if self.states.iter().any(open) {
            // Any other end closes every later step, so nothing has failed yet.
            RunState::Unfinished
        } else {
            RunState::Failed
        }
    }

    /// The step that [`Self::start`] would start.
    pub fn next_step(&self) -> Option<&ValidationStep> {
        self.waiting().map(|index| &self.plan.steps[index])
    }

    /// The first step that waits, unless one is running.
    fn waiting(&self) -> Option<usize> {
        let waits = |state: &StepState| matches!(state, StepState::Waiting);
        match self.running() {
            Some(_) => None,
            None => self.states.iter().position(waits),
        }
    }

    fn unstarted(&self) -> Result<usize, StartRefusal> {
        if self.running().is_some() {
            return Err(StartRefusal::Active);
        }
        self.waiting().ok_or(StartRefusal::Finished)
    }

    fn startable(&self, session: &SourceSession) -> Result<usize, StartRefusal> {
        let index = self.unstarted()?;
        if !session.is_current(&self.plan.context) {
            return Err(StartRefusal::StaleContext);
        }
        // The definitions are files that anything can change after the plan
        // was made: a step runs only what its gate names now.
        let now = ValidationPlan::observe(session, self.plan.target.clone())?;
        if now.steps != self.plan.steps {
            return Err(StartRefusal::PlanChanged);
        }
        Ok(index)
    }

    /// Give back the host's place for every ended step whose record is
    /// complete, or that has none. Its audit cannot be asked after that. The
    /// host keeps few requests, and refuses a start when they are all taken:
    /// call this once a run is over. [`Self::start`] does it for the earlier
    /// steps of its own run. Returns each request it released with the audit
    /// it read for it just before: the last word on that record, because an
    /// audit read earlier may be older than the save that allowed the release.
    pub fn release_saved(&self) -> Vec<(RequestId, AuditPersistenceStatus)> {
        let mut released = Vec::new();
        let Some(host) = &self.host else {
            return released;
        };
        let saved = [
            AuditPersistenceStatus::Durable,
            AuditPersistenceStatus::NotRecorded,
        ];
        for state in &self.states {
            let StepState::Ended(result) = state else {
                continue;
            };
            let Some(request) = result.request else {
                continue;
            };
            match host.audit(request) {
                // Already released is the only refusal, and it is the aim.
                Ok(audit) if saved.contains(&audit) && host.release(request).is_ok() => {
                    released.push((request, audit));
                }
                _ => {}
            }
        }
        released
    }

    /// What [`Self::start`] released since this was last asked, with the
    /// audit read for each (see [`Self::release_saved`]).
    pub fn take_released(&mut self) -> Vec<(RequestId, AuditPersistenceStatus)> {
        std::mem::take(&mut self.released)
    }

    /// `Ok` when the next step could be started now. Otherwise the refusal
    /// carries the trust question to show, or why there is none to ask. Reads
    /// every file the step would run: call it off a UI thread.
    pub fn review(
        &self,
        session: &SourceSession,
        ledger: &mut TrustLedger,
        search: &HelperSearch,
        settings: &HelperSettings,
    ) -> Result<(), StartRefusal> {
        let index = self.startable(session)?;
        ledger.review(session, &self.plan.steps[index].operation, search, settings)?;
        Ok(())
    }

    /// Start the next step: check the trust against the disk as it is now and
    /// hand the launch to the host, which saves its start before it runs. An
    /// explicit Run is the only caller (R7.6). Reads every file the step would
    /// run: call it off a UI thread.
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &mut self,
        session: &mut SourceSession,
        ledger: &mut TrustLedger,
        client: &EngineClient,
        search: &HelperSearch,
        settings: &HelperSettings,
        environment: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Result<StartedStep, StartRefusal> {
        let index = self.startable(session)?;
        let released = self.release_saved();
        self.released.extend(released);
        // Both are asked before the trust: a refused launch uses the approval up.
        match client.evidence() {
            Some(EvidenceState::Ready) => {}
            Some(other) => return Err(StartRefusal::Evidence(other.to_string())),
            None => return Err(StartRefusal::Evidence("no journal is open".into())),
        }
        client.admits_launch()?;
        let step = &self.plan.steps[index];
        let operation = session.register_operation()?;
        let started = ledger
            .authorize(
                session,
                &step.operation,
                Vec::new(),
                search,
                settings,
                environment,
            )
            .map_err(StartRefusal::from)
            .and_then(|launch| {
                let (timeout, protocol) = (step.timeout, OutputProtocol::Text);
                Ok(client.start_authorized(operation, launch, timeout, protocol)?)
            });
        let (ticket, output) = match started {
            Ok(started) => started,
            Err(refusal) => {
                end_operation(session, operation, OperationStatus::Failed);
                return Err(refusal);
            }
        };
        // Registered just above, so the move to running cannot be refused.
        let _ = session.transition_operation(operation, OperationStatus::Running);
        self.states[index] = StepState::Running {
            operation,
            request: ticket.id(),
        };
        self.host = Some(client.clone());
        Ok(StartedStep {
            operation,
            ticket,
            output,
        })
    }

    /// Give the next step up without starting it, for a reason to show.
    pub fn abandon(&mut self, reason: &str) -> Result<(), StartRefusal> {
        let index = self.unstarted()?;
        let result = StepResult {
            gate: self.plan.steps[index].gate.clone(),
            status: OperationStatus::Failed,
            operation: None,
            request: None,
            facts: None,
            cancellation_requested: false,
            reason: Some(reason.into()),
        };
        self.end(index, result);
        Ok(())
    }

    /// Take the host's answer for the running step.
    pub fn finish(
        &mut self,
        session: &mut SourceSession,
        outcome: &ReportOutcome,
    ) -> Result<StepResult, NotThisStep> {
        let (index, operation, request) = self.running().ok_or(NotThisStep)?;
        if outcome.request_id != request {
            return Err(NotThisStep);
        }
        // The host's own word on the start, set before the outcome was.
        let start = self.host.as_ref().map(|host| host.start_record(request));
        let start_unknown = !matches!(start, Some(Ok(StartRecord::NotSaved | StartRecord::Saved)));
        let (status, facts, cancellation_requested, reason) =
            observed(&outcome.completion, start_unknown);
        end_operation(session, operation, status);
        let result = StepResult {
            gate: self.plan.steps[index].gate.clone(),
            status,
            operation: Some(operation),
            request: Some(request),
            facts,
            cancellation_requested,
            reason,
        };
        Ok(self.end(index, result))
    }

    /// The step's ticket ended without an answer. Nobody saw how the step
    /// ended, so it is interrupted, never a success (R9.8). Refused while the
    /// host that started the step runs and still holds it, because the step
    /// may be running then; an answer that did arrive is taken as
    /// [`Self::finish`] takes it.
    pub fn lost(&mut self, session: &mut SourceSession) -> Result<StepResult, NotLost> {
        let (index, operation, request) = self.running().ok_or(NotLost::NoRunningStep)?;
        let host = self.host.clone().ok_or(NotLost::NoRunningStep)?;
        // Read whether the host ended first: no answer arrives after that, and
        // nothing that the host started still runs.
        let stopped = host.is_stopped();
        let reason = match host.outcome(request) {
            Ok(Some(outcome)) => {
                return self
                    .finish(session, &outcome)
                    .map_err(|_| NotLost::NoRunningStep)
            }
            // Only an ended request can be released: the step is over, and
            // its answer went unread.
            Err(error @ EngineError::UnknownRequest(_)) => error,
            _ if stopped => EngineError::Stopped,
            _ => return Err(NotLost::StillRunning),
        };
        let status = ActionEnd::NotObserved.status();
        end_operation(session, operation, status);
        let result = StepResult {
            gate: self.plan.steps[index].gate.clone(),
            status,
            operation: Some(operation),
            request: Some(request),
            facts: None,
            cancellation_requested: false,
            reason: Some(reason.to_string()),
        };
        Ok(self.end(index, result))
    }

    fn running(&self) -> Option<(usize, OperationId, RequestId)> {
        self.states
            .iter()
            .enumerate()
            .find_map(|(index, state)| match state {
                StepState::Running { operation, request } => Some((index, *operation, *request)),
                _ => None,
            })
    }

    /// Record the end of step `index`. After any end but a success, no later
    /// step is started.
    fn end(&mut self, index: usize, result: StepResult) -> StepResult {
        if result.status != OperationStatus::Succeeded {
            for state in &mut self.states[index + 1..] {
                *state = StepState::NotStarted {
                    waited_for: result.gate.clone(),
                };
            }
        }
        self.states[index] = StepState::Ended(result.clone());
        result
    }
}

/// The reason of a step whose process the host could not start.
const LAUNCH_FAILED: &str = "the process could not be started";

/// A step's status, process facts, cancel request and reason, as the host's
/// answer gives them. The status is the one the journal records for that end.
fn observed(
    completion: &ReportCompletion,
    start_unknown: bool,
) -> (OperationStatus, Option<ProcessFacts>, bool, Option<String>) {
    match completion {
        ReportCompletion::Process {
            terminal,
            facts,
            cancellation_requested,
        } => {
            let end = ActionEnd::Process {
                terminal: *terminal,
                facts: facts.clone(),
                cancellation_requested: *cancellation_requested,
            };
            // The one process end that leaves no facts to read it from.
            let reason = matches!(terminal, ProcessTerminal::LaunchFailed)
                .then(|| LAUNCH_FAILED.to_string());
            (end.status(), facts.clone(), *cancellation_requested, reason)
        }
        ReportCompletion::CancelledBeforeStart if !start_unknown => {
            (ActionEnd::CancelledBeforeLaunch.status(), None, true, None)
        }
        // Cancelled while its start was being saved, and that may be saved.
        ReportCompletion::CancelledBeforeStart => (
            ActionEnd::NotObserved.status(),
            None,
            true,
            Some("it is not known whether the start was saved".into()),
        ),
        // The host started nothing, and said why. Its start is not saved
        // either, so the journal has nothing that could say otherwise.
        ReportCompletion::Failed(error @ EngineError::StartNotRecorded(_)) if !start_unknown => (
            OperationStatus::Failed,
            None,
            false,
            Some(error.to_string()),
        ),
        // The host failed, a refused start may be saved all the same, or the
        // answer is no process: how the step ended is not known.
        ReportCompletion::Failed(error) => (
            ActionEnd::NotObserved.status(),
            None,
            false,
            Some(error.to_string()),
        ),
        _ => (
            ActionEnd::NotObserved.status(),
            None,
            false,
            Some("the engine did not answer with a process outcome".into()),
        ),
    }
}

/// End a session operation and give its place back. A refused transition
/// leaves nothing to correct here: the operation is this run's own, and every
/// status it is moved to is terminal.
fn end_operation(session: &mut SourceSession, operation: OperationId, status: OperationStatus) {
    let _ = session.transition_operation(operation, status);
    let _ = session.release_operation(operation);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_without_an_observed_process_is_never_a_success() {
        let status = |completion| observed(&completion, false).0;
        let (cancelled, _, requested, _) = observed(&ReportCompletion::CancelledBeforeStart, false);
        assert_eq!((cancelled, requested), (OperationStatus::Cancelled, true));
        let (unknown, _, requested, reason) =
            observed(&ReportCompletion::CancelledBeforeStart, true);
        assert_eq!((unknown, requested), (OperationStatus::Interrupted, true));
        assert!(reason.is_some());
        let refused = EngineError::StartNotRecorded("database is locked".into());
        let refused = ReportCompletion::Failed(refused);
        let (failed, _, _, reason) = observed(&refused, false);
        assert_eq!(failed, OperationStatus::Failed);
        assert!(reason.unwrap().contains("database is locked"));
        // The journal may hold that start: then nobody knows how it ended.
        let (unknown, _, _, reason) = observed(&refused, true);
        assert_eq!(unknown, OperationStatus::Interrupted);
        assert!(reason.unwrap().contains("database is locked"));
        for unknown in [
            ReportCompletion::Failed(EngineError::WorkFailed("supervisor".into())),
            ReportCompletion::Failed(EngineError::Stopped),
            ReportCompletion::CancelledWhileRunning,
        ] {
            assert_eq!(status(unknown), OperationStatus::Interrupted);
        }
        // An exit code of 0 without the facts of the run is not one either.
        let unobserved = ReportCompletion::Process {
            terminal: ProcessTerminal::Exited { code: Some(0) },
            facts: None,
            cancellation_requested: false,
        };
        assert_eq!(status(unobserved), OperationStatus::Failed);
        let launch = ReportCompletion::Process {
            terminal: ProcessTerminal::LaunchFailed,
            facts: None,
            cancellation_requested: true,
        };
        assert_eq!(observed(&launch, false).0, OperationStatus::Failed);
        assert!(observed(&launch, false).2);
        // No facts say it, so the reason does.
        assert_eq!(observed(&launch, false).3.as_deref(), Some(LAUNCH_FAILED));
        let ended = ReportCompletion::Process {
            terminal: ProcessTerminal::Exited { code: Some(0) },
            facts: None,
            cancellation_requested: false,
        };
        assert_eq!(observed(&ended, false).3, None);
    }
}
