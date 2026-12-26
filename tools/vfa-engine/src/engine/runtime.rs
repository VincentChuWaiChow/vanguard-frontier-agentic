//! Persistent presentation-neutral Tokio host serving read-only reports and
//! bounded process operations, one active request at a time.
//!
//! All started work stays tracked until its JoinHandle completes. A lost
//! observer is not cancellation or cleanup. Terminal outcomes remain in a
//! bounded registry until explicit release. No profile/journal is opened here:
//! `start_with_evidence` hands the host an already open evidence controller,
//! which shutdown closes explicitly after the active work's exit is observed.
//!
//! A host with that controller starts only authorized launches, each after its
//! start is durable. The outcome is published first and recorded after that, off
//! this host's loop, so a slow or failing journal neither hides an outcome nor
//! holds up reports, a cancel or a cleanup. An end that was not saved stays
//! pending: only a request, or the shutdown, tries again.
//!
//! A running report scan stops at its next cooperative cancellation check, and
//! its cancelled outcome is published only after its worker's JoinHandle
//! completed. A running process operation is stopped only through its request cell's
//! cancel, and its outcome is published only after the supervisor observed
//! the reap and drain, so Wait and Cancel shutdown acknowledge after it. A
//! failed output supervisor fails the host closed, as a panicked work task
//! does (decision 2); a launch failure stays that request's outcome.
//!
//! `ReportTicket::wait` and `ShutdownTicket::wait` use runtime-neutral channel
//! futures. The native adapter must own subscription handles and foreground
//! delivery. Own `EngineHost` off the UI thread: explicit `join` and its Drop
//! fallback block until the host exits, and never detach started work.
//!
//! The host also owns at most one latest-wins source watch, outside the
//! request queue and the single active slot: `EngineClient::watch_source`
//! replaces the wanted context, a supervisor task on the host runtime arms or
//! tears down the one watcher, and `SourceFeed` publishes change signals.
//! Nothing here reloads a catalog. Every watcher teardown is observed through
//! `WatcherHandle::shutdown_async`, and the host thread joins the supervisor
//! before it drops the runtime, on the clean, fail-closed and panic paths.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{mpsc as std_mpsc, Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tokio::sync::{mpsc, watch, Notify};

use crate::clock;
use crate::headless::reporter::ScanCancelled;
use crate::headless::{ReportRequest, ReportService};
use crate::subprocess::bounded::OutputProtocol;
use crate::subprocess::program::ProgramSpec;

use crate::catalog::watcher::{WatcherEvent, WatcherHandle};

use super::contracts::{
    AuditPersistenceStatus, Cancellation, EngineError, ReportCompletion, ReportOutcome, RequestId,
    RequestPhase, ShutdownChoice, SourceWatchState, SourceWatchStatus, StartRecord,
    MAX_RETAINED_REQUESTS,
};
use super::evidence::{
    ActionEnd, ActionRecord, Admission, EvidenceController, EvidenceState, RetryClass,
};
use super::operations::{ProcessFacts, ProcessOutput, ProcessTerminal, ProcessWork};
#[cfg(any(unix, windows))]
use super::session::OperationId;
use super::session::{arm_source_watch, watcher_detail, ContextTag};
#[cfg(any(unix, windows))]
use super::trust::AuthorizedLaunch;

const QUEUED: u8 = 0;
const RUNNING: u8 = 1;
const CANCELLED_QUEUED: u8 = 2;
const CANCELLED_RUNNING: u8 = 3;
const TERMINAL: u8 = 4;
const HOST_RUNNING: u8 = 0;
const HOST_STOPPED: u8 = 1;
const HOST_FAILED: u8 = 2;

type RetainedOutcome = Option<Arc<ReportOutcome>>;
type StoppedResult = Option<Result<(), EngineError>>;

/// Process-wide, so an ID issued by one host never names a request of another
/// (for example a host started to replace one that failed).
static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

struct RequestCell {
    phase: AtomicU8,
    outcome: watch::Sender<RetainedOutcome>,
    /// Signalled once, on RUNNING -> CANCELLED_RUNNING. notify_one stores a
    /// permit, so a cancel that lands before running work waits is kept.
    stop: Notify,
    audit: Mutex<AuditPersistenceStatus>,
    /// A `START_*` value: what came of saving this request's start.
    start: AtomicU8,
}

const START_NOT_SAVED: u8 = 0;
const START_SAVED: u8 = 1;
const START_UNKNOWN: u8 = 2;

impl RequestCell {
    fn new(outcome: watch::Sender<RetainedOutcome>) -> Self {
        Self {
            phase: AtomicU8::new(QUEUED),
            outcome,
            stop: Notify::new(),
            audit: Mutex::new(AuditPersistenceStatus::NotRecorded),
            start: AtomicU8::new(START_NOT_SAVED),
        }
    }

    fn start_record(&self) -> StartRecord {
        match self.start.load(Ordering::Acquire) {
            START_NOT_SAVED => StartRecord::NotSaved,
            START_SAVED => StartRecord::Saved,
            _ => StartRecord::Unknown,
        }
    }

