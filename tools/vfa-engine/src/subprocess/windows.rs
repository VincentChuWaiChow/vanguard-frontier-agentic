//! Windows Job Object containment for engine-owned launches.
//!
//! Every engine launch starts suspended, is assigned to a fresh job with
//! JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE (and no breakaway limit), and only then
//! runs. Its descendants are therefore created inside the job, so terminating
//! the job reaches them, and closing the last job handle kills whatever is
//! still in it. A process created outside the job (for example by a service
//! acting for the child) is not reached; this is containment of the child's
//! own process tree, not a sandbox.

use std::fmt;
use std::io;
use std::mem::{offset_of, size_of};
use std::os::windows::io::{
    AsHandle, AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle, RawHandle,
};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::process::{Child, Command};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE,
    WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
    JobObjectBasicAccountingInformation, JobObjectBasicProcessIdList,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
    TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_LIMIT_INFORMATION,
    JOBOBJECT_BASIC_PROCESS_ID_LIST, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{
    GetProcessId, GetProcessIdOfThread, OpenProcess, OpenThread, ResumeThread, TerminateProcess,
    WaitForSingleObject, CREATE_SUSPENDED, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    THREAD_QUERY_LIMITED_INFORMATION, THREAD_SUSPEND_RESUME,
};

/// Exit code given to every process still in a job when the engine stops it;
/// distinctive, like [`LAUNCH_ABORT_EXIT_CODE`], so a reaped status shows the
/// engine's job stop rather than an ordinary failure exit.
pub const JOB_TERMINATE_EXIT_CODE: u32 = 0x5646_4102;
/// Exit code of a suspended child the engine terminates because it could not
/// be contained; distinctive so a reaped status shows the launch was aborted
/// before the engine resumed it.
pub const LAUNCH_ABORT_EXIT_CODE: u32 = 0x5646_4101;
/// How long the engine waits for a terminated job (or an aborted launch) to
/// be observed empty before it reports the cleanup as unobserved.
pub const JOB_EMPTY_BOUND: Duration = Duration::from_secs(5);

const EMPTY_POLL: Duration = Duration::from_millis(10);
/// Byte offset of the pid array in JOBOBJECT_BASIC_PROCESS_ID_LIST; the two
/// u32 counts before it fill whole usize words on every target.
const PID_LIST_HEADER: usize = offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList);
const _: () = assert!(PID_LIST_HEADER.is_multiple_of(size_of::<usize>()));
/// Initial pid capacity of a member listing; a larger job is listed again
/// once it has reported its count.
const PID_LIST_START: usize = 16;
/// How many times a member listing is re-sized for a job that keeps growing
/// before the listing fails closed.
const PID_LIST_ATTEMPTS: usize = 8;

/// The containment step of [`spawn_contained`] that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchStage {
    CreateJob,
    Assign,
    FindThread,
    Resume,
}

impl fmt::Display for LaunchStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::CreateJob => "create job",
            Self::Assign => "assign",
            Self::FindThread => "find thread",
            Self::Resume => "resume",
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WindowsJobError {
    #[error("cannot create job object: {source}")]
    Create {
        #[source]
        source: io::Error,
    },
    #[error("cannot configure job object: {source}")]
    Configure {
        #[source]
        source: io::Error,
    },
    #[error("cannot assign process to job object: {source}")]
    Assign {
        #[source]
        source: io::Error,
    },
    #[error("cannot terminate job object: {source}")]
    Terminate {
        #[source]
        source: io::Error,
    },
    #[error("cannot query job object: {source}")]
    Query {
        #[source]
        source: io::Error,
    },
    #[error("cannot spawn contained process: {source}")]
    Spawn {
        #[source]
        source: io::Error,
    },
    /// The bound elapsed while the job's accounting still counted an active
    /// process, or a pinned member was not yet signalled (exited).
    #[error("job object still has {active} active process(es) and {unsignalled} pinned member(s) not yet exited")]
    NotEmpty { active: u32, unsignalled: usize },
    /// Containment failed; the child was terminated and reaped while the job
    /// was still held, and the engine had not resumed it. Its primary thread
    /// was created suspended; a thread found already running (a ResumeThread
    /// previous count other than 1) is rejected and aborted the same way, so
    /// this does not claim the child can never have run.
    #[error("containment failed at {stage}: {source}; the suspended child was terminated and reaped with exit code {exit_code}")]
    Contained {
        stage: LaunchStage,
        #[source]
        source: io::Error,
        exit_code: i32,
    },
    /// Containment failed and terminating or reaping the suspended child also
    /// failed, so it may still exist (suspended, never run).
    #[error("containment failed at {stage}: {source}; terminating or reaping the suspended child also failed: {cleanup}")]
    Uncontained {
        stage: LaunchStage,
        #[source]
        source: io::Error,
        cleanup: io::Error,
    },
}

