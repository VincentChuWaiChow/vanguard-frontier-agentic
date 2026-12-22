//! Raw entry point is UNREDACTED; the opt-in redacted entry point prepares only
//! a pattern-based display projection. Protocol/semantic fields remain private
//! engine data, not automatically safe audit output. Stop is not descendant
//! ownership: on Unix the child leads its own process group and a stop or
//! timeout SIGKILLs that group, which misses descendants that leave it; Windows
//! starts the child suspended inside a Job Object (kill on job close, no
//! breakaway), so a stop or timeout terminates every process still in that job.
//! Every Windows completion, stopped or not, then waits up to JOB_EMPTY_BOUND
//! for the job to be observed empty (JobDrain otherwise): its accounting
//! counts no active process and every member pinned before the stop or the
//! observation is signalled. A root that exits on its own with no stop has
//! any descendant still in the job terminated first, so
//! `descendant_cleanup_verified` is true only once the root is reaped, the
//! job observed empty and no pipe abandoned without EOF. A process created
//! outside the job is not reached. The root is reaped only after both pipes
//! close or the stop is sent, so the group is signalled only while the
//! unreaped root pins its id.
//! Either way, once stopped, draining is bounded by STOP_DRAIN_GRACE, so a
//! descendant holding the pipes cannot keep wait() pending; on Windows wait()
//! can then take up to JOB_EMPTY_BOUND more while the job drain is observed. An
//! abandoned pipe reports `eof: false`. Dropping a handle does not abort its
//! supervisor; runtime destruction is not shutdown/cleanup acceptance.
//!
//! Conservative reservation, NOT RSS/allocator metering: each pipe reserves
//! 4KiB read + 4KiB prefix + 4KiB construction. Export reserves32*64KiB for
//! bounded frame growth, typed wire strings and serde escaped-token/error
//! scratch (fixed schema, default recursion limit). Expected-plan/validated
//! effect models are semantic state excluded from raw transport accounting.
//! Fixed reservations persist with shared state. Remaining capacity is split
//! equally per pipe; payloads are exactly4KiB, charged BEFORE allocation.
//! Records are not Clone. Retained consumer tails retain permits; arbitrary
//! external copies of borrowed text are outside this contract.

use super::program::ProgramSpec;
#[cfg(windows)]
use super::windows::{WindowsJob, JOB_EMPTY_BOUND, JOB_TERMINATE_EXIT_CODE};
use crate::engine::export_protocol::{
    ExpectedFile, ExportProtocol, ProtocolError, MAX_RECORD_BYTES,
};
use crate::security::redact::StreamingRedactor;
use std::io;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

pub const RAW_BUDGET: usize = 8 * 1024 * 1024;
const CHUNK: usize = 4096;
const QUEUE_SLOTS: usize = 1024;
const FIXED_PIPES: usize = 2 * 3 * CHUNK;
const PARSER_RESERVATION: usize = 32 * MAX_RECORD_BYTES;
// Each safe pipe reserves 16KiB: heap projection prefix + recognizer (under
// 5KiB), construction/move scratch (under 5KiB), and all bounded sanitizer,
// token-copy and callback scratch (under 6KiB). No allocation grows with input.
// These reduce payload quotas, never increase RAW_BUDGET. Raw counter scratch
// remains private and bounded; it is not emitted by the safe entry point.
const SAFE_PIPES: usize = 2 * 4 * CHUNK;
/// After a stop or timeout, how long the supervisor keeps draining pipes and
/// waiting for the root before it abandons them.
pub const STOP_DRAIN_GRACE: Duration = Duration::from_secs(2);