    fn audit(&self) -> AuditPersistenceStatus {
        *self.audit.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_audit(&self, status: AuditPersistenceStatus) {
        *self.audit.lock().unwrap_or_else(PoisonError::into_inner) = status;
    }

    /// publish() swaps TERMINAL before it stores the outcome. Wait until the
    /// outcome is readable, so a terminal answer agrees with outcome() and
    /// release(). The wait spans only publish's own non-blocking steps.
    fn await_published(&self) {
        while self.outcome.borrow().is_none() {
            thread::yield_now();
        }
    }

    fn cancel(&self) -> Cancellation {
        loop {
            let phase = self.phase.load(Ordering::Acquire);
            let (next, answer) = match phase {
                QUEUED => (CANCELLED_QUEUED, Cancellation::PreventedLaunch),
                RUNNING => (CANCELLED_RUNNING, Cancellation::RequestedForStartedWork),
                CANCELLED_QUEUED => return Cancellation::PreventedLaunch,
                CANCELLED_RUNNING => return Cancellation::RequestedForStartedWork,
                _ => {
                    self.await_published();
                    return Cancellation::AlreadyTerminal;
                }
            };
            if self
                .phase
                .compare_exchange(phase, next, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                if next == CANCELLED_RUNNING {
                    self.stop.notify_one();
                }
                return answer;
            }
        }
    }

    fn phase(&self) -> RequestPhase {
        match self.phase.load(Ordering::Acquire) {
            QUEUED => RequestPhase::Queued,
            RUNNING => RequestPhase::Running,
            CANCELLED_QUEUED | CANCELLED_RUNNING => RequestPhase::Cancelling,
            _ => {
                self.await_published();
                RequestPhase::Terminal
            }
        }
    }

    fn begin(&self) -> bool {
        self.phase
            .compare_exchange(QUEUED, RUNNING, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    fn publish(&self, id: RequestId, result: WorkResult) {
        let previous = self.phase.swap(TERMINAL, Ordering::AcqRel);
        let cancellation_requested = previous == CANCELLED_RUNNING;
        let completion = match result {
            WorkResult::Report(report) => ReportCompletion::Report {
                report,
                cancellation_requested,
            },
            WorkResult::Process { terminal, facts } => ReportCompletion::Process {
                terminal,
                facts,
                cancellation_requested,
            },
            WorkResult::Cancelled => ReportCompletion::CancelledBeforeStart,
            WorkResult::CancelledWhileRunning => ReportCompletion::CancelledWhileRunning,
            // Never launched and already answered PreventedLaunch: a
            // fail-closed path must not report it as failed work.
            WorkResult::Failed(_) if previous == CANCELLED_QUEUED => {
                ReportCompletion::CancelledBeforeStart
            }
            WorkResult::Failed(error) | WorkResult::SupervisorFailed(error) => {
                ReportCompletion::Failed(error)
            }
            #[cfg(test)]
            WorkResult::Probe(kind) => ReportCompletion::Probe {
                kind,
                cancellation_requested,
            },
            #[cfg(test)]
            WorkResult::PausedPublish { reached, gate } => {
                reached.send(()).unwrap();
                gate.wait();
                ReportCompletion::Probe {
                    kind: "paused-publish",
                    cancellation_requested,
                }
            }
        };
        // send_replace retains the value even when every observer was dropped.
        self.outcome.send_replace(Some(Arc::new(ReportOutcome {
            request_id: id,
            completion,
        })));
    }
}

struct Registry {
    requests: BTreeMap<RequestId, Arc<RequestCell>>,
}

struct Shared {
    registry: Mutex<Registry>,
    shutdown: AtomicU8,
    control: Notify,
    status: AtomicU8,
    stopped: watch::Receiver<StoppedResult>,
    /// The single latest-wins wanted source watch. Admission and shutdown
    /// both write it under its lock, which linearizes them.
    watch_request: watch::Sender<Option<ContextTag>>,
    /// Published by the watch supervisor; closed once it has returned.
    watch_state: watch::Receiver<SourceWatchState>,
    /// Whether this host was given a journal.
    records: bool,
    /// Published by [`HostEvidence`]. `None` without a journal, and once it is
    /// closed.
    evidence: watch::Receiver<Option<EvidenceState>>,
    /// Set by a client, taken by the host loop.
    retry_evidence: AtomicBool,
    #[cfg(test)]
    watch_test: WatchTest,
}

impl Shared {
    /// Whether an authorized launch may be queued now, under the registry's lock.
    /// The outcomes come first: once a recorded launch shows one, the state below
    /// has long said that its end is not saved yet.
    fn admits_launch(&self, registry: &Registry) -> Result<(), EngineError> {
        let mut requests = registry.requests.values();
        if requests.any(|cell| cell.outcome.borrow().is_none()) {
            return Err(EngineError::Busy);
        }
        match &*self.evidence.borrow() {
            Some(EvidenceState::Ready) => Ok(()),
            Some(EvidenceState::Recording { .. }) => Err(EngineError::Busy),
            Some(state) => Err(EngineError::StartNotRecorded(state.to_string())),
            None => Err(EngineError::Stopped),
        }
    }

    fn shutdown(&self, choice: ShutdownChoice) -> ShutdownTicket {
        let requested = match choice {
            ShutdownChoice::Wait => 1,
            ShutdownChoice::Cancel => 2,
        };
        self.shutdown.fetch_max(requested, Ordering::AcqRel);
        // After the flag: a watch_source that takes this lock later sees the
        // shutdown, and one that took it earlier is cleared here. Either
        // choice tears the source watch down while queued work drains.
        self.watch_request.send_modify(|wanted| *wanted = None);
        if choice == ShutdownChoice::Cancel {
            let registry = match self.registry.lock() {
                Ok(registry) => registry,
                Err(poisoned) => {
                    self.status.store(HOST_FAILED, Ordering::Release);
                    // Cleanup only: admission stays closed and runtime-stop/join
                    // report StatePoisoned. Never clear poison or reuse state.
                    poisoned.into_inner()
                }
            };
            // Includes dequeued requests not yet dispatched by the host. Each
            // cell's CAS linearizes cancellation against its actual begin().
            for cell in registry.requests.values() {
                cell.cancel();
            }
        }
        self.control.notify_one();
        ShutdownTicket {
            stopped: self.stopped.clone(),
        }
    }

    fn cell(&self, id: RequestId) -> Result<Arc<RequestCell>, EngineError> {
        self.registry
            .lock()
            .map_err(|_| EngineError::StatePoisoned)?
            .requests
            .get(&id)
            .cloned()
            .ok_or(EngineError::UnknownRequest(id))
    }
}

enum Work {
    Report(ReportRequest),
    Process(ProcessWork),
    Authorized(Box<AuthorizedWork>),
    #[cfg(test)]
    Probe(Probe),
}

/// A process that starts only after its start is saved under `operation`.
struct AuthorizedWork {
    operation: String,
    action: ActionRecord,
    process: ProcessWork,
}

struct Request {
    id: RequestId,
    cell: Arc<RequestCell>,
    work: Work,
}

enum WorkResult {
    Report(Box<crate::headless::ReportResult>),
    Process {
        terminal: ProcessTerminal,
        facts: Option<ProcessFacts>,
    },
    Cancelled,
    /// A started scan saw the cancel at a check; its worker has returned.
    CancelledWhileRunning,
    Failed(EngineError),
    /// The output supervisor failed (decision 2). The host never publishes
    /// it as is: it takes the fail-closed path of a panicked work task.
    SupervisorFailed(EngineError),
    #[cfg(test)]
    Probe(&'static str),
    /// Pauses `publish` after the terminal phase swap, before the outcome.
    #[cfg(test)]
    PausedPublish {
        reached: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
    },
}

#[derive(Clone)]
pub struct EngineClient {
    sender: mpsc::Sender<Request>,
    shared: Arc<Shared>,
}

impl EngineClient {
    /// Admission never waits for queue space or work; it may wait only for the
    /// registry's short, non-blocking critical sections. Busy means the
    /// retained budget or the queue is full. Retained terminal results consume
    /// slots.
    pub fn build_report(&self, request: ReportRequest) -> Result<ReportTicket, EngineError> {
        self.submit(Work::Report(request))
    }

    /// Admit one bounded process operation through the same admission,
    /// queue and single active slot as reports. The returned `ProcessOutput`
    /// yields the safe redacted display streams once launched, or `None` when
    /// nothing launched. No authorization, preview binding or trust check is
    /// added here (D-9): pass an already validated `ProgramSpec`. Cancel before
    /// launch spawns nothing; cancel or timeout after launch stops and reaps
    /// the tree before the single outcome is published.
    ///
    /// Refused on a host with a journal, where nothing runs without a record:
    /// use [`Self::start_authorized`] there.
    pub fn start_process(
        &self,
        spec: ProgramSpec,
        timeout: Duration,
        protocol: OutputProtocol,
    ) -> Result<(ReportTicket, ProcessOutput), EngineError> {
        if self.shared.records {
            return Err(EngineError::StartNotRecorded(
                "only an authorized launch can be".into(),
            ));
        }
        let (work, output) = ProcessWork::new(spec, timeout, protocol);
        Ok((self.submit(Work::Process(work))?, output))
    }

    /// Admit one authorized launch as [`Self::start_process`] admits a process,
    /// recorded in the journal under `operation`. Its start is saved before
    /// anything runs: if that fails, the request ends with
    /// `EngineError::StartNotRecorded` and nothing was started. Its outcome is
    /// published first and saved after that; [`Self::audit`] says how far.
    ///
    /// An authorization is as fresh as its check, so it never waits in line. It
    /// is refused as `Busy` while other work is queued or running, or while the
    /// end of the last launch is being saved. Check [`Self::evidence`] before
    /// asking for an authorization, because a refusal here uses it up.
    #[cfg(any(unix, windows))]
    pub fn start_authorized(
        &self,
        operation: OperationId,
        launch: AuthorizedLaunch,
        timeout: Duration,
        protocol: OutputProtocol,
    ) -> Result<(ReportTicket, ProcessOutput), EngineError> {
        if !self.shared.records {
            return Err(EngineError::StartNotRecorded(
                "this engine was started without a journal".into(),
            ));
        }
        let action = ActionRecord::launch(&launch)
            .map_err(|error| EngineError::StartNotRecorded(error.to_string()))?;
        let (process, output) = ProcessWork::new(launch.into_spec(), timeout, protocol);
        let work = Work::Authorized(Box::new(AuthorizedWork {
            operation: operation.to_string(),
            action,
            process,
        }));
        Ok((self.submit(work)?, output))
    }

    /// Whether [`Self::start_authorized`] would admit a launch now, with the
    /// refusal it would give. Ask before asking for an authorization, because a
    /// refused launch uses it up. Other callers can change the answer before
    /// the launch arrives, so this lowers that cost and does not remove it.
    #[cfg(any(unix, windows))]
    pub fn admits_launch(&self) -> Result<(), EngineError> {
        if !self.shared.records {
            return Err(EngineError::StartNotRecorded(
                "this engine was started without a journal".into(),
            ));
        }
        if self.shared.status.load(Ordering::Acquire) != HOST_RUNNING {
            return Err(EngineError::Stopped);
        }
        if self.shared.shutdown.load(Ordering::Acquire) != 0 {
            return Err(EngineError::ShuttingDown);
        }
        let registry = self
            .shared
            .registry
            .lock()
            .map_err(|_| EngineError::StatePoisoned)?;
        self.shared.admits_launch(&registry)?;
        if registry.requests.len() >= MAX_RETAINED_REQUESTS {
            return Err(EngineError::Busy);
        }
        Ok(())
    }

    /// Whether the host has ended: its runtime is gone, nothing it started
    /// runs any more, and every request it still held has its last outcome. A
    /// host that only refuses new work, or is failing, has not ended yet.
    pub fn is_stopped(&self) -> bool {
        // A host thread that died before it could say so has ended as well.
        self.shared.stopped.borrow().is_some() || self.shared.stopped.has_changed().is_err()
    }

    fn submit(&self, work: Work) -> Result<ReportTicket, EngineError> {
        if self.shared.status.load(Ordering::Acquire) != HOST_RUNNING {
            return Err(EngineError::Stopped);
        }
        if self.shared.shutdown.load(Ordering::Acquire) != 0 {
            return Err(EngineError::ShuttingDown);
        }
        let mut registry = self
            .shared
            .registry
            .lock()
            .map_err(|_| EngineError::StatePoisoned)?;
        // Synchronize reservation with the global Cancel sweep: an admission
        // that passed the outer checks cannot enter after the sweep returned.
        if self.shared.status.load(Ordering::Acquire) != HOST_RUNNING {
            return Err(EngineError::Stopped);
        }
        if self.shared.shutdown.load(Ordering::Acquire) != 0 {
            return Err(EngineError::ShuttingDown);
        }
        if matches!(work, Work::Authorized(_)) {
            self.shared.admits_launch(&registry)?;
        }
        if registry.requests.len() >= MAX_RETAINED_REQUESTS {
            return Err(EngineError::Busy);
        }
        let id = NEXT_REQUEST_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
                next.checked_add(1)
            })
            .map(RequestId)
            .map_err(|_| EngineError::IdExhausted)?;
        let (outcome, receiver) = watch::channel(None);
        let cell = Arc::new(RequestCell::new(outcome));
        registry.requests.insert(id, cell.clone());
        // Same as try_send (reserve, then push), split only so a test can hold
        // open the window where a permit is taken but nothing is queued yet.
        let permit = match self.sender.try_reserve() {
            Ok(permit) => permit,
            Err(error) => {
                registry.requests.remove(&id);
                return Err(match error {
                    mpsc::error::TrySendError::Full(()) => EngineError::Busy,
                    mpsc::error::TrySendError::Closed(()) => EngineError::Stopped,
                });
            }
        };
        #[cfg(test)]
        if let Work::Probe(Probe::PausedAdmission { reached, gate }) = &work {
            reached.send(()).unwrap();
            gate.wait();
        }
        permit.send(Request {
            id,
            cell: cell.clone(),
            work,
        });
        Ok(ReportTicket {
            id,
            cell,
            outcome: receiver,
            stopped: self.shared.stopped.clone(),
        })
    }

    /// Reattach after a lost observer, including after runtime shutdown.
    pub fn observe(&self, id: RequestId) -> Result<ReportTicket, EngineError> {
        let cell = self.shared.cell(id)?;
        Ok(ReportTicket {
            id,
            outcome: cell.outcome.subscribe(),
            cell,
            stopped: self.shared.stopped.clone(),
        })
    }

    /// Observable phase (R9.1); `Terminal` implies a readable outcome.
    pub fn phase(&self, id: RequestId) -> Result<RequestPhase, EngineError> {
        Ok(self.shared.cell(id)?.phase())
    }

    pub fn outcome(&self, id: RequestId) -> Result<RetainedOutcome, EngineError> {
        let cell = self.shared.cell(id)?;
        let outcome = cell.outcome.borrow().clone();
        Ok(outcome)
    }

    /// How far the record of a request got, whatever its outcome is.
    pub fn audit(&self, id: RequestId) -> Result<AuditPersistenceStatus, EngineError> {
        Ok(self.shared.cell(id)?.audit())
    }

    /// Whether the journal holds the start of a request. It is set before the
    /// request has an outcome and does not change after that.
    pub fn start_record(&self, id: RequestId) -> Result<StartRecord, EngineError> {
        Ok(self.shared.cell(id)?.start_record())
    }

    /// What the journal can take next, and what holds it up. `None` on a host
    /// without one, and once it is closed.
    pub fn evidence(&self) -> Option<EvidenceState> {
        self.shared.evidence.borrow().clone()
    }

    /// A feed of [`Self::evidence`], starting with the current value.
    pub fn evidence_changes(&self) -> EvidenceFeed {
        EvidenceFeed {
            state: self.shared.evidence.clone(),
            first: true,
        }
    }

    /// Ask for one more attempt to save evidence that is not saved yet, or to
    /// finish the recovery of earlier sessions. Never waits and never runs an
    /// action again. While an attempt runs, all calls together ask for one more.
    ///
    /// `false` when an attempt could change nothing: no evidence waits, or only an
    /// operator can correct it. After `true`, a feed that was taken from
    /// [`Self::evidence_changes`] before has another state to show, which can equal
    /// the last one, or it ends with the host. One state can answer several calls.
    pub fn retry_evidence(&self) -> bool {
        let waits = matches!(
            &*self.shared.evidence.borrow(),
            Some(
                EvidenceState::Unrecovered { .. }
                    | EvidenceState::Unsaved {
                        retry: RetryClass::Transient,
                        ..
                    }
            )
        );
        if waits {
            self.shared.retry_evidence.store(true, Ordering::Release);
            self.shared.control.notify_one();
        }
        waits
    }

    /// Direct atomic control: ordinary queue saturation cannot block cancellation.
    pub fn cancel(&self, id: RequestId) -> Result<Cancellation, EngineError> {
        Ok(self.shared.cell(id)?.cancel())
    }

    /// Only explicit terminal release returns admission budget to the engine.
    pub fn release(&self, id: RequestId) -> Result<(), EngineError> {
        let mut registry = self
            .shared
            .registry
            .lock()
            .map_err(|_| EngineError::StatePoisoned)?;
        let cell = registry
            .requests
            .get(&id)
            .ok_or(EngineError::UnknownRequest(id))?;
        if cell.outcome.borrow().is_none() {
            return Err(EngineError::NotTerminal(id));
        }
        registry.requests.remove(&id);
        Ok(())
    }

    /// Repeated requests are idempotent; Wait can escalate to Cancel, never back.
    pub fn request_shutdown(&self, choice: ShutdownChoice) -> ShutdownTicket {
        self.shared.shutdown(choice)
    }

    /// Ask the host to watch `context`'s checkout, replacing any other wanted
    /// context (latest wins). Never waits, never answers Busy, and uses no
    /// request slot, queue space or retention budget. The supervisor tears
    /// the previous watch down (observed) before it arms this one. Repeating
    /// the same context while it is armed keeps that watch; repeating it
    /// after `Failed` makes exactly one new attempt.
    pub fn watch_source(&self, context: ContextTag) -> Result<(), EngineError> {
        if self.shared.status.load(Ordering::Acquire) != HOST_RUNNING {
            return Err(EngineError::Stopped);
        }
        if self.shared.shutdown.load(Ordering::Acquire) != 0 {
            return Err(EngineError::ShuttingDown);
        }
        let mut refused = None;
        // Re-checked under the request's lock, which Shared::shutdown also
        // takes after storing its flag, so no request survives a shutdown.
        self.shared.watch_request.send_if_modified(|wanted| {
            if self.shared.status.load(Ordering::Acquire) != HOST_RUNNING {
                refused = Some(EngineError::Stopped);
                return false;
            }
            if self.shared.shutdown.load(Ordering::Acquire) != 0 {
                refused = Some(EngineError::ShuttingDown);
                return false;
            }
            *wanted = Some(context);
            true
        });
        refused.map_or(Ok(()), Err)
    }

    /// Clear the wanted source watch. Idempotent and non-blocking; the
    /// supervisor observes the teardown and then publishes `Idle`.
    pub fn unwatch_source(&self) {
        self.shared
            .watch_request
            .send_modify(|wanted| *wanted = None);
    }

    /// A feed of the source watch's state, starting with the current value.
    pub fn source_changes(&self) -> SourceFeed {
        SourceFeed {
            state: self.shared.watch_state.clone(),
            first: true,
        }
    }
}

/// Runtime-neutral observations of the host's source watch, the same
/// contract as `ReportTicket::wait`: no Tokio executor is required to await
/// it. Values coalesce to the latest, so a slow consumer never queues them.
pub struct SourceFeed {
    state: watch::Receiver<SourceWatchState>,
    first: bool,
}

impl SourceFeed {
    /// The first call yields the current value; later calls wait for a newer
    /// one. `None` once the supervisor has returned and its last value was
    /// seen.
    pub async fn next(&mut self) -> Option<SourceWatchState> {
        if !std::mem::take(&mut self.first) {
            self.state.changed().await.ok()?;
        }
        Some(self.state.borrow_and_update().clone())
    }
}

/// Runtime-neutral observations of the host's journal, with the contract of
/// [`SourceFeed`]: values coalesce to the latest.
pub struct EvidenceFeed {
    state: watch::Receiver<Option<EvidenceState>>,
    first: bool,
}

impl EvidenceFeed {
    /// The first call yields the current value; later calls wait for the next
    /// one, which is the same again after a retry that changed nothing. `None` on
    /// a host without a journal, and once it is closed.
    pub async fn next(&mut self) -> Option<EvidenceState> {
        if !std::mem::take(&mut self.first) {
            self.state.changed().await.ok()?;
        }
        self.state.borrow_and_update().clone()
    }
}

pub struct ReportTicket {
    id: RequestId,
    cell: Arc<RequestCell>,
    outcome: watch::Receiver<RetainedOutcome>,
    stopped: watch::Receiver<StoppedResult>,
}

impl ReportTicket {
    pub fn id(&self) -> RequestId {
        self.id
    }

    pub fn cancel(&self) -> Cancellation {
        self.cell.cancel()
    }

    /// Owned runtime-neutral future; no Tokio executor is required to await it.
    pub async fn wait(mut self) -> Result<Arc<ReportOutcome>, EngineError> {
        loop {
            if let Some(outcome) = self.outcome.borrow().clone() {
                return Ok(outcome);
            }
            if self.stopped.borrow().is_some() {
                return self.outcome.borrow().clone().ok_or(EngineError::Stopped);
            }
            tokio::select! {
                biased;
                changed = self.outcome.changed() => { changed.map_err(|_| EngineError::Stopped)?; }
                changed = self.stopped.changed() => {
                    if changed.is_err() {
                        return self.outcome.borrow().clone().ok_or(EngineError::Stopped);
                    }
                }
            }
        }
    }
}

pub struct ShutdownTicket {
    stopped: watch::Receiver<StoppedResult>,
}

impl ShutdownTicket {
    /// Acknowledges runtime destruction, NOT exit of the std host thread.
    pub async fn wait(mut self) -> Result<(), EngineError> {
        loop {
            if let Some(result) = self.stopped.borrow().clone() {
                return result;
            }
            self.stopped
                .changed()
                .await
                .map_err(|_| EngineError::Stopped)?;
        }
    }
}

pub struct EngineHost {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<Result<(), EngineError>>>,
    /// Lets a test hold the close (it locks this slot) and observe the ack.
    #[cfg(test)]
    evidence: EvidenceSlot,
}

/// Held so a failed thread spawn still leaves the controller to the caller.
type EvidenceSlot = Arc<Mutex<Option<HostEvidence>>>;

/// The host's journal. Its lock is held for as long as a commit takes, so only
/// blocking threads take it. A client reads what [`Self::publish`] left.
struct HostEvidence {
    controller: EvidenceController,
    /// Of the launch whose end is not known here yet.
    admission: Option<Admission>,
    /// The request whose end is not saved yet.
    recording: Option<Arc<RequestCell>>,
    state: watch::Sender<Option<EvidenceState>>,
}

impl HostEvidence {
    /// Save the start of `action`. Nothing may be launched after an error.
    fn admit(
        &mut self,
        operation: &str,
        action: &ActionRecord,
        cell: &Arc<RequestCell>,
    ) -> Result<(), EngineError> {
        let admitted = self
            .controller
            .admit(operation, &clock::now_millis(), action);
        let result = match admitted {
            Ok(admission) => {
                cell.start.store(START_SAVED, Ordering::Release);
                self.admission = Some(admission);
                self.recording = Some(cell.clone());
                Ok(())
            }
            Err(error) => {
                // Only then is it unknown whether the start was saved.
                if matches!(self.controller.state(), EvidenceState::Blocked { .. }) {
                    cell.start.store(START_UNKNOWN, Ordering::Release);
                    cell.set_audit(AuditPersistenceStatus::Failed);
                }
                Err(EngineError::StartNotRecorded(error.to_string()))
            }
        };
        self.publish();
        result
    }

    /// Keep the end that the request's outcome shows. Memory only, and nothing
    /// without an admission.
    fn conclude(&mut self, observed_at: &str) {
        let Some(admission) = self.admission.take() else {
            return;
        };
        let end = match &self.recording {
            Some(cell) => action_end(cell.outcome.borrow().as_deref()),
            None => ActionEnd::NotObserved,
        };
        // It fails only for the admission of another controller, and would leave
        // this record interrupted.
        let _ = self.controller.conclude(admission, &end, observed_at);
    }

    /// Record the end of the launch of `cell`, whose outcome was just published.
    /// If its start was refused there is none, and the record found here belongs
    /// to a later launch, which may still run.
    fn finish(&mut self, cell: &Arc<RequestCell>, observed_at: &str) {
        let recording = self.recording.as_ref();
        if recording.is_some_and(|recording| Arc::ptr_eq(recording, cell)) {
            self.conclude(observed_at);
            self.controller.save();
            self.publish();
        }
    }

    /// One attempt to save what is not saved, then the rest of the recovery, if
    /// any. `stopping` ends that between two of its pages.
    fn retry(&mut self, stopping: impl Fn() -> bool) {
        let mut done =
            self.controller.pending().is_some() && self.controller.retry_pending().is_err();
        while !done && !stopping() {
            done = !matches!(
                self.controller.recover_step(&clock::now_millis()),
                Ok(false)
            );
        }
        self.publish();
    }

    /// The last attempt to save an end, then the controller's explicit close.
    fn close(mut self) -> Result<(), String> {
        self.conclude(&clock::now_millis());
        if self.controller.pending().is_some() {
            // A failure shows in the state below.
            let _ = self.controller.retry_pending();
            self.publish();
        }
        let unsaved = match self.controller.state() {
            state @ EvidenceState::Unsaved { .. } => Err(state.to_string()),
            _ => Ok(()),
        };
        let closed = self.controller.close().map_err(|error| error.to_string());
        self.state.send_replace(None);
        match (unsaved, closed) {
            (Err(unsaved), Err(error)) => Err(format!("{unsaved}; {error}")),
            (unsaved, closed) => unsaved.and(closed),
        }
    }

    /// Say where the record stands: first for its request, so that whoever sees
    /// the new state finds the same answer there.
    fn publish(&mut self) {
        let state = self.controller.state();
        if let Some(cell) = self.recording.take() {
            match state {
                EvidenceState::Recording { .. } => {
                    cell.set_audit(AuditPersistenceStatus::Pending);
                    self.recording = Some(cell);
                }
                EvidenceState::Unsaved { .. } => {
                    cell.set_audit(AuditPersistenceStatus::Failed);
                    self.recording = Some(cell);
                }
                _ => cell.set_audit(AuditPersistenceStatus::Durable),
            }
        }
        // Also when it is the same: somebody may wait for what came of a retry.
        self.state.send_replace(Some(state));
    }
}

/// How a launch ended, as far as its one published outcome shows.
fn action_end(outcome: Option<&ReportOutcome>) -> ActionEnd {
    match outcome.map(|outcome| &outcome.completion) {
        Some(ReportCompletion::Process {
            terminal,
            facts,
            cancellation_requested,
        }) => ActionEnd::Process {
            terminal: *terminal,
            facts: facts.clone(),
            cancellation_requested: *cancellation_requested,
        },
        Some(ReportCompletion::CancelledBeforeStart) => ActionEnd::CancelledBeforeLaunch,
        _ => ActionEnd::NotObserved,
    }
}

/// Run `task` on the host's journal. Blocks for as long as a commit takes.
fn with_evidence<T>(slot: &EvidenceSlot, task: impl FnOnce(&mut HostEvidence) -> T) -> T {
    let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
    task(slot.as_mut().expect("only a host with a journal records"))
}

impl EngineHost {
    /// Start once, outside render/input callbacks. Startup waits for runtime creation.
    /// No profile or journal is opened (record D-6).
    pub fn start() -> Result<(Self, EngineClient), EngineError> {
        Self::launch(None)
    }

    /// As [`Self::start`], but the host owns `controller` (record D-5): a Wait
    /// or Cancel shutdown stops admission, cancels or drains the active work
    /// and observes its worker's exit, then drops the runtime, then closes the
    /// controller with its explicit `close` (draining admitted appends, joining
    /// the writer and releasing the profile lock), then acknowledges.
    /// A close error is the shutdown result. Every exit path, startup and
    /// host failure included, closes the controller explicitly, never by Drop.
    ///
    /// Such a host starts only authorized launches and records each one. An end
    /// that could not be saved is tried once more before the close; if it still
    /// cannot, the shutdown result names the operation.
    pub fn start_with_evidence(
        controller: EvidenceController,
    ) -> Result<(Self, EngineClient), EngineError> {
        Self::launch(Some(controller))
    }

    fn launch(controller: Option<EvidenceController>) -> Result<(Self, EngineClient), EngineError> {
        let records = controller.is_some();
        let (state, evidence_state) =
            watch::channel(controller.as_ref().map(EvidenceController::state));
        let evidence: EvidenceSlot =
            Arc::new(Mutex::new(controller.map(|controller| HostEvidence {
                controller,
                admission: None,
                recording: None,
                state,
            })));
        let worker_evidence = evidence.clone();
        let (sender, receiver) = mpsc::channel(MAX_RETAINED_REQUESTS);
        let (stopped_sender, stopped) = watch::channel(None);
        let (watch_request, wanted) = watch::channel(None);
        let (watch_publisher, watch_state) = watch::channel(SourceWatchState {
            context: None,
            sequence: 0,
            status: SourceWatchStatus::Idle,
        });
        let shared = Arc::new(Shared {
            registry: Mutex::new(Registry {
                requests: BTreeMap::new(),
            }),
            shutdown: AtomicU8::new(0),
            control: Notify::new(),
            status: AtomicU8::new(HOST_RUNNING),
            stopped,
            watch_request,
            watch_state,
            records,
            evidence: evidence_state,
            retry_evidence: AtomicBool::new(false),
            #[cfg(test)]
            watch_test: WatchTest::new(),
        });
        let worker_shared = shared.clone();
        let (ready_sender, ready_receiver) = std_mpsc::sync_channel(1);
        let spawned = thread::Builder::new()
            .name("vfa-engine-host".into())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        let failed = closed_result(
                            Err(EngineError::Startup(error.to_string())),
                            close_evidence(&worker_evidence),
                        );
                        let _ = ready_sender.send(failed.clone());
                        return failed;
                    }
                };
                // Spawned on the runtime, never inside the block_on below, so
                // a host panic cannot drop it unobserved.
                let (stop_watch, watch_stop) = watch::channel(false);
                let supervisor = runtime.spawn(watch_supervisor(
                    worker_shared.clone(),
                    wanted,
                    watch_publisher,
                    watch_stop,
                ));
                let _ = ready_sender.send(Ok(()));
                // A panic on this thread (for example spawn_blocking refused a
                // thread) must fail closed like a work panic, not strand cells.
                let hosted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    runtime.block_on(run_host(worker_shared.clone(), &worker_evidence, receiver))
                }));
                // The runtime is still alive on every path here, clean,
                // fail-closed or panicked: stop the source watch and join its
                // supervisor, so its watcher teardown is observed, never left
                // to a runtime drop that only cancels it.
                stop_watch.send_replace(true);
                let watched = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    runtime.block_on(supervisor)
                })) {
                    Ok(Ok(result)) => result,
                    Ok(Err(error)) => Err(format!("watch supervisor did not complete: {error}")),
                    Err(_) => Err("watch supervisor join panicked".into()),
                };
                // Runtime drop blocks until started blocking work returns, even
                // after a host panic. D-5: only then close the controller
                // explicitly, so the close follows every worker's observed exit
                // on every path, and the acknowledgment follows the close.
                drop(runtime);
                let closed = close_evidence(&worker_evidence);
                let mut result = hosted.unwrap_or_else(|_| {
                    fail_closed(&worker_shared, EngineError::HostPanicked);
                    Err(EngineError::HostPanicked)
                });
                if result.is_ok()
                    && (worker_shared.status.load(Ordering::Acquire) == HOST_FAILED
                        || worker_shared.registry.is_poisoned())
                {
                    result = Err(EngineError::StatePoisoned);
                }
                let result = closed_result(watched_result(result, watched), closed);
                worker_shared.status.store(
                    if result.is_ok() {
                        HOST_STOPPED
                    } else {
                        HOST_FAILED
                    },
                    Ordering::Release,
                );
                stopped_sender.send_replace(Some(result.clone()));
                result
            });
        let worker = match spawned {
            Ok(worker) => worker,
            Err(error) => {
                // The closure was dropped unrun; this slot still holds the controller.
                let failure = EngineError::Startup(error.to_string());
                return Err(
                    closed_result(Err(failure.clone()), close_evidence(&evidence))
                        .err()
                        .unwrap_or(failure),
                );
            }
        };
        match ready_receiver.recv() {
            Ok(Ok(())) => {
                let client = EngineClient {
                    sender,
                    shared: shared.clone(),
                };
                Ok((
                    Self {
                        shared,
                        worker: Some(worker),
                        #[cfg(test)]
                        evidence,
                    },
                    client,
                ))
            }
            result => {
                drop(sender);
                let joined = worker.join().map_err(|_| EngineError::HostPanicked)?;
                match result {
                    Ok(Err(error)) => Err(error),
                    _ => joined.and(Err(EngineError::Stopped)),
                }
            }
        }
    }

    pub fn request_shutdown(&self, choice: ShutdownChoice) -> ShutdownTicket {
        self.shared.shutdown(choice)
    }

    /// Blocking, off-UI join is the only proof that the std host thread exited.
    pub fn join(mut self) -> Result<(), EngineError> {
        self.shared.shutdown(ShutdownChoice::Wait);
        self.finish()
    }

    fn finish(&mut self) -> Result<(), EngineError> {
        match self.worker.take() {
            Some(worker) => worker.join().map_err(|_| EngineError::HostPanicked)?,
            None => Ok(()),
        }
    }
}