impl WindowsJobError {
    /// The OS error kind behind this failure, for fixed diagnostics.
    pub(crate) fn io_kind(&self) -> io::ErrorKind {
        match self {
            Self::Create { source }
            | Self::Configure { source }
            | Self::Assign { source }
            | Self::Terminate { source }
            | Self::Query { source }
            | Self::Spawn { source }
            | Self::Contained { source, .. }
            | Self::Uncontained { source, .. } => source.kind(),
            Self::NotEmpty { .. } => io::ErrorKind::TimedOut,
        }
    }

    fn into_source(self) -> io::Error {
        match self {
            Self::Create { source }
            | Self::Configure { source }
            | Self::Assign { source }
            | Self::Terminate { source }
            | Self::Query { source }
            | Self::Spawn { source } => source,
            other => io::Error::other(other),
        }
    }
}

/// An owned Job Object with JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE.
///
/// Dropping it closes the handle; when that is the last handle to the job,
/// the system terminates every process still associated with it.
///
/// It also owns the members it has pinned (see [`Self::wait_empty`]): one
/// SYNCHRONIZE handle per member process, keyed by pid, held until that
/// member is observed signalled. A held handle keeps its pid from being
/// reused, so the key cannot come to name another process.
#[derive(Debug)]
pub struct WindowsJob {
    handle: OwnedHandle,
    pinned: Mutex<Vec<(u32, OwnedHandle)>>,
}

impl WindowsJob {
    fn from_handle(handle: OwnedHandle) -> Self {
        Self {
            handle,
            pinned: Mutex::default(),
        }
    }