pub enum OutputProtocol {
    Text,
    Export {
        digest: String,
        files: Vec<ExpectedFile>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    Requested,
    Timeout,
    Protocol,
    Io,
}
/// Fixed diagnostics exclude child-controlled bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOperation {
    StdoutRead,
    StderrRead,
    RootWait,
    RootStop,
    /// Signalling the child's own process group (Unix only).
    GroupStop,
    /// Terminating the child's Job Object (Windows only).
    JobStop,
    /// Observing the child's Job Object empty after a stop (Windows only).
    JobDrain,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IoFailure {
    pub operation: IoOperation,
    pub kind: io::ErrorKind,
}
#[derive(Debug, Default, Clone, Copy)]
pub struct StreamStats {
    pub bytes_read: u64,
    /// True only for an observed zero-byte read, never a read failure or a
    /// pipe abandoned after STOP_DRAIN_GRACE.
    pub eof: bool,
    /// Whole source record loss, including LF when present.
    pub dropped_bytes: u64,
    pub dropped_records: u64,
    /// Content bytes a delivered record could not carry; excludes LF. Raw
    /// entry point: source bytes beyond the fixed UTF8 prefix. Redacted entry
    /// point: bytes of the safe projection beyond it, since that projection is
    /// the record's whole text; a long source line whose projection fits is
    /// not truncated. Redacted, this counts projection bytes while bytes_read
    /// and dropped_bytes count source bytes, so do not add it to them.
    pub truncated_bytes: u64,
    /// Delivered records whose `truncated` flag is set; always agrees with it.
    pub truncated_records: u64,
}
#[derive(Debug, Clone, Copy)]
pub struct BudgetSnapshot {
    pub limit: usize,
    pub current: usize,
    pub peak: usize,
    pub fixed_reservation: usize,
    pub per_stream_payload_limit: usize,
    pub stdout_payload: usize,
    pub stderr_payload: usize,
    pub stdout_peak_payload: usize,
    pub stderr_peak_payload: usize,
}
struct Budget {
    fixed: usize,
    per_stream: usize,
    current: AtomicUsize,
    peak: AtomicUsize,
    payload: [AtomicUsize; 2],
    payload_peak: [AtomicUsize; 2],
}
impl Budget {
    fn new(export: bool, redacted: bool) -> Arc<Self> {
        let fixed = FIXED_PIPES
            + if export { PARSER_RESERVATION } else { 0 }
            + if redacted { SAFE_PIPES } else { 0 };
        Arc::new(Self {
            fixed,
            per_stream: ((RAW_BUDGET - fixed) / 2 / CHUNK) * CHUNK,
            current: AtomicUsize::new(fixed),
            peak: AtomicUsize::new(fixed),
            payload: [AtomicUsize::new(0), AtomicUsize::new(0)],
            payload_peak: [AtomicUsize::new(0), AtomicUsize::new(0)],
        })
    }
    fn acquire(self: &Arc<Self>, stream: usize) -> Option<PayloadPermit> {
        let mut previous = self.payload[stream].load(Ordering::SeqCst);
        loop {
            if previous > self.per_stream - CHUNK {
                return None;
            }
            match self.payload[stream].compare_exchange_weak(
                previous,
                previous + CHUNK,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(current) => previous = current,
            }
        }
        self.payload_peak[stream].fetch_max(previous + CHUNK, Ordering::SeqCst);
        let current = self.current.fetch_add(CHUNK, Ordering::SeqCst) + CHUNK;
        self.peak.fetch_max(current, Ordering::SeqCst);
        Some(PayloadPermit {
            budget: Arc::clone(self),
            stream,
        })
    }
    fn snapshot(&self) -> BudgetSnapshot {
        BudgetSnapshot {
            limit: RAW_BUDGET,
            current: self.current.load(Ordering::SeqCst),
            peak: self.peak.load(Ordering::SeqCst),
            fixed_reservation: self.fixed,
            per_stream_payload_limit: self.per_stream,
            stdout_payload: self.payload[0].load(Ordering::SeqCst),
            stderr_payload: self.payload[1].load(Ordering::SeqCst),
            stdout_peak_payload: self.payload_peak[0].load(Ordering::SeqCst),
            stderr_peak_payload: self.payload_peak[1].load(Ordering::SeqCst),
        }
    }
}
struct PayloadPermit {
    budget: Arc<Budget>,
    stream: usize,
}
impl Drop for PayloadPermit {
    fn drop(&mut self) {
        // Global release first prevents transient overstatement across a
        // consumer release and the single supervisor's next acquisition.
        self.budget.current.fetch_sub(CHUNK, Ordering::SeqCst);
        self.budget.payload[self.stream].fetch_sub(CHUNK, Ordering::SeqCst);
    }
}
/// Deliberately not Clone or Debug. Raw entry-point records are NOT UI/audit
/// safe; only spawn_bounded_redacted prepares a safe pattern-based projection.
pub struct OutputRecord {
    // Declaration order frees allocation before releasing its permit.
    payload: Box<[u8; CHUNK]>,
    _permit: PayloadPermit,
    len: usize,
    pub truncated: bool,
}
impl OutputRecord {
    /// Raw entry point: a prefix of the source line. Redacted entry point: a
    /// prefix of the line's safe projection; `truncated` refers to that text.
    pub fn text(&self) -> &str {
        // emit() exclusively writes this private payload using valid UTF8 spans.
        std::str::from_utf8(&self.payload[..self.len]).unwrap_or("")
    }
}
pub struct OutputCompletion {
    pub exit_code: Option<i32>,
    pub stop_reason: Option<StopReason>,
    pub stdout: StreamStats,
    pub stderr: StreamStats,
    pub root_wait_observed: bool,
    pub root_reaped: bool,
    /// Windows: true only when the root was reaped, every job stop succeeded,
    /// the Job Object was observed empty within JOB_EMPTY_BOUND (its
    /// accounting counts no active process and every member pinned before
    /// the stop or the observation is signalled), and neither pipe was
    /// abandoned without EOF. An abandoned pipe was still held by a process
    /// no job stop reached, so outside the job; `true` therefore also means
    /// no such holder was seen. Always false on Unix, where no stop is proven
    /// to reach every descendant.
    pub descendant_cleanup_verified: bool,
    pub io_error: Option<IoFailure>,
    pub protocol_error: Option<ProtocolError>,
    /// Retains validated effects even when later protocol/transport input fails.
    export: Option<ExportProtocol>,
    _budget: Arc<Budget>,
}
impl OutputCompletion {
    /// Read-only protocol observation; raw framing cannot be extracted and fed
    /// again outside its retained reservation by mutating this completion.
    pub fn export(&self) -> Option<&ExportProtocol> {
        self.export.as_ref()
    }
}
pub struct BoundedOutputHandle {
    stdout: Option<mpsc::Receiver<OutputRecord>>,
    stderr: Option<mpsc::Receiver<OutputRecord>>,
    stop: watch::Sender<bool>,
    terminal: watch::Receiver<Option<Arc<OutputCompletion>>>,
    supervisor: JoinHandle<()>,
    joined: bool,
    join_failed: bool,
    budget: Arc<Budget>,
}
impl BoundedOutputHandle {
    pub fn take_stdout(&mut self) -> Option<mpsc::Receiver<OutputRecord>> {
        self.stdout.take()
    }
    pub fn take_stderr(&mut self) -> Option<mpsc::Receiver<OutputRecord>> {
        self.stderr.take()
    }
    /// Stops the root and, on Unix, its own process group, or on Windows,
    /// every process in its Job Object; caller must still
    /// observe wait(), which the stop bounds by STOP_DRAIN_GRACE plus, on
    /// Windows, up to JOB_EMPTY_BOUND for the job to be observed empty (an
    /// unobserved drain is reported as `io_error` with `IoOperation::JobDrain`).
    pub fn request_root_stop(&self) {
        self.stop.send_replace(true);
    }
    pub fn budget(&self) -> BudgetSnapshot {
        self.budget.snapshot()
    }
    /// Test-only (decision 2): end the supervisor task as a panic in it would.
    /// Its owned child and Windows job are dropped with it; wait() then
    /// reports the supervisor failure.
    #[cfg(test)]
    pub(crate) fn abort_supervisor(&self) {
        self.supervisor.abort();
    }
    /// JoinHandle remains in self across await: cancelling this observer cannot
    /// detach readers or discard the reliable terminal result. Repeated waits
    /// share the same Arc, after observing the entire supervisor's completion.
    pub async fn wait(&mut self) -> anyhow::Result<Arc<OutputCompletion>> {
        if !self.joined {
            self.join_failed = (&mut self.supervisor).await.is_err();
            self.joined = true;
        }
        if self.join_failed {
            anyhow::bail!("bounded output supervisor failed");
        }
        self.terminal
            .borrow()
            .as_ref()
            .map(Arc::clone)
            .ok_or_else(|| anyhow::anyhow!("bounded output supervisor closed without completion"))
    }
}
struct Display {
    prefix: [u8; CHUNK],
    len: usize,
    content_bytes: u64,
    stats: StreamStats,
    stream: usize,
    tx: mpsc::Sender<OutputRecord>,
    budget: Arc<Budget>,
    safe: Option<Box<SafeDisplay>>,
}
struct SafeDisplay {
    redactor: StreamingRedactor,
    prefix: [u8; CHUNK],
    len: usize,
    /// Projection bytes of the current record that did not fit the prefix.
    cut: u64,
}
const _: () = assert!(std::mem::size_of::<SafeDisplay>() < 5 * 1024);
impl SafeDisplay {
    fn append(prefix: &mut [u8; CHUNK], len: &mut usize, cut: &mut u64, bytes: &[u8]) {
        let take = bytes.len().min(CHUNK - *len);
        prefix[*len..*len + take].copy_from_slice(&bytes[..take]);
        *len += take;
        *cut += (bytes.len() - take) as u64;
    }
    fn feed(&mut self, bytes: &[u8]) {
        let Self {
            redactor,
            prefix,
            len,
            cut,
        } = self;
        redactor.feed(bytes, |bytes| {
            if bytes != b"\n" {
                Self::append(prefix, len, cut, bytes);
            }
        });
    }
    fn finish(&mut self) {
        let Self {
            redactor,
            prefix,
            len,
            cut,
        } = self;
        redactor.finish(|bytes| Self::append(prefix, len, cut, bytes));
    }
}
impl Display {
    fn new(
        stream: usize,
        tx: mpsc::Sender<OutputRecord>,
        budget: Arc<Budget>,
        redacted: bool,
    ) -> Self {
        Self {
            prefix: [0; CHUNK],
            len: 0,
            content_bytes: 0,
            stats: StreamStats::default(),
            stream,
            tx,
            budget,
            safe: redacted.then(|| {
                Box::new(SafeDisplay {
                    redactor: StreamingRedactor::default(),
                    prefix: [0; CHUNK],
                    len: 0,
                    cut: 0,
                })
            }),
        }
    }
    fn feed(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if let Some(safe) = &mut self.safe {
                safe.feed(&[byte]);
            }
            if byte == b'\n' {
                self.emit(true);
            } else {
                self.content_bytes += 1;
                if self.len < CHUNK {
                    self.prefix[self.len] = byte;
                    self.len += 1;
                }
            }
        }
    }
    fn finish(&mut self) {
        if let Some(safe) = &mut self.safe {
            safe.finish();
        }
        if self.content_bytes > 0 || self.safe.as_ref().is_some_and(|safe| safe.len > 0) {
            self.emit(false);
        }
    }
    fn emit(&mut self, newline: bool) {
        // Fixed construction scratch, no allocating lossy UTF8 intermediates.
        let mut rendered = [0u8; CHUNK];
        let (mut written, mut consumed) = (0, 0);
        while consumed < self.len && written < CHUNK {
            let remaining = &self.prefix[consumed..self.len];
            let (valid, invalid) = match std::str::from_utf8(remaining) {
                Ok(_) => (remaining.len(), None),
                Err(e) => (e.valid_up_to(), Some(e.error_len())),
            };
            let mut take = valid.min(CHUNK - written);
            while take > 0 && std::str::from_utf8(&remaining[..take]).is_err() {
                take -= 1;
            }
            rendered[written..written + take].copy_from_slice(&remaining[..take]);
            written += take;
            consumed += take;
            if take < valid {
                break;
            }
            match invalid {
                None => break,
                // Don't render an incomplete prefix cut as an invalid sequence.
                Some(None) if self.content_bytes > self.len as u64 => break,
                Some(length) => {
                    if CHUNK - written < 3 {
                        break;
                    }
                    rendered[written..written + 3].copy_from_slice("�".as_bytes());
                    written += 3;
                    consumed += length.unwrap_or(remaining.len() - valid);
                }
            }
        }
        // Bytes of the record's own text that it cannot carry: the raw source
        // beyond the prefix, or (redacted) the projection beyond it.
        let mut omitted = self.content_bytes - consumed as u64;
        if let Some(safe) = &mut self.safe {
            written = match std::str::from_utf8(&safe.prefix[..safe.len]) {
                Ok(_) => safe.len,
                Err(error) => error.valid_up_to(),
            };
            // Do not retain the raw counter-rendering scratch even in the
            // inaccessible tail of a safe record's fixed payload.
            rendered.fill(0);
            rendered[..written].copy_from_slice(&safe.prefix[..written]);
            // The raw prefix is private scratch here; the redactor saw every
            // source byte, so only projection loss truncates a safe record.
            omitted = safe.cut + (safe.len - written) as u64;
            safe.len = 0;
            safe.cut = 0;
        }
        let source_bytes = self.content_bytes + u64::from(newline);
        let sent = match self.tx.try_reserve() {
            Ok(slot) => match self.budget.acquire(self.stream) {
                Some(permit) => {
                    let payload = Box::new(rendered);
                    slot.send(OutputRecord {
                        payload,
                        _permit: permit,
                        len: written,
                        truncated: omitted > 0,
                    });
                    true
                }
                None => false,
            },
            Err(_) => false,
        };
        if sent && omitted > 0 {
            self.stats.truncated_records += 1;
            self.stats.truncated_bytes += omitted;
        } else if !sent {
            self.stats.dropped_records += 1;
            self.stats.dropped_bytes += source_bytes;
        }
        self.len = 0;
        self.content_bytes = 0;
    }
}
pub(crate) async fn spawn(
    program: &ProgramSpec,
    timeout: Duration,
    protocol: OutputProtocol,
) -> anyhow::Result<BoundedOutputHandle> {
    spawn_mode(program, timeout, protocol, false).await
}
pub(crate) async fn spawn_redacted(
    program: &ProgramSpec,
    timeout: Duration,
    protocol: OutputProtocol,
) -> anyhow::Result<BoundedOutputHandle> {
    spawn_mode(program, timeout, protocol, true).await
}
async fn spawn_mode(
    program: &ProgramSpec,
    timeout: Duration,
    protocol: OutputProtocol,
    redacted: bool,
) -> anyhow::Result<BoundedOutputHandle> {
    // Fresh plan validation occurs BEFORE child launch or output allocation.
    let parser = match protocol {
        OutputProtocol::Text => None,
        OutputProtocol::Export { digest, files } => Some(ExportProtocol::new(digest, files)?),
    };
    let budget = Budget::new(parser.is_some(), redacted);
    let mut command = Command::from(program.command()?);
    command
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // As SubprocessExecutor::spawn_command: the child leads a new process group,
    // so terminal signals to the caller's group miss it and a stop can signal
    // the descendants that stayed in it.
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(not(windows))]
    let mut child = command.spawn()?;
    #[cfg(windows)]
    let (mut child, job) = super::windows::spawn_contained(&mut command, 0).await?;
    let pipes = (child.stdout.take(), child.stderr.take());
    let (stdout, stderr) = match pipes {
        (Some(stdout), Some(stderr)) => (stdout, stderr),
        _ => {
            #[cfg(windows)]
            let job_stop = job.terminate(JOB_TERMINATE_EXIT_CODE);
            let stop = child.start_kill();
            let waited = child.wait().await;
            #[cfg(windows)]
            job_stop?;
            stop?;
            waited?;
            anyhow::bail!("bounded subprocess pipes unavailable");
        }
    };
    let (out_tx, out_rx) = mpsc::channel(QUEUE_SLOTS);
    let (err_tx, err_rx) = mpsc::channel(QUEUE_SLOTS);
    let (stop_tx, stop_rx) = watch::channel(false);
    let (terminal_tx, terminal_rx) = watch::channel(None);
    let stdout_display = Display::new(0, out_tx, Arc::clone(&budget), redacted);
    let stderr_display = Display::new(1, err_tx, Arc::clone(&budget), redacted);
    let supervisor = tokio::spawn(async move {
        let completion = supervise(
            child,
            stdout,
            stderr,
            stdout_display,
            stderr_display,
            parser,
            stop_rx,
            timeout,
            #[cfg(windows)]
            job,
        )
        .await;
        terminal_tx.send_replace(Some(Arc::new(completion)));
    });
    Ok(BoundedOutputHandle {
        stdout: Some(out_rx),
        stderr: Some(err_rx),
        stop: stop_tx,
        terminal: terminal_rx,
        supervisor,
        joined: false,
        join_failed: false,
        budget,
    })
}
// The supervisor task owns the child, both pipes and their displays, the parser
// and the stop channel; bundling them into a struct only to satisfy this lint
// would add a type without making ownership any clearer.
#[allow(clippy::too_many_arguments)]
async fn supervise(
    mut child: Child,
    mut stdout: ChildStdout,
    mut stderr: ChildStderr,
    mut out: Display,
    mut err: Display,
    mut parser: Option<ExportProtocol>,
    mut stop: watch::Receiver<bool>,
    timeout: Duration,
    #[cfg(windows)] job: WindowsJob,
) -> OutputCompletion {
    let mut out_buffer = [0; CHUNK];
    let mut err_buffer = [0; CHUNK];
    let (mut out_done, mut err_done, mut wait_done) = (false, false, false);
    let (mut requested_stop, mut stop_open, mut root_reaped) = (false, true, false);
    let mut exit_code = None;
    let mut stop_reason = None;
    let mut io_error = None;
    let mut protocol_error = None;
    // The first failed job stop, for the cleanup verdict.
    #[cfg(windows)]
    let mut job_stop: Result<(), io::ErrorKind> = Ok(());
    // Captured before any wait: tokio forgets the id once the root is reaped.
    #[cfg(unix)]
    let group = child.id();
    let deadline = tokio::time::sleep(timeout);
    tokio::pin!(deadline);
    // Armed (reset) when the stop is requested; its select arm is gated on it.
    let grace = tokio::time::sleep(STOP_DRAIN_GRACE);
    tokio::pin!(grace);
    let mut abandoned = false;
    while !(out_done && err_done && wait_done) && !abandoned {
        // Unbiased select; locked Tokio read()/Child::wait() are cancel safe.
        // Separate quotas ensure a hot stdout cannot take stderr capacity.
        tokio::select! {
            read = stdout.read(&mut out_buffer), if !out_done => {
                match read {
                    Ok(0) => { out_done = true; out.stats.eof = true; if parser.is_none() { out.finish(); } }
                    Ok(n) => {
                        out.stats.bytes_read += n as u64;
                        if let Some(parser) = parser.as_mut() {
                            if protocol_error.is_none() {
                                if let Err(error) = parser.feed(&out_buffer[..n]) {
                                    protocol_error = Some(error); stop_reason.get_or_insert(StopReason::Protocol);
                                }
                            }
                        } else { out.feed(&out_buffer[..n]); }
                    }
                    Err(error) => {
                        out_done = true; out.finish();
                        io_error.get_or_insert(IoFailure { operation: IoOperation::StdoutRead, kind: error.kind() });
                        stop_reason.get_or_insert(StopReason::Io);
                    }
                }
            }
            read = stderr.read(&mut err_buffer), if !err_done => {
                match read {
                    Ok(0) => { err_done = true; err.stats.eof = true; err.finish(); }
                    Ok(n) => { err.stats.bytes_read += n as u64; err.feed(&err_buffer[..n]); }
                    Err(error) => {
                        err_done = true; err.finish();
                        io_error.get_or_insert(IoFailure { operation: IoOperation::StderrRead, kind: error.kind() });
                        stop_reason.get_or_insert(StopReason::Io);
                    }
                }
            }
            // The root is reaped only once both pipes are closed or the stop has
            // been sent. Until then an exited root stays a zombie, which keeps
            // its pid, and so its process group's id, from being reused: every
            // signal below therefore reaches only processes this child started.
            status = child.wait(), if !wait_done && ((out_done && err_done) || requested_stop) => {
                wait_done = true;
                match status {
                    Ok(status) => { root_reaped = true; exit_code = status.code(); }
                    Err(error) => {
                        io_error.get_or_insert(IoFailure { operation: IoOperation::RootWait, kind: error.kind() });
                        stop_reason.get_or_insert(StopReason::Io);
                    }
                }
            }
            changed = stop.changed(), if stop_open && stop_reason.is_none() => {
                if changed.is_err() { stop_open = false; }
                else if *stop.borrow() { stop_reason = Some(StopReason::Requested); }
            }
            _ = &mut deadline, if stop_reason.is_none() => { stop_reason = Some(StopReason::Timeout); }
            _ = &mut grace, if requested_stop => {
                // A pipe still open here is held by a process no stop reached.
                abandoned = true;
                if !out_done && parser.is_none() { out.finish(); }
                if !err_done { err.finish(); }
            }
        }
        if stop_reason.is_some() && !requested_stop {
            requested_stop = true;
            // Not yet awaited, so not reaped: the root (alive or a zombie) still
            // holds its pid. A root wait that failed leaves that unknown, so
            // nothing is signalled after it.
            if !wait_done {
                if let Err(error) = stop_root(&mut child) {
                    io_error.get_or_insert(IoFailure {
                        operation: IoOperation::RootStop,
                        kind: error.kind(),
                    });
                }
                // The group's id is the unreaped root's pid, so it still names
                // the group this child created, even when the root has exited.
                #[cfg(unix)]
                if let Some(Err(error)) = group.map(kill_group) {
                    io_error.get_or_insert(IoFailure {
                        operation: IoOperation::GroupStop,
                        kind: error.kind(),
                    });
                }
                // A job handle names only this job, so unlike the group it
                // needs no unreaped root to stay unambiguous.
                #[cfg(windows)]
                stop_job(&job, &mut job_stop, &mut io_error);
            }
            // Reached only when the root wait completed in this same iteration
            // and set the stop reason, which only a failed root wait does
            // (RootWait, StopReason::Io): a successful reap sets none, and
            // ends the loop. The root is then not signalled, but the job
            // handle still names only this job, so its members are stopped.
            #[cfg(windows)]
            if wait_done {
                stop_job(&job, &mut job_stop, &mut io_error);
            }
            grace
                .as_mut()
                .reset(tokio::time::Instant::now() + STOP_DRAIN_GRACE);
        }
    }
    // Every completion observes the job (see post_run_job_stop_needed and
    // job_cleanup_verdict for the decision itself).
    #[cfg(windows)]
    let descendant_cleanup_verified = {
        let active = job.active_processes().map_err(|error| error.io_kind());
        if post_run_job_stop_needed(requested_stop, active) {
            stop_job(&job, &mut job_stop, &mut io_error);
        }
        // One bound for every path. io_kind() reports NotEmpty as TimedOut
        // and a query failure as its own kind.
        let drain = job
            .wait_empty(JOB_EMPTY_BOUND)
            .await
            .map_err(|error| error.io_kind());
        // The grace abandoned a pipe that had not reached EOF: something
        // still held it, which no job stop reached.
        let pipe_abandoned = abandoned && !(out_done && err_done);
        let (verified, failure) = job_cleanup_verdict(root_reaped, job_stop, drain, pipe_abandoned);
        if let Some(failure) = failure {
            io_error.get_or_insert(failure);
        }
        verified
    };
    #[cfg(not(windows))]
    let descendant_cleanup_verified = false;
    if let Some(parser) = parser.as_mut() {
        // ExportProtocol::finish is valid only at stdout EOF. A read failure or
        // an abandoned drain leaves an unseen tail, so the protocol stays
        // Incomplete whatever was parsed; the completion keeps the parser
        // read-only, so it can never be finished later.
        let verdict = if out.stats.eof {
            parser.finish(exit_code).err()
        } else {
            Some(ProtocolError::Incomplete)
        };
        if let Some(error) = verdict {
            protocol_error.get_or_insert(error);
            stop_reason.get_or_insert(StopReason::Protocol);
        }
    }
    OutputCompletion {
        exit_code,
        stop_reason,
        stdout: out.stats,
        stderr: err.stats,
        root_wait_observed: wait_done,
        root_reaped,
        descendant_cleanup_verified,
        io_error,
        protocol_error,
        export: parser,
        _budget: Arc::clone(&out.budget),
    }
}
/// Terminate every process in the child's job. The first failure is kept in
/// `job_stop` for the cleanup verdict, and recorded in `io_error` now, so a
/// stop that fails during the run keeps its place among the run's failures.
#[cfg(windows)]
fn stop_job(
    job: &WindowsJob,
    job_stop: &mut Result<(), io::ErrorKind>,
    io_error: &mut Option<IoFailure>,
) {
    if let Err(error) = job.terminate(JOB_TERMINATE_EXIT_CODE) {
        let kind = error.io_kind();
        if job_stop.is_ok() {
            *job_stop = Err(kind);
        }
        io_error.get_or_insert(IoFailure {
            operation: IoOperation::JobStop,
            kind,
        });
    }
}
/// Whether a completion must terminate the job itself after the run. With no
/// stop sent during the run, members still active after the root's end are
/// descendants that outlived it; a failed count query is not proof of an
/// empty job, so it terminates too. After a stop the job was terminated then.
#[cfg(any(windows, test))]
fn post_run_job_stop_needed(requested_stop: bool, active: Result<u32, io::ErrorKind>) -> bool {
    !requested_stop && !matches!(active, Ok(0))
}
/// The Windows completion's verdict on descendant cleanup:
/// `(descendant_cleanup_verified, failure to record)`.
///
/// Verified only when the root was reaped, every job stop succeeded, the job
/// was observed empty (`drain`), and no pipe was abandoned without EOF (its
/// holder is outside the job, since a job stop would have closed it). The
/// first failure wins: a failed stop (JobStop) is reported before a drain
/// that was not observed (JobDrain).
#[cfg(any(windows, test))]
fn job_cleanup_verdict(
    root_reaped: bool,
    job_stop: Result<(), io::ErrorKind>,
    drain: Result<(), io::ErrorKind>,
    pipe_abandoned: bool,
) -> (bool, Option<IoFailure>) {
    let failure = match (job_stop, drain) {
        (Err(kind), _) => Some(IoFailure {
            operation: IoOperation::JobStop,
            kind,
        }),
        (Ok(()), Err(kind)) => Some(IoFailure {
            operation: IoOperation::JobDrain,
            kind,
        }),
        (Ok(()), Ok(())) => None,
    };
    let verified = root_reaped && failure.is_none() && !pipe_abandoned;
    (verified, failure)
}
/// Kill the unreaped root. It may already have exited: Linux delivers the
/// signal to the zombie, while other Unix kernels may answer ESRCH, which here
/// can only mean that, since the pid stays ours until the reap.
fn stop_root(child: &mut Child) -> io::Result<()> {
    let result = child.start_kill();
    // Not a match with a cfg'd arm: on Windows that would leave a lone binding.
    #[cfg(unix)]
    if let Err(error) = &result {
        if error.raw_os_error() == Some(libc::ESRCH) {
            return Ok(());
        }
    }
    result
}
/// SIGKILL the process group the bounded child leads (it was spawned with
/// `process_group(0)`, so its group id is its pid). Call it only while that
/// root is unreaped: its pid, alive or a zombie, cannot be reused before the
/// reap, so the group id cannot name an unrelated group (design D7: never
/// signal an unrelated reused PID). After the reap that guarantee is gone even
/// when a pipe is still open, since its holder may have left the group. ESRCH
/// means no live member remains and is not an error. On macOS, XNU's killpg1
/// skips zombie members and answers EPERM when it signalled no live one, so a
/// group whose unreaped root is its only member (an exited root whose
/// descendants left) reports EPERM where Linux reports success; that is not an
/// error either. A live root that cannot be signalled is still reported, by the
/// root stop that runs first. As on Linux, a live member that cannot be
/// signalled behind a zombie root is not reported here; descendant cleanup
/// stays unverified for it.
#[cfg(unix)]
fn kill_group(leader: u32) -> io::Result<()> {
    let group = libc::pid_t::try_from(leader)
        .ok()
        .filter(|group| *group > 1)
        // kill(-1) would address every process this user may signal.
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: kill(2) takes plain integers and touches no Rust memory; the
    // negative id addresses only the process group `group`, which is > 1.
    if unsafe { libc::kill(-group, libc::SIGKILL) } == 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    let code = error.raw_os_error();
    if code == Some(libc::ESRCH) || (cfg!(target_os = "macos") && code == Some(libc::EPERM)) {
        Ok(())
    } else {
        Err(error)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const DENIED: io::ErrorKind = io::ErrorKind::PermissionDenied;
    const TIMED_OUT: io::ErrorKind = io::ErrorKind::TimedOut;

    fn failure(operation: IoOperation, kind: io::ErrorKind) -> Option<IoFailure> {
        Some(IoFailure { operation, kind })
    }

    #[test]
    fn post_run_job_stop_runs_only_without_a_stop_and_without_a_proven_empty_job() {
        assert!(
            !post_run_job_stop_needed(false, Ok(0)),
            "a proven-empty job"
        );
        assert!(
            post_run_job_stop_needed(false, Ok(1)),
            "a member outlived the root"
        );
        assert!(
            post_run_job_stop_needed(false, Err(DENIED)),
            "a failed query is not proof of an empty job, so the stop is attempted"
        );
        for active in [Ok(0), Ok(3), Err(DENIED)] {
            assert!(
                !post_run_job_stop_needed(true, active),
                "a stopped run already terminated the job: {active:?}"
            );
        }
    }

    #[test]
    fn cleanup_is_verified_only_for_a_reaped_root_and_an_observed_drain() {
        assert_eq!(
            job_cleanup_verdict(true, Ok(()), Ok(()), false),
            (true, None)
        );
    }

    #[test]
    fn cleanup_is_not_verified_when_the_root_was_not_reaped() {
        assert_eq!(
            job_cleanup_verdict(false, Ok(()), Ok(()), false),
            (false, None)
        );
    }

    #[test]
    fn cleanup_is_not_verified_when_the_drain_was_not_observed() {
        assert_eq!(
            job_cleanup_verdict(true, Ok(()), Err(TIMED_OUT), false),
            (false, failure(IoOperation::JobDrain, TIMED_OUT))
        );
    }

    #[test]
    fn a_failed_stop_is_not_verified_and_wins_over_a_failed_drain() {
        assert_eq!(
            job_cleanup_verdict(true, Err(DENIED), Ok(()), false),
            (false, failure(IoOperation::JobStop, DENIED))
        );
        assert_eq!(
            job_cleanup_verdict(true, Err(DENIED), Err(TIMED_OUT), false),
            (false, failure(IoOperation::JobStop, DENIED)),
            "first failure wins: JobStop before JobDrain"
        );
    }

    #[test]
    fn an_abandoned_pipe_is_not_verified_even_with_an_observed_drain() {
        assert_eq!(
            job_cleanup_verdict(true, Ok(()), Ok(()), true),
            (false, None),
            "a pipe abandoned without EOF had a holder outside the job"
        );
    }
}