impl Drop for EngineHost {
    fn drop(&mut self) {
        // Non-UI fallback only. Never detach a runtime or started blocking work.
        self.shared.shutdown(ShutdownChoice::Cancel);
        let _ = self.finish();
    }
}

/// D-5: the slot's explicit close, never a Drop, so a close error is
/// observed. Poison is tolerated: a task that panicked fails the host, and what
/// it left is what is saved here.
fn close_evidence(slot: &EvidenceSlot) -> Result<(), String> {
    let evidence = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
    evidence.map_or(Ok(()), HostEvidence::close)
}

/// D-5: a close error is the shutdown result, never success. An earlier host
/// failure is kept in its text rather than discarded.
fn closed_result(
    hosted: Result<(), EngineError>,
    closed: Result<(), String>,
) -> Result<(), EngineError> {
    let Err(error) = closed else {
        return hosted;
    };
    Err(EngineError::EvidenceClose(match hosted {
        Ok(()) => error,
        Err(failure) => format!("{error}; after host failure: {failure}"),
    }))
}

/// A failed source-watch cleanup is the shutdown result, never success, as a
/// close error is (D-5). An earlier host failure is kept in its text.
fn watched_result(
    hosted: Result<(), EngineError>,
    watched: Result<(), String>,
) -> Result<(), EngineError> {
    let Err(error) = watched else {
        return hosted;
    };
    Err(EngineError::WatchCleanup(match hosted {
        Ok(()) => error,
        Err(failure) => format!("{error}; after host failure: {failure}"),
    }))
}

/// The one armed source watch, owned only by the supervisor.
struct ArmedWatch {
    context: ContextTag,
    watcher: WatcherHandle,
    events: mpsc::Receiver<WatcherEvent>,
}

type ArmResult = Result<(WatcherHandle, mpsc::Receiver<WatcherEvent>), String>;

/// Owns at most one watcher. On every request or stop edge it tears down a
/// watch that is no longer wanted (awaiting `shutdown_async`), then arms the
/// wanted one, exactly once per edge. A drained burst of events is one
/// sequence step. Returns the first observed cleanup failure once stopped
/// with nothing armed; dropping `state` then closes every `SourceFeed`.
async fn watch_supervisor(
    shared: Arc<Shared>,
    mut request: watch::Receiver<Option<ContextTag>>,
    state: watch::Sender<SourceWatchState>,
    mut stop: watch::Receiver<bool>,
) -> Result<(), String> {
    // Captured once: arming runs on a blocking thread that enters it
    // explicitly, never relying on an implicit runtime context.
    let handle = tokio::runtime::Handle::current();
    let mut armed: Option<ArmedWatch> = None;
    let mut sequence: u64 = 0;
    let mut cleanup: Result<(), String> = Ok(());
    let mut stopping = false;
    let mut edge = true;
    loop {
        if std::mem::take(&mut edge) {
            let requested = request.borrow_and_update().clone();
            stopping |= *stop.borrow_and_update();
            let wanted =
                requested.filter(|_| !stopping && shared.shutdown.load(Ordering::Acquire) == 0);
            if armed
                .as_ref()
                .is_some_and(|watch| Some(&watch.context) != wanted.as_ref())
            {
                if let Some(old) = armed.take() {
                    record_cleanup(&mut cleanup, teardown(&shared, old).await);
                }
            }
            match wanted {
                None => publish(&state, None, sequence, SourceWatchStatus::Idle),
                Some(context) if armed.is_none() => {
                    publish(
                        &state,
                        Some(context.clone()),
                        sequence,
                        SourceWatchStatus::Arming,
                    );
                    match arm(&handle, &shared, &context).await {
                        Ok((watcher, events)) => {
                            // The arm step closes the load-to-arm gap: the
                            // consumer re-observes once after it.
                            sequence += 1;
                            armed = Some(ArmedWatch {
                                context: context.clone(),
                                watcher,
                                events,
                            });
                            publish(&state, Some(context), sequence, SourceWatchStatus::Armed);
                        }
                        Err(detail) => publish(
                            &state,
                            Some(context),
                            sequence,
                            SourceWatchStatus::Failed(detail),
                        ),
                    }
                }
                Some(_) => {}
            }
            if stopping && armed.is_none() {
                return cleanup;
            }
            continue;
        }
        let watching = armed.is_some();
        tokio::select! {
            biased;
            changed = stop.changed(), if !stopping => {
                stopping |= changed.is_err();
                edge = true;
            }
            changed = request.changed(), if !stopping => {
                stopping |= changed.is_err();
                edge = true;
            }
            event = async {
                next_event(&shared, armed.as_mut().expect("watching branch is enabled")).await
            }, if watching => {
                match event {
                    Some(_) => {
                        if let Some(watch) = armed.as_mut() {
                            // Every event means "re-observe the source": one
                            // burst, one sequence step.
                            while watch.events.try_recv().is_ok() {}
                            sequence += 1;
                            publish(
                                &state,
                                Some(watch.context.clone()),
                                sequence,
                                SourceWatchStatus::Armed,
                            );
                        }
                    }
                    None => {
                        if let Some(old) = armed.take() {
                            let context = old.context.clone();
                            record_cleanup(&mut cleanup, teardown(&shared, old).await);
                            publish(
                                &state,
                                Some(context),
                                sequence,
                                SourceWatchStatus::Failed("notifications stopped".into()),
                            );
                        }
                    }
                }
            }
            else => {
                stopping = true;
                edge = true;
            }
        }
    }
}

/// Publish only an actual change, so repeated edges add no wakeups.
fn publish(
    state: &watch::Sender<SourceWatchState>,
    context: Option<ContextTag>,
    sequence: u64,
    status: SourceWatchStatus,
) {
    let next = SourceWatchState {
        context,
        sequence,
        status,
    };
    state.send_if_modified(|current| {
        if *current == next {
            return false;
        }
        *current = next;
        true
    });
}

fn record_cleanup(cleanup: &mut Result<(), String>, result: Result<(), String>) {
    if cleanup.is_ok() {
        *cleanup = result;
    }
}

/// One arm attempt. The blocking thread enters the captured runtime handle
/// explicitly, because the watcher spawns its worker there. The JoinHandle is
/// always awaited: an unobserved `WatcherHandle` drop is not cleanup.
async fn arm(handle: &tokio::runtime::Handle, shared: &Shared, context: &ContextTag) -> ArmResult {
    #[cfg(test)]
    {
        shared.watch_test.arms.fetch_add(1, Ordering::SeqCst);
        if let Some(detail) = shared.watch_test.fail_arm.lock().unwrap().take() {
            return Err(detail);
        }
    }
    #[cfg(not(test))]
    let _ = shared;
    let root = context.source().root().to_path_buf();
    let entered = handle.clone();
    let joined = handle
        .spawn_blocking(move || {
            let _runtime = entered.enter();
            arm_source_watch(&root)
        })
        .await;
    #[cfg_attr(not(test), allow(unused_mut))]
    let (watcher, mut events) = match joined {
        Ok(Ok(armed)) => armed,
        Ok(Err(error)) => {
            return Err(format!(
                "catalog watcher unavailable: {}",
                watcher_detail(&error)
            ))
        }
        Err(error) => return Err(format!("watch arming did not complete: {error}")),
    };
    #[cfg(test)]
    {
        *shared.watch_test.ingress.lock().unwrap() = Some(watcher.test_ingress());
        if shared.watch_test.close_events.swap(false, Ordering::SeqCst) {
            // The watcher's own receiver is dropped, so its worker stops too.
            let (closed, receiver) = mpsc::channel(1);
            drop(closed);
            events = receiver;
        }
    }
    Ok((watcher, events))
}

/// Observed teardown: the watcher's own `shutdown_async`, then the receiver
/// and the tag (releasing its directory handle) before any next arm.
async fn teardown(shared: &Shared, mut watch: ArmedWatch) -> Result<(), String> {
    let result = watch.watcher.shutdown_async().await;
    #[cfg(test)]
    let result = {
        *shared.watch_test.ingress.lock().unwrap() = None;
        match shared.watch_test.fail_cleanup.lock().unwrap().take() {
            Some(detail) => result.and(Err(detail)),
            None => result,
        }
    };
    #[cfg(not(test))]
    let _ = shared;
    drop(watch);
    result
}

/// The next notification. Under test a gate can hold it after receipt, so a
/// staged burst is fully queued before the drain runs.
async fn next_event(shared: &Shared, watch: &mut ArmedWatch) -> Option<WatcherEvent> {
    let event = watch.events.recv().await;
    #[cfg(test)]
    {
        let mut gate = shared.watch_test.event_gate.subscribe();
        let _ = gate.wait_for(|open| *open).await;
    }
    #[cfg(not(test))]
    let _ = shared;
    event
}

/// After the host loop is gone: close admission and give every retained
/// request that has no outcome a terminal one. Runs after runtime drop, so no
/// other publisher remains.
fn fail_closed(shared: &Shared, failure: EngineError) {
    shared.status.store(HOST_FAILED, Ordering::Release);
    shared.shutdown.fetch_max(2, Ordering::AcqRel);
    // Cleanup only; poison is kept and reported, never cleared.
    let registry = shared
        .registry
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (id, cell) in &registry.requests {
        if cell.phase.load(Ordering::Acquire) != TERMINAL {
            cell.publish(*id, WorkResult::Failed(failure.clone()));
        }
    }
}

struct Active {
    id: RequestId,
    cell: Arc<RequestCell>,
    /// An authorized launch, whose end is recorded.
    recorded: bool,
    task: tokio::task::JoinHandle<WorkResult>,
}

async fn run_host(
    shared: Arc<Shared>,
    evidence: &EvidenceSlot,
    mut receiver: mpsc::Receiver<Request>,
) -> Result<(), EngineError> {
    let mut active: Option<Active> = None;
    // Work on the journal beside the active request. The slot's lock orders it.
    let mut saves = tokio::task::JoinSet::new();
    let mut retry: Option<tokio::task::AbortHandle> = None;
    loop {
        // One attempt at a time, or a locked journal gathers blocked threads.
        if retry.as_ref().is_none_or(|retry| retry.is_finished())
            && shared.retry_evidence.swap(false, Ordering::AcqRel)
        {
            let (shared, evidence) = (shared.clone(), evidence.clone());
            retry = Some(saves.spawn_blocking(move || {
                let stopping = || shared.shutdown.load(Ordering::Acquire) != 0;
                with_evidence(&evidence, |evidence| evidence.retry(stopping));
            }));
        }
        let shutdown = shared.shutdown.load(Ordering::Acquire);
        if shutdown != 0 {
            receiver.close();
        }
        if shutdown == 2 {
            if let Some(active) = &active {
                active.cell.cancel();
            }
            while let Ok(request) = receiver.try_recv() {
                request.cell.cancel();
                request.cell.publish(request.id, WorkResult::Cancelled);
            }
        }
        // No early exit on an empty buffer: an admission can hold a permit it
        // has not pushed yet. recv() yields None only once the channel is
        // closed, empty and no permit is outstanding.
        let has_active = active.is_some();
        tokio::select! {
            biased;
            _ = shared.control.notified() => {}
            // A panic there fails the host closed, as any on this thread does.
            Some(saved) = saves.join_next() => saved.expect("evidence work completed"),
            result = async { (&mut active.as_mut().expect("active branch is enabled").task).await }, if has_active => {
                let completed = active.take().expect("tracked active work");
                // A panicked work task and a failed output supervisor (decision
                // 2) take the same fail-closed path.
                let failure = match result {
                    Ok(WorkResult::SupervisorFailed(failure)) => failure,
                    Ok(result) => {
                        completed.cell.publish(completed.id, result);
                        if completed.recorded {
                            let (observed_at, evidence) = (clock::now_millis(), evidence.clone());
                            saves.spawn_blocking(move || {
                                with_evidence(&evidence, |evidence| {
                                    evidence.finish(&completed.cell, &observed_at);
                                });
                            });
                        }
                        continue;
                    }
                    Err(error) => EngineError::WorkFailed(error.to_string()),
                };
                shared.status.store(HOST_FAILED, Ordering::Release);
                shared.shutdown.fetch_max(2, Ordering::AcqRel);
                completed.cell.publish(completed.id, WorkResult::Failed(failure.clone()));
                receiver.close();
                while let Some(request) = receiver.recv().await {
                    request.cell.publish(request.id, WorkResult::Failed(failure.clone()));
                }
                return Err(failure);
            }
            request = receiver.recv(), if !has_active => {
                match request {
                    Some(request) => {
                        if shared.shutdown.load(Ordering::Acquire) == 2 { request.cell.cancel(); }
                        if request.cell.phase.load(Ordering::Acquire) == CANCELLED_QUEUED {
                            request.cell.publish(request.id, WorkResult::Cancelled);
                        } else {
                            #[cfg(test)]
                            let launch_observed = match &request.work {
                                Work::Probe(Probe::BeforeDispatch { observed, gate, launch_observed, .. }) => {
                                    observed.send(()).unwrap();
                                    gate.wait();
                                    Some(launch_observed.clone())
                                }
                                _ => None,
                            };
                            let cell = request.cell.clone();
                            active = Some(Active {
                                id: request.id,
                                recorded: matches!(request.work, Work::Authorized(_)),
                                task: start_work(request.work, cell.clone(), evidence),
                                cell,
                            });
                            #[cfg(test)]
                            if let Some(launch_observed) = launch_observed { launch_observed.wait(); }
                        }
                    }
                    None => {
                        while let Some(saved) = saves.join_next().await {
                            saved.expect("evidence work completed");
                        }
                        return Ok(());
                    }
                }
            }
        }
    }
}