    pub fn new() -> Result<Self, WindowsJobError> {
        // SAFETY: both pointers may be null: a null SECURITY_ATTRIBUTES gives
        // the default descriptor and a non-inheritable handle, and a null name
        // creates an unnamed job. No Rust memory is touched.
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(WindowsJobError::Create {
                source: io::Error::last_os_error(),
            });
        }
        // SAFETY: `raw` is a new, non-null job handle that nothing else owns,
        // so OwnedHandle becomes its only closer.
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        let job = Self::from_handle(handle);
        // Only KILL_ON_JOB_CLOSE: never BREAKAWAY_OK or SILENT_BREAKAWAY_OK,
        // so every descendant stays in the job.
        let limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
            BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
                LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: the job handle is live for the call, and the pointer and
        // length describe `limits`, a fully initialized extended-limit struct
        // that outlives the call and is only read.
        let set = unsafe {
            SetInformationJobObject(
                job.raw(),
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if set == 0 {
            return Err(WindowsJobError::Configure {
                source: io::Error::last_os_error(),
            });
        }
        Ok(job)
    }

    fn raw(&self) -> RawHandle {
        self.handle.as_raw_handle()
    }

    pub fn assign(&self, process: BorrowedHandle<'_>) -> Result<(), WindowsJobError> {
        // SAFETY: both handles are borrowed and stay open for the call.
        if unsafe { AssignProcessToJobObject(self.raw(), process.as_raw_handle()) } == 0 {
            return Err(WindowsJobError::Assign {
                source: io::Error::last_os_error(),
            });
        }
        Ok(())
    }

    /// Pin every current member (see [`Self::wait_empty`]), then terminate
    /// every process in the job. Members are pinned first because a
    /// terminated member leaves the job's list and accounting before its
    /// process object is signalled, so a later listing could miss it.
    ///
    /// The job is terminated even when pinning fails, since stopping the tree
    /// comes before observing it; the pinning failure is then returned (as
    /// [`WindowsJobError::Query`]), so a caller never takes an unpinned stop
    /// for an observable one. A termination failure takes precedence.
    pub fn terminate(&self, exit_code: u32) -> Result<(), WindowsJobError> {
        let pinned = self.pin_members();
        // SAFETY: the job handle is owned by self and stays open for the call.
        if unsafe { TerminateJobObject(self.raw(), exit_code) } == 0 {
            return Err(WindowsJobError::Terminate {
                source: io::Error::last_os_error(),
            });
        }
        pinned
    }

    pub fn active_processes(&self) -> Result<u32, WindowsJobError> {
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        let size = size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32;
        let mut written = 0u32;
        // SAFETY: the job handle is open for the call; the pointer and `size`
        // describe `info`, a writable accounting struct, and `written` is a
        // writable u32. Both outlive the call.
        let queried = unsafe {
            QueryInformationJobObject(
                self.raw(),
                JobObjectBasicAccountingInformation,
                std::ptr::from_mut(&mut info).cast(),
                size,
                &mut written,
            )
        };
        if queried == 0 {
            return Err(WindowsJobError::Query {
                source: io::Error::last_os_error(),
            });
        }
        // A short write would leave ActiveProcesses unfilled, reading as 0.
        if written != size {
            return Err(WindowsJobError::Query {
                source: io::Error::from(io::ErrorKind::InvalidData),
            });
        }
        Ok(info.ActiveProcesses)
    }

    pub fn contains(&self, process: BorrowedHandle<'_>) -> Result<bool, WindowsJobError> {
        let mut result: BOOL = 0;
        // SAFETY: both handles are borrowed and stay open for the call, and
        // `result` is a writable BOOL that outlives it.
        if unsafe { IsProcessInJob(process.as_raw_handle(), self.raw(), &mut result) } == 0 {
            return Err(WindowsJobError::Query {
                source: io::Error::last_os_error(),
            });
        }
        Ok(result != 0)
    }

    /// Observe the job empty: pin whatever the job lists, on entry and on
    /// every poll, until BOTH the job's accounting reports no active process
    /// AND every pinned member is signalled (has exited), or fail with
    /// [`WindowsJobError::NotEmpty`] once `bound` has elapsed. A zero `bound`
    /// still checks once.
    ///
    /// The accounting count alone is not enough: it reaches 0 slightly before
    /// a terminated member's process object is signalled. Members are pinned
    /// here and by [`Self::terminate`] (just before it terminates), so every
    /// member either of them listed is waited on through its own process
    /// object.
    ///
    /// Pinning again on every poll narrows what the count alone covers to a
    /// member that is created and leaves the accounting between two polls
    /// (about 10 ms apart), or that left it before the first pin.
    /// Such a member is seen only through the accounting count, never through
    /// its own process object.
    pub async fn wait_empty(&self, bound: Duration) -> Result<(), WindowsJobError> {
        let deadline = tokio::time::Instant::now() + bound;
        loop {
            self.pin_members()?;
            let active = self.active_processes()?;
            let unsignalled = self.release_signalled()?;
            if active == 0 && unsignalled == 0 {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(WindowsJobError::NotEmpty {
                    active,
                    unsignalled,
                });
            }
            tokio::time::sleep(EMPTY_POLL).await;
        }
    }

    fn lock_pinned(&self) -> MutexGuard<'_, Vec<(u32, OwnedHandle)>> {
        // A panic while the list was held cannot leave an entry half-made:
        // each one is a complete (pid, OwnedHandle) pair, so the list is
        // still sound after poisoning.
        self.pinned.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The pids pinned and not yet released by an observation.
    #[cfg(test)]
    fn pinned_ids(&self) -> Vec<u32> {
        self.lock_pinned().iter().map(|(pid, _)| *pid).collect()
    }

    /// Pin every process the job lists now: open it with SYNCHRONIZE and keep
    /// the handle only if the process is in this job. A listed pid that can no
    /// longer be opened (ERROR_INVALID_PARAMETER: no such process) has already
    /// exited and is skipped; a pid reused by a process outside the job is
    /// skipped by the membership check. Any other failure fails closed. A pid
    /// already pinned is not opened again.
    fn pin_members(&self) -> Result<(), WindowsJobError> {
        let listed = self.member_ids()?;
        let mut pinned = self.lock_pinned();
        for pid in listed {
            if pinned.iter().any(|(known, _)| *known == pid) {
                continue;
            }
            if let Some(member) = self.open_member(pid)? {
                pinned.push(member);
            }
        }
        Ok(())
    }

    /// The pids the job lists now (JobObjectBasicProcessIdList), listed again
    /// with a larger buffer while the job reports more members than fit.
    fn member_ids(&self) -> Result<Vec<u32>, WindowsJobError> {
        let invalid = || WindowsJobError::Query {
            source: io::Error::from(io::ErrorKind::InvalidData),
        };
        let header_words = PID_LIST_HEADER / size_of::<usize>();
        let mut capacity = PID_LIST_START;
        for _ in 0..PID_LIST_ATTEMPTS {
            // usize words, so the buffer is aligned for the list's usize
            // fields; the two counts occupy the first `header_words`.
            let mut buffer = vec![0usize; header_words + capacity];
            let size = u32::try_from(buffer.len() * size_of::<usize>()).map_err(|_| invalid())?;
            let mut written = 0u32;
            // SAFETY: the job handle is open for the call; the pointer and
            // `size` describe `buffer`, which is writable, usize-aligned and
            // longer than one JOBOBJECT_BASIC_PROCESS_ID_LIST, and `written`
            // is a writable u32. Both outlive the call.
            let queried = unsafe {
                QueryInformationJobObject(
                    self.raw(),
                    JobObjectBasicProcessIdList,
                    buffer.as_mut_ptr().cast(),
                    size,
                    &mut written,
                )
            };
            let more = if queried == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_MORE_DATA as i32) {
                    return Err(WindowsJobError::Query { source: error });
                }
                true
            } else {
                false
            };
            // SAFETY: `buffer` is usize-aligned (the list's alignment), longer
            // than the struct and fully initialized, and the struct is plain
            // integers, so every bit pattern is a valid value.
            let list = unsafe {
                buffer
                    .as_ptr()
                    .cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>()
                    .read()
            };
            let assigned = list.NumberOfAssignedProcesses as usize;
            let in_list = list.NumberOfProcessIdsInList as usize;
            if !more && in_list == assigned && in_list <= capacity {
                // A short write would leave listed pids unfilled, reading as 0.
                if (written as usize) < PID_LIST_HEADER + in_list * size_of::<usize>() {
                    return Err(invalid());
                }
                return buffer[header_words..header_words + in_list]
                    .iter()
                    .map(|&pid| u32::try_from(pid).map_err(|_| invalid()))
                    .collect();
            }
            // The job outgrew the buffer: size it for the reported count,
            // with room for members created before the next query.
            capacity = (capacity * 2).max(assigned + PID_LIST_START);
        }
        Err(WindowsJobError::Query {
            source: io::Error::other("job membership kept outgrowing every listing"),
        })
    }

    /// Open `pid` with SYNCHRONIZE and keep it only if it is in this job.
    fn open_member(&self, pid: u32) -> Result<Option<(u32, OwnedHandle)>, WindowsJobError> {
        // SAFETY: OpenProcess takes plain integers and touches no Rust memory;
        // the result is checked for null before use.
        let raw = unsafe {
            OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                pid,
            )
        };
        if raw.is_null() {
            let error = io::Error::last_os_error();
            // No process has this pid any more: the member already exited
            // and its process object is gone.
            if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
                return Ok(None);
            }
            return Err(WindowsJobError::Query { source: error });
        }
        // SAFETY: `raw` is a new, non-null process handle that nothing else owns.
        let process = unsafe { OwnedHandle::from_raw_handle(raw) };
        // The pid may have been reused between the listing and OpenProcess:
        // only a process in this job is a member.
        if !self.contains(process.as_handle())? {
            return Ok(None);
        }
        // SAFETY: the process handle is owned above, was opened with
        // PROCESS_QUERY_LIMITED_INFORMATION, and stays open for the call.
        let id = unsafe { GetProcessId(process.as_raw_handle()) };
        if id == 0 {
            return Err(WindowsJobError::Query {
                source: io::Error::last_os_error(),
            });
        }
        Ok(Some((id, process)))
    }

    /// Release every pinned member that is signalled (has exited), and return
    /// how many are not yet. A failed wait fails closed and releases nothing.
    fn release_signalled(&self) -> Result<usize, WindowsJobError> {
        let mut pinned = self.lock_pinned();
        let mut signalled = Vec::with_capacity(pinned.len());
        for (_, process) in pinned.iter() {
            // SAFETY: the process handle is owned by the pinned list, which
            // the lock keeps unchanged for the call; it was opened with
            // SYNCHRONIZE, and a zero timeout never blocks.
            match unsafe { WaitForSingleObject(process.as_raw_handle(), 0) } {
                WAIT_OBJECT_0 => signalled.push(true),
                WAIT_TIMEOUT => signalled.push(false),
                _ => {
                    return Err(WindowsJobError::Query {
                        source: io::Error::last_os_error(),
                    })
                }
            }
        }
        let mut verdicts = signalled.into_iter();
        pinned.retain(|_| !verdicts.next().unwrap_or(false));
        Ok(pinned.len())
    }
}