fn start_work(
    work: Work,
    cell: Arc<RequestCell>,
    evidence: &EvidenceSlot,
) -> tokio::task::JoinHandle<WorkResult> {
    match work {
        Work::Report(request) => {
            tokio::task::spawn_blocking(move || report_worker(&cell, &request, &|| {}))
        }
        // Async, so the supervisor keeps the host runtime context throughout.
        Work::Process(work) => tokio::spawn(async move { run_process(work, &cell).await }),
        Work::Authorized(work) => {
            let AuthorizedWork {
                operation,
                action,
                process,
            } = *work;
            let evidence = evidence.clone();
            tokio::spawn(async move {
                // Still queued meanwhile: a cancel now prevents the launch.
                let admitted = cell.clone();
                let start = tokio::task::spawn_blocking(move || {
                    with_evidence(&evidence, |evidence| {
                        evidence.admit(&operation, &action, &admitted)
                    })
                });
                match start.await.expect("saving the start completed") {
                    Ok(()) => run_process(process, &cell).await,
                    // Dropping `process` drops its delivery sender.
                    Err(error) => WorkResult::Failed(error),
                }
            })
        }
        #[cfg(test)]
        Work::Probe(probe) => start_probe(probe, cell),
    }
}

/// Launch, unless a cancel came first.
async fn run_process(work: ProcessWork, cell: &RequestCell) -> WorkResult {
    if !cell.begin() {
        // Dropping `work` drops its delivery sender: nothing launched.
        return WorkResult::Cancelled;
    }
    match work.run(&cell.stop).await {
        Ok((terminal, facts)) => WorkResult::Process { terminal, facts },
        Err(error) => WorkResult::SupervisorFailed(error),
    }
}

/// The one report-scan worker, for production work and the gated test probe
/// alike. D-2: each cancellation check is the request cell's own phase.
/// D-3: a cancelled scan's result, which the host publishes only after this
/// worker returned and its JoinHandle completed. `before_check` runs before
/// every check; production passes a no-op.
fn report_worker(
    cell: &RequestCell,
    request: &ReportRequest,
    before_check: &dyn Fn(),
) -> WorkResult {
    if !cell.begin() {
        return WorkResult::Cancelled;
    }
    let cancelled = || {
        before_check();
        cell.phase.load(Ordering::Acquire) == CANCELLED_RUNNING
    };
    match ReportService::generate_cancellable(request, &cancelled) {
        Ok(report) => WorkResult::Report(Box::new(report)),
        Err(ScanCancelled) => WorkResult::CancelledWhileRunning,
    }
}

#[cfg(test)]
enum Probe {
    Timer,
    Io(std::path::PathBuf),
    Blocking {
        started: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
    },
    BeforeDispatch {
        observed: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
        launch_observed: Arc<TestGate>,
        effects: Arc<std::sync::atomic::AtomicUsize>,
    },
    Panic,
    /// Pauses admission while it holds a queue permit, before the push.
    PausedAdmission {
        reached: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
    },
    /// Pauses the host's publish after the terminal phase swap.
    PausedPublish {
        reached: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
    },
    /// Panics on the host thread itself, as a refused spawn_blocking does.
    HostPanic,
    /// A real report scan through the production `report_worker`, whose
    /// first cancellation check signals `started` and blocks on `gate`.
    /// `calls` counts checks; `exited` is set once the worker returned, as
    /// its last step.
    GatedReport {
        request: Box<ReportRequest>,
        started: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
        calls: Arc<std::sync::atomic::AtomicUsize>,
        exited: Arc<std::sync::atomic::AtomicBool>,
    },
    /// Starts blocking work held on `gate`, then panics on the host thread
    /// while it still runs; `exited` is that work's last step.
    HostPanicAfterBlocking {
        started: std_mpsc::Sender<()>,
        gate: Arc<TestGate>,
        exited: Arc<std::sync::atomic::AtomicBool>,
        /// When set, the held work's last step records whether this profile
        /// was still owned (its reacquire refused) while the work ran.
        owned_at_exit: Option<(
            crate::engine::profile::ProfilePaths,
            Arc<std::sync::atomic::AtomicBool>,
        )>,
    },
}

/// Test-only handles on the source watch supervisor.
#[cfg(test)]
struct WatchTest {
    /// The armed watch's own event sender, cleared at teardown.
    ingress: Mutex<Option<mpsc::Sender<WatcherEvent>>>,
    /// Fails the next arm attempt with this detail, without arming.
    fail_arm: Mutex<Option<String>>,
    /// Replaces the next armed watch's receiver with a closed one.
    close_events: std::sync::atomic::AtomicBool,
    /// Fails the next teardown, after its real shutdown_async, with this.
    fail_cleanup: Mutex<Option<String>>,
    /// Arm attempts, failed ones included.
    arms: std::sync::atomic::AtomicUsize,
    /// While false, a received event waits before its drain.
    event_gate: watch::Sender<bool>,
}

#[cfg(test)]
impl WatchTest {
    fn new() -> Self {
        Self {
            ingress: Mutex::new(None),
            fail_arm: Mutex::new(None),
            close_events: std::sync::atomic::AtomicBool::new(false),
            fail_cleanup: Mutex::new(None),
            arms: std::sync::atomic::AtomicUsize::new(0),
            event_gate: watch::channel(true).0,
        }
    }
}

#[cfg(test)]
struct TestGate {
    released: Mutex<bool>,
    condition: std::sync::Condvar,
}

#[cfg(test)]
impl TestGate {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            released: Mutex::new(false),
            condition: std::sync::Condvar::new(),
        })
    }
    fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.condition.notify_all();
    }
    fn wait(&self) {
        let mut released = self.released.lock().unwrap();
        while !*released {
            released = self.condition.wait(released).unwrap();
        }
    }
}

#[cfg(test)]
fn start_probe(probe: Probe, cell: Arc<RequestCell>) -> tokio::task::JoinHandle<WorkResult> {
    match probe {
        Probe::Timer => tokio::spawn(async move {
            if !cell.begin() {
                return WorkResult::Cancelled;
            }
            assert_eq!(
                tokio::runtime::Handle::current().runtime_flavor(),
                tokio::runtime::RuntimeFlavor::MultiThread
            );
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            WorkResult::Probe("timer")
        }),
        Probe::Io(executable) => tokio::spawn(async move {
            if !cell.begin() {
                return WorkResult::Cancelled;
            }
            let output = tokio::process::Command::new(executable)
                .arg("--list")
                .stdout(std::process::Stdio::piped())
                .output()
                .await
                .unwrap();
            assert!(output.status.success());
            assert!(!output.stdout.is_empty());
            WorkResult::Probe("piped-io")
        }),
        Probe::Blocking { started, gate } => tokio::task::spawn_blocking(move || {
            if !cell.begin() {
                return WorkResult::Cancelled;
            }
            started.send(()).unwrap();
            gate.wait();
            WorkResult::Probe("blocking")
        }),
        Probe::BeforeDispatch {
            launch_observed,
            effects,
            ..
        } => tokio::task::spawn_blocking(move || {
            if !cell.begin() {
                launch_observed.release();
                return WorkResult::Cancelled;
            }
            effects.fetch_add(1, Ordering::SeqCst);
            launch_observed.release();
            WorkResult::Probe("prelaunch-side-effect")
        }),
        Probe::Panic => tokio::task::spawn_blocking(move || {
            if !cell.begin() {
                return WorkResult::Cancelled;
            }
            panic!("controlled engine work panic");
        }),
        Probe::PausedAdmission { .. } => tokio::spawn(async move {
            if !cell.begin() {
                return WorkResult::Cancelled;
            }
            WorkResult::Probe("paused-admission")
        }),
        Probe::PausedPublish { reached, gate } => tokio::task::spawn_blocking(move || {
            if !cell.begin() {
                return WorkResult::Cancelled;
            }
            WorkResult::PausedPublish { reached, gate }
        }),
        Probe::HostPanic => panic!("controlled engine host-thread panic"),
        Probe::GatedReport {
            request,
            started,
            gate,
            calls,
            exited,
        } => tokio::task::spawn_blocking(move || {
            let result = report_worker(&cell, &request, &|| {
                if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                    started.send(()).unwrap();
                    gate.wait();
                }
            });
            exited.store(true, Ordering::SeqCst);
            result
        }),
        Probe::HostPanicAfterBlocking {
            started,
            gate,
            exited,
            owned_at_exit,
        } => {
            // Detached handle, still tracked by the runtime's blocking pool.
            drop(tokio::task::spawn_blocking(move || {
                started.send(()).unwrap();
                gate.wait();
                if let Some((paths, owned)) = owned_at_exit {
                    let refused = crate::engine::profile::ProfileOwner::acquire(paths).is_err();
                    owned.store(refused, Ordering::SeqCst);
                }
                exited.store(true, Ordering::SeqCst);
            }));
            panic!("controlled engine host-thread panic with blocking work held");
        }
    }
}

// Shared test support, declared at file level so each path is relative to
// this file's directory on every platform (an inline module's `#[path]` would
// pass through a `runtime/tests/` directory that does not exist).
#[cfg(test)]
#[path = "../../tests/support/fixture_dir.rs"]
mod fixture_dir;
#[cfg(all(test, windows))]
#[path = "../../tests/support/windows_process.rs"]
mod windows_process;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::operations::JournalError;
    use futures_util::FutureExt;
    use std::future::Future;
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::Duration;

    struct ThreadWake(thread::Thread);

    impl Wake for ThreadWake {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    fn block_on<T>(future: impl Future<Output = T>) -> T {
        let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
        let mut context = Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => thread::park(),
            }
        }
    }

    struct GateOwner(Arc<TestGate>);

    impl Drop for GateOwner {
        fn drop(&mut self) {
            self.0.release();
        }
    }

    fn held(client: &EngineClient) -> (ReportTicket, GateOwner) {
        let gate = GateOwner(TestGate::new());
        let (started, observed) = std_mpsc::channel();
        let ticket = client
            .submit(Work::Probe(Probe::Blocking {
                started,
                gate: gate.0.clone(),
            }))
            .unwrap();
        observed
            .recv_timeout(Duration::from_secs(10))
            .expect("blocking work actually started");
        (ticket, gate)
    }

    #[test]
    fn persistent_multithread_runtime_drives_real_timer_and_piped_process_io() {
        let (host, client) = EngineHost::start().unwrap();
        assert_ne!(
            host.worker.as_ref().unwrap().thread().id(),
            thread::current().id()
        );
        let timer = client.submit(Work::Probe(Probe::Timer)).unwrap();
        assert!(matches!(
            &block_on(timer.wait()).unwrap().completion,
            ReportCompletion::Probe { kind: "timer", .. }
        ));
        let io = client
            .submit(Work::Probe(Probe::Io(std::env::current_exe().unwrap())))
            .unwrap();
        assert!(matches!(
            &block_on(io.wait()).unwrap().completion,
            ReportCompletion::Probe {
                kind: "piped-io",
                ..
            }
        ));
        block_on(host.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    /// The dequeue-to-begin window: a cancel that lands after the host's own
    /// CANCELLED_QUEUED check must still stop process work before launch, and
    /// drop the stream delivery. The spec names a launchable program, so only
    /// the begin() guard keeps it from running.
    #[test]
    fn process_work_cancelled_before_begin_never_launches() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let cwd = std::env::temp_dir();
        let spec = ProgramSpec::resolve(
            &std::env::current_exe().unwrap(),
            vec!["--list".into()],
            &cwd,
            vec![],
        )
        .unwrap();
        let (work, output) = ProcessWork::new(spec, Duration::from_secs(30), OutputProtocol::Text);
        let (sender, _receiver) = watch::channel(None);
        let cell = Arc::new(RequestCell::new(sender));
        assert_eq!(cell.cancel(), Cancellation::PreventedLaunch);
        // start_work spawns, so it runs inside the runtime context.
        let result = runtime
            .block_on(async {
                let no_evidence = EvidenceSlot::default();
                start_work(Work::Process(work), cell.clone(), &no_evidence).await
            })
            .unwrap();
        assert!(matches!(result, WorkResult::Cancelled));
        assert!(block_on(output.streams()).is_none(), "nothing was launched");
        assert_eq!(cell.phase(), RequestPhase::Cancelling);
    }

    /// D-3: a cancel that lands while the root is exiting on its own records
    /// the request but never turns the observed exit into a stop.
    #[test]
    fn a_cancel_racing_a_natural_exit_keeps_exited() {
        let (sender, receiver) = watch::channel(None);
        let cell = RequestCell::new(sender);
        assert!(cell.begin());
        assert_eq!(cell.cancel(), Cancellation::RequestedForStartedWork);
        let id = RequestId(1);
        cell.publish(
            id,
            WorkResult::Process {
                terminal: ProcessTerminal::Exited { code: Some(0) },
                facts: None,
            },
        );
        let outcome = receiver.borrow().clone().expect("published");
        assert!(matches!(
            outcome.completion,
            ReportCompletion::Process {
                terminal: ProcessTerminal::Exited { code: Some(0) },
                cancellation_requested: true,
                ..
            }
        ));
    }

    #[test]
    fn prelaunch_cancellation_skips_work_and_release_requires_terminal() {
        let (host, client) = EngineHost::start().unwrap();
        let (first, gate) = held(&client);
        let second_gate = GateOwner(TestGate::new());
        let (started, observed) = std_mpsc::channel();
        let second = client
            .submit(Work::Probe(Probe::Blocking {
                started,
                gate: second_gate.0.clone(),
            }))
            .unwrap();
        let id = second.id();
        assert_eq!(client.release(id), Err(EngineError::NotTerminal(id)));
        assert_eq!(second.cancel(), Cancellation::PreventedLaunch);
        gate.0.release();
        block_on(first.wait()).unwrap();
        assert!(matches!(
            &block_on(second.wait()).unwrap().completion,
            ReportCompletion::CancelledBeforeStart
        ));
        assert!(
            observed.try_recv().is_err(),
            "cancelled queued work must not start"
        );
        block_on(host.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
        assert_eq!(
            observed.try_recv(),
            Err(std_mpsc::TryRecvError::Disconnected)
        );
        client.release(id).unwrap();
    }

    #[test]
    fn global_cancel_after_dequeue_before_dispatch_prevents_launch() {
        let (host, client) = EngineHost::start().unwrap();
        let gate = GateOwner(TestGate::new());
        let (observed, dequeued) = std_mpsc::channel();
        let effects = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let ticket = client
            .submit(Work::Probe(Probe::BeforeDispatch {
                observed,
                gate: gate.0.clone(),
                launch_observed: TestGate::new(),
                effects: effects.clone(),
            }))
            .unwrap();
        dequeued
            .recv_timeout(Duration::from_secs(10))
            .expect("host paused after its Cancel check");
        let stopped = client.request_shutdown(ShutdownChoice::Cancel);
        gate.0.release();
        let outcome = block_on(ticket.wait()).unwrap();
        block_on(stopped.wait()).unwrap();
        host.join().unwrap();
        assert_eq!(
            effects.load(Ordering::SeqCst),
            0,
            "global Cancel returned before any launch side effect"
        );
        assert!(matches!(
            &outcome.completion,
            ReportCompletion::CancelledBeforeStart
        ));
    }

    #[test]
    fn lost_observer_has_recoverable_immutable_outcome_and_bounded_retention() {
        let (host, client) = EngineHost::start().unwrap();
        let (ticket, gate) = held(&client);
        let id = ticket.id();
        drop(ticket);
        assert!(client.outcome(id).unwrap().is_none());
        let recovered = client.observe(id).unwrap();
        gate.0.release();
        let outcome = block_on(recovered.wait()).unwrap();
        let retained = client.outcome(id).unwrap().unwrap();
        assert!(Arc::ptr_eq(&outcome, &retained));
        assert!(matches!(
            &outcome.completion,
            ReportCompletion::Probe {
                kind: "blocking",
                cancellation_requested: false
            }
        ));
        for _ in 1..MAX_RETAINED_REQUESTS {
            let ticket = client.submit(Work::Probe(Probe::Timer)).unwrap();
            block_on(ticket.wait()).unwrap();
        }
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Busy)
        ));
        client.release(id).unwrap();
        assert!(
            matches!(client.outcome(id), Err(EngineError::UnknownRequest(found)) if found == id)
        );
        let replacement = client.submit(Work::Probe(Probe::Timer)).unwrap();
        assert_ne!(replacement.id(), id);
        block_on(replacement.wait()).unwrap();
        block_on(host.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
        assert!(matches!(
            &retained.completion,
            ReportCompletion::Probe {
                kind: "blocking",
                ..
            }
        ));
    }

    #[test]
    fn saturated_ordinary_budget_cannot_starve_cancel_or_escalated_shutdown() {
        let (host, client) = EngineHost::start().unwrap();
        let (started, gate) = held(&client);
        let started_id = started.id();
        let mut queued_ids = Vec::new();
        for _ in 1..MAX_RETAINED_REQUESTS {
            let queued = client.submit(Work::Probe(Probe::Timer)).unwrap();
            queued_ids.push(queued.id());
            drop(queued);
        }
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Busy)
        ));
        assert_eq!(
            client.cancel(started_id).unwrap(),
            Cancellation::RequestedForStartedWork
        );
        let wait = client.request_shutdown(ShutdownChoice::Wait);
        assert!(wait.wait().now_or_never().is_none());
        let cancel = client.request_shutdown(ShutdownChoice::Cancel);
        assert!(
            cancel.wait().now_or_never().is_none(),
            "a dropped wait future is not cleanup proof"
        );
        client.request_shutdown(ShutdownChoice::Wait);
        assert_eq!(client.shared.shutdown.load(Ordering::Acquire), 2);
        drop(started);
        assert!(client.outcome(started_id).unwrap().is_none());
        gate.0.release();
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
        assert!(matches!(
            &client.outcome(started_id).unwrap().unwrap().completion,
            ReportCompletion::Probe {
                kind: "blocking",
                cancellation_requested: true
            }
        ));
        for id in queued_ids {
            assert!(matches!(
                &client.outcome(id).unwrap().unwrap().completion,
                ReportCompletion::CancelledBeforeStart
            ));
        }
    }

    #[test]
    fn wait_shutdown_drains_accepted_work_and_repeated_acknowledgments_are_stable() {
        let (host, client) = EngineHost::start().unwrap();
        let (first, gate) = held(&client);
        let second = client.submit(Work::Probe(Probe::Timer)).unwrap();
        assert!(host
            .request_shutdown(ShutdownChoice::Wait)
            .wait()
            .now_or_never()
            .is_none());
        gate.0.release();
        block_on(first.wait()).unwrap();
        assert!(matches!(
            &block_on(second.wait()).unwrap().completion,
            ReportCompletion::Probe {
                kind: "timer",
                cancellation_requested: false
            }
        ));
        block_on(host.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        block_on(client.request_shutdown(ShutdownChoice::Cancel).wait()).unwrap();
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Stopped)
        ));
    }

    #[test]
    fn work_panic_fails_closed_publishes_failures_and_never_reuses_host() {
        let (host, client) = EngineHost::start().unwrap();
        let (first, gate) = held(&client);
        let panicking = client.submit(Work::Probe(Probe::Panic)).unwrap();
        let queued = client.submit(Work::Probe(Probe::Timer)).unwrap();
        let cancelled = client.submit(Work::Probe(Probe::Timer)).unwrap();
        assert_eq!(cancelled.cancel(), Cancellation::PreventedLaunch);
        gate.0.release();
        block_on(first.wait()).unwrap();
        assert!(matches!(
            &block_on(panicking.wait()).unwrap().completion,
            ReportCompletion::Failed(EngineError::WorkFailed(_))
        ));
        assert!(matches!(
            &block_on(queued.wait()).unwrap().completion,
            ReportCompletion::Failed(EngineError::WorkFailed(_))
        ));
        // The caller was told PreventedLaunch; the fail-closed drain must not
        // contradict that answer.
        let cancelled_completion = &block_on(cancelled.wait()).unwrap().completion;
        assert!(
            matches!(cancelled_completion, ReportCompletion::CancelledBeforeStart),
            "cancelled queued request drained as {cancelled_completion:?}"
        );
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Stopped)
        ));
        assert!(matches!(
            block_on(client.request_shutdown(ShutdownChoice::Wait).wait()),
            Err(EngineError::WorkFailed(_))
        ));
        assert!(matches!(host.join(), Err(EngineError::WorkFailed(_))));
    }

    #[test]
    fn non_ui_host_drop_waits_instead_of_detaching_started_blocking_work() {
        let (host, client) = EngineHost::start().unwrap();
        let (ticket, gate) = held(&client);
        let id = ticket.id();
        drop(ticket);
        let (entered, observed_entry) = std_mpsc::channel();
        let (finished, observed_finish) = std_mpsc::channel();
        let outcome_client = client.clone();
        let dropping_thread = thread::spawn(move || {
            entered.send(()).unwrap();
            drop(host);
            // Read on the dropping thread at once: a detaching drop returns
            // before the host could publish the started work's outcome.
            let published = outcome_client.outcome(id).unwrap().is_some();
            finished.send(published).unwrap();
        });
        observed_entry
            .recv_timeout(Duration::from_secs(10))
            .unwrap();
        // A bounded wait, not a single poll: drop must still be blocked on the
        // started work after this interval, while its gate is held.
        assert_eq!(
            observed_finish.recv_timeout(Duration::from_millis(200)),
            Err(std_mpsc::RecvTimeoutError::Timeout),
            "drop returned while started blocking work was still held"
        );
        gate.0.release();
        let published = observed_finish
            .recv_timeout(Duration::from_secs(10))
            .unwrap();
        assert!(
            published,
            "drop returned before the started work's outcome was published"
        );
        dropping_thread.join().unwrap();
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        assert!(matches!(
            &client.outcome(id).unwrap().unwrap().completion,
            ReportCompletion::Probe {
                kind: "blocking",
                cancellation_requested: true
            }
        ));
    }

    #[test]
    fn poisoned_registry_shutdown_preserves_started_result_and_reports_failed_cleanup() {
        let (host, client) = EngineHost::start().unwrap();
        let (active, gate) = held(&client);
        let active_observer = client.observe(active.id()).unwrap();
        let queued_gate = TestGate::new();
        queued_gate.release();
        let (queued_started, observed_queued_start) = std_mpsc::channel();
        let queued = client
            .submit(Work::Probe(Probe::Blocking {
                started: queued_started,
                gate: queued_gate,
            }))
            .unwrap();
        let queued_observer = client.observe(queued.id()).unwrap();
        let shared = client.shared.clone();
        let poisoner = thread::spawn(move || {
            let _registry = shared.registry.lock().unwrap();
            panic!("controlled registry mutex poisoning");
        });
        assert!(poisoner.join().is_err());
        assert!(client.shared.registry.is_poisoned());

        // Existing owned tickets remain usable; poisoned registry lookups are
        // not a recovery mechanism and are deliberately not used here.
        let stopped = client.request_shutdown(ShutdownChoice::Cancel);
        assert!(stopped.wait().now_or_never().is_none());
        assert!(host
            .request_shutdown(ShutdownChoice::Wait)
            .wait()
            .now_or_never()
            .is_none());
        assert!(active.outcome.borrow().is_none());
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Stopped)
        ));
        gate.0.release();
        let active_outcome = block_on(active.wait()).unwrap();
        let queued_outcome = block_on(queued.wait()).unwrap();
        assert_eq!(
            block_on(client.request_shutdown(ShutdownChoice::Wait).wait()),
            Err(EngineError::StatePoisoned)
        );
        assert_eq!(host.join(), Err(EngineError::StatePoisoned));
        assert!(matches!(
            &active_outcome.completion,
            ReportCompletion::Probe {
                kind: "blocking",
                cancellation_requested: true
            }
        ));
        assert!(matches!(
            &queued_outcome.completion,
            ReportCompletion::CancelledBeforeStart
        ));
        assert!(Arc::ptr_eq(
            &active_outcome,
            &block_on(active_observer.wait()).unwrap()
        ));
        assert!(Arc::ptr_eq(
            &queued_outcome,
            &block_on(queued_observer.wait()).unwrap()
        ));
        assert_eq!(
            observed_queued_start.try_recv(),
            Err(std_mpsc::TryRecvError::Disconnected)
        );
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Stopped)
        ));
    }

    #[test]
    fn concurrent_cloned_admission_and_global_cancel_preserve_bounded_owned_outcomes() {
        const SUBMITTERS: usize = 8;
        const ATTEMPTS: usize = 8;
        let (host, client) = EngineHost::start().unwrap();
        let (active, gate) = held(&client);
        // Ensure this scenario always has queued work, even if Cancel wins
        // every concurrently scheduled admission attempt.
        let mut accepted = vec![client.submit(Work::Probe(Probe::Timer)).unwrap()];
        let start = Arc::new(std::sync::Barrier::new(SUBMITTERS + 2));
        let mut submitters = Vec::new();
        for _ in 0..SUBMITTERS {
            let client = client.clone();
            let start = start.clone();
            submitters.push(thread::spawn(move || {
                start.wait();
                (0..ATTEMPTS)
                    .map(|_| client.submit(Work::Probe(Probe::Timer)))
                    .collect::<Vec<_>>()
            }));
        }
        let (cancel_returned, observed_cancel_return) = std_mpsc::channel();
        let cancelling_client = client.clone();
        let cancel_start = start.clone();
        let canceller = thread::spawn(move || {
            cancel_start.wait();
            let stopped = cancelling_client.request_shutdown(ShutdownChoice::Cancel);
            cancel_returned.send(()).unwrap();
            stopped
        });
        start.wait();
        observed_cancel_return
            .recv_timeout(Duration::from_secs(10))
            .expect("global Cancel returned independently of ordinary saturation");
        let stopped = canceller.join().unwrap();
        let admission_results = submitters
            .into_iter()
            .flat_map(|submitter| submitter.join().unwrap())
            .collect::<Vec<_>>();
        for result in admission_results {
            match result {
                Ok(ticket) => accepted.push(ticket),
                Err(EngineError::Busy | EngineError::ShuttingDown | EngineError::Stopped) => {}
                Err(error) => panic!("unexpected admission outcome: {error}"),
            }
        }
        let mut ids = std::collections::BTreeSet::new();
        assert!(ids.insert(active.id()));
        for ticket in &accepted {
            assert!(ids.insert(ticket.id()), "accepted IDs must remain unique");
        }
        assert!(ids.len() <= MAX_RETAINED_REQUESTS);
        assert_eq!(
            client.shared.registry.lock().unwrap().requests.len(),
            ids.len()
        );
        for _ in 0..ATTEMPTS {
            assert!(matches!(
                client.submit(Work::Probe(Probe::Timer)),
                Err(EngineError::ShuttingDown | EngineError::Stopped)
            ));
        }
        assert!(stopped.wait().now_or_never().is_none());
        assert!(active.outcome.borrow().is_none());
        gate.0.release();
        let active_outcome = block_on(active.wait()).unwrap();
        let mut queued_outcomes = Vec::new();
        for ticket in accepted {
            queued_outcomes.push(block_on(ticket.wait()).unwrap());
        }
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
        assert!(matches!(
            &active_outcome.completion,
            ReportCompletion::Probe {
                kind: "blocking",
                cancellation_requested: true
            }
        ));
        for outcome in queued_outcomes {
            assert!(matches!(
                &outcome.completion,
                ReportCompletion::CancelledBeforeStart
            ));
            assert!(Arc::ptr_eq(
                &outcome,
                &client.outcome(outcome.request_id).unwrap().unwrap()
            ));
        }
    }

    #[test]
    fn shutdown_never_strands_an_admission_that_holds_a_queue_permit() {
        let (host, client) = EngineHost::start().unwrap();
        let gate = GateOwner(TestGate::new());
        let (reached, observed) = std_mpsc::channel();
        let submitter_client = client.clone();
        let submit_gate = gate.0.clone();
        let submitter = thread::spawn(move || {
            submitter_client.submit(Work::Probe(Probe::PausedAdmission {
                reached,
                gate: submit_gate,
            }))
        });
        observed
            .recv_timeout(Duration::from_secs(10))
            .expect("admission paused while holding its queue permit");
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        // Bounded observation window: the host must still be running while an
        // admission that passed every check holds a permit.
        let deadline = std::time::Instant::now() + Duration::from_millis(300);
        while std::time::Instant::now() < deadline && client.shared.stopped.borrow().is_none() {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            client.shared.stopped.borrow().is_none(),
            "host stopped while an admitted request still held a queue permit"
        );
        gate.0.release();
        let ticket = submitter
            .join()
            .unwrap()
            .unwrap_or_else(|error| panic!("admission passed its checks: {error}"));
        let id = ticket.id();
        let outcome = block_on(ticket.wait());
        assert!(
            matches!(
                outcome.as_deref().map(|outcome| &outcome.completion),
                Ok(ReportCompletion::Probe {
                    kind: "paused-admission",
                    cancellation_requested: false
                })
            ),
            "accepted request got {:?}",
            outcome.as_ref().map(|outcome| &outcome.completion)
        );
        block_on(stopped.wait()).unwrap();
        host.join().unwrap();
        client.release(id).unwrap();
    }

    #[test]
    fn registry_contention_alone_is_never_reported_as_busy() {
        let (host, client) = EngineHost::start().unwrap();
        let (held_sender, held_observed) = std_mpsc::channel();
        let (unlock, unlock_observed) = std_mpsc::channel::<()>();
        let shared = client.shared.clone();
        let holder = thread::spawn(move || {
            let registry = shared.registry.lock().unwrap();
            held_sender.send(()).unwrap();
            unlock_observed.recv().unwrap();
            drop(registry);
        });
        held_observed
            .recv_timeout(Duration::from_secs(10))
            .expect("registry briefly held by a concurrent operation");
        let (answered, answer) = std_mpsc::channel();
        let submitter_client = client.clone();
        let submitter = thread::spawn(move || {
            answered
                .send(submitter_client.submit(Work::Probe(Probe::Timer)))
                .unwrap();
        });
        // 0 of MAX_RETAINED_REQUESTS slots are used; only the lock is contended.
        if let Ok(early) = answer.recv_timeout(Duration::from_millis(200)) {
            panic!(
                "admission answered during a short critical section: {:?}",
                early.map(|ticket| ticket.id())
            );
        }
        unlock.send(()).unwrap();
        holder.join().unwrap();
        let ticket = answer
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .unwrap_or_else(|error| panic!("admission below budget: {error}"));
        submitter.join().unwrap();
        block_on(ticket.wait()).unwrap();
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    #[test]
    fn already_terminal_cancellation_implies_a_readable_releasable_outcome() {
        let (host, client) = EngineHost::start().unwrap();
        let gate = GateOwner(TestGate::new());
        let (reached, observed) = std_mpsc::channel();
        let ticket = client
            .submit(Work::Probe(Probe::PausedPublish {
                reached,
                gate: gate.0.clone(),
            }))
            .unwrap();
        let id = ticket.id();
        observed
            .recv_timeout(Duration::from_secs(10))
            .expect("host paused between the terminal phase and its outcome");
        let (answered, answer) = std_mpsc::channel();
        let cancelling_client = client.clone();
        let canceller = thread::spawn(move || {
            let cancellation = cancelling_client.cancel(id).unwrap();
            let readable = cancelling_client.outcome(id).unwrap().is_some();
            answered.send((cancellation, readable)).unwrap();
            cancelling_client.release(id)
        });
        let early = answer.recv_timeout(Duration::from_millis(200)).ok();
        gate.0.release();
        let (cancellation, readable) =
            early.unwrap_or_else(|| answer.recv_timeout(Duration::from_secs(10)).unwrap());
        assert_eq!(cancellation, Cancellation::AlreadyTerminal);
        assert!(
            readable,
            "cancel answered AlreadyTerminal while outcome() was still None"
        );
        assert_eq!(canceller.join().unwrap(), Ok(()));
        assert!(matches!(
            &block_on(ticket.wait()).unwrap().completion,
            ReportCompletion::Probe {
                kind: "paused-publish",
                cancellation_requested: false
            }
        ));
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    #[test]
    fn wait_shutdown_of_a_poisoned_registry_reports_state_poisoned() {
        let (host, client) = EngineHost::start().unwrap();
        let shared = client.shared.clone();
        let poisoner = thread::spawn(move || {
            let _registry = shared.registry.lock().unwrap();
            panic!("controlled registry mutex poisoning");
        });
        assert!(poisoner.join().is_err());
        assert!(client.shared.registry.is_poisoned());
        // Wait only: no Cancel sweep runs before the stop result is published.
        let stopped = host.request_shutdown(ShutdownChoice::Wait);
        assert_eq!(block_on(stopped.wait()), Err(EngineError::StatePoisoned));
        assert_eq!(host.join(), Err(EngineError::StatePoisoned));
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Stopped)
        ));
    }

    #[test]
    fn host_thread_panic_fails_closed_for_every_retained_request() {
        let (host, client) = EngineHost::start().unwrap();
        let (first, gate) = held(&client);
        let first_id = first.id();
        let panicking = client.submit(Work::Probe(Probe::HostPanic)).unwrap();
        let queued = client.submit(Work::Probe(Probe::Timer)).unwrap();
        let cancelled = client.submit(Work::Probe(Probe::Timer)).unwrap();
        assert_eq!(cancelled.cancel(), Cancellation::PreventedLaunch);
        let ids = [panicking.id(), queued.id(), cancelled.id()];
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        gate.0.release();
        block_on(first.wait()).unwrap();
        for (name, ticket) in [("panicking", panicking), ("queued", queued)] {
            let outcome = block_on(ticket.wait());
            assert!(
                matches!(
                    outcome.as_deref().map(|outcome| &outcome.completion),
                    Ok(ReportCompletion::Failed(EngineError::HostPanicked))
                ),
                "{name} request got {:?}",
                outcome.as_ref().map(|outcome| &outcome.completion)
            );
        }
        let cancelled_outcome = block_on(cancelled.wait());
        assert!(
            matches!(
                cancelled_outcome
                    .as_deref()
                    .map(|outcome| &outcome.completion),
                Ok(ReportCompletion::CancelledBeforeStart)
            ),
            "cancelled request got {:?}",
            cancelled_outcome
                .as_ref()
                .map(|outcome| &outcome.completion)
        );
        assert_eq!(block_on(stopped.wait()), Err(EngineError::HostPanicked));
        assert_eq!(
            client.shared.status.load(Ordering::Acquire),
            HOST_FAILED,
            "a host-thread panic must not leave the host marked running"
        );
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Stopped)
        ));
        assert_eq!(host.join(), Err(EngineError::HostPanicked));
        for id in std::iter::once(first_id).chain(ids) {
            assert_eq!(client.release(id), Ok(()), "request {id} is releasable");
        }
    }

    /// The dequeue-to-begin window on the report arm: a cancel that lands
    /// before begin() must stop the scan before its first check, so a request
    /// already answered PreventedLaunch never runs or publishes a report.
    #[test]
    fn report_work_cancelled_before_begin_never_scans() {
        let temp = tempfile::tempdir().unwrap();
        let (sender, _receiver) = watch::channel(None);
        let cell = RequestCell::new(sender);
        assert_eq!(cell.cancel(), Cancellation::PreventedLaunch);
        let checks = std::sync::atomic::AtomicUsize::new(0);
        let result = report_worker(&cell, &fixture_request(temp.path()), &|| {
            checks.fetch_add(1, Ordering::SeqCst);
        });
        assert!(matches!(result, WorkResult::Cancelled));
        assert_eq!(checks.load(Ordering::SeqCst), 0, "no scan check ran");
        assert_eq!(cell.phase(), RequestPhase::Cancelling);
    }

    fn fixture_request(temp: &std::path::Path) -> ReportRequest {
        ReportRequest {
            catalog_root: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
            registry_path: temp.join("not-configured-registry.toml"),
            policy_path: temp.join("not-configured-policy.toml"),
            index_path: temp.join("never-created-index").join("legacy.sqlite"),
            report_types: vec![crate::models::report::ReportType::All],
            format: crate::models::report::OutputFormat::Json,
            workspace_filter: None,
            allow_empty_policy: false,
            producer: crate::headless::ReportProducer {
                name: "runtime-gated-scan".into(),
                version: "fixture".into(),
            },
        }
    }

    struct GatedScan {
        ticket: ReportTicket,
        gate: GateOwner,
        calls: Arc<std::sync::atomic::AtomicUsize>,
        exited: Arc<std::sync::atomic::AtomicBool>,
        _temp: tempfile::TempDir,
    }

    /// A real scan held inside its first cancellation check.
    fn gated_scan(client: &EngineClient) -> GatedScan {
        let temp = tempfile::tempdir().unwrap();
        let gate = GateOwner(TestGate::new());
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let exited = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (started, observed) = std_mpsc::channel();
        let ticket = client
            .submit(Work::Probe(Probe::GatedReport {
                request: Box::new(fixture_request(temp.path())),
                started,
                gate: gate.0.clone(),
                calls: calls.clone(),
                exited: exited.clone(),
            }))
            .unwrap();
        observed
            .recv_timeout(Duration::from_secs(10))
            .expect("scan reached its first cancellation check");
        GatedScan {
            ticket,
            gate,
            calls,
            exited,
            _temp: temp,
        }
    }

    /// D-3: cancelled while running is published only after the worker exits.
    #[test]
    fn cancelled_running_scan_publishes_only_after_its_worker_exits() {
        let (host, client) = EngineHost::start().unwrap();
        let scan = gated_scan(&client);
        let id = scan.ticket.id();
        assert_eq!(scan.ticket.cancel(), Cancellation::RequestedForStartedWork);
        assert_eq!(client.phase(id).unwrap(), RequestPhase::Cancelling);
        assert!(
            client.outcome(id).unwrap().is_none(),
            "published while the scan worker was still held"
        );
        assert!(!scan.exited.load(Ordering::SeqCst));
        scan.gate.0.release();
        let outcome = block_on(scan.ticket.wait()).unwrap();
        assert!(scan.exited.load(Ordering::SeqCst));
        assert!(matches!(
            &outcome.completion,
            ReportCompletion::CancelledWhileRunning
        ));
        assert_eq!(
            scan.calls.load(Ordering::SeqCst),
            1,
            "the scan stopped at the check that saw the cancel"
        );
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    /// D-3: a scan that passed its last check before the cancel keeps its report.
    #[test]
    fn a_scan_finished_before_the_cancel_keeps_its_report() {
        let temp = tempfile::tempdir().unwrap();
        let (sender, receiver) = watch::channel(None);
        let cell = RequestCell::new(sender);
        let result = report_worker(&cell, &fixture_request(temp.path()), &|| {});
        assert_eq!(cell.cancel(), Cancellation::RequestedForStartedWork);
        cell.publish(RequestId(1), result);
        let outcome = receiver.borrow().clone().expect("published");
        assert!(matches!(
            &outcome.completion,
            ReportCompletion::Report {
                cancellation_requested: true,
                ..
            }
        ));
    }

    #[test]
    fn saturated_cancel_shutdown_never_acks_before_worker_exit() {
        let (host, client) = EngineHost::start().unwrap();
        let scan = gated_scan(&client);
        let id = scan.ticket.id();
        let temp = tempfile::tempdir().unwrap();
        let mut queued = Vec::new();
        for _ in 1..MAX_RETAINED_REQUESTS {
            let ticket = client
                .submit(Work::Report(fixture_request(temp.path())))
                .unwrap();
            queued.push(ticket.id());
        }
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Busy)
        ));
        // An observer future polled mid-run and dropped loses nothing.
        assert!(client.observe(id).unwrap().wait().now_or_never().is_none());
        let stopped = client.request_shutdown(ShutdownChoice::Cancel);
        assert!(
            client
                .request_shutdown(ShutdownChoice::Cancel)
                .wait()
                .now_or_never()
                .is_none(),
            "acknowledged while the scan worker was held"
        );
        assert!(client.outcome(id).unwrap().is_none());
        drop(scan.ticket);
        scan.gate.0.release();
        block_on(stopped.wait()).unwrap();
        assert!(
            scan.exited.load(Ordering::SeqCst),
            "acknowledged before the scan worker exited"
        );
        assert_eq!(scan.calls.load(Ordering::SeqCst), 1);
        assert!(matches!(
            &client.outcome(id).unwrap().unwrap().completion,
            ReportCompletion::CancelledWhileRunning
        ));
        for queued_id in queued {
            assert!(matches!(
                &client.outcome(queued_id).unwrap().unwrap().completion,
                ReportCompletion::CancelledBeforeStart
            ));
        }
        host.join().unwrap();
    }

    /// The D-5 mapping on its own, including a close error after a host
    /// failure; the host-level test below drives it through the host thread.
    #[test]
    fn close_error_is_the_shutdown_result() {
        let journal = || JournalError::WorkerPanicked.to_string();
        assert_eq!(closed_result(Ok(()), Ok(())), Ok(()));
        assert_eq!(
            closed_result(Err(EngineError::HostPanicked), Ok(())),
            Err(EngineError::HostPanicked)
        );
        assert_eq!(
            closed_result(Ok(()), Err(journal())),
            Err(EngineError::EvidenceClose(journal()))
        );
        let Err(EngineError::EvidenceClose(text)) =
            closed_result(Err(EngineError::HostPanicked), Err(journal()))
        else {
            panic!("a close error after a host failure must stay the result");
        };
        assert!(text.contains(&journal()));
        assert!(text.contains(&EngineError::HostPanicked.to_string()));
    }

    /// D-5 and owner decision 4: a real controller whose journal writer
    /// really closes and releases the profile, with only the close result
    /// replaced by the test-only fault. That error is the acknowledged
    /// shutdown result and the join agrees, so a close that discards its
    /// error (for example by Drop) fails here.
    #[test]
    fn a_failing_evidence_close_is_the_host_shutdown_result() {
        use crate::engine::profile::{ProfileOwner, ProfilePaths};
        use crate::persistence::operations::{close_fault, OperationJournal};
        let (_temp, root) = crate::engine::profile::private_temp_dir();
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        let journal = close_fault::with_failing_close(|| OperationJournal::open(owner)).unwrap();
        let controller =
            EvidenceController::new(journal, "7b4e1c9a-2d6f-4a8e-9c3b-5f0d2e8a1b64").unwrap();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let expected = Err(EngineError::EvidenceClose(
            JournalError::Io(std::io::Error::other(close_fault::INJECTED)).to_string(),
        ));
        assert_eq!(
            block_on(client.request_shutdown(ShutdownChoice::Wait).wait()),
            expected
        );
        assert_eq!(host.join(), expected);
        // Only the result was faulted: the real close released the profile.
        ProfileOwner::acquire(paths).expect("profile released by the real close");
    }

    /// D-6: a host started without a controller holds none, so it has no
    /// journal or profile lock to open or close. The engine exposes no other
    /// signal of an open journal, and `start` is given no profile path.
    #[test]
    fn start_without_evidence_holds_no_controller() {
        let (host, client) = EngineHost::start().unwrap();
        assert!(
            host.evidence.lock().unwrap().is_none(),
            "start must not open a journal or take a controller"
        );
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    /// D-5 on the failure path: the controller is still closed explicitly, so
    /// the profile is free at the failed acknowledgment.
    #[test]
    fn failed_host_still_closes_its_evidence_controller() {
        use crate::engine::profile::{ProfileOwner, ProfilePaths};
        let (_temp, root) = crate::engine::profile::private_temp_dir();
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        let journal = crate::persistence::operations::OperationJournal::open(owner).unwrap();
        let controller =
            EvidenceController::new(journal, "a3c1d8e2-6f4b-4a7e-8d2c-1e9f0b3a5c77").unwrap();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let panicking = client.submit(Work::Probe(Probe::HostPanic)).unwrap();
        assert!(matches!(
            &block_on(panicking.wait()).unwrap().completion,
            ReportCompletion::Failed(EngineError::HostPanicked)
        ));
        assert_eq!(
            block_on(client.request_shutdown(ShutdownChoice::Wait).wait()),
            Err(EngineError::HostPanicked)
        );
        ProfileOwner::acquire(paths).expect("controller closed on the failure path");
        assert_eq!(host.join(), Err(EngineError::HostPanicked));
    }

    /// D-5: the acknowledgment follows the controller's close. Holding the
    /// slot holds the close; the bounded window only gives an early ack time
    /// to show, and the passing path never needs it.
    #[test]
    fn shutdown_ack_follows_the_evidence_close() {
        use crate::engine::profile::{ProfileOwner, ProfilePaths};
        let (_temp, root) = crate::engine::profile::private_temp_dir();
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        let journal = crate::persistence::operations::OperationJournal::open(owner).unwrap();
        let controller =
            EvidenceController::new(journal, "a3c1d8e2-6f4b-4a7e-8d2c-1e9f0b3a5c77").unwrap();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let held = host.evidence.lock().unwrap();
        assert!(
            held.is_some(),
            "start_with_evidence hands the host its controller"
        );
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        let (acknowledged, answer) = std_mpsc::channel();
        let waiter = thread::spawn(move || acknowledged.send(block_on(stopped.wait())).unwrap());
        assert_eq!(
            answer.recv_timeout(Duration::from_millis(200)),
            Err(std_mpsc::RecvTimeoutError::Timeout),
            "acknowledged before the evidence controller closed"
        );
        drop(held);
        assert_eq!(
            answer.recv_timeout(Duration::from_secs(10)).unwrap(),
            Ok(())
        );
        ProfileOwner::acquire(paths).expect("profile released at the acknowledgment");
        waiter.join().unwrap();
        host.join().unwrap();
    }

    /// D-5 on the panic path: the controller closes only after the runtime
    /// drop, so blocking work still running after a host panic sees the
    /// profile owned, and the profile is free at the acknowledgment. The
    /// window only gives an early close time to show; the passing path never
    /// needs it.
    #[test]
    fn host_panic_closes_evidence_only_after_blocking_work_exits() {
        use crate::engine::profile::{ProfileOwner, ProfilePaths};
        let (_temp, root) = crate::engine::profile::private_temp_dir();
        let paths = ProfilePaths::resolve(Some(&root)).unwrap();
        let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        let journal = crate::persistence::operations::OperationJournal::open(owner).unwrap();
        let controller =
            EvidenceController::new(journal, "5d2e8f1a-3b7c-4e9d-a6f0-2c8b1d4e7a93").unwrap();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let gate = GateOwner(TestGate::new());
        let exited = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let owned = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (started, observed) = std_mpsc::channel();
        let _panicking = client
            .submit(Work::Probe(Probe::HostPanicAfterBlocking {
                started,
                gate: gate.0.clone(),
                exited: exited.clone(),
                owned_at_exit: Some((paths.clone(), owned.clone())),
            }))
            .unwrap();
        observed
            .recv_timeout(Duration::from_secs(10))
            .expect("blocking work started before the host panic");
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        let (acknowledged, answer) = std_mpsc::channel();
        let waiter = thread::spawn(move || acknowledged.send(block_on(stopped.wait())).unwrap());
        assert_eq!(
            answer.recv_timeout(Duration::from_millis(200)),
            Err(std_mpsc::RecvTimeoutError::Timeout),
            "acknowledged while started blocking work was held"
        );
        gate.0.release();
        assert_eq!(
            answer.recv_timeout(Duration::from_secs(10)).unwrap(),
            Err(EngineError::HostPanicked)
        );
        assert!(exited.load(Ordering::SeqCst));
        assert!(
            owned.load(Ordering::SeqCst),
            "the controller closed before the blocking work exited"
        );
        ProfileOwner::acquire(paths).expect("profile released at the acknowledgment");
        waiter.join().unwrap();
        assert_eq!(host.join(), Err(EngineError::HostPanicked));
    }

    /// The acknowledgment follows the runtime drop, which waits for started
    /// blocking work even after a host panic. The bounded window only gives
    /// a non-waiting shutdown time to show; the passing path never needs it.
    #[test]
    fn host_panic_ack_waits_for_started_blocking_work() {
        let (host, client) = EngineHost::start().unwrap();
        let gate = GateOwner(TestGate::new());
        let exited = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (started, observed) = std_mpsc::channel();
        let _panicking = client
            .submit(Work::Probe(Probe::HostPanicAfterBlocking {
                started,
                gate: gate.0.clone(),
                exited: exited.clone(),
                owned_at_exit: None,
            }))
            .unwrap();
        observed
            .recv_timeout(Duration::from_secs(10))
            .expect("blocking work started before the host panic");
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        let (acknowledged, answer) = std_mpsc::channel();
        let exited_at_ack = exited.clone();
        let waiter = thread::spawn(move || {
            let result = block_on(stopped.wait());
            acknowledged
                .send((result, exited_at_ack.load(Ordering::SeqCst)))
                .unwrap();
        });
        let early = answer.recv_timeout(Duration::from_millis(200)).ok();
        gate.0.release();
        let (result, exited_at_ack) =
            early.unwrap_or_else(|| answer.recv_timeout(Duration::from_secs(10)).unwrap());
        assert!(
            exited_at_ack,
            "acknowledged before started blocking work returned"
        );
        assert_eq!(result, Err(EngineError::HostPanicked));
        waiter.join().unwrap();
        assert_eq!(host.join(), Err(EngineError::HostPanicked));
    }

    /// Decision 2: a failed output supervisor fails the host closed through
    /// the existing work-failure path, with a real launched helper whose
    /// descendant still runs. The failed request gets that path's single
    /// Failed outcome, never a process terminal, so no cleanup is claimed;
    /// cleanup is only what dropping the supervisor's child and Windows job
    /// does, and the OS view of the descendant is printed, not asserted.
    #[tokio::test]
    async fn supervisor_failure_fails_the_host_closed() {
        async fn within<T>(future: impl Future<Output = T>) -> T {
            tokio::time::timeout(Duration::from_secs(15), future)
                .await
                .expect("a bounded event")
        }
        let helper = fixture_dir::compiled_helper(
            "output-budget",
            "output-helper",
            "vfa_output_helper",
            include_str!("../../tests/support/process_helper.rs"),
        );
        let spec = |args: &[&str]| {
            ProgramSpec::resolve(
                &helper,
                args.iter().map(Into::into).collect(),
                helper.parent().unwrap(),
                vec![],
            )
            .unwrap()
        };
        const LONG: Duration = Duration::from_secs(60);
        let (host, client) = EngineHost::start().unwrap();
        let (finished, _) = client
            .start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text)
            .unwrap();
        let finished_id = finished.id();
        let finished = within(finished.wait()).await.unwrap();

        let trigger = Arc::new(Notify::new());
        let (mut work, output) = ProcessWork::new(
            spec(&["output-descendant", "30000", "30000", "shared", "text"]),
            LONG,
            OutputProtocol::Text,
        );
        work.fail_supervisor = Some(trigger.clone());
        let active = client.submit(Work::Process(work)).unwrap();
        let active_id = active.id();
        let (mut out, mut err) = within(output.streams()).await.expect("launched");
        #[cfg(windows)]
        let descendant = windows_process::open_reported_descendant(
            &mut err,
            crate::subprocess::bounded::OutputRecord::text,
        )
        .await;
        let record = within(out.recv()).await.expect("an open record stream");
        assert_eq!(record.text(), "descendant-started");
        let (queued, queued_output) = client
            .start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text)
            .unwrap();
        let (cancelled, cancelled_output) = client
            .start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text)
            .unwrap();
        assert_eq!(cancelled.cancel(), Cancellation::PreventedLaunch);

        trigger.notify_one();
        let failed = within(active.wait()).await.unwrap();
        assert!(
            matches!(
                &failed.completion,
                ReportCompletion::Failed(EngineError::WorkFailed(_))
            ),
            "the failed request got {:?}",
            failed.completion
        );
        assert!(matches!(
            client.start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text),
            Err(EngineError::Stopped)
        ));
        let queued_outcome = within(queued.wait()).await.unwrap();
        assert!(
            matches!(
                &queued_outcome.completion,
                ReportCompletion::Failed(EngineError::WorkFailed(_))
            ),
            "the queued request got {:?}",
            queued_outcome.completion
        );
        assert!(within(queued_output.streams()).await.is_none());
        let cancelled_outcome = within(cancelled.wait()).await.unwrap();
        assert!(
            matches!(
                &cancelled_outcome.completion,
                ReportCompletion::CancelledBeforeStart
            ),
            "the cancelled request got {:?}",
            cancelled_outcome.completion
        );
        assert!(within(cancelled_output.streams()).await.is_none());
        let acknowledged = within(client.request_shutdown(ShutdownChoice::Wait).wait()).await;
        assert!(
            matches!(acknowledged, Err(EngineError::WorkFailed(_))),
            "acknowledged {acknowledged:?}"
        );
        assert!(matches!(host.join(), Err(EngineError::WorkFailed(_))));

        // One outcome per request, and the earlier terminal one is kept.
        for _ in 0..2 {
            let observed = within(client.observe(active_id).unwrap().wait()).await;
            assert!(Arc::ptr_eq(&failed, &observed.unwrap()));
        }
        assert_eq!(
            client.cancel(active_id).unwrap(),
            Cancellation::AlreadyTerminal
        );
        assert!(Arc::ptr_eq(
            &finished,
            &client.outcome(finished_id).unwrap().unwrap()
        ));
        assert!(matches!(
            &finished.completion,
            ReportCompletion::Process {
                terminal: ProcessTerminal::Exited { code: Some(0) },
                ..
            }
        ));
        // The supervisor's stream senders ended with it.
        for receiver in [&mut out, &mut err] {
            while let Ok(_record) = receiver.try_recv() {}
            assert_eq!(
                receiver.try_recv().err(),
                Some(tokio::sync::mpsc::error::TryRecvError::Disconnected)
            );
        }
        // An observation only, sampled after the host join and the checks
        // above, not at the acknowledgment: the engine observed no kill, so
        // none is asserted.
        #[cfg(windows)]
        {
            let bound = crate::subprocess::windows::JOB_EMPTY_BOUND;
            let at_once = windows_process::exited_within(&descendant, Duration::ZERO);
            let within_bound = windows_process::exited_within(&descendant, bound);
            eprintln!(
                "decision 2 observation: descendant exited by the host join: {at_once}; \
                 within {bound:?}: {within_bound}"
            );
        }
    }

    // ── Source watch supervisor ──────────────────────────────────────────

    /// A minimal selectable checkout (package marker plus catalog/) and the
    /// context a session selected for it. The tag is only an engine key here.
    fn watch_checkout() -> (tempfile::TempDir, ContextTag) {
        let temp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(temp.path())
            .unwrap()
            .join("watched checkout");
        std::fs::create_dir_all(root.join("catalog")).unwrap();
        std::fs::write(
            root.join("package.json"),
            r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
        )
        .unwrap();
        let snapshot = crate::engine::session::SourceSession::new()
            .select(&root)
            .unwrap();
        (temp, snapshot.context().clone())
    }

    /// A bounded wait on a test-owned executor; the host never runs it.
    fn within<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(async {
                tokio::time::timeout(Duration::from_secs(10), future)
                    .await
                    .expect("a bounded observation")
            })
    }

    fn until(
        feed: &mut SourceFeed,
        wanted: impl Fn(&SourceWatchState) -> bool,
    ) -> SourceWatchState {
        within(async {
            loop {
                let state = feed.next().await.expect("the feed is open");
                if wanted(&state) {
                    return state;
                }
            }
        })
    }

    fn armed_for(context: &ContextTag) -> impl Fn(&SourceWatchState) -> bool + '_ {
        move |state| {
            state.status == SourceWatchStatus::Armed && state.context.as_ref() == Some(context)
        }
    }

    fn ingress(client: &EngineClient) -> mpsc::Sender<WatcherEvent> {
        client
            .shared
            .watch_test
            .ingress
            .lock()
            .unwrap()
            .clone()
            .expect("an armed watch publishes its ingress")
    }

    fn change() -> WatcherEvent {
        WatcherEvent::Catalog(std::path::PathBuf::from("catalog/agents.json"))
    }

    fn arms(client: &EngineClient) -> usize {
        client.shared.watch_test.arms.load(Ordering::SeqCst)
    }

    /// Drain a feed to its end and return the last value it showed.
    fn last_value(mut feed: SourceFeed) -> SourceWatchState {
        within(async {
            let mut last = None;
            while let Some(state) = feed.next().await {
                last = Some(state);
            }
            last.expect("the feed showed a value before it closed")
        })
    }

    #[test]
    fn a_source_change_bumps_the_sequence_and_a_burst_is_one_step() {
        let (host, client) = EngineHost::start().unwrap();
        let (_temp, a) = watch_checkout();
        let mut feed = client.source_changes();
        let first = within(feed.next()).unwrap();
        assert_eq!(first.status, SourceWatchStatus::Idle);
        assert_eq!(first.sequence, 0);
        client.watch_source(a.clone()).unwrap();
        let armed = until(&mut feed, armed_for(&a));
        let s0 = armed.sequence;
        assert!(s0 >= 1, "arming is itself one step (load-to-arm gap)");
        let ingress = ingress(&client);

        ingress.try_send(change()).unwrap();
        let changed = until(&mut feed, |state| state.sequence > s0);
        assert_eq!(changed.sequence, s0 + 1);
        assert_eq!(changed.status, SourceWatchStatus::Armed);

        // 100 events fully queued before the supervisor may drain them.
        client.shared.watch_test.event_gate.send_replace(false);
        for _ in 0..100 {
            ingress.try_send(change()).unwrap();
        }
        client.shared.watch_test.event_gate.send_replace(true);
        let burst = until(&mut feed, |state| state.sequence > s0 + 1);
        assert_eq!(burst.sequence, s0 + 2, "one burst is one step");
        assert_eq!(
            ingress.capacity(),
            ingress.max_capacity(),
            "the step was published only after the whole burst was drained"
        );
        assert_eq!(client.shared.watch_state.borrow().sequence, s0 + 2);

        client.unwatch_source();
        let idle = until(&mut feed, |state| state.status == SourceWatchStatus::Idle);
        assert_eq!(idle.context, None);
        assert!(ingress.is_closed(), "unwatch tore the watch down");
        assert!(ingress.try_send(change()).is_err());
        assert_eq!(client.shared.watch_state.borrow().sequence, s0 + 2);
        assert_eq!(arms(&client), 1);

        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
        // Idle was already seen, so the closed feed has nothing newer.
        assert!(within(feed.next()).is_none(), "the feed closed");
        assert_eq!(
            client.shared.watch_state.borrow().status,
            SourceWatchStatus::Idle
        );
    }

    #[test]
    fn re_requesting_another_context_tears_the_old_watch_down_first() {
        let (host, client) = EngineHost::start().unwrap();
        let (_temp_a, a) = watch_checkout();
        let (_temp_b, b) = watch_checkout();
        let mut feed = client.source_changes();
        client.watch_source(a.clone()).unwrap();
        let sa = until(&mut feed, armed_for(&a)).sequence;
        let ingress_a = ingress(&client);

        // The same context while armed keeps that watch. Request edges win
        // the supervisor's biased select, so the event below fences it.
        client.watch_source(a.clone()).unwrap();
        ingress_a.try_send(change()).unwrap();
        let fenced = until(&mut feed, |state| state.sequence > sa);
        assert_eq!(fenced.sequence, sa + 1);
        assert_eq!(arms(&client), 1, "an armed context is not re-armed");
        assert!(!ingress_a.is_closed());

        // A's observed teardown fails; that must reach the shutdown result.
        *client.shared.watch_test.fail_cleanup.lock().unwrap() =
            Some("injected watch cleanup failure".into());
        client.watch_source(b.clone()).unwrap();
        let armed_b = until(&mut feed, armed_for(&b));
        assert!(armed_b.sequence > sa + 1);
        assert!(
            ingress_a.is_closed(),
            "A was torn down before B was published armed"
        );
        assert_eq!(arms(&client), 2);
        let ingress_b = ingress(&client);
        ingress_b.try_send(change()).unwrap();
        let changed = until(&mut feed, |state| state.sequence > armed_b.sequence);
        assert_eq!(changed.context.as_ref(), Some(&b));

        let stopped = block_on(client.request_shutdown(ShutdownChoice::Wait).wait());
        assert!(
            matches!(&stopped, Err(EngineError::WatchCleanup(text)) if text.contains("injected watch cleanup failure")),
            "acknowledged {stopped:?}"
        );
        assert_eq!(host.join(), stopped);
        assert!(ingress_b.is_closed());
        assert_eq!(last_value(feed).status, SourceWatchStatus::Idle);
    }

    #[test]
    fn shutdown_clears_the_watch_refuses_requests_and_closes_every_feed() {
        let (host, client) = EngineHost::start().unwrap();
        let (_temp, a) = watch_checkout();
        let mut feed = client.source_changes();
        let late_feed = client.source_changes();
        client.watch_source(a.clone()).unwrap();
        until(&mut feed, armed_for(&a));
        let ingress = ingress(&client);
        // Held work keeps the host loop running: only the cleared request,
        // not the host stop, can tear the watch down before the release.
        let (ticket, gate) = held(&client);
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        let idle = until(&mut feed, |state| state.status == SourceWatchStatus::Idle);
        assert_eq!(idle.context, None);
        assert!(ingress.is_closed());
        assert!(stopped.wait().now_or_never().is_none());
        assert_eq!(
            client.watch_source(a.clone()),
            Err(EngineError::ShuttingDown)
        );
        assert!(client.shared.watch_request.borrow().is_none());
        gate.0.release();
        block_on(ticket.wait()).unwrap();
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        assert_eq!(client.watch_source(a), Err(EngineError::Stopped));
        host.join().unwrap();
        assert!(within(feed.next()).is_none(), "the feed closed");
        assert_eq!(last_value(late_feed).status, SourceWatchStatus::Idle);
    }

    #[test]
    fn a_failed_arm_is_reported_once_and_a_new_request_re_arms() {
        let (host, client) = EngineHost::start().unwrap();
        let (_temp_a, a) = watch_checkout();
        let (_temp_b, b) = watch_checkout();
        let mut feed = client.source_changes();
        *client.shared.watch_test.fail_arm.lock().unwrap() = Some("injected arm failure".into());
        client.watch_source(a.clone()).unwrap();
        let failed = until(&mut feed, |state| {
            matches!(state.status, SourceWatchStatus::Failed(_))
        });
        assert_eq!(
            failed.status,
            SourceWatchStatus::Failed("injected arm failure".into())
        );
        assert_eq!(failed.context.as_ref(), Some(&a));
        assert_eq!(failed.sequence, 0, "a failed arm is not a change");
        // The host still serves requests, and nothing retries on its own.
        let temp = tempfile::tempdir().unwrap();
        let report = client.build_report(fixture_request(temp.path())).unwrap();
        assert!(matches!(
            &block_on(report.wait()).unwrap().completion,
            ReportCompletion::Report { .. }
        ));
        assert_eq!(arms(&client), 1, "exactly one attempt per request");

        client.watch_source(a.clone()).unwrap();
        let armed = until(&mut feed, armed_for(&a));
        assert_eq!(armed.sequence, 1);
        assert_eq!(arms(&client), 2);

        // A notification stream that ends without a stop is a failure too.
        client
            .shared
            .watch_test
            .close_events
            .store(true, Ordering::SeqCst);
        client.watch_source(b.clone()).unwrap();
        let stopped = until(&mut feed, |state| {
            state.context.as_ref() == Some(&b)
                && matches!(state.status, SourceWatchStatus::Failed(_))
        });
        assert_eq!(
            stopped.status,
            SourceWatchStatus::Failed("notifications stopped".into())
        );
        assert!(client.shared.watch_test.ingress.lock().unwrap().is_none());
        assert_eq!(arms(&client), 3);

        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    #[test]
    fn reports_and_processes_are_unaffected_while_a_watch_is_armed() {
        let helper = fixture_dir::compiled_helper(
            "output-budget",
            "output-helper",
            "vfa_output_helper",
            include_str!("../../tests/support/process_helper.rs"),
        );
        let (host, client) = EngineHost::start().unwrap();
        let (_temp_a, a) = watch_checkout();
        let (_temp_b, b) = watch_checkout();
        let mut feed = client.source_changes();
        client.watch_source(a.clone()).unwrap();
        until(&mut feed, armed_for(&a));

        let temp = tempfile::tempdir().unwrap();
        let report = client.build_report(fixture_request(temp.path())).unwrap();
        let report_id = report.id();
        assert!(matches!(
            &block_on(report.wait()).unwrap().completion,
            ReportCompletion::Report { .. }
        ));
        let spec = ProgramSpec::resolve(
            &helper,
            vec!["exit".into(), "0".into()],
            helper.parent().unwrap(),
            vec![],
        )
        .unwrap();
        let (process, _output) = client
            .start_process(spec, Duration::from_secs(60), OutputProtocol::Text)
            .unwrap();
        let process_id = process.id();
        assert!(matches!(
            &block_on(process.wait()).unwrap().completion,
            ReportCompletion::Process {
                terminal: ProcessTerminal::Exited { code: Some(0) },
                ..
            }
        ));

        // A full retention budget refuses requests, never the watch.
        let mut retained = vec![report_id, process_id];
        while retained.len() < MAX_RETAINED_REQUESTS {
            let ticket = client.submit(Work::Probe(Probe::Timer)).unwrap();
            retained.push(ticket.id());
            block_on(ticket.wait()).unwrap();
        }
        assert!(matches!(
            client.submit(Work::Probe(Probe::Timer)),
            Err(EngineError::Busy)
        ));
        client.watch_source(b.clone()).unwrap();
        until(&mut feed, armed_for(&b));
        assert_eq!(
            client.shared.registry.lock().unwrap().requests.len(),
            MAX_RETAINED_REQUESTS,
            "the watch took no request slot"
        );
        for id in retained {
            client.release(id).unwrap();
        }
        block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
        host.join().unwrap();
    }

    /// The supervisor is joined on the host thread even after a host panic.
    #[test]
    fn a_host_panic_still_joins_the_watch_supervisor() {
        for injected_cleanup_failure in [false, true] {
            let (host, client) = EngineHost::start().unwrap();
            let (_temp, a) = watch_checkout();
            let mut feed = client.source_changes();
            client.watch_source(a.clone()).unwrap();
            until(&mut feed, armed_for(&a));
            let ingress = ingress(&client);
            if injected_cleanup_failure {
                *client.shared.watch_test.fail_cleanup.lock().unwrap() =
                    Some("injected watch cleanup failure".into());
            }
            let panicking = client.submit(Work::Probe(Probe::HostPanic)).unwrap();
            assert!(matches!(
                &block_on(panicking.wait()).unwrap().completion,
                ReportCompletion::Failed(EngineError::HostPanicked)
            ));
            let stopped = block_on(client.request_shutdown(ShutdownChoice::Wait).wait());
            if injected_cleanup_failure {
                assert!(
                    matches!(&stopped, Err(EngineError::WatchCleanup(text))
                        if text.contains("injected watch cleanup failure")
                            && text.contains(&EngineError::HostPanicked.to_string())),
                    "acknowledged {stopped:?}"
                );
            } else {
                assert_eq!(stopped, Err(EngineError::HostPanicked));
            }
            assert!(ingress.is_closed(), "the watch was torn down");
            assert_eq!(last_value(feed).status, SourceWatchStatus::Idle);
            assert_eq!(host.join(), stopped);
        }
    }

    // ── Recorded launches ───────────────────────────────────────────────
    // The numbered checks are in `.kiro/specs/gpui-desktop/evals/task-4.3.md`.

    use crate::subprocess::bounded::StopReason;

    const OPERATION: &str = "3f0d4c1e-8a52-4b7d-9e61-5c2a7f9b0d13";
    const NEXT_OPERATION: &str = "90b1c7de-2f43-4a68-8d05-b7e4a1c3f926";
    const LONG: Duration = Duration::from_secs(60);

    /// A journal that is ready for a launch, a second connection to it, and a
    /// directory for the program to run in.
    struct Journal {
        directory: tempfile::TempDir,
        db: rusqlite::Connection,
    }

    impl Journal {
        fn open() -> (Self, EvidenceController) {
            let (journal, mut controller) = Self::unrecovered();
            assert!(controller.recover_step(&clock::now_millis()).unwrap());
            (journal, controller)
        }

        fn unrecovered() -> (Self, EvidenceController) {
            use crate::engine::profile::{private_temp_dir, ProfileOwner, ProfilePaths};
            let (directory, root) = private_temp_dir();
            let paths = ProfilePaths::resolve(Some(&root)).unwrap();
            let file = paths.journal().to_path_buf();
            let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
            let journal = crate::persistence::operations::OperationJournal::open(owner).unwrap();
            let session = "c5a0f1d7-6b32-4e98-a4c7-1f8e2d9b3a60";
            let controller = EvidenceController::new(journal, session).unwrap();
            let db = rusqlite::Connection::open(file).unwrap();
            (Self { directory, db }, controller)
        }

        /// The test helper as a recorded launch, with a made-up description: only
        /// an authorized launch has a real one, and `evidence_recovery.rs` runs
        /// those.
        fn work(
            &self,
            operation: &str,
            arguments: &[&str],
            timeout: Duration,
        ) -> (Box<AuthorizedWork>, ProcessOutput) {
            let helper = fixture_dir::compiled_helper(
                "output-budget",
                "output-helper",
                "vfa_output_helper",
                include_str!("../../tests/support/process_helper.rs"),
            );
            let arguments = arguments.iter().map(Into::into).collect();
            let spec =
                ProgramSpec::resolve(&helper, arguments, self.directory.path(), vec![]).unwrap();
            let (process, output) = ProcessWork::new(spec, timeout, OutputProtocol::Text);
            let described = serde_json::json!({"operation": "a test"});
            let work = AuthorizedWork {
                operation: operation.into(),
                action: ActionRecord::bounded("package_script", described, &[]).unwrap(),
                process,
            };
            (Box::new(work), output)
        }

        /// Status, effects and end of every event of `operation`, in order.
        fn events(&self, operation: &str) -> Vec<String> {
            let sql = "SELECT status, payload FROM operation_events
                       WHERE operation_id = ?1 ORDER BY sequence";
            let mut query = self.db.prepare(sql).unwrap();
            let rows = query.query_map([operation], |row| Ok((row.get(0)?, row.get(1)?)));
            rows.unwrap()
                .map(|row| {
                    let (status, payload): (String, String) = row.unwrap();
                    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
                    let text = |key: &str| payload[key].as_str().unwrap_or("-").to_owned();
                    format!("{status} {} {}", text("effects"), text("end"))
                })
                .collect()
        }

        fn lock(&self) {
            self.db.execute_batch("BEGIN IMMEDIATE;").unwrap();
        }

        fn unlock(&self) {
            self.db.execute_batch("ROLLBACK;").unwrap();
        }

        /// Lets `output-release` finish.
        fn release(&self) {
            std::fs::write(self.directory.path().join("release"), "").unwrap();
        }

        /// One line for each run of `output-release`.
        fn runs(&self) -> String {
            std::fs::read_to_string(self.directory.path().join("runs")).unwrap()
        }

        /// What `output-marker` leaves behind.
        fn marker(&self) -> std::path::PathBuf {
            self.directory.path().join("must-not-launch")
        }
    }

    fn host_evidence(controller: EvidenceController) -> HostEvidence {
        HostEvidence {
            controller,
            admission: None,
            recording: None,
            state: watch::channel(None).0,
        }
    }

    fn evidence_until(
        client: &EngineClient,
        wanted: impl Fn(&EvidenceState) -> bool,
    ) -> EvidenceState {
        let mut feed = client.evidence_changes();
        within(async {
            loop {
                let state = feed.next().await.expect("the journal is open");
                if wanted(&state) {
                    return state;
                }
            }
        })
    }

    fn saved(client: &EngineClient, id: RequestId) {
        evidence_until(client, |state| *state == EvidenceState::Ready);
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Durable));
        assert_eq!(client.start_record(id), Ok(StartRecord::Saved));
    }

    fn is_success(outcome: &ReportOutcome) -> bool {
        matches!(
            outcome.completion,
            ReportCompletion::Process {
                terminal: ProcessTerminal::Exited { code: Some(0) },
                cancellation_requested: false,
                ..
            }
        )
    }

    const STARTED: &str = "RUNNING none_verified -";
    const SUCCEEDED: &str = "SUCCEEDED unknown exited";

    // Check 9. Holding the slot holds the save.
    #[test]
    fn an_outcome_and_a_report_do_not_wait_for_the_record() {
        let (journal, controller) = Journal::open();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let (work, output) = journal.work(OPERATION, &["output-release", "30000"], LONG);
        let ticket = client.submit(Work::Authorized(work)).unwrap();
        let id = ticket.id();
        within(output.streams()).expect("launched");
        assert_eq!(journal.events(OPERATION), [STARTED]);
        let held = host.evidence.lock().unwrap();
        journal.release();
        let outcome = within(ticket.wait()).unwrap();
        assert!(is_success(&outcome), "{outcome:?}");
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Pending));
        assert_eq!(
            client.evidence(),
            Some(EvidenceState::Recording {
                operation_id: OPERATION.into()
            })
        );
        let report = client.build_report(fixture_request(journal.directory.path()));
        assert!(matches!(
            within(report.unwrap().wait()).unwrap().completion,
            ReportCompletion::Report { .. }
        ));
        let (next, _output) = journal.work(NEXT_OPERATION, &["output-marker"], LONG);
        assert!(matches!(
            client.submit(Work::Authorized(next)),
            Err(EngineError::Busy)
        ));
        assert_eq!(journal.events(OPERATION), [STARTED]);
        drop(held);
        saved(&client, id);
        assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
        let after = client.outcome(id).unwrap().unwrap();
        assert!(Arc::ptr_eq(&outcome, &after));
        host.join().unwrap();
        assert_eq!(client.evidence(), None);
        assert!(!journal.marker().exists());
    }

    // Check 6.
    #[test]
    fn an_unsaved_end_changes_no_outcome_and_is_saved_on_request_only() {
        let (journal, controller) = Journal::open();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let (work, output) = journal.work(OPERATION, &["output-release", "30000"], LONG);
        let ticket = client.submit(Work::Authorized(work)).unwrap();
        let id = ticket.id();
        within(output.streams()).expect("launched");
        journal.lock();
        journal.release();
        let outcome = within(ticket.wait()).unwrap();
        assert!(is_success(&outcome), "{outcome:?}");
        let unsaved = |expected: usize| move |state: &EvidenceState| matches!(state, EvidenceState::Unsaved { retries, .. } if *retries == expected);
        let state = evidence_until(&client, unsaved(0));
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Failed));
        // The end is what failed: the start stays saved.
        assert_eq!(client.start_record(id), Ok(StartRecord::Saved));
        let (next, _output) = journal.work(NEXT_OPERATION, &["output-marker"], LONG);
        let Err(EngineError::StartNotRecorded(reason)) = client.submit(Work::Authorized(next))
        else {
            panic!("a launch was admitted beside an unsaved end");
        };
        assert_eq!(reason, state.to_string());
        assert!(reason.contains(OPERATION) && reason.contains("(SUCCEEDED)"));
        let report = client.build_report(fixture_request(journal.directory.path()));
        assert!(matches!(
            within(report.unwrap().wait()).unwrap().completion,
            ReportCompletion::Report { .. }
        ));
        client.retry_evidence();
        evidence_until(&client, unsaved(1));
        journal.unlock();
        client.retry_evidence();
        saved(&client, id);
        assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
        let after = client.outcome(id).unwrap().unwrap();
        assert!(Arc::ptr_eq(&outcome, &after));
        // With nothing left to save, a retry does nothing and a launch runs.
        client.retry_evidence();
        let (next, _output) = journal.work(NEXT_OPERATION, &["output-marker"], LONG);
        let next = client.submit(Work::Authorized(next)).unwrap();
        assert!(is_success(&within(next.wait()).unwrap()));
        host.join().unwrap();
        assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
        assert_eq!(journal.events(NEXT_OPERATION), [STARTED, SUCCEEDED]);
        assert_eq!(journal.runs(), "run\n", "a retry never runs the program");
    }

    // Check 6: whoever asks for a retry can wait for what comes of it.
    #[test]
    fn every_retry_is_answered_and_a_pointless_one_is_refused() {
        let (journal, controller) = Journal::unrecovered();
        // Now even a read fails.
        journal.db.execute_batch("BEGIN EXCLUSIVE;").unwrap();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let mut feed = client.evidence_changes();
        let mut next = || within(feed.next()).expect("the journal is open");
        assert_eq!(next(), EvidenceState::Unrecovered { reason: None });
        assert!(client.retry_evidence());
        let locked = next();
        assert!(
            matches!(&locked, EvidenceState::Unrecovered { reason: Some(reason) }
                if reason.contains("locked")),
            "{locked}"
        );
        assert!(client.retry_evidence());
        assert_eq!(next(), locked, "the same answer is an answer too");
        journal.unlock();
        assert!(client.retry_evidence());
        assert_eq!(next(), EvidenceState::Ready);
        assert!(!client.retry_evidence(), "nothing waits");

        let (work, output) = journal.work(OPERATION, &["output-release", "30000"], LONG);
        let ticket = client.submit(Work::Authorized(work)).unwrap();
        within(output.streams()).expect("launched");
        let refuse = "CREATE TRIGGER refuse BEFORE INSERT ON operation_events
                      BEGIN SELECT RAISE(ABORT, 'refused'); END;";
        journal.db.execute_batch(refuse).unwrap();
        journal.release();
        assert!(is_success(&within(ticket.wait()).unwrap()));
        evidence_until(&client, |state| {
            matches!(state, EvidenceState::Unsaved { retry: RetryClass::Permanent, reason: Some(reason), .. }
                if reason.contains("refused"))
        });
        assert!(!client.retry_evidence(), "only an operator can correct it");
        assert!(matches!(host.join(), Err(EngineError::EvidenceClose(_))));
        assert!(!client.retry_evidence(), "the journal is closed");
    }

    // Check 6. Holding the slot holds an attempt, as a locked journal does for a
    // while.
    #[test]
    fn attempts_to_save_do_not_gather() {
        let (journal, controller) = Journal::unrecovered();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let asked = || client.shared.retry_evidence.load(Ordering::Acquire);
        let taken = || async {
            while asked() {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        };
        let held = host.evidence.lock().unwrap();
        assert!(client.retry_evidence());
        within(taken());
        for _ in 0..3 {
            assert!(client.retry_evidence());
            let report = client.build_report(fixture_request(journal.directory.path()));
            within(report.unwrap().wait()).unwrap();
            assert!(asked(), "the host has seen it, but one attempt still runs");
        }
        drop(held);
        evidence_until(&client, |state| *state == EvidenceState::Ready);
        within(taken());
        host.join().unwrap();
    }

    // Check 10. Without a host, so that the cancel surely comes after dispatch.
    #[test]
    fn a_cancel_while_the_start_is_being_saved_launches_nothing() {
        let (journal, controller) = Journal::open();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let slot: EvidenceSlot = Arc::new(Mutex::new(Some(host_evidence(controller))));
        let (work, output) = journal.work(OPERATION, &["output-marker"], LONG);
        let (sender, _receiver) = watch::channel(None);
        let cell = Arc::new(RequestCell::new(sender));
        let held = slot.lock().unwrap();
        let task = {
            let _entered = runtime.enter();
            start_work(Work::Authorized(work), cell.clone(), &slot)
        };
        assert_eq!(cell.phase(), RequestPhase::Queued);
        assert_eq!(cell.cancel(), Cancellation::PreventedLaunch);
        drop(held);
        let result = runtime.block_on(task).unwrap();
        assert!(matches!(result, WorkResult::Cancelled));
        assert!(within(output.streams()).is_none(), "nothing was launched");
        cell.publish(RequestId(1), result);
        with_evidence(&slot, |evidence| {
            evidence.finish(&cell, &clock::now_millis())
        });
        assert_eq!(cell.audit(), AuditPersistenceStatus::Durable);
        assert_eq!(
            journal.events(OPERATION),
            [STARTED, "CANCELLED none_verified cancelled_before_launch"]
        );
        assert!(!journal.marker().exists());
        close_evidence(&slot).unwrap();
    }

    // Check 10.
    #[test]
    fn a_stop_does_not_wait_for_a_locked_journal() {
        for (reason, timeout) in [
            (StopReason::Requested, LONG),
            (StopReason::Timeout, Duration::from_secs(2)),
        ] {
            let (journal, controller) = Journal::open();
            let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
            let (work, output) = journal.work(OPERATION, &["output-hold", "30000"], timeout);
            let ticket = client.submit(Work::Authorized(work)).unwrap();
            let id = ticket.id();
            let _streams = within(output.streams()).expect("launched");
            journal.lock();
            if reason == StopReason::Requested {
                assert_eq!(client.cancel(id), Ok(Cancellation::RequestedForStartedWork));
            }
            let outcome = within(ticket.wait()).unwrap();
            // Only Windows can verify the cleanup before task 2.2.
            let (expected, end) = match reason {
                _ if cfg!(not(windows)) => (
                    ProcessTerminal::CleanupUnverified {
                        reason: Some(reason),
                    },
                    "FAILED unknown cleanup_unverified",
                ),
                StopReason::Timeout => (
                    ProcessTerminal::Stopped { reason },
                    "TIMED_OUT unknown stopped",
                ),
                _ => (
                    ProcessTerminal::Stopped { reason },
                    "CANCELLED unknown stopped",
                ),
            };
            let ReportCompletion::Process { terminal, .. } = &outcome.completion else {
                panic!("expected a process outcome, got {outcome:?}");
            };
            assert_eq!(*terminal, expected);
            evidence_until(&client, |state| {
                matches!(state, EvidenceState::Unsaved { .. })
            });
            journal.unlock();
            client.retry_evidence();
            saved(&client, id);
            assert_eq!(journal.events(OPERATION), [STARTED, end]);
            host.join().unwrap();
        }
    }

    // Check 11.
    #[test]
    fn a_launch_never_waits_in_line_and_never_repeats_an_operation() {
        let (journal, controller) = Journal::open();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let launch = || {
            let (work, _output) = journal.work(OPERATION, &["output-marker"], LONG);
            client.submit(Work::Authorized(work))
        };
        let (running, gate) = held(&client);
        assert!(matches!(launch(), Err(EngineError::Busy)));
        gate.0.release();
        within(running.wait()).unwrap();

        let ticket = launch().unwrap();
        let id = ticket.id();
        assert!(is_success(&within(ticket.wait()).unwrap()));
        saved(&client, id);
        std::fs::remove_file(journal.marker()).unwrap();

        let ticket = launch().unwrap();
        let id = ticket.id();
        let outcome = within(ticket.wait()).unwrap();
        assert!(
            matches!(&outcome.completion, ReportCompletion::Failed(EngineError::StartNotRecorded(reason))
                if reason.contains("already used")),
            "{outcome:?}"
        );
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::NotRecorded));
        assert_eq!(client.start_record(id), Ok(StartRecord::NotSaved));
        assert_eq!(client.evidence(), Some(EvidenceState::Ready));
        host.join().unwrap();
        assert!(!journal.marker().exists());
        assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
    }

    // Check 11. A refused launch has no end to record, and the next one may already
    // run when the host comes to that.
    #[test]
    fn a_refused_launch_does_not_end_the_next_one() {
        let (journal, controller) = Journal::open();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let (work, output) = journal.work(OPERATION, &["output-release", "30000"], LONG);
        let ticket = client.submit(Work::Authorized(work)).unwrap();
        let id = ticket.id();
        within(output.streams()).expect("launched");
        let refused = Arc::new(RequestCell::new(watch::channel(None).0));
        with_evidence(&host.evidence, |evidence| {
            evidence.finish(&refused, &clock::now_millis());
        });
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Pending));
        assert_eq!(journal.events(OPERATION), [STARTED]);
        journal.release();
        assert!(is_success(&within(ticket.wait()).unwrap()));
        saved(&client, id);
        assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
        host.join().unwrap();
    }

    // Check 13.
    #[test]
    fn a_failed_supervisor_leaves_an_interrupted_record() {
        let (journal, controller) = Journal::open();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let (mut work, output) = journal.work(OPERATION, &["output-hold", "30000"], LONG);
        let trigger = Arc::new(Notify::new());
        work.process.fail_supervisor = Some(trigger.clone());
        let ticket = client.submit(Work::Authorized(work)).unwrap();
        let id = ticket.id();
        let _streams = within(output.streams()).expect("launched");
        trigger.notify_one();
        assert!(matches!(
            within(ticket.wait()).unwrap().completion,
            ReportCompletion::Failed(EngineError::WorkFailed(_))
        ));
        let stopped = within(client.request_shutdown(ShutdownChoice::Wait).wait());
        assert!(
            matches!(stopped, Err(EngineError::WorkFailed(_))),
            "{stopped:?}"
        );
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Durable));
        assert_eq!(
            journal.events(OPERATION),
            [STARTED, "INTERRUPTED unknown not_observed"]
        );
        assert_eq!(host.join(), stopped);
    }

    // Check 13: a save that panics, here because its journal is gone, fails the
    // host closed. The outcome was known by then, and the close still saves it.
    #[test]
    fn a_panic_while_saving_fails_the_host_and_keeps_the_outcome() {
        for stopping in [false, true] {
            let (journal, controller) = Journal::open();
            let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
            let (work, output) = journal.work(OPERATION, &["output-release", "30000"], LONG);
            let ticket = client.submit(Work::Authorized(work)).unwrap();
            let id = ticket.id();
            within(output.streams()).expect("launched");
            let taken = host.evidence.lock().unwrap().take();
            if stopping {
                client.request_shutdown(ShutdownChoice::Wait);
            }
            journal.release();
            assert!(is_success(&within(ticket.wait()).unwrap()));
            if !stopping {
                // Before anybody stops it: that would find the panic too.
                within(async {
                    while client.shared.status.load(Ordering::Acquire) != HOST_FAILED {
                        tokio::time::sleep(Duration::from_millis(1)).await;
                    }
                });
            }
            assert_eq!(host.join(), Err(EngineError::HostPanicked));
            assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Pending));
            taken.unwrap().close().unwrap();
            assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Durable));
            assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
        }
    }

    // The checks of earlier sessions can take many pages.
    #[test]
    fn a_shutdown_ends_a_recovery_between_two_pages() {
        let (_journal, controller) = Journal::unrecovered();
        let mut evidence = host_evidence(controller);
        evidence.retry(|| true);
        assert!(matches!(
            evidence.controller.state(),
            EvidenceState::Unrecovered { reason: None }
        ));
        evidence.retry(|| false);
        assert_eq!(evidence.controller.state(), EvidenceState::Ready);
        evidence.close().unwrap();
    }

    // Check 14. Holding the slot holds the save. The window only gives an early
    // acknowledgment time to show.
    #[test]
    fn a_shutdown_that_waits_ends_after_the_record_is_saved() {
        let (journal, controller) = Journal::open();
        let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
        let (work, output) = journal.work(OPERATION, &["output-release", "30000"], LONG);
        let ticket = client.submit(Work::Authorized(work)).unwrap();
        within(output.streams()).expect("launched");
        let held = host.evidence.lock().unwrap();
        let stopped = client.request_shutdown(ShutdownChoice::Wait);
        let (acknowledged, answer) = std_mpsc::channel();
        let waiter = thread::spawn(move || acknowledged.send(block_on(stopped.wait())).unwrap());
        journal.release();
        assert!(is_success(&within(ticket.wait()).unwrap()));
        assert_eq!(
            answer.recv_timeout(Duration::from_millis(200)),
            Err(std_mpsc::RecvTimeoutError::Timeout),
            "acknowledged before the end was saved"
        );
        drop(held);
        assert_eq!(answer.recv_timeout(Duration::from_secs(10)), Ok(Ok(())));
        assert_eq!(journal.events(OPERATION), [STARTED, SUCCEEDED]);
        waiter.join().unwrap();
        host.join().unwrap();
    }
}