/// Spawn `command` suspended, place it in a new job, then let it run.
///
/// The command's creation flags are replaced by `CREATE_SUSPENDED | extra_flags`:
/// a flag set earlier on `command` is lost, so pass every other creation flag
/// the launch needs in `extra_flags` (engine callers pass 0). Never pass
/// `CREATE_BREAKAWAY_FROM_JOB` there: it would ask the child to leave an
/// enclosing job, which is the opposite of this launcher's purpose.
///
/// Never returns a running child outside a job: if containment fails, the
/// suspended child is terminated and reaped before the error is returned.
pub async fn spawn_contained(
    command: &mut Command,
    extra_flags: u32,
) -> Result<(Child, WindowsJob), WindowsJobError> {
    spawn_contained_with(command, extra_flags, WindowsJob::new, resume_primary_thread).await
}

/// `make_job` and `resume` are the seams the unit tests use to inject a
/// failure at each containment stage; production passes `WindowsJob::new` and
/// `resume_primary_thread`.
async fn spawn_contained_with(
    command: &mut Command,
    extra_flags: u32,
    make_job: impl FnOnce() -> Result<WindowsJob, WindowsJobError>,
    resume: impl FnOnce(u32) -> Result<(), (LaunchStage, io::Error)>,
) -> Result<(Child, WindowsJob), WindowsJobError> {
    command.creation_flags(CREATE_SUSPENDED | extra_flags);
    let mut child = command
        .spawn()
        .map_err(|source| WindowsJobError::Spawn { source })?;
    // From here until assignment the child exists outside any job. A crash in
    // this window leaves a suspended orphan that never ran, never a running
    // unowned child: its only thread does not start until resume_primary_thread.
    match contain(&child, make_job, resume) {
        Ok(job) => Ok((child, job)),
        Err(failure) => Err(abort_launch(&mut child, failure).await),
    }
}

struct ContainFailure {
    stage: LaunchStage,
    source: io::Error,
    // Held until the child is reaped, so dropping it (KILL_ON_JOB_CLOSE)
    // cannot race the abort's own TerminateProcess and exit code.
    job: Option<WindowsJob>,
}

fn contain(
    child: &Child,
    make_job: impl FnOnce() -> Result<WindowsJob, WindowsJobError>,
    resume: impl FnOnce(u32) -> Result<(), (LaunchStage, io::Error)>,
) -> Result<WindowsJob, ContainFailure> {
    let fail = |stage, source, job| ContainFailure { stage, source, job };
    let job =
        make_job().map_err(|error| fail(LaunchStage::CreateJob, error.into_source(), None))?;
    let Some(process) = process_handle(child) else {
        return Err(fail(
            LaunchStage::Assign,
            io::Error::other("child process handle unavailable"),
            Some(job),
        ));
    };
    if let Err(error) = job.assign(process) {
        return Err(fail(LaunchStage::Assign, error.into_source(), Some(job)));
    }
    // The pid cannot be reused while the thread is looked up and resumed: the
    // child is unreaped and its process handle is held open, which keeps the
    // id assigned to it.
    let Some(pid) = child.id() else {
        return Err(fail(
            LaunchStage::FindThread,
            io::Error::other("child process id unavailable"),
            Some(job),
        ));
    };
    if let Err((stage, source)) = resume(pid) {
        return Err(fail(stage, source, Some(job)));
    }
    Ok(job)
}

fn process_handle(child: &Child) -> Option<BorrowedHandle<'_>> {
    let raw = child.raw_handle()?;
    // SAFETY: tokio returns the handle only while it still owns the unreaped
    // child, and the borrow is tied to `child`, so the handle stays open for
    // the borrow's lifetime.
    Some(unsafe { BorrowedHandle::borrow_raw(raw) })
}

/// tokio exposes only the process handle, and std's own primary-thread handle
/// is reachable only through `ChildExt::main_thread_handle` on a std Child,
/// which tokio does not expose, so the suspended thread is found by enumeration.
///
/// The thread id comes from a snapshot, so it is checked again once a handle
/// pins the thread: an open thread handle keeps its thread object, and so its
/// id, from being reused, and GetProcessIdOfThread on that handle must name
/// `pid`, whose id the unreaped child keeps assigned (see `contain`). A thread
/// that exited between the snapshot and OpenThread, with its id reused by a
/// thread of another process, therefore fails here instead of being resumed.
/// ResumeThread must then report a previous suspend count of exactly 1, the
/// count CREATE_SUSPENDED leaves; any other count means the thread was not
/// the suspended primary thread this launch created, so the launch aborts.
fn resume_primary_thread(pid: u32) -> Result<(), (LaunchStage, io::Error)> {
    let thread_id = primary_thread_id(pid).map_err(|error| (LaunchStage::FindThread, error))?;
    resume_thread(thread_id, pid)
}

/// The per-thread step of [`resume_primary_thread`]: resume `thread_id` only
/// if a handle that pins it shows it belongs to `pid`, and only accept a
/// previous suspend count of exactly 1. Every failure is a Resume-stage error.
fn resume_thread(thread_id: u32, pid: u32) -> Result<(), (LaunchStage, io::Error)> {
    // SAFETY: OpenThread takes plain integers and touches no Rust memory; the
    // result is checked for null before use.
    let raw = unsafe {
        OpenThread(
            THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION,
            0,
            thread_id,
        )
    };
    if raw.is_null() {
        return Err((LaunchStage::Resume, io::Error::last_os_error()));
    }
    // SAFETY: `raw` is a new, non-null thread handle that nothing else owns.
    let thread = unsafe { OwnedHandle::from_raw_handle(raw) };
    // SAFETY: the thread handle is owned above, was opened with
    // THREAD_QUERY_LIMITED_INFORMATION, and stays open for the call.
    let owner = unsafe { GetProcessIdOfThread(thread.as_raw_handle()) };
    if owner == 0 {
        return Err((LaunchStage::Resume, io::Error::last_os_error()));
    }
    if owner != pid {
        return Err((
            LaunchStage::Resume,
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("thread {thread_id} belongs to process {owner}, not the child {pid}"),
            ),
        ));
    }
    // SAFETY: the thread handle is owned above, was opened with
    // THREAD_SUSPEND_RESUME, and stays open for the call.
    let previous = unsafe { ResumeThread(thread.as_raw_handle()) };
    if previous == u32::MAX {
        return Err((LaunchStage::Resume, io::Error::last_os_error()));
    }
    if previous != 1 {
        return Err((
            LaunchStage::Resume,
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("expected suspend count 1 on the child's primary thread, found {previous}"),
            ),
        ));
    }
    Ok(())
}

/// The id of the only thread of `pid`. A suspended child that never ran has
/// exactly one; any other count means this is not that child.
fn primary_thread_id(pid: u32) -> io::Result<u32> {
    // SAFETY: CreateToolhelp32Snapshot takes plain integers and touches no Rust
    // memory; the result is checked against INVALID_HANDLE_VALUE before use.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    // This API reports failure as INVALID_HANDLE_VALUE, not null, and that
    // value is the current-process pseudo-handle to OwnedHandle.
    if raw == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `raw` is a new snapshot handle, not INVALID_HANDLE_VALUE, that
    // nothing else owns.
    let snapshot = unsafe { OwnedHandle::from_raw_handle(raw) };
    let size = size_of::<THREADENTRY32>() as u32;
    let needed = (offset_of!(THREADENTRY32, th32OwnerProcessID) + size_of::<u32>()) as u32;
    let mut entry = THREADENTRY32 {
        dwSize: size,
        ..Default::default()
    };
    // SAFETY: the snapshot handle is open for the call, and `entry` is a
    // writable THREADENTRY32 whose dwSize holds its own size.
    let mut found = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) } != 0;
    let mut threads = Vec::new();
    loop {
        if !found {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                break;
            }
            return Err(error);
        }
        // A shorter entry leaves the owner id unwritten.
        if entry.dwSize < needed {
            return Err(io::Error::from(io::ErrorKind::InvalidData));
        }
        if entry.th32OwnerProcessID == pid {
            threads.push(entry.th32ThreadID);
        }
        entry.dwSize = size;
        // SAFETY: as for Thread32First: open snapshot, writable sized entry.
        found = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) } != 0;
    }
    match threads.as_slice() {
        [thread] => Ok(*thread),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "expected one thread in the suspended child, found {}",
                threads.len()
            ),
        )),
    }
}

async fn abort_launch(child: &mut Child, failure: ContainFailure) -> WindowsJobError {
    let ContainFailure { stage, source, job } = failure;
    let cleanup = match terminate_suspended(child) {
        Err(error) => Err(error),
        Ok(()) => match tokio::time::timeout(JOB_EMPTY_BOUND, child.wait()).await {
            Ok(waited) => waited,
            Err(_) => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "suspended child was not reaped within the bound",
            )),
        },
    };
    drop(job);
    match cleanup {
        Ok(status) => WindowsJobError::Contained {
            stage,
            source,
            exit_code: status.code().unwrap_or(-1),
        },
        Err(cleanup) => WindowsJobError::Uncontained {
            stage,
            source,
            cleanup,
        },
    }
}

fn terminate_suspended(child: &Child) -> io::Result<()> {
    let process = process_handle(child)
        .ok_or_else(|| io::Error::other("child process handle unavailable"))?;
    // SAFETY: the process handle is borrowed from the unreaped child and stays
    // open for the call.
    if unsafe { TerminateProcess(process.as_raw_handle(), LAUNCH_ABORT_EXIT_CODE) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::JobObjects::{
        JOB_OBJECT_LIMIT_BREAKAWAY_OK, JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentThreadId, GetExitCodeProcess, SuspendThread,
    };

    #[test]
    fn new_job_kills_on_close_and_allows_no_breakaway() {
        let job = WindowsJob::new().unwrap();
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
        let mut written = 0u32;
        // SAFETY: the job handle is open for the call; the pointer and `size`
        // describe `info`, a writable extended-limit struct, and `written` is
        // a writable u32. Both outlive the call.
        let queried = unsafe {
            QueryInformationJobObject(
                job.raw(),
                JobObjectExtendedLimitInformation,
                std::ptr::from_mut(&mut info).cast(),
                size,
                &mut written,
            )
        };
        assert_ne!(queried, 0, "{}", io::Error::last_os_error());
        assert_eq!(written, size);
        let flags = info.BasicLimitInformation.LimitFlags;
        assert_ne!(flags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, 0);
        assert_eq!(flags & JOB_OBJECT_LIMIT_BREAKAWAY_OK, 0);
        assert_eq!(flags & JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK, 0);
    }

    /// The dummy child is this lib test binary. Should containment or
    /// suspension ever regress and let it run, these inert arguments make it
    /// list no test and exit, instead of running this suite recursively.
    fn inert_child() -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--list", "--exact", "__vfa_never_matches__"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true);
        command
    }

    fn assert_contained_at(
        result: Result<(Child, WindowsJob), WindowsJobError>,
        expected: LaunchStage,
    ) {
        match result {
            Err(WindowsJobError::Contained {
                stage, exit_code, ..
            }) if stage == expected => assert_eq!(
                exit_code, LAUNCH_ABORT_EXIT_CODE as i32,
                "the aborted child must be reaped with the abort code, so it never ran"
            ),
            other => panic!("expected Contained at {expected}, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn assignment_failure_terminates_and_reaps_the_suspended_child() {
        let dir = tempfile::tempdir().unwrap();
        // A valid handle of the wrong type, so assignment fails. Never
        // INVALID_HANDLE_VALUE: that is the current-process pseudo-handle.
        let not_a_job = std::fs::File::create(dir.path().join("not-a-job")).unwrap();
        let result = spawn_contained_with(
            &mut inert_child(),
            0,
            || Ok(WindowsJob::from_handle(OwnedHandle::from(not_a_job))),
            |_| panic!("resume must not be reached after an assignment failure"),
        )
        .await;
        assert_contained_at(result, LaunchStage::Assign);
    }

    /// Opens the suspended child by pid from inside a `resume` seam, where the
    /// unreaped child still pins the pid, so the handle names that child and
    /// keeps naming it after it is reaped.
    fn open_observer(pid: u32) -> OwnedHandle {
        // SAFETY: OpenProcess takes plain integers and touches no Rust memory;
        // the result is checked for null before ownership is taken.
        let raw = unsafe {
            OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                pid,
            )
        };
        assert!(
            !raw.is_null(),
            "OpenProcess({pid}) failed: {}",
            io::Error::last_os_error()
        );
        // SAFETY: `raw` is a new, non-null process handle that nothing else owns.
        unsafe { OwnedHandle::from_raw_handle(raw) }
    }

    /// The child the observer names is already gone (signalled without
    /// waiting) and carries the abort code, so the abort really terminated
    /// and reaped it rather than only reporting that it did.
    fn assert_observed_aborted(observer: Option<OwnedHandle>) {
        let process = observer.expect("the resume seam must have opened the child");
        // SAFETY: the process handle is owned above, was opened with
        // SYNCHRONIZE, and stays open for the call; a zero timeout never blocks.
        let waited = unsafe { WaitForSingleObject(process.as_raw_handle(), 0) };
        assert_eq!(waited, WAIT_OBJECT_0, "the aborted child must be gone");
        let mut code = 0u32;
        // SAFETY: the process handle is owned above, was opened with
        // PROCESS_QUERY_LIMITED_INFORMATION, and `code` is a writable u32.
        let queried = unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) };
        assert_ne!(queried, 0, "{}", io::Error::last_os_error());
        assert_eq!(code, LAUNCH_ABORT_EXIT_CODE);
    }

    #[tokio::test]
    async fn find_thread_failure_terminates_and_reaps_the_suspended_child() {
        let mut observer = None;
        let result = spawn_contained_with(&mut inert_child(), 0, WindowsJob::new, |pid| {
            observer = Some(open_observer(pid));
            Err((
                LaunchStage::FindThread,
                io::Error::other("injected thread lookup failure"),
            ))
        })
        .await;
        assert_contained_at(result, LaunchStage::FindThread);
        assert_observed_aborted(observer);
    }

    #[tokio::test]
    async fn resume_failure_terminates_and_reaps_the_suspended_child() {
        let mut observer = None;
        let result = spawn_contained_with(&mut inert_child(), 0, WindowsJob::new, |pid| {
            observer = Some(open_observer(pid));
            Err((
                LaunchStage::Resume,
                io::Error::other("injected resume failure"),
            ))
        })
        .await;
        assert_contained_at(result, LaunchStage::Resume);
        assert_observed_aborted(observer);
    }

    fn open_thread(thread_id: u32) -> OwnedHandle {
        // SAFETY: OpenThread takes plain integers and touches no Rust memory;
        // the result is checked for null before ownership is taken.
        let raw = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, thread_id) };
        assert!(!raw.is_null(), "{}", io::Error::last_os_error());
        // SAFETY: `raw` is a new, non-null thread handle that nothing else owns.
        unsafe { OwnedHandle::from_raw_handle(raw) }
    }

    fn suspend(thread: &OwnedHandle) -> u32 {
        // SAFETY: the thread handle is owned by the caller, was opened with
        // THREAD_SUSPEND_RESUME, and stays open for the call.
        let previous = unsafe { SuspendThread(thread.as_raw_handle()) };
        assert_ne!(previous, u32::MAX, "{}", io::Error::last_os_error());
        previous
    }

    /// A primary thread suspended once more than CREATE_SUSPENDED left it
    /// (count 2) is not the thread this launch created: the per-thread step
    /// must refuse it, leave it suspended, and the launch must abort.
    #[tokio::test]
    async fn an_over_suspended_primary_thread_is_not_resumed() {
        let mut observer = None;
        let result = spawn_contained_with(&mut inert_child(), 0, WindowsJob::new, |pid| {
            observer = Some(open_observer(pid));
            let thread_id = primary_thread_id(pid).map_err(|e| (LaunchStage::FindThread, e))?;
            let thread = open_thread(thread_id);
            assert_eq!(suspend(&thread), 1, "CREATE_SUSPENDED leaves count 1");
            let refused = resume_thread(thread_id, pid);
            match &refused {
                Err((LaunchStage::Resume, error)) => {
                    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
                    assert!(error.to_string().contains("found 2"), "{error}");
                }
                other => panic!("an over-suspended thread must be refused: {other:?}"),
            }
            // Still suspended: the refused step dropped the count to 1 only.
            assert_eq!(suspend(&thread), 1, "the thread must not be running");
            refused
        })
        .await;
        assert_contained_at(result, LaunchStage::Resume);
        assert_observed_aborted(observer);
    }

    /// A thread id that belongs to another process (here the running test
    /// thread) must be refused before it is resumed.
    #[tokio::test]
    async fn a_thread_of_another_process_is_not_resumed() {
        let mut observer = None;
        let result = spawn_contained_with(&mut inert_child(), 0, WindowsJob::new, |pid| {
            observer = Some(open_observer(pid));
            // SAFETY: GetCurrentThreadId takes no argument and touches no memory.
            let foreign = unsafe { GetCurrentThreadId() };
            let refused = resume_thread(foreign, pid);
            match &refused {
                Err((LaunchStage::Resume, error)) => {
                    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
                    let owner = format!("belongs to process {}", std::process::id());
                    assert!(error.to_string().contains(&owner), "{error}");
                }
                other => panic!("a foreign thread must be refused: {other:?}"),
            }
            refused
        })
        .await;
        assert_contained_at(result, LaunchStage::Resume);
        assert_observed_aborted(observer);
    }

    #[test]
    fn fresh_job_has_no_active_process() {
        assert_eq!(WindowsJob::new().unwrap().active_processes().unwrap(), 0);
    }

    /// A live member that cannot exit on its own: the inert child, created
    /// suspended (and never resumed) inside a fresh job. A failing test drops
    /// the job, whose KILL_ON_JOB_CLOSE kills the member, so nothing leaks.
    fn job_with_suspended_member() -> (WindowsJob, std::process::Child) {
        let job = WindowsJob::new().unwrap();
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--list", "--exact", "__vfa_never_matches__"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_SUSPENDED);
        let mut child = command.spawn().unwrap();
        if let Err(error) = job.assign(child.as_handle()) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("cannot assign the suspended member to the job: {error}");
        }
        (job, child)
    }

    fn signalled(child: &std::process::Child) -> bool {
        // SAFETY: the std Child owns its process handle (opened with full
        // access) and keeps it open for the call; a zero timeout never blocks.
        unsafe { WaitForSingleObject(child.as_handle().as_raw_handle(), 0) == WAIT_OBJECT_0 }
    }

    /// terminate() pins every live member before it terminates the job, so a
    /// member that leaves the job's accounting is still waited on through its
    /// own process object, and an observed-empty job has it signalled.
    #[tokio::test]
    async fn terminate_pins_live_members_before_terminating() {
        let (job, mut child) = job_with_suspended_member();
        job.terminate(JOB_TERMINATE_EXIT_CODE).unwrap();
        assert_eq!(
            job.pinned_ids(),
            vec![child.id()],
            "terminate must pin the live member before terminating it"
        );
        job.wait_empty(JOB_EMPTY_BOUND)
            .await
            .expect("a terminated job must be observed empty within the bound");
        assert!(
            signalled(&child),
            "an observed-empty job must have every pinned member already signalled"
        );
        assert!(job.pinned_ids().is_empty(), "observed members are released");
        assert_eq!(
            child.wait().unwrap().code(),
            Some(JOB_TERMINATE_EXIT_CODE as i32)
        );
    }

    /// wait_empty() pins again on every poll, so a member that joins the job
    /// after the wait started is waited on through its own process object.
    #[tokio::test]
    async fn wait_empty_pins_a_member_that_joins_while_it_polls() {
        let (job, mut first) = job_with_suspended_member();
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--list", "--exact", "__vfa_never_matches__"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_SUSPENDED);
        let mut late = command.spawn().unwrap();
        let joined = async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            if let Err(error) = job.assign(late.as_handle()) {
                // Outside the job nothing else would ever end the suspended child.
                let _ = late.kill();
                let _ = late.wait();
                panic!("cannot assign the late member to the job: {error}");
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
            job.pinned_ids()
        };
        let (waited, pinned) = tokio::join!(job.wait_empty(Duration::from_millis(300)), joined);
        assert!(
            matches!(waited, Err(WindowsJobError::NotEmpty { .. })),
            "live members keep the job non-empty: {waited:?}"
        );
        assert!(
            pinned.contains(&first.id()) && pinned.contains(&late.id()),
            "a member that joined during the wait must be pinned on a later poll: {pinned:?}"
        );
        job.terminate(JOB_TERMINATE_EXIT_CODE).unwrap();
        job.wait_empty(JOB_EMPTY_BOUND).await.unwrap();
        assert!(signalled(&first) && signalled(&late));
        let _ = first.wait();
        let _ = late.wait();
    }

    /// The pid-reuse guard: a live process outside the job (this test
    /// process) is never pinned, even when its pid is offered as if listed.
    #[test]
    fn a_process_outside_the_job_is_never_pinned() {
        let job = WindowsJob::new().unwrap();
        assert!(
            job.open_member(std::process::id()).unwrap().is_none(),
            "only a member of this job may be pinned"
        );
        assert!(job.pinned_ids().is_empty());
    }

    /// wait_empty() pins what the job lists at entry, even when nothing
    /// terminated the job, and reports a live pinned member as not yet exited.
    #[tokio::test]
    async fn wait_empty_pins_and_reports_a_live_member() {
        let (job, mut child) = job_with_suspended_member();
        match job.wait_empty(Duration::from_millis(50)).await {
            Err(WindowsJobError::NotEmpty {
                active,
                unsignalled,
            }) => {
                assert_eq!(active, 1, "the live member is counted");
                assert_eq!(unsignalled, 1, "the live member is pinned and unsignalled");
            }
            other => panic!("a job with a live member must not be observed empty: {other:?}"),
        }
        assert_eq!(job.pinned_ids(), vec![child.id()]);
        assert!(!signalled(&child), "wait_empty only observes");
        job.terminate(JOB_TERMINATE_EXIT_CODE).unwrap();
        assert_eq!(
            job.pinned_ids(),
            vec![child.id()],
            "a pinned pid is not pinned twice"
        );
        job.wait_empty(JOB_EMPTY_BOUND).await.unwrap();
        assert!(signalled(&child));
        assert_eq!(
            child.wait().unwrap().code(),
            Some(JOB_TERMINATE_EXIT_CODE as i32)
        );
    }
}
