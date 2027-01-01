//! Explicit real-window probes: the bootstrap, the foreground bridge, the
//! shell's checkout picker, the catalog's search, filters and refresh and, on
//! Windows only, native process admission and worker shutdown. Every other
//! admission or worker-shutdown target fails closed. `app_launch` alone starts
//! the shipped application binary; every other scenario's child builds its own
//! application inside this test binary.

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Entity, QuitMode, Window, WindowOptions,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    pin::pin,
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    rc::Rc,
    sync::{Arc, mpsc},
    task::{Context, Poll, Waker},
    thread::{self, JoinHandle, ThreadId},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vfa_desktop::app::DesktopApp;
use vfa_desktop::catalog::freshness;
use vfa_desktop::engine_bridge::EngineBridge;
use vfa_engine::{
    engine::{
        catalog::{CatalogController, SearchQuery},
        contracts::{
            EngineError, ReportCompletion, ReportOutcome, RequestId, RequestPhase, ShutdownChoice,
            SourceWatchStatus,
        },
        evidence::{AuditStatus, EvidenceController, ProbeOutcome},
        operations::{ProcessOutput, ProcessStreams},
        profile::{ProfileError, ProfileOwner, ProfilePaths},
        runtime::{EngineClient, EngineHost},
        session::SourceSession,
        snapshot::CollectionKind,
    },
    headless::{ReportProducer, ReportRequest},
    models::report::{OutputFormat, ReportType},
    persistence::operations::{CommitReceipt, OperationJournal},
    subprocess::{
        bounded::OutputProtocol,
        program::{ProgramError, ProgramSpec},
    },
};

// TUI owns this source's edition-2021 formatting; Desktop uses edition 2024.
#[rustfmt::skip]
#[path = "../../vfa-engine/tests/support/fixture_dir.rs"]
mod fixture_dir;

#[path = "support/reachability.rs"]
mod reachability;

/// R14.4: cancel-to-terminal bound, also the slack allowed after a timeout.
const CANCEL_BOUND: Duration = Duration::from_secs(10);
/// The admission scenario's timeout operation; far below its helper's hold.
const ADMISSION_TIMEOUT: Duration = Duration::from_secs(2);
const LONG: Duration = Duration::from_secs(60);

type Observation = Rc<RefCell<Option<Result<Value, String>>>>;

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn file_digest(path: &Path) -> Result<String, String> {
    let mut source = File::open(path).map_err(|error| error.to_string())?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let count = source
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if count == 0 {
            return Ok(format!("{:x}", hash.finalize()));
        }
        hash.update(&buffer[..count]);
    }
}

fn write_new(path: &Path, value: &Value) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("Cannot create evidence: {error}"))?;
    serde_json::to_writer_pretty(&mut file, value).map_err(|error| error.to_string())?;
    file.write_all(b"\n").map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())
}

fn compatible_host(backend: &str) -> bool {
    match backend {
        "x11" | "wayland" => cfg!(all(target_os = "linux", target_arch = "x86_64")),
        "macos" => cfg!(all(target_os = "macos", target_arch = "aarch64")),
        "windows" => cfg!(all(
            target_os = "windows",
            target_arch = "x86_64",
            target_env = "msvc"
        )),
        _ => false,
    }
}

fn admission_unsupported(backend: &str) -> String {
    format!(
        "--scenario admission is not implemented on the {backend} target: native admission runs \
         only with --backend windows on Windows; macOS and Linux remain DEFERRED/UNVERIFIED"
    )
}

/// The engine's own helper source, compiled once per digest as tests/bridge.rs does.
fn helper() -> PathBuf {
    fixture_dir::compiled_helper(
        "output-budget",
        "output-helper",
        "vfa_output_helper",
        include_str!("../../vfa-engine/tests/support/process_helper.rs"),
    )
}

/// The helper's fixture directory is the cwd: only modes that write nothing.
fn spec(helper: &Path, args: &[&str]) -> Result<ProgramSpec, String> {
    spec_in(
        helper,
        helper.parent().ok_or("Helper has no directory")?,
        args,
    )
}

fn spec_in(helper: &Path, directory: &Path, args: &[&str]) -> Result<ProgramSpec, String> {
    ProgramSpec::resolve(
        helper,
        args.iter().map(Into::into).collect(),
        directory,
        vec![],
    )
    .map_err(|error| error.to_string())
}

fn backend_of(window: &Window) -> &'static str {
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)) => "x11",
        Ok(RawWindowHandle::Wayland(_)) => "wayland",
        Ok(RawWindowHandle::AppKit(_)) => "macos",
        Ok(RawWindowHandle::Win32(_)) => "windows",
        _ => "unsupported",
    }
}

/// In this snapshot frame callbacks run BEFORE draw/present, despite the API
/// comment. Force a draw turn, then observe on the next turn.
fn after_draw_turn(window: &Window, then: impl FnOnce(&mut Window, &mut App) + 'static) {
    window.on_next_frame(move |window, _| {
        window.refresh();
        window.on_next_frame(then);
    });
}

fn gpu_record(window: &Window) -> Option<Value> {
    window.gpu_specs().map(|gpu| {
        // WARP is listed as "Microsoft Basic Render Driver" and can arrive
        // without the software flag (research.md, "Native acceptance host
        // evaluation"), so the name counts too.
        let software_render =
            gpu.is_software_emulated || gpu.device_name == "Microsoft Basic Render Driver";
        json!({
            "device": gpu.device_name, "driver": gpu.driver_name,
            "driver_info": gpu.driver_info,
            "software_emulated": gpu.is_software_emulated,
            "software_render": software_render,
        })
    })
}

/// Engine probes end here, after their engine checks: one native frame turn
/// with the requested backend, a nonempty scene and reported GPU information,
/// then the window closes and the event loop quits.
fn close_after_frame(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    backend: String,
    mut value: Value,
    observed: Observation,
) -> Result<(), String> {
    handle
        .update(cx, move |_, window, _| {
            after_draw_turn(window, move |window, cx| {
                let actual = backend_of(window);
                let quads = window.painted_quads().len();
                let gpu = gpu_record(window);
                *observed.borrow_mut() =
                    Some(if actual != backend || quads == 0 || gpu.is_none() {
                        Err(format!(
                            "Native frame failed: backend {actual}, {quads} quads, GPU {}",
                            gpu.is_some()
                        ))
                    } else {
                        value["observed_backend"] = json!(actual);
                        value["native_frame_progress_observed"] = json!(true);
                        value["painted_quads"] = json!(quads);
                        value["gpu"] = json!(gpu);
                        Ok(value)
                    });
                window.remove_window();
                cx.quit();
            });
        })
        .map_err(|error| error.to_string())
}

fn write_observation(observation: Observation, output: &Path, missing: &str) -> Result<(), String> {
    let mut value = observation.take().ok_or(missing)??;
    value["event_loop_returned"] = json!(true);
    write_new(output, &value)
}

/// A persistent engine host owned by a real OS thread from startup through
/// its blocking join, so no join runs on the foreground.
struct OwnedHost {
    client: EngineClient,
    owner: JoinHandle<Result<ThreadId, String>>,
    finish: mpsc::Sender<()>,
}

fn own_host() -> Result<OwnedHost, String> {
    own_host_from(EngineHost::start)
}

/// As [`own_host`], with the host started by `start` on the owner thread.
fn own_host_from(
    start: impl FnOnce() -> Result<(EngineHost, EngineClient), EngineError> + Send + 'static,
) -> Result<OwnedHost, String> {
    let (ready, client) = mpsc::sync_channel(1);
    let (finish, finished) = mpsc::channel::<()>();
    let owner = thread::spawn(move || {
        let (host, client) = start().map_err(|error| error.to_string())?;
        ready.send(client).map_err(|error| error.to_string())?;
        if finished.recv().is_err() {
            host.request_shutdown(ShutdownChoice::Cancel);
        }
        host.join().map_err(|error| error.to_string())?;
        Ok::<_, String>(thread::current().id())
    });
    let client = client.recv().map_err(|error| error.to_string())?;
    Ok(OwnedHost {
        client,
        owner,
        finish,
    })
}

/// Call after the host's ShutdownTicket resolved: the owner joins off the UI thread.
async fn join_off_foreground(
    owner: JoinHandle<Result<ThreadId, String>>,
    finish: mpsc::Sender<()>,
    foreground: ThreadId,
    cx: &AsyncApp,
) -> Result<ThreadId, String> {
    finish.send(()).map_err(|error| error.to_string())?;
    let joined = cx
        .background_spawn(async move {
            owner
                .join()
                .map_err(|_| "Join owner panicked".to_string())?
        })
        .await?;
    if joined == foreground {
        return Err("Engine joined on foreground".into());
    }
    Ok(joined)
}

fn bridge_child(backend: String, output: PathBuf) -> Result<(), String> {
    // macOS exits inside its event loop (see native_child), so this scenario,
    // which writes after the loop returns, stays limited to X11, Wayland and Windows.
    if !matches!(backend.as_str(), "x11" | "wayland" | "windows") || !compatible_host(&backend) {
        return Err(
            "The foreground bridge supports x11/wayland on Linux and windows on Windows".into(),
        );
    }
    let foreground = thread::current().id();
    let OwnedHost {
        client,
        owner,
        finish,
    } = own_host()?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    // Own both observer and application task until the event loop returns.
    let observer = Rc::new(RefCell::new(None));
    let retained_observer = observer.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let setup = (|| {
                let (handle, _) = vfa_desktop::open_bootstrap(cx, WindowOptions::default())?;
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vfa-engine/tests/fixtures")
                    .canonicalize().map_err(|error| error.to_string())?;
                let bridge = cx.new(|_| EngineBridge::new(client.clone()));
                let id = bridge.update(cx, |bridge, cx| bridge.build_report(ReportRequest {
                    catalog_root: root.clone(),
                    registry_path: root.join("not-configured-registry.toml"),
                    policy_path: root.join("not-configured-policy.toml"),
                    index_path: root.join("never-created-index.sqlite"),
                    report_types: vec![ReportType::Summary], format: OutputFormat::Json,
                    workspace_filter: None,
                    allow_empty_policy: false,
                    producer: ReportProducer { name: "native-foreground-probe".into(), version: "fixture".into() },
                }, cx)).map_err(|error| error.to_string())?;
                let mut owner = Some(owner);
                let mut finish = Some(finish);
                let failed = captured.clone();
                *retained_observer.borrow_mut() = Some(cx.observe(&bridge, move |bridge, cx| {
                    let Some(result) = bridge.read(cx).outcome(id) else { return; };
                    let valid = result.as_ref().is_ok_and(|outcome| {
                        outcome.request_id == id && matches!(&outcome.completion,
                            ReportCompletion::Report { report, .. }
                            if report.producer.name == "native-foreground-probe" && report.provenance.catalog_root == root)
                    }) && thread::current().id() == foreground;
                    let Some(owner) = owner.take() else { return; };
                    if !valid {
                        *failed.borrow_mut() = Some(Err("Owned foreground report validation failed".into()));
                        cx.quit();
                        return;
                    }
                    let stopped = bridge.read(cx).request_shutdown(ShutdownChoice::Wait);
                    let finish = finish.take().expect("single finish signal");
                    let captured = failed.clone();
                    let backend = backend.clone();
                    let bridge = bridge.clone();
                    *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                        let result = async {
                            stopped.wait().await.map_err(|error| error.to_string())?;
                            let joined = join_off_foreground(owner, finish, foreground, cx).await?;
                            bridge.update(cx, |bridge, _| bridge.release(id))
                                .map_err(|error| error.to_string())?;
                            close_after_frame(handle, cx, backend, json!({
                                "foreground_report_delivered": true,
                                "runtime_stopped": true, "engine_host_joined_off_foreground": true,
                                "foreground_thread": format!("{foreground:?}"), "join_owner_thread": format!("{joined:?}"),
                                "request_id": id.get(),
                            }), captured.clone())
                        }.await;
                        if let Err(error) = result {
                            *captured.borrow_mut() = Some(Err(error));
                            cx.update(|cx| cx.quit());
                        }
                    }));
                }));
                // Keep the entity alive through the actual subscription, not a detached task.
                cx.set_global(BridgeProbeEntity { _entity: bridge });
                Ok::<_, String>(())
            })();
            if let Err(error) = setup {
                *captured.borrow_mut() = Some(Err(error));
                cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
            }
        });
    write_observation(
        observation,
        &output,
        "Event loop returned without a foreground report",
    )
}

struct BridgeProbeEntity {
    _entity: Entity<EngineBridge>,
}
impl gpui_kit::Global for BridgeProbeEntity {}

/// Resolves on the foreground once the bridge delivered `id`: the bridge's own
/// notify wakes it through a GPUI observer, so no sleep or poll orders steps.
async fn delivered(
    bridge: &Entity<EngineBridge>,
    id: RequestId,
    cx: &mut AsyncApp,
) -> Result<Arc<ReportOutcome>, String> {
    let state: Rc<RefCell<(bool, Option<Waker>)>> = Rc::default();
    let signal = state.clone();
    let _observer = cx.update(|cx| {
        state.borrow_mut().0 = bridge.read(cx).outcome(id).is_some();
        cx.observe(bridge, move |bridge, cx| {
            if bridge.read(cx).outcome(id).is_some() {
                let waker = {
                    let mut signal = signal.borrow_mut();
                    signal.0 = true;
                    signal.1.take()
                };
                if let Some(waker) = waker {
                    waker.wake();
                }
            }
        })
    });
    std::future::poll_fn(|task| {
        let mut state = state.borrow_mut();
        if state.0 {
            Poll::Ready(())
        } else {
            state.1 = Some(task.waker().clone());
            Poll::Pending
        }
    })
    .await;
    cx.update(|cx| bridge.read(cx).outcome(id).cloned())
        .ok_or("Delivered outcome vanished")?
        .map_err(|error| error.to_string())
}

fn start(
    bridge: &Entity<EngineBridge>,
    cx: &mut AsyncApp,
    program: ProgramSpec,
    timeout: Duration,
) -> Result<(RequestId, ProcessOutput), String> {
    bridge
        .update(cx, |bridge, cx| {
            bridge.start_process(program, timeout, OutputProtocol::Text, cx)
        })
        .map_err(|error| error.to_string())
}

/// Child times are fractional milliseconds on one monotonic clock, so a strict
/// order between two facts microseconds apart is still decidable.
fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}

/// Reads delivered stdout until `line` and returns when it was seen. Dropping
/// the streams afterwards discards and counts undrained records, never a stop.
async fn seen_at(streams: ProcessStreams, line: &str, origin: Instant) -> Option<f64> {
    let (mut stdout, _stderr) = streams;
    while let Some(record) = stdout.recv().await {
        if record.text().trim_end() == line {
            return Some(ms(origin.elapsed()));
        }
    }
    None
}

/// One step's delivered terminal and the supervisor's own facts, recorded on
/// the foreground at delivery. Evidence, not a verdict: the parent decides PASS.
fn step_record(
    step: &str,
    delivered: &Arc<ReportOutcome>,
    retained: &Option<Arc<ReportOutcome>>,
    started: Instant,
    origin: Instant,
    foreground: ThreadId,
) -> Value {
    let (terminal, facts, cancellation_requested) = match &delivered.completion {
        ReportCompletion::Process {
            terminal,
            facts,
            cancellation_requested,
        } => (
            format!("{terminal:?}"),
            facts.as_ref(),
            Some(*cancellation_requested),
        ),
        ReportCompletion::CancelledBeforeStart => ("CancelledBeforeStart".into(), None, None),
        other => (format!("Unexpected {other:?}"), None, None),
    };
    json!({
        "step": step, "terminal": terminal, "cancellation_requested": cancellation_requested,
        "exit_code": facts.and_then(|facts| facts.exit_code),
        "root_wait_observed": facts.map(|facts| facts.root_wait_observed),
        "root_reaped": facts.map(|facts| facts.root_reaped),
        "descendant_cleanup_verified": facts.map(|facts| facts.descendant_cleanup_verified),
        // Debug text, or null when the supervisor reported none.
        "io_error": facts.and_then(|facts| facts.io_error.map(|error| format!("{error:?}"))),
        "protocol_error": facts.and_then(|facts| facts.protocol_error.map(|error| format!("{error:?}"))),
        "delivered_is_retained": retained.as_ref().is_some_and(|retained| Arc::ptr_eq(retained, delivered)),
        // By-construction record (every step runs in one foreground task), not an independent check.
        "foreground_delivery": thread::current().id() == foreground,
        "elapsed_ms": ms(started.elapsed()),
        "completed_at_ms": ms(origin.elapsed()),
    })
}

/// The admission child's helper, compiled by the parent, so that the child
/// starts no compiler inside the job of the inherited-job run.
const ADMISSION_HELPER: &str = "VFA_ADMISSION_HELPER";
/// Set for the inherited-job run only: the child does nothing until the parent
/// has placed it in the job and written the gate byte to its stdin.
const ADMISSION_GATE: &str = "VFA_ADMISSION_GATE";
/// How long the harness's job may take to read empty once its child ended.
const INHERITED_EMPTY: Duration = Duration::from_secs(5);

/// The operating system's own word on processes and jobs, for admission only.
/// The job is the engine's public type; the four process queries have no safe
/// binding among this target's dependencies.
#[cfg(windows)]
mod os_facts {
    use std::{
        ffi::c_void,
        io,
        os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle},
        process::Child,
    };
    use vfa_engine::subprocess::windows::{JOB_TERMINATE_EXIT_CODE, WindowsJob};

    /// What a process carries when a job stop ended it, not its own return.
    pub const JOB_STOP_CODE: u32 = JOB_TERMINATE_EXIT_CODE;

    const SYNCHRONIZE: u32 = 0x0010_0000;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 258;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn WaitForSingleObject(handle: *mut c_void, millis: u32) -> u32;
        fn GetExitCodeProcess(process: *mut c_void, code: *mut u32) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn IsProcessInJob(process: *mut c_void, job: *mut c_void, result: *mut i32) -> i32;
    }

    fn last_error(call: &str) -> String {
        format!("{call}: {}", io::Error::last_os_error())
    }

    /// A process opened while it was known to hold, so its PID named it; the
    /// handle then keeps naming it after it ends.
    pub struct Process(OwnedHandle);

    impl Process {
        pub fn open(pid: u32) -> Result<Self, String> {
            // SAFETY: OpenProcess takes plain values and touches no Rust memory.
            let raw =
                unsafe { OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
            if raw.is_null() {
                return Err(last_error("OpenProcess"));
            }
            // SAFETY: `raw` is a new, non-null handle that nothing else owns.
            Ok(Self(unsafe { OwnedHandle::from_raw_handle(raw) }))
        }

        /// Whether the process has ended, asked without waiting.
        pub fn ended(&self) -> Result<bool, String> {
            // SAFETY: the handle is owned by self, was opened with SYNCHRONIZE
            // and stays open for the call; a zero timeout never blocks.
            match unsafe { WaitForSingleObject(self.0.as_raw_handle(), 0) } {
                WAIT_OBJECT_0 => Ok(true),
                WAIT_TIMEOUT => Ok(false),
                _ => Err(last_error("WaitForSingleObject")),
            }
        }

        pub fn exit_code(&self) -> Result<u32, String> {
            let mut code = 0;
            // SAFETY: the handle is owned by self and allows the query, and
            // `code` is a writable u32 that outlives the call.
            if unsafe { GetExitCodeProcess(self.0.as_raw_handle(), &mut code) } == 0 {
                return Err(last_error("GetExitCodeProcess"));
            }
            Ok(code)
        }
    }

    /// Whether this process is in any job at all, an ambient one included.
    pub fn in_any_job() -> Result<bool, String> {
        let mut inside = 0;
        // SAFETY: GetCurrentProcess returns a pseudo-handle that needs no
        // close, a null job asks about any job, and `inside` is a writable
        // BOOL that outlives the call.
        if unsafe { IsProcessInJob(GetCurrentProcess(), std::ptr::null_mut(), &mut inside) } == 0 {
            return Err(last_error("IsProcessInJob"));
        }
        Ok(inside != 0)
    }

    /// The harness's own job. Closing it kills whatever is still inside.
    pub struct Job(WindowsJob);

    impl Job {
        pub fn new() -> Result<Self, String> {
            WindowsJob::new().map(Self).map_err(|e| e.to_string())
        }
        pub fn assign(&self, child: &Child) -> Result<(), String> {
            self.0.assign(child.as_handle()).map_err(|e| e.to_string())
        }
        pub fn contains(&self, child: &Child) -> Result<bool, String> {
            self.0
                .contains(child.as_handle())
                .map_err(|e| e.to_string())
        }
        /// How many live processes the operating system counts in the job.
        pub fn active(&self) -> Result<u32, String> {
            self.0.active_processes().map_err(|e| e.to_string())
        }
    }
}

/// Admission fails closed before it reaches any of these.
#[cfg(not(windows))]
mod os_facts {
    use std::process::Child;

    pub const JOB_STOP_CODE: u32 = 0x5646_4102;
    const ONLY: &str = "Windows only";

    pub enum Process {}

    impl Process {
        pub fn open(_: u32) -> Result<Self, String> {
            Err(ONLY.into())
        }
        pub fn ended(&self) -> Result<bool, String> {
            match *self {}
        }
        pub fn exit_code(&self) -> Result<u32, String> {
            match *self {}
        }
    }

    pub fn in_any_job() -> Result<bool, String> {
        Err(ONLY.into())
    }

    pub enum Job {}

    impl Job {
        pub fn new() -> Result<Self, String> {
            Err(ONLY.into())
        }
        pub fn assign(&self, _: &Child) -> Result<(), String> {
            match *self {}
        }
        pub fn contains(&self, _: &Child) -> Result<bool, String> {
            match *self {}
        }
        pub fn active(&self) -> Result<u32, String> {
            match *self {}
        }
    }
}

/// A Wait shutdown of a held root on one host, then, on a second, timeout,
/// prelaunch cancel, a missing executable, a root that exits before its
/// descendant and a Cancel shutdown of a live tree, each observed by
/// foreground events.
async fn admission_steps(
    cx: &mut AsyncApp,
    hosts: [OwnedHost; 2],
    helper: &Path,
    foreground: ThreadId,
) -> Result<Vec<Value>, String> {
    let text = |error: vfa_engine::engine::contracts::EngineError| error.to_string();
    let origin = Instant::now();
    let mut steps = Vec::new();
    let [first, second] = hosts;

    // a. A Wait shutdown while the root runs: it cannot exit until `release`
    // exists in its own fresh cwd, so the ticket must still be pending then.
    let OwnedHost {
        client,
        owner,
        finish,
    } = first;
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let cwd = tempfile::tempdir().map_err(|error| error.to_string())?;
    let started = Instant::now();
    let program = spec_in(helper, cwd.path(), &["output-release", "60000"])?;
    let (id, output) = start(&bridge, cx, program, LONG)?;
    let streams = output.streams().await;
    let launched = streams.is_some();
    let waiting_seen_at = seen_at(
        streams.ok_or("The Wait root never launched")?,
        "waiting",
        origin,
    )
    .await;
    let phase = cx.update(|cx| bridge.read(cx).phase(id)).map_err(text)?;
    let shutdown_requested_at = ms(origin.elapsed());
    let stopped = cx.update(|cx| bridge.read(cx).request_shutdown(ShutdownChoice::Wait));
    let mut stopped = pin!(stopped.wait());
    let pending_before_release = stopped
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
        .is_pending();
    fs::write(cwd.path().join("release"), b"").map_err(|error| error.to_string())?;
    stopped.await.map_err(text)?;
    // Read at ticket resolution: the outcome must already be published.
    let retained = client.outcome(id).map_err(text)?;
    let outcome = delivered(&bridge, id, cx).await?;
    let mut step = step_record(
        "wait-shutdown",
        &outcome,
        &retained,
        started,
        origin,
        foreground,
    );
    step["launched"] = json!(launched);
    step["waiting_seen_at_ms"] = json!(waiting_seen_at);
    step["phase_at_shutdown_request"] = json!(format!("{phase:?}"));
    step["shutdown_requested_at_ms"] = json!(shutdown_requested_at);
    step["shutdown_ticket_pending_before_release"] = json!(pending_before_release);
    step["outcome_retained_at_shutdown_ticket"] = json!(retained.is_some());
    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
    // By construction: join_off_foreground already fails a foreground join.
    step["engine_host_joined_off_foreground"] = json!(joined != foreground);
    steps.push(step);
    bridge
        .update(cx, |bridge, _| bridge.release(id))
        .map_err(text)?;

    // b1. A timeout stops a held root; Windows verifies the job cleanup.
    let OwnedHost {
        client,
        owner,
        finish,
    } = second;
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let started = Instant::now();
    let (timed, output) = start(
        &bridge,
        cx,
        spec(helper, &["output-hold", "60000"])?,
        ADMISSION_TIMEOUT,
    )?;
    // Delivered streams prove the timed operation holds the single active slot.
    let launched = output.streams().await.is_some();
    // b2. Queued behind it, cancelled before it can begin.
    let queued_started = Instant::now();
    let (queued, queued_output) = start(&bridge, cx, spec(helper, &["exit", "0"])?, LONG)?;
    let queued_phase = cx
        .update(|cx| bridge.read(cx).phase(queued))
        .map_err(text)?;
    let cancellation = cx
        .update(|cx| bridge.read(cx).cancel(queued))
        .map_err(text)?;
    let outcome = delivered(&bridge, timed, cx).await?;
    let retained = client.outcome(timed).map_err(text)?;
    let mut step = step_record("timeout", &outcome, &retained, started, origin, foreground);
    step["launched"] = json!(launched);
    steps.push(step);
    let outcome = delivered(&bridge, queued, cx).await?;
    let retained = client.outcome(queued).map_err(text)?;
    let mut step = step_record(
        "prelaunch-cancel",
        &outcome,
        &retained,
        queued_started,
        origin,
        foreground,
    );
    step["phase_before_cancel"] = json!(format!("{queued_phase:?}"));
    step["cancellation"] = json!(format!("{cancellation:?}"));
    step["launched"] = json!(queued_output.streams().await.is_some());
    steps.push(step);
    for id in [timed, queued] {
        bridge
            .update(cx, |bridge, _| bridge.release(id))
            .map_err(text)?;
    }

    // b3. An executable that is not there. Admission refuses a path that never
    // existed, so the bridge only sees a file that vanished after admission: a
    // copy of the helper that would leave a marker in its cwd if it ever ran.
    let cwd = tempfile::tempdir().map_err(|error| error.to_string())?;
    let never_existed = match ProgramSpec::resolve(
        &cwd.path().join("never-existed.exe"),
        vec![],
        cwd.path(),
        vec![],
    ) {
        Ok(_) => "admitted".to_string(),
        Err(ProgramError::Path { field, source }) => format!("{field}: {:?}", source.kind()),
        Err(_) => "another refusal".to_string(),
    };
    let vanished = cwd.path().join("vanished.exe");
    fs::copy(helper, &vanished).map_err(|error| error.to_string())?;
    let program = spec_in(&vanished, cwd.path(), &["output-marker"])?;
    fs::remove_file(&vanished).map_err(|error| error.to_string())?;
    let missing_at_start = !vanished.exists();
    let started = Instant::now();
    let (missing, output) = start(&bridge, cx, program, LONG)?;
    let outcome = delivered(&bridge, missing, cx).await?;
    let retained = client.outcome(missing).map_err(text)?;
    let mut step = step_record(
        "missing-executable",
        &outcome,
        &retained,
        started,
        origin,
        foreground,
    );
    step["never_existed_admission"] = json!(never_existed);
    step["executable_missing_at_start"] = json!(missing_at_start);
    step["launched"] = json!(output.streams().await.is_some());
    step["marker_written"] = json!(cwd.path().join("must-not-launch").exists());
    steps.push(step);
    bridge
        .update(cx, |bridge, _| bridge.release(missing))
        .map_err(text)?;

    // b4. On the same host, a root that exits on its own while its descendant,
    // which does not hold the output pipes, would live for another 30 s. The
    // root waits for its release file, so both PIDs still name them when opened.
    let cwd = tempfile::tempdir().map_err(|error| error.to_string())?;
    let started = Instant::now();
    let program = spec_in(helper, cwd.path(), &["job-orphan", "30000"])?;
    let (orphan, output) = start(&bridge, cx, program, LONG)?;
    let streams = output.streams().await;
    let launched = streams.is_some();
    let (mut stdout, _stderr) = streams.ok_or("The root-first tree never launched")?;
    let record = stdout
        .recv()
        .await
        .ok_or("The root-first tree reported nothing")?;
    let tree_seen_at = ms(origin.elapsed());
    let tree: Value = serde_json::from_str(record.text()).map_err(|error| error.to_string())?;
    let open = |key: &str| {
        tree[key]
            .as_u64()
            .and_then(|pid| u32::try_from(pid).ok())
            .ok_or_else(|| format!("No {key} PID"))
            .and_then(os_facts::Process::open)
    };
    let (root, descendant) = (open("root")?, open("descendant")?);
    let phase = cx
        .update(|cx| bridge.read(cx).phase(orphan))
        .map_err(text)?;
    let root_alive = !root.ended()?;
    let descendant_alive = !descendant.ended()?;
    let released_at = ms(origin.elapsed());
    fs::write(cwd.path().join("job-orphan-release"), b"").map_err(|error| error.to_string())?;
    let outcome = delivered(&bridge, orphan, cx).await?;
    // Asked at once and without waiting: the outcome claims both have ended.
    let (root_ended, descendant_ended) = (root.ended()?, descendant.ended()?);
    let retained = client.outcome(orphan).map_err(text)?;
    let mut step = step_record(
        "root-first-exit",
        &outcome,
        &retained,
        started,
        origin,
        foreground,
    );
    step["launched"] = json!(launched);
    step["tree_seen_at_ms"] = json!(tree_seen_at);
    step["phase_at_release"] = json!(format!("{phase:?}"));
    step["root_alive_before_release"] = json!(root_alive);
    step["descendant_alive_before_release"] = json!(descendant_alive);
    step["released_at_ms"] = json!(released_at);
    step["root_ended_at_delivery"] = json!(root_ended);
    step["descendant_ended_at_delivery"] = json!(descendant_ended);
    step["root_os_exit_code"] = json!(root.exit_code()?);
    step["descendant_os_exit_code"] = json!(descendant.exit_code()?);
    steps.push(step);
    bridge
        .update(cx, |bridge, _| bridge.release(orphan))
        .map_err(text)?;

    // b5. A live root with an unjoined descendant, then a Cancel shutdown.
    let started = Instant::now();
    let program = spec(
        helper,
        &["output-descendant", "60000", "60000", "shared", "text"],
    )?;
    let (tree, output) = start(&bridge, cx, program, LONG)?;
    let streams = output.streams().await;
    let launched = streams.is_some();
    let descendant_seen_at = seen_at(
        streams.ok_or("The descendant tree never launched")?,
        "descendant-started",
        origin,
    )
    .await;
    let phase = cx.update(|cx| bridge.read(cx).phase(tree)).map_err(text)?;
    let cancelled_at = Instant::now();
    let stopped = cx.update(|cx| bridge.read(cx).request_shutdown(ShutdownChoice::Cancel));
    stopped.wait().await.map_err(text)?;
    let retained = client.outcome(tree).map_err(text)?;
    let outcome = delivered(&bridge, tree, cx).await?;
    // Measured to foreground delivery, so an upper bound on cancel-to-terminal.
    let cancel_to_terminal = cancelled_at.elapsed();
    let mut step = step_record(
        "cancel-shutdown",
        &outcome,
        &retained,
        started,
        origin,
        foreground,
    );
    step["launched"] = json!(launched);
    step["descendant_started_observed"] = json!(descendant_seen_at.is_some());
    step["descendant_seen_at_ms"] = json!(descendant_seen_at);
    step["phase_at_cancel"] = json!(format!("{phase:?}"));
    step["cancel_requested_at_ms"] = json!(ms(cancelled_at - origin));
    step["outcome_retained_at_shutdown_ticket"] = json!(retained.is_some());
    step["cancel_to_terminal_ms"] = json!(ms(cancel_to_terminal));
    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
    // By construction: join_off_foreground already fails a foreground join.
    step["engine_host_joined_off_foreground"] = json!(joined != foreground);
    steps.push(step);
    bridge
        .update(cx, |bridge, _| bridge.release(tree))
        .map_err(text)?;
    Ok(steps)
}

fn admission_child(backend: String, output: PathBuf) -> Result<(), String> {
    if backend != "windows" || !compatible_host(&backend) {
        return Err(admission_unsupported(&backend));
    }
    if std::env::var_os(ADMISSION_GATE).is_some() {
        let mut gate = [0];
        std::io::stdin()
            .read_exact(&mut gate)
            .map_err(|_| "The admission gate never opened")?;
    }
    let in_any_job = os_facts::in_any_job()?;
    let foreground = thread::current().id();
    let helper = PathBuf::from(
        std::env::var_os(ADMISSION_HELPER).ok_or("The parent named no admission helper")?,
    );
    let hosts = [own_host()?, own_host()?];
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    // Own the application task until the event loop returns.
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let handle = match vfa_desktop::open_bootstrap(cx, WindowOptions::default()) {
                Ok((handle, _)) => handle,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let steps = admission_steps(cx, hosts, &helper, foreground).await?;
                    // Only after every engine step: one native frame, then close.
                    let value = json!({
                        "admission_steps": steps, "foreground_thread": format!("{foreground:?}"),
                        "process_id": std::process::id(), "in_any_job": in_any_job,
                    });
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    write_observation(
        observation,
        &output,
        "Event loop returned without an admission record",
    )
}

/// The admission child once more, inside a job this parent owns, so that every
/// job the engine makes is nested in an inherited one. Everything but `record`
/// is the parent's own observation. The child does nothing before the gate, and
/// the job refuses breakaway, so all it starts is counted in the job.
fn admission_inherited(
    executable: &Path,
    helper: &Path,
    backend: &str,
    base: &Path,
    budget: Duration,
) -> Result<Value, String> {
    let record = base.with_extension("json");
    let log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(base.with_extension("log"))
        .map_err(|e| e.to_string())?;
    // Declared first, so dropped last: on an early return the job's close ends
    // whatever the child left.
    let job = os_facts::Job::new()?;
    let started = Instant::now();
    let mut owned = OwnedProcess(
        Command::new(executable)
            .args(["--native-child", "admission", backend])
            .arg(&record)
            .env(ADMISSION_HELPER, helper)
            .env(ADMISSION_GATE, "1")
            .stdin(Stdio::piped())
            .stdout(log.try_clone().map_err(|e| e.to_string())?)
            .stderr(log)
            .spawn()
            .map_err(|e| format!("Cannot launch the inherited-job child: {e}"))?,
    );
    let contained_before = job.contains(&owned.0)?;
    job.assign(&owned.0)?;
    let contained = job.contains(&owned.0)?;
    let active_at_gate = job.active()?;
    owned
        .0
        .stdin
        .take()
        .ok_or("The gated child has no stdin")?
        .write_all(b"G")
        .map_err(|e| e.to_string())?;
    let mut peak = active_at_gate;
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = owned.0.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if started.elapsed() >= budget {
            timed_out = true;
            owned.0.kill().map_err(|e| e.to_string())?;
            break owned.0.wait().map_err(|e| e.to_string())?;
        }
        peak = peak.max(job.active()?);
        thread::sleep(Duration::from_millis(20));
    };
    let child_ms = ms(started.elapsed());
    let ended = Instant::now();
    let left = loop {
        let left = job.active()?;
        if left == 0 || ended.elapsed() >= INHERITED_EMPTY {
            break left;
        }
        thread::sleep(Duration::from_millis(10));
    };
    let value = fs::read(&record)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    Ok(json!({
        "child_process_id": owned.0.id(),
        "child_in_job_before_assignment": contained_before,
        "child_in_job_at_gate": contained,
        "active_at_gate": active_at_gate,
        "peak_active": peak,
        "active_after_child": left,
        "empty_after_ms": ms(ended.elapsed()),
        "timed_out": timed_out, "child_exit_code": status.code(),
        "child_ms": child_ms, "budget_ms": budget.as_millis(),
        "record": value,
    }))
}

/// Both admission runs: the child on its own, then inside the harness's job,
/// where every step must pass again.
fn admission_failures(value: &Value, child_ms: f64) -> Vec<String> {
    let mut failures = admission_run_failures(value, child_ms);
    let inherited = &value["inherited_job"];
    let record = &inherited["record"];
    let mut check = |passed: bool, name: &str| {
        if !passed {
            failures.push(format!("inherited-job: {name}"));
        }
    };
    for (key, expected) in [
        ("child_in_job_before_assignment", json!(false)),
        ("child_in_job_at_gate", json!(true)),
        // Nothing but the gated child: it had started no process yet.
        ("active_at_gate", json!(1)),
        // Not a test of the engine's own cleanup: the child's end closes the
        // engine's kill-on-close jobs, which also empties them. The per-step
        // flags and the OS exit code in the root-first-exit step carry that evidence.
        ("active_after_child", json!(0)),
        ("timed_out", json!(false)),
        ("child_exit_code", json!(0)),
    ] {
        check(inherited.get(key) == Some(&expected), key);
    }
    check(
        inherited["peak_active"]
            .as_u64()
            .is_some_and(|peak| peak >= 2),
        "a process the child started was counted in the harness's job",
    );
    check(
        record["process_id"].is_u64() && record["process_id"] == inherited["child_process_id"],
        "the record comes from the process in the job",
    );
    // Necessary, not sufficient: an ambient job (Cargo's, a terminal's) also
    // answers true. child_in_job_at_gate asks about the harness's own job.
    check(record["in_any_job"] == true, "in_any_job");
    check(
        record["observed_backend"] == "windows"
            && record["native_frame_progress_observed"] == true
            && record["painted_quads"]
                .as_u64()
                .is_some_and(|quads| quads > 0)
            && record["event_loop_returned"] == true,
        "native frame and event loop return",
    );
    let nested_ms = inherited["child_ms"].as_f64().unwrap_or(f64::NAN);
    for failure in admission_run_failures(record, nested_ms) {
        check(false, &failure);
    }
    failures
}

/// The parent alone judges one admission run from the child's recorded facts: the six
/// steps in order, their exact terminals and facts, the event order inside
/// each shutdown step and the time bounds, cross-checked against `child_ms`,
/// the parent's own wall-clock measure of the child. Returns the failed checks.
/// Terminals, `cancellation_requested` and the timeout gap test the engine; the
/// in-step order checks mostly guard the probe's own request sequence.
fn admission_run_failures(value: &Value, child_ms: f64) -> Vec<String> {
    let expected = [
        (
            "wait-shutdown",
            "Exited { code: Some(0) }",
            json!({
                "cancellation_requested": false, "launched": true, "exit_code": 0,
                "root_reaped": true, "root_wait_observed": true, "descendant_cleanup_verified": true,
                "phase_at_shutdown_request": "Running", "shutdown_ticket_pending_before_release": true,
                "outcome_retained_at_shutdown_ticket": true,
            }),
        ),
        (
            "timeout",
            "Stopped { reason: Timeout }",
            json!({
                "cancellation_requested": false, "launched": true,
                "root_reaped": true, "root_wait_observed": true, "descendant_cleanup_verified": true,
            }),
        ),
        (
            "prelaunch-cancel",
            "CancelledBeforeStart",
            json!({
                "launched": false, "phase_before_cancel": "Queued", "cancellation": "PreventedLaunch",
            }),
        ),
        (
            "missing-executable",
            "LaunchFailed",
            json!({
                "cancellation_requested": false, "launched": false, "marker_written": false,
                "never_existed_admission": "executable: NotFound", "executable_missing_at_start": true,
                // No process, so the supervisor has no facts to claim.
                "exit_code": null, "root_reaped": null, "root_wait_observed": null,
                "descendant_cleanup_verified": null,
            }),
        ),
        (
            "root-first-exit",
            "Exited { code: Some(0) }",
            json!({
                "cancellation_requested": false, "launched": true, "exit_code": 0,
                "root_reaped": true, "root_wait_observed": true, "descendant_cleanup_verified": true,
                "phase_at_release": "Running",
                "root_alive_before_release": true, "descendant_alive_before_release": true,
                "root_ended_at_delivery": true, "descendant_ended_at_delivery": true,
                // The root returned; the descendant was stopped through the
                // engine's job, so it was still alive when the root ended.
                "root_os_exit_code": 0, "descendant_os_exit_code": os_facts::JOB_STOP_CODE,
            }),
        ),
        (
            "cancel-shutdown",
            "Stopped { reason: Requested }",
            json!({
                "cancellation_requested": true, "launched": true, "descendant_started_observed": true,
                "phase_at_cancel": "Running",
                "root_reaped": true, "root_wait_observed": true, "descendant_cleanup_verified": true,
                "outcome_retained_at_shutdown_ticket": true,
            }),
        ),
    ];
    // Every step; foreground_delivery and engine_host_joined_off_foreground are
    // by-construction records, so they are deliberately not judged here.
    let common = json!({"delivered_is_retained": true, "io_error": null, "protocol_error": null});
    let Some(steps) = value["admission_steps"]
        .as_array()
        .filter(|steps| steps.len() == expected.len())
    else {
        return vec!["exactly six admission steps".into()];
    };
    // A missing or non-numeric time is NaN, which fails every comparison below.
    let at = |step: &Value, key: &str| step[key].as_f64().unwrap_or(f64::NAN);
    let timeout = ms(ADMISSION_TIMEOUT);
    let bound = ms(CANCEL_BOUND);
    let mut failures = Vec::new();
    let mut check = |passed: bool, name: String| {
        if !passed {
            failures.push(name);
        }
    };
    for (step, (name, terminal, flags)) in steps.iter().zip(&expected) {
        check(
            step.get("step") == Some(&json!(name))
                && step.get("terminal") == Some(&json!(terminal)),
            format!("{name}: step and terminal"),
        );
        for (key, flag) in [flags, &common]
            .into_iter()
            .filter_map(Value::as_object)
            .flatten()
        {
            // Presence is required: a missing key never stands in for null.
            check(step.get(key) == Some(flag), format!("{name}: {key}"));
        }
    }
    let [wait, timed, missing, orphan, cancel] =
        [&steps[0], &steps[1], &steps[3], &steps[4], &steps[5]];
    check(
        at(wait, "waiting_seen_at_ms") < at(wait, "shutdown_requested_at_ms")
            && at(wait, "shutdown_requested_at_ms") <= at(wait, "completed_at_ms"),
        "wait-shutdown: waiting < shutdown request <= completion".into(),
    );
    check(
        at(missing, "elapsed_ms") < bound,
        "missing-executable: delivered within 10 s".into(),
    );
    check(
        at(missing, "completed_at_ms") < at(orphan, "tree_seen_at_ms")
            && at(orphan, "tree_seen_at_ms") < at(orphan, "released_at_ms")
            && at(orphan, "released_at_ms") <= at(orphan, "completed_at_ms"),
        "root-first-exit: previous step < tree seen < release <= completion".into(),
    );
    // Far below the descendant's own 30 s hold: it was stopped, not waited out.
    check(
        at(orphan, "completed_at_ms") - at(orphan, "released_at_ms") < bound,
        "root-first-exit: release to terminal within 10 s".into(),
    );
    check(
        at(cancel, "descendant_seen_at_ms") < at(cancel, "cancel_requested_at_ms")
            && at(cancel, "cancel_requested_at_ms") <= at(cancel, "completed_at_ms"),
        "cancel-shutdown: descendant seen < cancel request <= completion".into(),
    );
    check(
        steps
            .windows(2)
            .all(|pair| at(&pair[0], "completed_at_ms") <= at(&pair[1], "completed_at_ms")),
        "steps complete in order".into(),
    );
    check(
        (timeout..timeout + bound).contains(&at(timed, "elapsed_ms")),
        "timeout: elapsed within [timeout, timeout + 10 s)".into(),
    );
    check(
        at(timed, "completed_at_ms") - at(wait, "completed_at_ms") >= timeout,
        "timeout: completed at least the timeout after the previous step".into(),
    );
    check(
        at(cancel, "cancel_to_terminal_ms") < bound,
        "cancel-shutdown: cancel to terminal within 10 s".into(),
    );
    check(
        child_ms >= at(cancel, "completed_at_ms"),
        "parent-measured child duration covers the last completion".into(),
    );
    check(value["gpu"]["device"].is_string(), "reported GPU".into());
    failures
}

fn worker_shutdown_unsupported(backend: &str) -> String {
    format!(
        "--scenario worker_shutdown is not implemented on the {backend} target: native worker \
         shutdown runs only with --backend windows on Windows; macOS and Linux remain \
         DEFERRED/UNVERIFIED"
    )
}

const WORKER_OP: &str = "5b0f3f0e-58d4-4c5e-9a3f-2f6f1b7f9c41";
const WORKER_SESSION: &str = "a3c1d8e2-6f4b-4a7e-8d2c-1e9f0b3a5c77";
const WORKER_AT: &str = "2026-12-20T10:00:00Z";

/// Task 4.7 increment 3: a foreground cancel of a real scan, then a Wait
/// shutdown of a host that owns a real evidence controller on a temporary
/// profile. Every fact is recorded for the parent to judge.
async fn worker_shutdown_steps(
    cx: &mut AsyncApp,
    host: OwnedHost,
    paths: ProfilePaths,
    committed: (CommitReceipt, CommitReceipt),
    foreground: ThreadId,
) -> Result<Vec<Value>, String> {
    let text = |error: EngineError| error.to_string();
    let origin = Instant::now();
    let OwnedHost {
        client,
        owner,
        finish,
    } = host;
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../vfa-engine/tests/fixtures")
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let request = ReportRequest {
        catalog_root: root.clone(),
        registry_path: root.join("not-configured-registry.toml"),
        policy_path: root.join("not-configured-policy.toml"),
        index_path: root.join("never-created-index.sqlite"),
        report_types: vec![ReportType::All],
        format: OutputFormat::Json,
        workspace_filter: None,
        allow_empty_policy: false,
        producer: ReportProducer {
            name: "native-worker-shutdown-probe".into(),
            version: "fixture".into(),
        },
    };

    // a. A real scan, cancelled from the foreground once it left the queue.
    let started = Instant::now();
    let id = bridge
        .update(cx, |bridge, cx| bridge.build_report(request, cx))
        .map_err(text)?;
    let deadline = Instant::now() + CANCEL_BOUND;
    let (phase, answer) = loop {
        let phase = cx.update(|cx| bridge.read(cx).phase(id)).map_err(text)?;
        if phase != RequestPhase::Queued {
            break (
                phase,
                cx.update(|cx| bridge.read(cx).cancel(id)).map_err(text)?,
            );
        }
        if Instant::now() >= deadline {
            return Err("The scan never left the queue".into());
        }
        thread::yield_now();
    };
    let cancel_requested_at = ms(origin.elapsed());
    let outcome = delivered(&bridge, id, cx).await?;
    let retained = client.outcome(id).map_err(text)?;
    let completion = match &outcome.completion {
        ReportCompletion::CancelledWhileRunning => "CancelledWhileRunning".to_string(),
        ReportCompletion::Report {
            cancellation_requested,
            ..
        } => format!("Report {{ cancellation_requested: {cancellation_requested} }}"),
        other => format!("Unexpected {other:?}"),
    };
    let mut steps = vec![json!({
        "step": "scan-cancel",
        "phase_at_cancel": format!("{phase:?}"),
        "cancellation": format!("{answer:?}"),
        "completion": completion,
        "delivered_is_retained": retained.as_ref().is_some_and(|retained| Arc::ptr_eq(retained, &outcome)),
        "phase_after_delivery": format!("{:?}", client.phase(id).map_err(text)?),
        "cancel_requested_at_ms": cancel_requested_at,
        "elapsed_ms": ms(started.elapsed()),
        "completed_at_ms": ms(origin.elapsed()),
    })];
    bridge
        .update(cx, |bridge, _| bridge.release(id))
        .map_err(text)?;

    // b. The host owns the controller: the profile is busy until the
    // acknowledgment, then free, and the committed evidence reopens intact.
    let started = Instant::now();
    let busy_before = matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(ProfileError::Busy { .. })
    );
    let shutdown_requested_at = ms(origin.elapsed());
    let acknowledged = cx
        .update(|cx| bridge.read(cx).request_shutdown(ShutdownChoice::Wait))
        .wait()
        .await;
    let acknowledged_at = ms(origin.elapsed());
    let reacquired = ProfileOwner::acquire(paths).map_err(|error| error.to_string());
    let released_at_ack = reacquired.is_ok();
    let preserved = match reacquired {
        Ok(owner) => {
            let journal =
                OperationJournal::open(Arc::new(owner)).map_err(|error| error.to_string())?;
            let start = journal
                .event(WORKER_OP, 1)
                .map_err(|error| error.to_string())?;
            let end = journal
                .event(WORKER_OP, 2)
                .map_err(|error| error.to_string())?;
            journal.close().map_err(|error| error.to_string())?;
            start.map(|event| event.receipt) == Some(committed.0)
                && end.map(|event| event.receipt) == Some(committed.1)
        }
        Err(_) => false,
    };
    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
    steps.push(json!({
        "step": "evidence-shutdown",
        "profile_busy_before_ack": busy_before,
        "acknowledged": acknowledged.map(|()| "Ok".to_string()).unwrap_or_else(|error| error.to_string()),
        "profile_released_at_ack": released_at_ack,
        "committed_evidence_preserved": preserved,
        "shutdown_requested_at_ms": shutdown_requested_at,
        "acknowledged_at_ms": acknowledged_at,
        "elapsed_ms": ms(started.elapsed()),
        "completed_at_ms": ms(origin.elapsed()),
        // By construction: join_off_foreground already fails a foreground join.
        "engine_host_joined_off_foreground": joined != foreground,
    }));
    Ok(steps)
}

fn worker_shutdown_child(backend: String, output: PathBuf) -> Result<(), String> {
    if backend != "windows" || !compatible_host(&backend) {
        return Err(worker_shutdown_unsupported(&backend));
    }
    let foreground = thread::current().id();
    let error = |error: &dyn std::fmt::Display| error.to_string();
    let profile = tempfile::tempdir().map_err(|e| error(&e))?;
    let paths =
        ProfilePaths::resolve(Some(&profile.path().join("profile"))).map_err(|e| error(&e))?;
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).map_err(|e| error(&e))?);
    let journal = OperationJournal::open(owner).map_err(|e| error(&e))?;
    let mut controller = EvidenceController::new(journal, WORKER_SESSION).map_err(|e| error(&e))?;
    while !controller.recover_step(WORKER_AT).map_err(|e| error(&e))? {}
    let probe = controller
        .run_probe(WORKER_OP, WORKER_AT, || ProbeOutcome {
            succeeded: true,
            observed_at: WORKER_AT.into(),
        })
        .map_err(|e| error(&e))?;
    let AuditStatus::Committed(terminal) = &probe.audit else {
        return Err(format!("Probe evidence was not committed: {probe:?}"));
    };
    let committed = (probe.start.clone(), terminal.clone());
    let host = own_host_from(move || EngineHost::start_with_evidence(controller))?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let handle = match vfa_desktop::open_bootstrap(cx, WindowOptions::default()) {
                Ok((handle, _)) => handle,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let steps =
                        worker_shutdown_steps(cx, host, paths, committed, foreground).await?;
                    let value = json!({
                        "worker_shutdown_steps": steps,
                        "foreground_thread": format!("{foreground:?}"),
                    });
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(profile);
    write_observation(
        observation,
        &output,
        "Event loop returned without a worker shutdown record",
    )
}

/// The parent alone judges worker shutdown from the child's recorded facts.
/// The scan step must be the cancelled-while-running branch: the public API
/// cannot hold a scan, so a scan that finished first fails this run visibly.
fn worker_shutdown_failures(value: &Value, child_ms: f64) -> Vec<String> {
    let expected = [
        json!({
            "step": "scan-cancel", "phase_at_cancel": "Running",
            "cancellation": "RequestedForStartedWork", "completion": "CancelledWhileRunning",
            "delivered_is_retained": true, "phase_after_delivery": "Terminal",
        }),
        json!({
            "step": "evidence-shutdown", "profile_busy_before_ack": true, "acknowledged": "Ok",
            "profile_released_at_ack": true, "committed_evidence_preserved": true,
        }),
    ];
    let Some(steps) = value["worker_shutdown_steps"]
        .as_array()
        .filter(|steps| steps.len() == expected.len())
    else {
        return vec!["exactly two worker shutdown steps".into()];
    };
    let at = |step: &Value, key: &str| step[key].as_f64().unwrap_or(f64::NAN);
    let mut failures = Vec::new();
    let mut check = |passed: bool, name: String| {
        if !passed {
            failures.push(name);
        }
    };
    for (step, flags) in steps.iter().zip(&expected) {
        for (key, flag) in flags.as_object().into_iter().flatten() {
            check(
                step.get(key) == Some(flag),
                format!("{}: {key}", flags["step"]),
            );
        }
    }
    let [scan, shutdown] = [&steps[0], &steps[1]];
    check(
        at(scan, "cancel_requested_at_ms") <= at(scan, "completed_at_ms")
            && at(scan, "completed_at_ms") <= at(shutdown, "shutdown_requested_at_ms")
            && at(shutdown, "shutdown_requested_at_ms") <= at(shutdown, "acknowledged_at_ms"),
        "cancel <= delivery <= shutdown request <= acknowledgment".into(),
    );
    check(
        child_ms >= at(shutdown, "completed_at_ms"),
        "parent-measured child duration covers the last completion".into(),
    );
    check(value["gpu"]["device"].is_string(), "reported GPU".into());
    failures
}

fn shell_checkout(temp: &Path, name: &str) -> Result<PathBuf, String> {
    fn copy(source: &Path, target: &Path) -> std::io::Result<()> {
        fs::create_dir_all(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            fs::copy(entry.path(), target.join(entry.file_name()))?;
        }
        Ok(())
    }
    let root = temp.join(name);
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../vfa-engine/tests/fixtures/compatibility/core/catalog"),
        &root.join("catalog"),
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        root.join("package.json"),
        r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
    )
    .map_err(|e| e.to_string())?;
    Ok(root)
}

/// Wait, bounded, until the shell's one load finished; report its state.
async fn settled(
    cx: &mut AsyncApp,
    view: &Entity<vfa_desktop::app::DesktopApp>,
) -> Result<(String, Option<PathBuf>, f64), String> {
    let started = Instant::now();
    loop {
        let (loading, word, root) = view.update(cx, |app, _| {
            let state = app.state();
            (
                state.is_loading(),
                state.status().word().to_string(),
                state
                    .loaded()
                    .map(|s| s.context().source().root().to_path_buf()),
            )
        });
        if !loading {
            return Ok((word, root, ms(started.elapsed())));
        }
        if started.elapsed() >= Duration::from_secs(5) {
            return Err("The shell's checkout load did not finish within 5 s".into());
        }
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
}

/// The real shell in a real window: a saved checkout is validated and loaded
/// by the engine off the foreground, then a missing one is refused while the
/// loaded context stays. Keyboard, pointer and AT are not driven natively here.
fn shell_child(backend: String, output: PathBuf) -> Result<(), String> {
    if !compatible_host(&backend) {
        return Err("Requested backend does not match this native host".into());
    }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = shell_checkout(temp.path(), "saved checkout Ω 東京")?;
    let canonical = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let missing = temp.path().join("missing checkout");
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let opened =
                vfa_desktop::app::open_desktop(cx, WindowOptions::default(), Some(saved.clone()));
            let (handle, view) = match opened {
                Ok(opened) => opened,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let (saved_status, saved_root, saved_ms) = settled(cx, &view).await?;
                    view.update(cx, |app, cx| app.load(missing.clone(), cx));
                    let (missing_status, kept_root, missing_ms) = settled(cx, &view).await?;
                    let value = json!({
                        "shell_steps": {
                            "saved_status": saved_status,
                            "saved_root_is_canonical": saved_root.as_deref() == Some(canonical.as_path()),
                            "saved_wait_ms": saved_ms,
                            "missing_status": missing_status,
                            "loaded_context_kept": kept_root.as_deref() == Some(canonical.as_path()),
                            "missing_wait_ms": missing_ms,
                        },
                    });
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without a shell record",
    )
}

/// The parent alone judges the shell from the child's recorded facts.
fn shell_failures(value: &Value, child_ms: f64) -> Vec<String> {
    let steps = &value["shell_steps"];
    let mut failed = Vec::new();
    for (key, expected) in [
        ("saved_status", json!("CURRENT")),
        ("saved_root_is_canonical", json!(true)),
        ("missing_status", json!("UNAVAILABLE")),
        ("loaded_context_kept", json!(true)),
    ] {
        if steps[key] != expected {
            failed.push(format!("{key} is {}, expected {expected}", steps[key]));
        }
    }
    for key in ["saved_wait_ms", "missing_wait_ms"] {
        if !steps[key]
            .as_f64()
            .is_some_and(|t| (0.0..=child_ms).contains(&t))
        {
            failed.push(format!("{key} {} is outside the child's run", steps[key]));
        }
    }
    failed
}

/// The catalog fixture with a second aws agent on two harnesses, so a
/// provider and harness choice leave two agents and a CJK summary can match.
fn catalog_checkout(temp: &Path) -> Result<PathBuf, String> {
    let root = shell_checkout(temp, "catalog checkout Ω 東京")?;
    edit_agents(&root, |agents| {
        let mut extra = agents[1].clone();
        extra["id"] = json!("gamma-agent");
        extra["name"] = json!("Gamma Identity");
        extra["summary"] = json!("東京 storage review");
        extra["harnesses"] = json!(["codex", "cursor"]);
        agents
            .as_array_mut()
            .ok_or("agents is not an array")?
            .push(extra);
        Ok(())
    })?;
    Ok(root)
}

fn edit_agents(
    root: &Path,
    edit: impl FnOnce(&mut Value) -> Result<(), String>,
) -> Result<(), String> {
    let path = root.join("catalog").join("agents.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    edit(&mut value)?;
    fs::write(
        path,
        serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

/// The engine's own answer from an independent session: the oracle.
fn engine_ids(root: &Path, query: SearchQuery) -> Result<Vec<String>, String> {
    let mut session = SourceSession::new();
    session.select(root).map_err(|e| e.to_string())?;
    let mut controller = CatalogController::new();
    let response = controller
        .request(&session, query)
        .map_err(|e| e.to_string())?
        .execute();
    if !controller.accept(&session, response) {
        return Err("the oracle's own result was not accepted".into());
    }
    Ok(controller
        .visible(&session)
        .map(|visible| visible.entities().iter().map(|e| e.id.clone()).collect())
        .unwrap_or_default())
}

fn shown(app: &DesktopApp) -> Vec<String> {
    app.browser()
        .rows()
        .iter()
        .map(|row| row.id.clone())
        .collect()
}

/// Wait, bounded, until no load, refresh or search is outstanding.
async fn quiet(cx: &mut AsyncApp, view: &Entity<DesktopApp>) -> Result<f64, String> {
    let started = Instant::now();
    loop {
        let busy = view.update(cx, |app, _| {
            app.state().is_loading() || app.is_refreshing() || app.browser().is_pending()
        });
        if !busy {
            return Ok(ms(started.elapsed()));
        }
        if started.elapsed() >= Duration::from_secs(5) {
            return Err("The catalog did not settle within 5 s".into());
        }
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
}

/// GPUI-level input dispatched into the real window's own dispatch tree: not
/// OS input, which would need the foreground and an input-injection API.
fn act(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut Window, &mut App),
) -> Result<(), String> {
    handle
        .update(cx, |_, window, cx| f(window, cx))
        .map_err(|error| error.to_string())
}

fn label_of(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    id: &'static str,
) -> Result<String, String> {
    handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window
                .try_find(id)
                .and_then(|element| element.label().map(|text| text.to_string()))
        })
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("no labelled {id}"))
}

/// The engine's result for the Desktop's current filters, and what is shown.
fn consistent(
    root: &Path,
    cx: &mut AsyncApp,
    view: &Entity<DesktopApp>,
) -> Result<(bool, Vec<String>), String> {
    // Built here from the filter values, not through `Filters::query`, so
    // the oracle does not share the code it checks.
    let (query, rows) = view.update(cx, |app, _| {
        let filters = app.filters();
        let query = SearchQuery {
            collection: CollectionKind::Agents,
            text: filters.text.clone(),
            provider: filters.provider.clone(),
            harness: filters.harness.clone(),
        };
        (query, shown(app))
    });
    Ok((engine_ids(root, query)? == rows, rows))
}

async fn catalog_steps(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: Entity<DesktopApp>,
    root: PathBuf,
) -> Result<Value, String> {
    let mut steps = serde_json::Map::new();
    let (status, _, load_ms) = settled(cx, &view).await?;
    quiet(cx, &view).await?;
    steps.insert("load_status".into(), json!(status));
    steps.insert("load_wait_ms".into(), json!(load_ms));
    // The order of agents.json itself; the engine's store sorts on load.
    let file_order: Vec<String> = serde_json::from_slice::<Value>(
        &fs::read(root.join("catalog").join("agents.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?
    .as_array()
    .map(|agents| {
        agents
            .iter()
            .filter_map(|agent| agent["id"].as_str().map(str::to_string))
            .collect()
    })
    .unwrap_or_default();
    let revision =
        |cx: &mut AsyncApp| view.update(cx, |app, _| app.state().loaded().map(|s| s.revision()));

    // Typed queries, Unicode included. The oracle is the engine's own result
    // (it shares the engine's matcher and ranker); what it checks is the
    // Desktop's path from the field to the list. "ga" matches every agent,
    // so its order is the ranking itself, pinned below by the judge.
    let by_id = |mut ids: Vec<String>| {
        ids.sort_by_key(|id| id.to_lowercase());
        ids
    };
    let mut queries = Vec::new();
    for text in ["gamma", "ga", "東京"] {
        act(handle, cx, |window, cx| {
            window.click("clear-filters", cx);
            window.click("catalog-search", cx);
            window.input(text, cx);
        })?;
        let wait = quiet(cx, &view).await?;
        let (matches, rows) = consistent(&root, cx, &view)?;
        let typed = view.update(cx, |app, _| app.filters().text.clone());
        queries.push(json!({
            "text": text, "typed_kept": typed == text, "matches_engine": matches,
            "differs_from_id_order": rows != by_id(rows.clone()),
            "differs_from_file_order": rows != file_order,
            "shown": rows, "wait_ms": wait,
        }));
    }
    steps.insert("queries".into(), json!(queries));

    // Text, provider and harness together, chosen with keys in the window.
    let choose = |select: &'static str, steps: usize| {
        move |window: &mut Window, cx: &mut App| {
            window.within(select).click("input", cx);
            for _ in 0..steps {
                window.press("down", cx);
            }
            window.press("enter", cx);
        }
    };
    act(handle, cx, |window, cx| {
        window.click("clear-filters", cx);
        window.click("catalog-search", cx);
        window.input("ga", cx);
    })?;
    act(handle, cx, choose("filter-provider", 1))?;
    act(handle, cx, choose("filter-harness", 2))?;
    let started = Instant::now();
    loop {
        let (provider, harness) = view.update(cx, |app, _| {
            (
                app.filters().provider.clone(),
                app.filters().harness.clone(),
            )
        });
        if (provider.is_some() && harness.is_some()) || started.elapsed() >= Duration::from_secs(2)
        {
            steps.insert("provider_chosen".into(), json!(provider));
            steps.insert("harness_chosen".into(), json!(harness));
            break;
        }
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
    quiet(cx, &view).await?;
    let (matches, rows) = consistent(&root, cx, &view)?;
    let text = view.update(cx, |app, _| app.filters().text.clone());
    steps.insert("intersect_text_kept".into(), json!(text == "ga"));
    steps.insert("intersect_matches_engine".into(), json!(matches));
    steps.insert("intersect_shown".into(), json!(rows));
    act(handle, cx, |window, cx| window.click("clear-filters", cx))?;
    quiet(cx, &view).await?;

    // Keystrokes and refreshes in three schedules on the real executors.
    // "g" matches every agent and "gamma" one or two, so a result for the
    // prefix shown under the full text is caught. Every fifth round adds or
    // removes a second gamma agent, so a refresh that kept old data is too.
    let mut race = Vec::new();
    for round in 0..21 {
        let edited = round % 5 == 4;
        if edited {
            let add = round % 10 == 4;
            edit_agents(&root, |agents| {
                let list = agents.as_array_mut().ok_or("agents is not an array")?;
                if add {
                    let mut extra = list[0].clone();
                    extra["id"] = json!("gamma-two-agent");
                    extra["name"] = json!("Gamma Two");
                    list.push(extra);
                } else {
                    list.retain(|agent| agent["id"] != "gamma-two-agent");
                }
                Ok(())
            })?;
        }
        let before = revision(cx);
        let prefix_differs =
            engine_ids(&root, query_of("g"))? != engine_ids(&root, query_of("gamma"))?;
        act(handle, cx, |window, cx| {
            window.click("catalog-search", cx);
            window.input("g", cx);
        })?;
        match round % 3 {
            // Refresh while the "g" search runs; the rest types meanwhile.
            0 => {
                view.update(cx, |app, cx| app.refresh(cx));
                act(handle, cx, |window, cx| window.input("amma", cx))?;
            }
            // The "g" result lands first, then refresh and typing.
            1 => {
                quiet(cx, &view).await?;
                view.update(cx, |app, cx| app.refresh(cx));
                act(handle, cx, |window, cx| window.input("amma", cx))?;
            }
            // Refresh with "g" pending, then type after the refresh ends.
            _ => {
                view.update(cx, |app, cx| app.refresh(cx));
                quiet(cx, &view).await?;
                act(handle, cx, |window, cx| window.input("amma", cx))?;
            }
        }
        quiet(cx, &view).await?;
        let typed = view.update(cx, |app, _| app.filters().text.clone());
        let (settled_ok, rows) = consistent(&root, cx, &view)?;
        let after = revision(cx);
        act(handle, cx, |window, cx| {
            for _ in 0.."gamma".len() {
                window.press("backspace", cx);
            }
        })?;
        quiet(cx, &view).await?;
        let cleared_text = view.update(cx, |app, _| app.filters().text.clone());
        let cleared_ok = consistent(&root, cx, &view)?.0;
        race.push(json!({
            "schedule": round % 3, "edited": edited,
            "revision_advanced": before.is_some() && after != before,
            "prefix_differs": prefix_differs, "typed": typed, "settled_ok": settled_ok,
            "shown": rows, "cleared_text": cleared_text, "cleared_ok": cleared_ok,
        }));
    }
    steps.insert("race_rounds".into(), json!(race));

    // A changed refresh: new revision, the list and freshness line from it,
    // selection kept.
    act(handle, cx, |window, cx| {
        window.click("row-agents-gamma-agent", cx)
    })?;
    let before = revision(cx);
    edit_agents(&root, |agents| {
        let mut extra = agents[0].clone();
        extra["id"] = json!("delta-agent");
        agents
            .as_array_mut()
            .ok_or("agents is not an array")?
            .push(extra);
        Ok(())
    })?;
    act(handle, cx, |window, cx| window.click("refresh-catalog", cx))?;
    quiet(cx, &view).await?;
    let after = revision(cx);
    let (selected, summary) = view.update(cx, |app, _| {
        (
            app.browser().selected().map(|s| s.id.clone()),
            app.state().loaded().map(|s| freshness::summary(s)),
        )
    });
    let (matches, rows) = consistent(&root, cx, &view)?;
    steps.insert(
        "changed_revision".into(),
        json!(before.is_some() && after != before),
    );
    steps.insert("changed_selection".into(), json!(selected));
    steps.insert("changed_matches_engine".into(), json!(matches));
    steps.insert(
        "changed_shows_new_agent".into(),
        json!(rows.contains(&"delta-agent".to_string())),
    );
    steps.insert(
        "changed_freshness_shown".into(),
        json!(summary.is_some() && label_of(handle, cx, "catalog-freshness").ok() == summary),
    );
    // Notes are recorded as matches, never verbatim: a failure note could
    // carry the temporary checkout path.
    steps.insert(
        "changed_note_ok".into(),
        json!(
            label_of(handle, cx, "refresh-note").ok().as_deref()
                == Some("Refreshed: the catalog changed.")
        ),
    );

    // A file broken after a good load: STALE with its last records, named,
    // and the agents list still the engine's.
    fs::write(root.join("catalog").join("skills.json"), b"not json").map_err(|e| e.to_string())?;
    act(handle, cx, |window, cx| window.click("refresh-catalog", cx))?;
    quiet(cx, &view).await?;
    steps.insert(
        "stale_skills_ok".into(),
        json!(
            label_of(handle, cx, "collection-skills").ok().as_deref() == Some("Skills: 1, STALE")
        ),
    );
    let problems = label_of(handle, cx, "catalog-problems").unwrap_or_default();
    steps.insert(
        "stale_problem_named".into(),
        json!(problems.starts_with("Skills: STALE. ") && problems.contains("skills.json")),
    );
    steps.insert(
        "stale_note_ok".into(),
        json!(
            label_of(handle, cx, "refresh-note").ok().as_deref()
                == Some("Refreshed, but not all catalog data is current: see the problems listed.")
        ),
    );
    steps.insert(
        "stale_agents_match_engine".into(),
        json!(consistent(&root, cx, &view)?.0),
    );

    // Layout and display facts of this native window.
    let layout = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            let viewport = window.viewport_size();
            let refresh = window.find("refresh-catalog");
            let bounds = refresh.bounds();
            json!({
                "refresh_visible": refresh.visible(),
                "refresh_inside_viewport": bounds.origin.x >= gpui_kit::px(0.)
                    && bounds.origin.y >= gpui_kit::px(0.)
                    && bounds.origin.x + bounds.size.width <= viewport.width
                    && bounds.origin.y + bounds.size.height <= viewport.height,
                "viewport": [f32::from(viewport.width), f32::from(viewport.height)],
                "scale_factor": window.scale_factor(),
                "appearance": format!("{:?}", window.appearance()),
                // Real OS input reaches this window during the run; a FAIL
                // with an inactive window may come from stray input.
                "window_active_at_end": window.is_window_active(),
            })
        })
        .map_err(|error| error.to_string())?;
    steps.insert("layout".into(), layout);
    Ok(json!({ "catalog_steps": steps }))
}

fn query_of(text: &str) -> SearchQuery {
    SearchQuery {
        collection: CollectionKind::Agents,
        text: text.to_string(),
        provider: None,
        harness: None,
    }
}

/// The catalog in a real window: typed queries, a key-driven provider select,
/// keystrokes interleaved with refreshes on the real executors, a changed and
/// a failed refresh. Input is GPUI-level dispatch into the native window, not
/// OS input; AT, 200% scale and pixels are not observed.
fn catalog_child(backend: String, output: PathBuf) -> Result<(), String> {
    if !compatible_host(&backend) {
        return Err("Requested backend does not match this native host".into());
    }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = catalog_checkout(temp.path())?;
    let root = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let opened =
                vfa_desktop::app::open_desktop(cx, WindowOptions::default(), Some(saved.clone()));
            let (handle, view) = match opened {
                Ok(opened) => opened,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let value = catalog_steps(cx, handle, view, root).await?;
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without a catalog record",
    )
}

/// The parent alone judges the catalog from the child's recorded facts.
fn catalog_failures(value: &Value, _child_ms: f64) -> Vec<String> {
    let steps = &value["catalog_steps"];
    let mut failed = Vec::new();
    // Name the check only: recorded values never go into the verdict.
    let mut expect = |what: &str, ok: bool| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    expect("load_status is CURRENT", steps["load_status"] == "CURRENT");
    let queries = steps["queries"].as_array().cloned().unwrap_or_default();
    expect("three queries recorded", queries.len() == 3);
    for query in &queries {
        expect("query text kept", query["typed_kept"] == true);
        expect("query matches the engine", query["matches_engine"] == true);
    }
    expect(
        "gamma shows gamma-agent",
        queries
            .first()
            .is_some_and(|q| q["shown"] == json!(["gamma-agent"])),
    );
    // Every agent matches "ga"; the ranker puts the prefix match first, and
    // the order is neither ID nor file order.
    expect(
        "ga is ranked",
        queries.get(1).is_some_and(|q| {
            q["shown"] == json!(["gamma-agent", "Beta-agent", "zeta-agent", "alpha-agent"])
                && q["differs_from_id_order"] == true
                && q["differs_from_file_order"] == true
        }),
    );
    expect(
        "東京 shows gamma-agent",
        queries
            .get(2)
            .is_some_and(|q| q["shown"] == json!(["gamma-agent"])),
    );
    expect("provider aws chosen", steps["provider_chosen"] == "aws");
    expect("harness cursor chosen", steps["harness_chosen"] == "cursor");
    expect(
        "text kept with filters",
        steps["intersect_text_kept"] == true,
    );
    expect(
        "intersection matches the engine",
        steps["intersect_matches_engine"] == true,
    );
    expect(
        "intersection is Beta-agent and gamma-agent",
        steps["intersect_shown"].as_array().is_some_and(|rows| {
            let mut ids: Vec<_> = rows.iter().filter_map(Value::as_str).collect();
            ids.sort_unstable();
            ids == ["Beta-agent", "gamma-agent"]
        }),
    );
    let race = steps["race_rounds"].as_array().cloned().unwrap_or_default();
    expect("21 race rounds recorded", race.len() == 21);
    for schedule in 0..3 {
        expect(
            "every schedule ran",
            race.iter().filter(|r| r["schedule"] == schedule).count() == 7,
        );
    }
    expect(
        "edited rounds recorded",
        race.iter().filter(|r| r["edited"] == true).count() == 4,
    );
    for round in &race {
        expect(
            "race prefix result differs",
            round["prefix_differs"] == true,
        );
        expect("race text is gamma", round["typed"] == "gamma");
        expect("race list matches the engine", round["settled_ok"] == true);
        expect("race text cleared", round["cleared_text"] == "");
        expect(
            "race cleared list matches the engine",
            round["cleared_ok"] == true,
        );
        if round["edited"] == true {
            expect(
                "edited round advanced the revision",
                round["revision_advanced"] == true,
            );
        }
    }
    expect(
        "an edited round shows the added agent",
        race.iter().any(|r| {
            r["edited"] == true
                && r["shown"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|id| id == "gamma-two-agent"))
        }),
    );
    expect(
        "changed refresh advanced the revision",
        steps["changed_revision"] == true,
    );
    expect(
        "changed refresh kept the selection",
        steps["changed_selection"] == "gamma-agent",
    );
    expect(
        "changed list matches the engine",
        steps["changed_matches_engine"] == true,
    );
    expect(
        "changed list shows delta-agent",
        steps["changed_shows_new_agent"] == true,
    );
    expect(
        "changed freshness line shown",
        steps["changed_freshness_shown"] == true,
    );
    expect("changed refresh note", steps["changed_note_ok"] == true);
    expect(
        "skills STALE with records",
        steps["stale_skills_ok"] == true,
    );
    expect(
        "stale problem names skills.json",
        steps["stale_problem_named"] == true,
    );
    expect("partial refresh note", steps["stale_note_ok"] == true);
    expect(
        "stale agents match the engine",
        steps["stale_agents_match_engine"] == true,
    );
    expect(
        "Refresh visible",
        steps["layout"]["refresh_visible"] == true,
    );
    expect(
        "Refresh inside the viewport",
        steps["layout"]["refresh_inside_viewport"] == true,
    );
    expect(
        "scale factor recorded",
        steps["layout"]["scale_factor"]
            .as_f64()
            .is_some_and(|f| f > 0.0),
    );
    failed
}

fn catalog_watch_unsupported(backend: &str) -> String {
    format!(
        "--scenario catalog_watch is not implemented on the {backend} target: it runs only with \
         --backend windows on Windows; macOS and Linux native file notification remain \
         DEFERRED/UNVERIFIED"
    )
}

/// Wait, bounded, until `done` holds; the time it took, in milliseconds.
async fn until(
    cx: &mut AsyncApp,
    bound: Duration,
    what: &str,
    mut done: impl FnMut(&mut AsyncApp) -> Result<bool, String>,
) -> Result<f64, String> {
    let started = Instant::now();
    loop {
        if done(cx)? {
            return Ok(ms(started.elapsed()));
        }
        if started.elapsed() >= bound {
            return Err(format!("{what} did not happen within {bound:?}"));
        }
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
}

/// Automatic refresh in one real window over a persistent host: the
/// checkout is watched, an edit and a broken file are applied with no
/// click, then a Wait shutdown ends the source feed before its
/// acknowledgement and the host is joined off the foreground.
async fn catalog_watch_steps(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: Entity<DesktopApp>,
    root: PathBuf,
    client: EngineClient,
) -> Result<Value, String> {
    let mut steps = serde_json::Map::new();
    let (status, _, load_ms) = settled(cx, &view).await?;
    steps.insert("load_status".into(), json!(status));
    steps.insert("load_wait_ms".into(), json!(load_ms));
    let armed_ms = until(cx, Duration::from_secs(10), "Automatic refresh: on", |cx| {
        Ok(label_of(handle, cx, "auto-refresh").ok().as_deref() == Some("Automatic refresh: on"))
    })
    .await?;
    quiet(cx, &view).await?;
    steps.insert("armed_wait_ms".into(), json!(armed_ms));
    let revision =
        |cx: &mut AsyncApp| view.update(cx, |app, _| app.state().loaded().map(|s| s.revision()));

    // An edit with no click: a new revision, the engine's rows, the
    // automatic note and the selection kept.
    act(handle, cx, |window, cx| {
        window.click("row-agents-gamma-agent", cx)
    })?;
    let before = revision(cx);
    edit_agents(&root, |agents| {
        let mut extra = agents[0].clone();
        extra["id"] = json!("delta-agent");
        agents
            .as_array_mut()
            .ok_or("agents is not an array")?
            .push(extra);
        Ok(())
    })?;
    let edited = Instant::now();
    until(cx, Duration::from_secs(10), "an automatic refresh", |cx| {
        let busy = view.update(cx, |app, _| app.is_refreshing());
        Ok(!busy && revision(cx) != before)
    })
    .await?;
    steps.insert("changed_wait_ms".into(), json!(ms(edited.elapsed())));
    quiet(cx, &view).await?;
    let (matches, rows) = consistent(&root, cx, &view)?;
    let selected = view.update(cx, |app, _| app.browser().selected().map(|s| s.id.clone()));
    steps.insert(
        "changed_revision".into(),
        json!(before.is_some() && revision(cx) != before),
    );
    steps.insert("changed_matches_engine".into(), json!(matches));
    steps.insert(
        "changed_shows_new_agent".into(),
        json!(rows.contains(&"delta-agent".to_string())),
    );
    steps.insert("changed_selection".into(), json!(selected));
    steps.insert(
        "changed_note_ok".into(),
        json!(
            label_of(handle, cx, "refresh-note").ok().as_deref()
                == Some("Refreshed automatically: the catalog changed.")
        ),
    );

    // A file broken after a good load, with no click: STALE with its last
    // records.
    fs::write(root.join("catalog").join("skills.json"), b"not json").map_err(|e| e.to_string())?;
    let stale = until(cx, Duration::from_secs(10), "Skills STALE", |cx| {
        Ok(label_of(handle, cx, "collection-skills").ok().as_deref() == Some("Skills: 1, STALE"))
    })
    .await;
    steps.insert("stale_skills_ok".into(), json!(stale.is_ok()));
    quiet(cx, &view).await?;

    // Observed, not judged: renaming the watched checkout root while it is
    // watched. Windows refuses it; the owner accepted that (decision 7).
    let moved = root.with_file_name("catalog checkout renamed");
    let renamed = fs::rename(&root, &moved);
    steps.insert("root_rename_refused".into(), json!(renamed.is_err()));
    if renamed.is_ok() {
        fs::rename(&moved, &root).map_err(|e| format!("rename back: {e}"))?;
    }

    // Wait shutdown: the feed ends before the acknowledgement.
    let mut feed = client.source_changes();
    let last = feed.next().await;
    steps.insert(
        "armed_before_stop".into(),
        json!(last.is_some_and(|state| state.status == SourceWatchStatus::Armed)),
    );
    let stopped = client.request_shutdown(ShutdownChoice::Wait).wait().await;
    steps.insert("shutdown_ok".into(), json!(stopped.is_ok()));
    let mut after = Vec::new();
    while let Some(state) = feed.next().await {
        after.push(format!("{:?}", state.status));
        if after.len() > 8 {
            break;
        }
    }
    steps.insert(
        "feed_ended_idle".into(),
        // At least one value: the stop publishes Idle, which differs from
        // Armed, so an empty tail means the feed ended without it.
        json!(!after.is_empty() && after.len() <= 8 && after.iter().all(|status| status == "Idle")),
    );
    Ok(json!({ "catalog_watch_steps": steps }))
}

/// The catalog in a real window with a persistent host's source watch:
/// automatic refresh after real file writes, Windows only. GPUI-level
/// dispatch for the one selection click, never OS input.
fn catalog_watch_child(backend: String, output: PathBuf) -> Result<(), String> {
    if backend != "windows" || !compatible_host(&backend) {
        return Err(catalog_watch_unsupported(&backend));
    }
    let foreground = thread::current().id();
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = catalog_checkout(temp.path())?;
    let root = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let OwnedHost {
        client,
        owner,
        finish,
    } = own_host()?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    // The owner and its finish signal move into the run once; a failure
    // before the join leaves them to the owner's own Cancel on drop.
    let joining = Rc::new(RefCell::new(Some((owner, finish))));
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let opened = vfa_desktop::app::open_desktop_with_engine(
                cx,
                WindowOptions::default(),
                Some(saved.clone()),
                Ok(client.clone()),
            );
            let (handle, view) = match opened {
                Ok(opened) => opened,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            let client = client.clone();
            let joining = joining.clone();
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let mut value =
                        catalog_watch_steps(cx, handle, view, root, client.clone()).await?;
                    let (owner, finish) = joining.borrow_mut().take().ok_or("single host join")?;
                    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
                    value["engine_host_joined_off_foreground"] = json!(true);
                    value["join_owner_thread"] = json!(format!("{joined:?}"));
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without a catalog_watch record",
    )
}

/// The parent alone judges automatic refresh from the child's facts.
fn catalog_watch_failures(value: &Value, _child_ms: f64) -> Vec<String> {
    let steps = &value["catalog_watch_steps"];
    let mut failed = Vec::new();
    let mut expect = |what: &str, ok: bool| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    expect("load_status is CURRENT", steps["load_status"] == "CURRENT");
    expect(
        "armed within 10 s",
        steps["armed_wait_ms"]
            .as_f64()
            .is_some_and(|ms| ms <= 10_000.),
    );
    expect(
        "an edit refreshed within 10 s",
        steps["changed_wait_ms"]
            .as_f64()
            .is_some_and(|ms| ms <= 10_000.),
    );
    expect(
        "the edit advanced the revision",
        steps["changed_revision"] == true,
    );
    expect(
        "the edited list matches the engine",
        steps["changed_matches_engine"] == true,
    );
    expect(
        "the edited list shows delta-agent",
        steps["changed_shows_new_agent"] == true,
    );
    expect(
        "the selection was kept",
        steps["changed_selection"] == "gamma-agent",
    );
    expect("the automatic note", steps["changed_note_ok"] == true);
    expect(
        "skills STALE with no click",
        steps["stale_skills_ok"] == true,
    );
    expect("armed before the stop", steps["armed_before_stop"] == true);
    expect("Wait shutdown acknowledged", steps["shutdown_ok"] == true);
    expect(
        "the feed ended, Idle last",
        steps["feed_ended_idle"] == true,
    );
    expect(
        "host joined off the foreground",
        value["engine_host_joined_off_foreground"] == true,
    );
    failed
}

/// The application binary Cargo built for this test.
const APPLICATION: &str = env!("CARGO_BIN_EXE_vfa-desktop");
const A11Y_TITLE: &str = "Vanguard Frontier Agentic";
/// How long the child holds its window open for the external reader.
const A11Y_HOLD: Duration = Duration::from_secs(25);
/// The reader's own bound; the parent kills it past this.
const A11Y_READ: Duration = Duration::from_secs(20);

fn a11y_unsupported(backend: &str) -> String {
    format!(
        "--scenario a11y is not implemented on the {backend} target: it reads the native tree \
         through Windows UI Automation and runs only with --backend windows on Windows; macOS \
         and Linux native accessibility remain DEFERRED/UNVERIFIED"
    )
}

fn ready_path(output: &Path) -> PathBuf {
    output.with_extension("ready")
}

fn release_path(output: &Path) -> PathBuf {
    output.with_extension("release")
}

/// The shell's accessibility in a real window. A path is typed and Enter
/// pressed through GPUI-level dispatch (not OS input), an entry is selected,
/// then the window is held open while the parent reads its native UI
/// Automation tree, read-only. The child reports its process ID and window
/// handle; it never reads the tree itself.
fn a11y_child(backend: String, output: PathBuf) -> Result<(), String> {
    if !compatible_host(&backend) {
        return Err("Requested backend does not match this native host".into());
    }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = shell_checkout(temp.path(), "a11y checkout Ω 東京")?;
    let canonical = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    // The ready and release files sit beside the record.
    let sync = output.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let options = WindowOptions {
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some(A11Y_TITLE.into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let (handle, view) = match vfa_desktop::app::open_desktop(cx, options, None) {
                Ok(opened) => opened,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let value = a11y_steps(cx, handle, &view, &saved, &canonical, &sync).await?;
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without an a11y record",
    )
}

async fn a11y_steps(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    saved: &Path,
    canonical: &Path,
    output: &Path,
) -> Result<Value, String> {
    let focused = |cx: &mut AsyncApp, id: &'static str| {
        handle
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                window.find(id).focused()
            })
            .map_err(|error| error.to_string())
    };
    let focused_at_launch = focused(cx, "checkout-path-input")?;
    let typed = saved.display().to_string();
    act(handle, cx, |window, cx| {
        window.input(&typed, cx);
        window.press("enter", cx);
    })?;
    let loading_after_enter = view.update(cx, |app, _| app.state().is_loading());
    let focused_while_loading = focused(cx, "checkout-path-input")?;
    let (status, root, _) = settled(cx, view).await?;
    quiet(cx, view).await?;
    let focused_after_load = focused(cx, "checkout-path-input")?;
    view.update(cx, |app, cx| app.select_entity("alpha-agent", cx));
    quiet(cx, view).await?;
    let selection = view.update(cx, |app, _| app.browser().selected().map(|s| s.id.clone()));
    let hwnd = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
                Ok(RawWindowHandle::Win32(win32)) => Some(win32.hwnd.get() as i64),
                _ => None,
            }
        })
        .map_err(|error| error.to_string())?
        .ok_or("The window has no Win32 handle")?;
    let active_before = handle
        .update(cx, |_, window, _| window.is_window_active())
        .map_err(|error| error.to_string())?;
    // Written whole, then renamed: the parent never reads a partial file.
    let ready = ready_path(output);
    let partial = ready.with_extension("ready-partial");
    write_new(
        &partial,
        &json!({
            "pid": std::process::id(),
            "hwnd": hwnd,
            "redact": [canonical.display().to_string(), saved.display().to_string()],
        }),
    )?;
    fs::rename(&partial, &ready).map_err(|e| e.to_string())?;
    let release = release_path(output);
    let held = Instant::now();
    while !release.exists() {
        if held.elapsed() >= A11Y_HOLD {
            return Err("The reader did not finish within the hold".into());
        }
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    let held_ms = ms(held.elapsed());
    let (active_after, focused_after_read) = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            (
                window.is_window_active(),
                window.find("checkout-path-input").focused(),
            )
        })
        .map_err(|error| error.to_string())?;
    Ok(json!({
        "a11y_steps": {
            "path_focused_at_launch": focused_at_launch,
            "loading_after_enter": loading_after_enter,
            "path_focused_while_loading": focused_while_loading,
            "load_status": status,
            "root_is_canonical": root.as_deref() == Some(canonical),
            "path_focused_after_load": focused_after_load,
            "selection": selection,
            "window_active_before_read": active_before,
            "window_active_after_read": active_after,
            "path_focused_after_read": focused_after_read,
            "held_ms": held_ms,
        },
    }))
}

/// RFC 4648 base64, for PowerShell's -EncodedCommand (UTF-16LE text).
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Replace every redacted text in every string of `value`.
fn redact(value: &mut Value, secrets: &[(String, &str)]) {
    match value {
        Value::String(text) => {
            for (secret, placeholder) in secrets {
                if !secret.is_empty() && text.contains(secret.as_str()) {
                    *text = text.replace(secret.as_str(), placeholder);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| redact(item, secrets)),
        Value::Object(map) => map.values_mut().for_each(|item| redact(item, secrets)),
        _ => {}
    }
}

/// The longest `-EncodedCommand` argument sent. Windows refuses a command
/// line over 32,767 characters, and the shell's path and the other arguments
/// need room in it too.
const ENCODED_SCRIPT_LIMIT: usize = 31_000;

/// uia_probe.ps1 as it is sent: without its comment lines and with LF line
/// ends, so that neither a longer comment nor a CRLF checkout can push the
/// command line over the Windows limit. A line that starts with `#` is a
/// comment only while the script has no here-string and no block comment,
/// so either of those is refused.
fn uia_script() -> Result<String, String> {
    let source = include_str!("uia_probe.ps1");
    if ["@\"", "@'", "<#"].iter().any(|mark| source.contains(mark)) {
        return Err(
            "uia_probe.ps1 has a here-string or a block comment, which the comment filter \
             cannot tell from code"
                .into(),
        );
    }
    Ok(source
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n"))
}

/// The in-box Windows PowerShell running uia_probe.ps1, output piped.
fn uia_command() -> Result<Command, String> {
    let script: Vec<u8> = uia_script()?
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let encoded = base64(&script);
    if encoded.len() > ENCODED_SCRIPT_LIMIT {
        return Err(format!(
            "the UIA reader script needs {} characters of command line; {ENCODED_SCRIPT_LIMIT} \
             are allowed",
            encoded.len()
        ));
    }
    let shell = PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut command = Command::new(shell);
    command
        .args(["-NoLogo", "-NoProfile", "-NonInteractive"])
        // PowerShell would otherwise read its whole standard input first.
        .args(["-InputFormat", "None", "-EncodedCommand"])
        .arg(encoded)
        .env("VFA_UIA_ICON_READER", include_str!("uia_icon_reader.cs"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(command)
}

/// Read the child's window through Windows UI Automation, read-only, with
/// the in-box Windows PowerShell. The reader validates the process identity
/// and window ownership itself and aborts on any mismatch; the parent checks
/// first that the reported process is the one it launched.
fn uia_read(child: u32, ready: &Value, executable: &Path) -> Result<Value, String> {
    if ready["pid"].as_u64() != Some(u64::from(child)) {
        return Err("the reported process is not the launched child".into());
    }
    let hwnd = ready["hwnd"]
        .as_i64()
        .filter(|hwnd| *hwnd != 0)
        .ok_or("no window handle reported")?;
    let mut reader = uia_command()?
        .env("VFA_UIA_PID", child.to_string())
        .env("VFA_UIA_PARENT", std::process::id().to_string())
        .env("VFA_UIA_HWND", hwnd.to_string())
        .env("VFA_UIA_TITLE", A11Y_TITLE)
        .env("VFA_UIA_EXE", executable)
        // The application binary Cargo built for this test: its icon
        // resource 1 is what the window should carry.
        .env("VFA_UIA_ICON_EXE", APPLICATION)
        .stdin(Stdio::null())
        .spawn()
        .map_err(|e| format!("Cannot start the UIA reader: {e}"))?;
    let collect = |mut pipe: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut text = String::new();
            let _ = pipe.read_to_string(&mut text);
            text
        })
    };
    let stdout = collect(Box::new(reader.stdout.take().ok_or("no reader stdout")?));
    let stderr = collect(Box::new(reader.stderr.take().ok_or("no reader stderr")?));
    let started = Instant::now();
    let status = loop {
        if let Some(status) = reader.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if started.elapsed() >= A11Y_READ {
            // Only the reader this harness started.
            reader.kill().map_err(|e| e.to_string())?;
            reader.wait().map_err(|e| e.to_string())?;
            return Err("The UIA reader did not finish in time".into());
        }
        thread::sleep(Duration::from_millis(20));
    };
    let stdout = stdout.join().map_err(|_| "reader stdout thread panicked")?;
    let stderr = stderr.join().map_err(|_| "reader stderr thread panicked")?;
    let mut value: Value = serde_json::from_str(stdout.trim()).map_err(|_| {
        format!(
            "The UIA reader returned no JSON (exit {:?}); stderr has {} bytes",
            status.code(),
            stderr.len()
        )
    })?;
    value["reader_exit_code"] = json!(status.code());
    value["read_ms"] = json!(ms(started.elapsed()));
    Ok(value)
}

/// What every reading of a window has to show, whichever process owns it: the
/// validated identity, GPUI's window class and the project's window icon.
fn window_failures(uia: &Value) -> Vec<String> {
    let mut failed = Vec::new();
    let mut expect = |what: &str, ok: bool| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    expect(
        "the UIA reader reported no error",
        uia.get("error").is_none(),
    );
    expect("the UIA reader exited 0", uia["reader_exit_code"] == 0);
    let identity = &uia["identity"];
    for key in [
        "process_id_matches",
        "parent_matches",
        "executable_matches",
        "window_handle_matches",
        "title_matches",
        "every_element_same_pid",
    ] {
        expect(&format!("identity: {key}"), identity[key] == true);
    }
    expect(
        "window class is GPUI's",
        identity["window_class"] == "Zed::Window",
    );
    // GPUI registers its window class with icon resource 1 of the running
    // executable and never sends WM_SETICON. Microsoft documents that the
    // large class icon shows in Alt+Tab and the large icon views of the
    // taskbar, and a small one derived from it in the title bar and the
    // small icon views ("About Window Classes", Class Icons).
    let icon = &uia["icon"];
    expect("the window class has an icon", icon["class_icon"] == true);
    expect(
        "the window icon has a size",
        icon["width"].as_u64().is_some_and(|w| w >= 16)
            && icon["height"].as_u64().is_some_and(|h| h >= 16),
    );
    expect(
        "the window icon is the application binary's icon resource 1",
        icon["matches_application_icon"] == true,
    );
    expect(
        "the window class has a small icon",
        icon["small_class_icon"] == true,
    );
    expect(
        "the small window icon has a size",
        icon["small_width"].as_u64().is_some_and(|w| w >= 16)
            && icon["small_height"].as_u64().is_some_and(|h| h >= 16),
    );
    // Whether the small icon's pixels equal the binary's own image of that
    // size is recorded (small_matches_application_icon), not judged: at 150%
    // Windows made the 24 px class icon of the a11y child's window by scaling
    // the 48 px image, not from the 24 px one, while the window of the shipped
    // binary (app_launch) carries the 24 px image itself. Why they differ is
    // not known. small_scaled_from_size and small_source_different_pixels
    // record which image reproduces it exactly. No tolerance stands in.
    failed
}

/// The check that is made only for a window GPUI reported active.
const A11Y_FOCUS_CHECK: &str = "UIA focus is on the path field";

/// Whether [`A11Y_FOCUS_CHECK`] applies to this record: GPUI reported the
/// window active before and after the read. When it does not apply the
/// result names the check under `not_judged`, so that such a PASS cannot be
/// taken for one that judged focus.
fn a11y_focus_judged(value: &Value) -> bool {
    let steps = &value["a11y_steps"];
    steps["window_active_before_read"] == true && steps["window_active_after_read"] == true
}

/// The parent alone judges what assistive technology can reach.
fn a11y_failures(value: &Value, child_ms: f64) -> Vec<String> {
    let steps = &value["a11y_steps"];
    let uia = &value["uia"];
    let mut failed = window_failures(uia);
    let mut expect = |what: &str, ok: bool| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    expect("load_status is CURRENT", steps["load_status"] == "CURRENT");
    expect("root is canonical", steps["root_is_canonical"] == true);
    expect(
        "selection is alpha-agent",
        steps["selection"] == "alpha-agent",
    );
    expect(
        "path field focused at launch",
        steps["path_focused_at_launch"] == true,
    );
    expect("Enter started a load", steps["loading_after_enter"] == true);
    expect(
        "path field keeps focus while loading",
        steps["path_focused_while_loading"] == true,
    );
    expect(
        "path field keeps focus after the load",
        steps["path_focused_after_load"] == true,
    );
    expect(
        "held_ms inside the run",
        steps["held_ms"]
            .as_f64()
            .is_some_and(|t| (0.0..=child_ms).contains(&t)),
    );
    let nodes = uia["nodes"].as_array().cloned().unwrap_or_default();
    let of = |kind: &str| -> Vec<&Value> {
        nodes
            .iter()
            .filter(|node| node["type"] == format!("ControlType.{kind}"))
            .collect()
    };
    let has = |kind: &str, name: &str| of(kind).iter().any(|node| node["name"] == name);
    for (kind, name) in [
        ("Edit", "Checkout folder path"),
        ("Button", "Load path"),
        ("Button", "Choose folder…"),
        ("Text", "Checkout: <checkout>"),
        ("StatusBar", "Status: CURRENT"),
        ("Button", "Refresh the catalog from this checkout"),
        ("Tab", "Collections"),
        ("Edit", "Search agents"),
        ("ComboBox", "Provider filter"),
        ("ComboBox", "Harness filter"),
        ("Group", "Entry details. Arrow and page keys scroll."),
        ("Text", "Alpha IAM"),
        ("Text", "ID: alpha-agent"),
        ("Button", "Catalog, current surface"),
        ("Button", "Validation"),
    ] {
        expect(&format!("{kind} named {name}"), has(kind, name));
    }
    expect(
        "freshness is a status",
        of("StatusBar").iter().any(|node| {
            node["name"]
                .as_str()
                .is_some_and(|name| name.ends_with("all catalog data current."))
        }),
    );
    let tabs = of("TabItem");
    expect("six collection tabs", tabs.len() == 6);
    expect(
        "every tab exposes a selected state",
        tabs.iter().all(|tab| tab["selected"].is_boolean()),
    );
    let selected_tabs: Vec<&Value> = tabs
        .iter()
        .filter(|tab| tab["selected"] == true)
        .map(|tab| &tab["name"])
        .collect();
    expect(
        "only the Agents tab is selected",
        selected_tabs == [&json!("Agents: 3, CURRENT")],
    );
    expect(
        "the entry list is a list",
        of("List").iter().any(|node| {
            node["name"]
                .as_str()
                .is_some_and(|name| name.starts_with("Agents entries, 3 shown"))
        }),
    );
    let items = of("ListItem");
    expect("three entries", items.len() == 3);
    let selected_items: Vec<&Value> = items
        .iter()
        .filter(|item| item["selected"] == true)
        .map(|item| &item["name"])
        .collect();
    expect(
        "only alpha-agent is selected",
        selected_items == [&json!("Alpha IAM (alpha-agent)")],
    );
    // GPUI's "active" flag has been true while UIA reported focus on no
    // element. In the pinned toolkit that flag is seeded from GetActiveWindow,
    // the thread's active window, when the window is created. UIA focus comes
    // from AccessKit, which reports it only while it holds the window to be
    // focused: a flag seeded from GetForegroundWindow. Both then follow
    // WM_ACTIVATE, so they can disagree from their seeds until the next such
    // message, or when AccessKit's update is skipped (read from source, not
    // observed). So the reader also says whether the window was the OS
    // foreground window before and after the read. The answer does not
    // excuse the check: focus on the path field is still required whenever
    // GPUI reported the window active, and a failure in the background says
    // so. That the runs which failed were in the background is a possible
    // cause, not established: no failing record carries this fact.
    let foreground = &uia["foreground"];
    expect(
        "the reader says whether the window was the OS foreground window",
        foreground["before_read"].is_boolean() && foreground["after_read"].is_boolean(),
    );
    let focused: Vec<&Value> = nodes.iter().filter(|node| node["focus"] == true).collect();
    let on_path =
        |node: &Value| node["type"] == "ControlType.Edit" && node["name"] == "Checkout folder path";
    // Wherever the window is: UIA may report focus on no element, but never
    // on another one.
    expect(
        "UIA reports focus on no element other than the path field",
        focused.len() <= 1 && focused.iter().all(|node| on_path(node)),
    );
    if a11y_focus_judged(value) {
        let on_field = focused.len() == 1 && on_path(focused[0]);
        if foreground["before_read"] == true && foreground["after_read"] == true {
            expect(A11Y_FOCUS_CHECK, on_field);
        } else {
            expect(
                &format!(
                    "{A11Y_FOCUS_CHECK} (the window was not the OS foreground window \
                     throughout: before the read {}, after it {})",
                    foreground["before_read"], foreground["after_read"]
                ),
                on_field,
            );
        }
    }
    failed
}

/// The icon file the application binary is built with.
const BRAND_ICON: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/brand/vfa.ico");
/// Its image sizes (tests/brand_icon.rs draws them).
const BRAND_ICON_SIZES: [u64; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];
/// The empty start as assistive technology names it (tests/ui/context.rs and
/// the a11y scenario). The reader polls until all of these are there; the
/// parent then judges them one by one.
const EMPTY_START: [(&str, &str); 8] = [
    ("Edit", "Checkout folder path"),
    ("Button", "Load path"),
    ("Button", "Choose folder…"),
    ("Text", "Checkout: none selected"),
    ("StatusBar", "Status: NOT_CONFIGURED"),
    (
        "StatusBar",
        "No checkout selected. Choose a folder to load its catalog.",
    ),
    ("Button", "Catalog, current surface"),
    ("Button", "Validation"),
];
/// The reader's own start-up, before the application is started.
const LAUNCH_WARM: Duration = Duration::from_secs(20);
/// How long the reader polls for the empty start, and its pause between polls.
/// The first start of a freshly linked binary took 15.9 s on a busy host.
const LAUNCH_POLL: Duration = Duration::from_secs(40);
const LAUNCH_PAUSE: Duration = Duration::from_millis(50);
/// The rest of the reading (the icons), after the polls.
const LAUNCH_READ: Duration = Duration::from_secs(10);
/// How long a killed application may take to end, and the reader to answer
/// and end after it.
const LAUNCH_STOP: Duration = Duration::from_secs(5);

fn app_launch_unsupported(backend: &str) -> String {
    format!(
        "--scenario app_launch is not implemented on the {backend} target: it finds and reads \
         the shipped application's window through Win32 and Windows UI Automation and runs only \
         with --backend windows on Windows; it is not a PASS anywhere else"
    )
}

/// A process this harness started. It is killed and reaped when dropped, so
/// no way out of this program leaves it running, short of this program itself
/// being terminated.
struct OwnedProcess(Child);

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        // Both do nothing for a process already waited for.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl OwnedProcess {
    /// Wait for the end within `bound`; `None` while it still runs.
    fn ended(&mut self, bound: Duration) -> Result<Option<ExitStatus>, String> {
        let started = Instant::now();
        loop {
            let status = self.0.try_wait().map_err(|e| e.to_string())?;
            if status.is_some() || started.elapsed() >= bound {
                return Ok(status);
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

/// uia_probe.ps1 in its app_launch form, started before the application so
/// that PowerShell's own start-up stays out of the time sample. Each line of
/// its output is stamped with this process's clock as it arrives.
struct LaunchReader {
    process: OwnedProcess,
    input: ChildStdin,
    lines: mpsc::Receiver<(Instant, String)>,
}

impl LaunchReader {
    fn start() -> Result<Self, String> {
        let expected: Vec<String> = EMPTY_START
            .iter()
            .map(|(kind, name)| format!("{kind}\t{name}"))
            .collect();
        let mut process = OwnedProcess(
            uia_command()?
                .env("VFA_UIA_LAUNCH", "1")
                .env("VFA_UIA_PARENT", std::process::id().to_string())
                .env("VFA_UIA_TITLE", A11Y_TITLE)
                .env("VFA_UIA_EXE", APPLICATION)
                .env("VFA_UIA_ICON_EXE", APPLICATION)
                .env("VFA_UIA_ICON_FILE", BRAND_ICON)
                .env("VFA_UIA_EXPECT", expected.join("\n"))
                .env("VFA_UIA_WAIT_MS", LAUNCH_POLL.as_millis().to_string())
                .env("VFA_UIA_PAUSE_MS", LAUNCH_PAUSE.as_millis().to_string())
                .stdin(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Cannot start the UIA reader: {e}"))?,
        );
        let input = process.0.stdin.take().ok_or("no reader stdin")?;
        let output = process.0.stdout.take().ok_or("no reader stdout")?;
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if sender.send((Instant::now(), line)).is_err() {
                    break;
                }
            }
        });
        let mut reader = Self {
            process,
            input,
            lines,
        };
        let (_, warm) = reader.line(LAUNCH_WARM)?;
        if warm["stage"] != "warm" {
            return Err(format!("The UIA reader did not start: {}", warm["error"]));
        }
        Ok(reader)
    }

    fn line(&mut self, bound: Duration) -> Result<(Instant, Value), String> {
        let (at, line) = self
            .lines
            .recv_timeout(bound)
            .map_err(|_| "The UIA reader did not answer in time".to_string())?;
        let value = serde_json::from_str(&line).map_err(|_| "The UIA reader sent no JSON")?;
        Ok((at, value))
    }

    fn tell(&mut self, line: &str) -> Result<(), String> {
        writeln!(self.input, "{line}").map_err(|e| format!("Cannot tell the UIA reader: {e}"))
    }

    /// The reading, and when the reader first saw the whole empty start.
    fn read(&mut self, process: u32) -> Result<(Option<Instant>, Value), String> {
        self.tell(&process.to_string())?;
        let (at, first) = self.line(LAUNCH_POLL + LAUNCH_READ)?;
        if first["stage"] != "readable" {
            return Ok((None, first));
        }
        Ok((Some(at), self.line(LAUNCH_READ)?.1))
    }

    /// The windows the ended process still owns, and the reader's exit code.
    fn finish(mut self) -> Result<(Value, Option<i32>), String> {
        // A reader that aborted is gone and takes no more input.
        let left = match self.tell("stopped") {
            Ok(()) => self
                .line(LAUNCH_STOP)
                .map_or(Value::Null, |(_, value)| value["windows_left"].clone()),
            Err(_) => Value::Null,
        };
        let status = self.process.ended(LAUNCH_STOP)?;
        Ok((left, status.and_then(|status| status.code())))
    }
}

/// Read the launched application's window, then end the process this harness
/// started. `started` was taken just before the process was.
fn observe_launch(
    application: &mut OwnedProcess,
    mut reader: LaunchReader,
    started: Instant,
) -> Result<(ExitStatus, Value), String> {
    let (readable, mut uia) = reader
        .read(application.0.id())
        .unwrap_or_else(|error| (None, json!({ "error": error })));
    let running = application
        .0
        .try_wait()
        .map_err(|e| e.to_string())?
        .is_none();
    // TerminateProcess, through std: the window is sent nothing.
    application.0.kill().map_err(|e| e.to_string())?;
    let status = application.ended(LAUNCH_STOP)?;
    let (windows_left, reader_exit_code) = reader.finish()?;
    uia["reader_exit_code"] = json!(reader_exit_code);
    let focus = uia["nodes"]
        .as_array()
        .map(|nodes| nodes.iter().any(|node| node["focus"] == true));
    let value = json!({
        "app_launch": {
            "application_sha256": file_digest(Path::new(APPLICATION))?,
            "brand_icon_sha256": file_digest(Path::new(BRAND_ICON))?,
            "running_until_stopped": running,
            "ended_after_kill": status.is_some(),
            "windows_left": windows_left,
            // What UIA reports of keyboard focus, and whether the window was
            // the OS foreground window around the reading. Recorded, not
            // judged: whether a launch takes the foreground is the desktop's
            // decision.
            "keyboard_focus_reported": focus,
            "foreground_before_read": uia["foreground"]["before_read"],
            "foreground_after_read": uia["foreground"]["after_read"],
            "readable_after_spawn_ms": readable.map(|at| ms(at - started)),
            "poll_pause_ms": ms(LAUNCH_PAUSE),
            "time_is": "one debug-profile sample of an empty start, from just before the spawn \
                        to the arrival of the reader's first poll that held the whole empty \
                        start: an upper bound, recorded and not judged, NOT an R14.2 measurement",
        },
        "uia": uia,
    });
    // Reaped here if it outlived the bound; the record above then says so.
    let status = match status {
        Some(status) => status,
        None => {
            application.0.kill().map_err(|e| e.to_string())?;
            application.0.wait().map_err(|e| e.to_string())?
        }
    };
    Ok((status, value))
}

/// The parent judges the shipped application's window from outside it.
fn app_launch_failures(value: &Value, _elapsed_ms: f64) -> Vec<String> {
    let launch = &value["app_launch"];
    let uia = &value["uia"];
    let mut failed = window_failures(uia);
    let mut expect = |what: &str, ok: bool| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    let nodes = uia["nodes"].as_array().cloned().unwrap_or_default();
    for (kind, name) in EMPTY_START {
        let kind_name = format!("ControlType.{kind}");
        expect(
            &format!("{kind} named {name}, enabled"),
            nodes.iter().any(|node| {
                node["type"] == kind_name.as_str()
                    && node["name"] == name
                    && node["enabled"] == true
            }),
        );
    }
    // What only a loaded checkout shows.
    expect(
        "no catalog is shown",
        !nodes.is_empty()
            && !nodes.iter().any(|node| {
                ["Tab", "TabItem", "List", "ListItem"]
                    .iter()
                    .any(|kind| node["type"] == format!("ControlType.{kind}"))
            }),
    );
    let images = &uia["icon_images"];
    expect(
        "the application binary stores the nine sizes of brand/vfa.ico",
        images["stored_sizes"] == json!(BRAND_ICON_SIZES)
            && images["reference_sizes"] == json!(BRAND_ICON_SIZES),
    );
    expect(
        "every stored icon image equals brand/vfa.ico at its size",
        images["different_pixels"] == json!(BRAND_ICON_SIZES.map(|_| 0)),
    );
    expect(
        "the application ran until it was stopped",
        launch["running_until_stopped"] == true,
    );
    expect(
        "the application ended when killed",
        launch["ended_after_kill"] == true,
    );
    expect(
        "no window of the ended process remains",
        launch["windows_left"] == 0,
    );
    failed
}

/// The views the screenshots scenario captures, in order, with the logical
/// size of the window each is captured in.
const SCREEN_VIEWS: [(&str, f32, f32); 4] = [
    ("empty-start", 1280., 800.),
    ("catalog-agents", 1280., 800.),
    ("filters-in-use", 1280., 800.),
    ("narrow", 640., 400.),
];
/// Images wider than this are downscaled before they are written.
const SCREEN_MAX_WIDTH: u32 = 1600;
/// A redaction is a solid fill inside a distinct border, so it reads as one.
const MASK_FILL: image::Rgba<u8> = image::Rgba([17, 24, 39, 255]);
const MASK_BORDER: image::Rgba<u8> = image::Rgba([249, 115, 22, 255]);
const MASK_BORDER_PX: u32 = 3;
/// Device pixels added on every side of a masked element, for glyph
/// overhang and rounding.
const MASK_MARGIN_PX: f32 = 2.;
/// Elements that show the checkout path whenever a checkout is loaded. The
/// scan below finds any other; these must be found, or the view fails.
const PATH_SHOWN_WHEN_LOADED: [&str; 2] = ["checkout-path", "context-identity"];
/// The sidebar mark is compared with the SVG the application embeds.
const LOGO_REFERENCE: &[u8] = vfa_desktop::assets::BRAND_MARK_SVG;
/// GPUI draws the mark from a 2x raster of the SVG that the GPU samples down
/// to device size; resvg draws the reference at device size. Their edges
/// differ, so the match allows a mean RGB difference and a few outliers.
/// Measured at 150% (30 device px): the mark 6.2 and 1.6%; the mark without
/// its chevron 11.5 and 5.8%; with a solid stroke for the gradient 10.6 and
/// 7.7%. The bounds sit between them, so a near miss fails both. At doubled
/// text (60 device px), which `reflow` judges too, the mark gives 1.0 and 0%
/// and the mark without its chevron 7.2 and 4.6%: only the outlier bound
/// rejects it there. Not measured at any other display scale; a smaller mark
/// (20 device px at 100%) is drawn from a coarser sample and may not match.
const LOGO_MEAN_TOLERANCE: f64 = 9.;
const LOGO_PIXEL_TOLERANCE: u8 = 64;
const LOGO_OUTLIER_FRACTION: f64 = 0.03;
/// Device pixels searched around the computed position of the mark.
const LOGO_SEARCH_PX: i64 = 2;

fn screenshots_unsupported(backend: &str) -> String {
    format!(
        "--scenario screenshots is not implemented on the {backend} target: it captures with \
         GPUI's in-process render_to_image, which this snapshot implements for Windows; it \
         runs only with --backend windows on Windows and is not a PASS anywhere else"
    )
}

/// Text that must never reach a committed image or record: the checkout,
/// the temporary directory, the home directory and the user name, each also
/// with forward slashes. Read at run time, never written anywhere.
fn screenshot_secrets(paths: &[&Path]) -> Vec<String> {
    let mut found: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    found.push(std::env::temp_dir().display().to_string());
    for name in ["USERPROFILE", "HOME", "USERNAME", "USER"] {
        if let Some(value) = std::env::var_os(name) {
            found.push(value.to_string_lossy().into_owned());
        }
    }
    let mut secrets: Vec<String> = Vec::new();
    for text in found {
        let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
        let text = text.trim_end_matches(['\\', '/']);
        for variant in [text.to_string(), text.replace('\\', "/")] {
            if !variant.is_empty() && !secrets.contains(&variant) {
                secrets.push(variant);
            }
        }
    }
    secrets
}

fn shows_secret(text: Option<&str>, secrets: &[String]) -> bool {
    text.is_some_and(|text| {
        let text = text.to_lowercase();
        secrets
            .iter()
            .any(|secret| text.contains(&secret.to_lowercase()))
    })
}

/// Whether `bytes` hold any secret as UTF-8 or UTF-16LE text.
fn bytes_hold_secret(bytes: &[u8], secrets: &[String]) -> bool {
    secrets.iter().any(|secret| {
        let utf16: Vec<u8> = secret.encode_utf16().flat_map(u16::to_le_bytes).collect();
        [secret.as_bytes().to_vec(), utf16]
            .iter()
            .any(|needle| bytes.windows(needle.len()).any(|window| window == needle))
    })
}

/// Every observed element and painted text whose label, value, description,
/// placeholder or text holds a secret, with its window bounds.
fn path_regions(
    window: &Window,
    secrets: &[String],
) -> Vec<(String, gpui_kit::Bounds<gpui_kit::Pixels>)> {
    use gpui_kit::test::TestQueryExt as _;
    let name =
        |path: &[gpui_kit::ElementId]| path.last().map(ToString::to_string).unwrap_or_default();
    let mut found = Vec::new();
    for element in window.elements() {
        let texts = [
            element.label(),
            element.value(),
            element.description(),
            element.placeholder(),
        ];
        if texts.into_iter().any(|text| shows_secret(text, secrets)) {
            found.push((name(element.path()), element.bounds()));
        }
    }
    for text in gpui_kit::base::test_support::texts(window) {
        if shows_secret(Some(text.text()), secrets) {
            found.push((format!("text in {}", name(text.path())), text.bounds()));
        }
    }
    found
}

/// Window bounds as a device-pixel rectangle `[x0, y0, x1, y1)`, widened by
/// the mask margin and clipped to the image; `None` when nothing is inside.
fn device_rect(
    bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
    scale: f32,
    width: u32,
    height: u32,
) -> Option<[u32; 4]> {
    let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let x0 = (x * scale - MASK_MARGIN_PX).floor().max(0.);
    let y0 = (y * scale - MASK_MARGIN_PX).floor().max(0.);
    let x1 = ((x + w) * scale + MASK_MARGIN_PX).ceil().min(width as f32);
    let y1 = ((y + h) * scale + MASK_MARGIN_PX).ceil().min(height as f32);
    (x1 > x0 && y1 > y0).then_some([x0 as u32, y0 as u32, x1 as u32, y1 as u32])
}

fn redact_regions(image: &mut image::RgbaImage, rects: &[[u32; 4]]) {
    for &[x0, y0, x1, y1] in rects {
        for y in y0..y1 {
            for x in x0..x1 {
                let edge = x < x0 + MASK_BORDER_PX
                    || x + MASK_BORDER_PX >= x1
                    || y < y0 + MASK_BORDER_PX
                    || y + MASK_BORDER_PX >= y1;
                image.put_pixel(x, y, if edge { MASK_BORDER } else { MASK_FILL });
            }
        }
    }
}

/// Checked apart from the drawing: every pixel of every rectangle is the
/// redaction's fill or border, so no original pixel is left inside one.
fn redaction_holds(image: &image::RgbaImage, rects: &[[u32; 4]]) -> bool {
    rects.iter().all(|&[x0, y0, x1, y1]| {
        (y0..y1).all(|y| {
            (x0..x1).all(|x| {
                let pixel = image.get_pixel(x, y);
                *pixel == MASK_FILL || *pixel == MASK_BORDER
            })
        })
    })
}

fn encode_png(image: &image::RgbaImage) -> Result<Vec<u8>, String> {
    use image::ImageEncoder as _;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(
        &mut bytes,
        image::codecs::png::CompressionType::Best,
        image::codecs::png::FilterType::Adaptive,
    )
    .write_image(
        image.as_raw(),
        image.width(),
        image.height(),
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// The mark without its last path (the chevron): a near miss the comparison
/// must reject, so the bounds are shown to tell the mark from a mark that is
/// almost right. Fails when the SVG has no path to remove.
fn logo_near_miss() -> Result<Vec<u8>, String> {
    let svg = std::str::from_utf8(LOGO_REFERENCE).map_err(|e| e.to_string())?;
    let start = svg.rfind("<path").ok_or("the mark has no path to remove")?;
    let end = svg[start..]
        .find("/>")
        .map(|at| start + at + 2)
        .ok_or("the mark's last path is not self-closing")?;
    Ok(format!("{}{}", &svg[..start], &svg[end..]).into_bytes())
}

/// The reference mark `svg` at `size` device pixels, drawn by resvg as
/// tests/brand_icon.rs draws it, then laid over `background`.
fn logo_reference(
    svg: &[u8],
    size: u32,
    background: image::Rgba<u8>,
) -> Result<image::RgbaImage, String> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("zero-sized mark")?;
    let scale = size as f32 / tree.size().width().max(tree.size().height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    // Premultiplied source over an opaque background.
    let over = |premultiplied: u8, alpha: u8, under: u8| {
        ((u32::from(premultiplied) * 255 + u32::from(under) * (255 - u32::from(alpha)) + 127) / 255)
            as u8
    };
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let a = p.alpha();
            [
                over(p.red(), a, background[0]),
                over(p.green(), a, background[1]),
                over(p.blue(), a, background[2]),
                255,
            ]
        })
        .collect();
    image::RgbaImage::from_raw(size, size, rgba).ok_or_else(|| "reference size".into())
}

/// The best placement of `reference` within the search window around
/// `(x, y)`: offset, mean RGB difference and the fraction of outliers.
fn best_match(
    capture: &image::RgbaImage,
    reference: &image::RgbaImage,
    x: i64,
    y: i64,
) -> Option<(i64, i64, f64, f64)> {
    let mut best: Option<(i64, i64, f64, f64)> = None;
    for dy in -LOGO_SEARCH_PX..=LOGO_SEARCH_PX {
        for dx in -LOGO_SEARCH_PX..=LOGO_SEARCH_PX {
            let (left, top) = (x + dx, y + dy);
            if left < 0
                || top < 0
                || left + i64::from(reference.width()) > i64::from(capture.width())
                || top + i64::from(reference.height()) > i64::from(capture.height())
            {
                continue;
            }
            let (mut total, mut outliers) = (0u64, 0u64);
            for (rx, ry, want) in reference.enumerate_pixels() {
                let got = capture.get_pixel(left as u32 + rx, top as u32 + ry);
                let diffs = [0, 1, 2].map(|c| got[c].abs_diff(want[c]));
                total += diffs.iter().map(|&d| u64::from(d)).sum::<u64>();
                outliers += u64::from(diffs.iter().any(|&d| d > LOGO_PIXEL_TOLERANCE));
            }
            let pixels = u64::from(reference.width() * reference.height());
            let mean = total as f64 / (pixels * 3) as f64;
            let fraction = outliers as f64 / pixels as f64;
            if best.is_none_or(|(_, _, m, _)| mean < m) {
                best = Some((dx, dy, mean, fraction));
            }
        }
    }
    best
}

fn logo_matches(mean: f64, fraction: f64) -> bool {
    mean <= LOGO_MEAN_TOLERANCE && fraction <= LOGO_OUTLIER_FRACTION
}

/// The sidebar mark in the captured frame against the SVG drawn at the same
/// device size, and, so the comparison is not vacuous, an empty stretch of
/// the sidebar below the navigation against the same reference and the mark
/// without its chevron at the mark's own position.
fn logo_check(capture: &image::RgbaImage, window: &Window) -> Result<Value, String> {
    let scale = window.scale_factor();
    let rem = f32::from(window.rem_size());
    let mark = window
        .try_find("brand-mark")
        .ok_or("no brand-mark element")?
        .bounds();
    let nav = window
        .try_find("surface-nav")
        .ok_or("no surface-nav")?
        .bounds();
    let current = window
        .try_find("nav-validation")
        .ok_or("no nav-validation")?
        .bounds();
    // The mark's own box holds img(..).size_5() and nothing else; where the
    // brand row puts that box depends on the text size.
    let logical = rem * 1.25;
    let left = f32::from(mark.origin.x);
    let top = f32::from(mark.origin.y);
    let size = (logical * scale).round() as u32;
    let (x, y) = ((left * scale).round() as i64, (top * scale).round() as i64);
    // The sidebar's own background, in the padding left of the mark.
    let background = *capture
        .get_pixel_checked((x - 3).max(0) as u32, (y + i64::from(size) / 2) as u32)
        .ok_or("mark outside the capture")?;
    let reference = logo_reference(LOGO_REFERENCE, size, background)?;
    let (dx, dy, mean, fraction) =
        best_match(capture, &reference, x, y).ok_or("mark outside the capture")?;
    let near = logo_reference(&logo_near_miss()?, size, background)?;
    let (mdx, mdy, mmean, mfraction) =
        best_match(capture, &near, x, y).ok_or("mark outside the capture")?;
    // Empty sidebar two rems below the last surface item.
    let empty_top = f32::from(current.origin.y + current.size.height) + rem * 2.;
    let nav_bottom = f32::from(nav.origin.y + nav.size.height);
    if empty_top + logical > nav_bottom {
        return Err("no empty sidebar stretch for the negative check".into());
    }
    let ny = (empty_top * scale).round() as i64;
    let (ndx, ndy, nmean, nfraction) =
        best_match(capture, &reference, x, ny).ok_or("negative region outside the capture")?;
    Ok(json!({
        "scale_factor": scale, "rem": rem, "logical_size": logical, "device_size": size,
        "device_origin": [x, y], "background": background.0,
        "reference_sha256": digest(LOGO_REFERENCE),
        "best_offset": [dx, dy], "mean_abs_diff": mean, "outlier_fraction": fraction,
        "matched": logo_matches(mean, fraction),
        "negative": {
            "device_origin": [x, ny], "best_offset": [ndx, ndy],
            "mean_abs_diff": nmean, "outlier_fraction": nfraction,
            "matched": logo_matches(nmean, nfraction),
        },
        "near_miss": {
            "what": "the mark without its chevron", "best_offset": [mdx, mdy],
            "mean_abs_diff": mmean, "outlier_fraction": mfraction,
            "matched": logo_matches(mmean, mfraction),
        },
        "tolerance": {
            "mean_abs_diff": LOGO_MEAN_TOLERANCE, "pixel": LOGO_PIXEL_TOLERANCE,
            "outlier_fraction": LOGO_OUTLIER_FRACTION, "search_px": LOGO_SEARCH_PX,
        },
    }))
}

/// Resolves once GPUI's asset cache holds the brand mark, so the frame
/// captured next draws it rather than an empty image box.
async fn brand_mark_loaded(cx: &mut AsyncApp) -> Result<(), String> {
    let source = gpui_kit::Resource::Embedded(vfa_desktop::assets::BRAND_MARK.into());
    let started = Instant::now();
    loop {
        match cx.update(|cx| cx.fetch_asset::<gpui_kit::ImgResourceLoader>(&source)) {
            Some(Ok(_)) => return Ok(()),
            Some(Err(error)) => return Err(format!("The brand mark did not load: {error}")),
            None if started.elapsed() >= Duration::from_secs(5) => {
                return Err("The brand mark did not load within 5 s".into());
            }
            None => {
                cx.background_executor()
                    .timer(Duration::from_millis(20))
                    .await
            }
        }
    }
}

/// A window of the real shell at `logical` size, shown without activation:
/// the scenario never takes the foreground.
fn open_screen(
    cx: &mut AsyncApp,
    logical: (f32, f32),
    saved: Option<PathBuf>,
    client: &EngineClient,
) -> Result<(AnyWindowHandle, Entity<DesktopApp>), String> {
    cx.update(|cx| {
        let bounds = gpui_kit::Bounds::centered(
            None,
            gpui_kit::size(gpui_kit::px(logical.0), gpui_kit::px(logical.1)),
            cx,
        );
        let options = WindowOptions {
            window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui_kit::TitlebarOptions {
                title: Some(A11Y_TITLE.into()),
                ..Default::default()
            }),
            focus: false,
            ..Default::default()
        };
        // As the shipped binary does: with a running engine host, so the
        // automatic-refresh line shows what a user sees.
        vfa_desktop::app::open_desktop_with_engine(cx, options, saved, Ok(client.clone()))
    })
}

/// Wait until the window's checkout is watched, so the image shows the
/// line a user sees once the catalog is loaded.
async fn armed(cx: &mut AsyncApp, handle: AnyWindowHandle) -> Result<f64, String> {
    until(cx, Duration::from_secs(10), "Automatic refresh: on", |cx| {
        Ok(label_of(handle, cx, "auto-refresh").ok().as_deref() == Some("Automatic refresh: on"))
    })
    .await
}

/// Capture one view in process, mask every element that shows a secret,
/// check the mark, and write the PNG only when every guard holds.
fn capture_view(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    screen: (&str, f32, f32),
    secrets: &[String],
    output: &Path,
) -> Result<Value, String> {
    capture_measured(cx, handle, view, screen, secrets, output, |_, _, _| {
        Ok(Value::Null)
    })
}

/// As [`capture_view`]; `measure` also reads the raw frame, before anything
/// is masked, and what it returns is recorded as `measured` unless null.
fn capture_measured(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    (name, width, height): (&str, f32, f32),
    secrets: &[String],
    output: &Path,
    measure: impl FnOnce(&image::RgbaImage, &Window, &App) -> Result<Value, String>,
) -> Result<Value, String> {
    let state = view.update(cx, |app, _| {
        json!({
            "status": app.state().status().word(),
            "loaded": app.state().loaded().is_some(),
            "collection": app.browser().collection().name(),
            "rows": app.browser().rows().len(),
            "selected": app.browser().selected().map(|s| s.id.clone()),
            "filter_text": app.filters().text.clone(),
            "provider": app.filters().provider.clone(),
        })
    });
    let loaded = state["loaded"] == true;
    let auto_refresh = label_of(handle, cx, "auto-refresh").ok();
    let captured = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let raw = window
                .render_to_image()
                .map_err(|e| format!("render_to_image: {e}"))?;
            let scale = window.scale_factor();
            let viewport = window.viewport_size();
            let regions = path_regions(window, secrets);
            // Fail closed: an element known to show the path must be found,
            // visible and among the regions to mask.
            let mut missing = Vec::new();
            if loaded {
                for id in PATH_SHOWN_WHEN_LOADED {
                    let shown = window.try_find(id).is_some_and(|element| {
                        element.visible()
                            && [element.label(), element.value()]
                                .into_iter()
                                .any(|text| shows_secret(text, secrets))
                    });
                    if !shown || !regions.iter().any(|(found, _)| found == id) {
                        missing.push(id);
                    }
                }
            }
            let logo = logo_check(&raw, window)?;
            let measured = measure(&raw, window, cx)?;
            let pane = |id: &'static str| window.try_find(id).map(|element| element.bounds());
            let stacked = match (pane("entity-list-region"), pane("entity-details")) {
                (Some(list), Some(details)) => {
                    Some(details.origin.y >= list.origin.y + list.size.height - gpui_kit::px(1.))
                }
                _ => None,
            };
            let note = window.try_find("filter-note").is_some_and(|e| e.visible());
            let facts = json!({
                "viewport": [f32::from(viewport.width), f32::from(viewport.height)],
                "scale_factor": scale,
                "appearance": format!("{:?}", window.appearance()),
                "window_active": window.is_window_active(),
                "stacked": stacked,
                "filter_note_shown": note,
            });
            Ok::<_, String>((raw, scale, regions, missing, logo, facts, measured))
        })
        .map_err(|error| error.to_string())?;
    let (mut image, scale, regions, missing, logo, facts, measured) = captured?;
    let mut record = json!({
        "view": name, "requested_logical": [width, height], "state": state,
        "facts": facts, "capture": [image.width(), image.height()], "logo": logo,
        "required_missing": missing, "written": false, "auto_refresh": auto_refresh,
    });
    if !measured.is_null() {
        record["measured"] = measured;
    }
    let mut masked = Vec::new();
    let mut rects = Vec::new();
    for (id, bounds) in &regions {
        if let Some(rect) = device_rect(*bounds, scale, image.width(), image.height()) {
            masked.push(json!({ "id": id, "device": rect }));
            rects.push(rect);
        }
    }
    record["masked"] = json!(masked);
    if !missing.is_empty() {
        return Ok(record);
    }
    redact_regions(&mut image, &rects);
    let verified = redaction_holds(&image, &rects);
    record["masks_verified"] = json!(verified);
    if !verified {
        return Ok(record);
    }
    let image = if image.width() > SCREEN_MAX_WIDTH {
        let height = (u64::from(image.height()) * u64::from(SCREEN_MAX_WIDTH)
            / u64::from(image.width())) as u32;
        image::imageops::resize(
            &image,
            SCREEN_MAX_WIDTH,
            height,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        image
    };
    let bytes = encode_png(&image)?;
    let secret_free = !bytes_hold_secret(&bytes, secrets);
    record["png"] = json!([image.width(), image.height()]);
    record["png_secret_free"] = json!(secret_free);
    if !secret_free {
        return Ok(record);
    }
    let file = output.with_extension(format!("{name}.png"));
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .map_err(|error| format!("Cannot create a screenshot: {error}"))?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    out.sync_all().map_err(|e| e.to_string())?;
    record["png_file"] = json!(file.file_name().map(|f| f.to_string_lossy().into_owned()));
    record["png_sha256"] = json!(digest(&bytes));
    record["written"] = json!(true);
    Ok(record)
}

fn close_screen(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<(), String> {
    handle
        .update(cx, |_, window, _| window.remove_window())
        .map_err(|error| error.to_string())
}

/// The buttons with no visible border at rest. Kit's soft band is below 3:1,
/// so each carries a border that takes the ring color on focus (owner
/// decision, 2026-12-22).
const FOCUS_LINE_BUTTONS: [&str; 2] = ["choose-checkout", "clear-filters"];
/// Device pixels recorded on each side of a button's edge.
const FOCUS_LINE_STRIP_PX: i64 = 8;

/// The drawn frame is read at the middle of the left and top edges of `id`
/// twice: at rest, then once Tab, dispatched in process, has moved the focus
/// to it, in the theme the caller has drawn: `screenshots` draws Light,
/// `appearance` Dark. Called after the view's image is taken.
fn focus_line(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    id: &'static str,
) -> Result<Value, String> {
    let at_rest = edge_reading(cx, handle, id)?;
    let mut reached = false;
    act(handle, cx, |window, cx| {
        for _ in 0..30 {
            window.press("tab", cx);
            if window.find(id).focused() == Some(true) {
                reached = true;
                break;
            }
        }
    })?;
    let mut line = edge_reading(cx, handle, id)?;
    line["reached_by_tab"] = json!(reached);
    line["at_rest"] = at_rest;
    Ok(line)
}

/// One drawn frame at the edges of `id`, with what decides whether the button
/// is at rest in it: its focus and whether the window's pointer is over it.
/// The theme mode and an empty sidebar stretch are read with the same frame.
fn edge_reading(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    id: &'static str,
) -> Result<Value, String> {
    use gpui_kit::component::theme::ActiveTheme as _;
    handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let raw = window
                .render_to_image()
                .map_err(|e| format!("render_to_image: {e}"))?;
            let scale = window.scale_factor();
            let ring = gpui_kit::Rgba::from(cx.theme().ring);
            let ring = [ring.r, ring.g, ring.b].map(|c| (c * 255.).round() as u8);
            let bounds = window.find(id).bounds();
            let device = |v: gpui_kit::Pixels| (f32::from(v) * scale).round() as i64;
            let (x0, y0) = (device(bounds.origin.x), device(bounds.origin.y));
            let x1 = device(bounds.origin.x + bounds.size.width);
            let y1 = device(bounds.origin.y + bounds.size.height);
            let (width, height) = (i64::from(raw.width()), i64::from(raw.height()));
            let pixel = |x: i64, y: i64| {
                let p = raw.get_pixel(x.clamp(0, width - 1) as u32, y.clamp(0, height - 1) as u32);
                [p[0], p[1], p[2]]
            };
            // The line is the first device pixel inside the box; one either
            // side allows for the rounding of the box.
            let left: Vec<[u8; 3]> = (x0 - 1..=x0 + 1).map(|x| pixel(x, (y0 + y1) / 2)).collect();
            let top: Vec<[u8; 3]> = (y0 - 1..=y0 + 1).map(|y| pixel((x0 + x1) / 2, y)).collect();
            // Recorded, not judged: the colors either side of the line, from
            // outside the box to inside it, for its drawn contrast.
            let reach = FOCUS_LINE_STRIP_PX;
            let left_strip: Vec<[u8; 3]> = (x0 - reach..=x0 + reach)
                .map(|x| pixel(x, (y0 + y1) / 2))
                .collect();
            let top_strip: Vec<[u8; 3]> = (y0 - reach..=y0 + reach)
                .map(|y| pixel((x0 + x1) / 2, y))
                .collect();
            let is_ring = |p: &[u8; 3]| p.iter().zip(ring).all(|(a, b)| a.abs_diff(b) <= 2);
            Ok::<_, String>(json!({
                "id": id, "focused": window.find(id).focused(),
                "pointer_over": bounds.contains(&window.mouse_position()),
                "theme_mode": cx.theme().mode.name(),
                "sidebar": sidebar_luminance(&raw, window).ok(),
                "left_strip": left_strip, "top_strip": top_strip,
                "scale_factor": scale, "device_box": [x0, y0, x1, y1], "ring": ring,
                "left_edge": left, "top_edge": top,
                "ring_on_left_edge": left.iter().any(is_ring),
                "ring_on_top_edge": top.iter().any(is_ring),
            }))
        })
        .map_err(|error| error.to_string())?
}

/// The first reading was of the button at rest, at the pixels and in the theme
/// of the focused one, and shows no ring color. Without this a border that
/// always has the ring color would pass as a focus line. A button that already
/// had the focus, or was under the pointer, was not read at rest: it fails.
fn no_ring_at_rest(line: &Value) -> bool {
    let rest = &line["at_rest"];
    rest["focused"] == false
        && rest["pointer_over"] == false
        && ["device_box", "ring", "theme_mode"]
            .iter()
            .all(|key| !rest[key].is_null() && rest[key] == line[key])
        && rest["ring_on_left_edge"] == false
        && rest["ring_on_top_edge"] == false
}

async fn screenshot_steps(
    cx: &mut AsyncApp,
    saved: &Path,
    secrets: &[String],
    output: &Path,
    client: &EngineClient,
) -> Result<(AnyWindowHandle, Value), String> {
    let [empty, agents, filtered, narrow] = SCREEN_VIEWS;
    let mut views = Vec::new();
    brand_mark_loaded(cx).await?;

    // a. Empty start: no checkout.
    let (handle, view) = open_screen(cx, (empty.1, empty.2), None, client)?;
    views.push(capture_view(cx, handle, &view, empty, secrets, output)?);
    let mut lines = vec![focus_line(cx, handle, FOCUS_LINE_BUTTONS[0])?];
    close_screen(handle, cx)?;

    // b. The catalog loaded, Agents shown, one agent selected.
    let (handle, view) = open_screen(cx, (agents.1, agents.2), Some(saved.to_path_buf()), client)?;
    settled(cx, &view).await?;
    armed(cx, handle).await?;
    quiet(cx, &view).await?;
    view.update(cx, |app, cx| app.select_entity("alpha-agent", cx));
    quiet(cx, &view).await?;
    views.push(capture_view(cx, handle, &view, agents, secrets, output)?);

    // c. A search text and a provider chosen with the select's keys.
    act(handle, cx, |window, cx| {
        window.click("catalog-search", cx);
        window.input("review", cx);
        window.within("filter-provider").click("input", cx);
        window.press("down", cx);
        window.press("enter", cx);
    })?;
    let started = Instant::now();
    while view.update(cx, |app, _| app.filters().provider.is_none()) {
        if started.elapsed() >= Duration::from_secs(2) {
            return Err("No provider was chosen within 2 s".into());
        }
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
    quiet(cx, &view).await?;
    views.push(capture_view(cx, handle, &view, filtered, secrets, output)?);
    lines.push(focus_line(cx, handle, FOCUS_LINE_BUTTONS[1])?);
    close_screen(handle, cx)?;

    // d. A narrow window: the list and details stack.
    let (handle, view) = open_screen(cx, (narrow.1, narrow.2), Some(saved.to_path_buf()), client)?;
    settled(cx, &view).await?;
    armed(cx, handle).await?;
    quiet(cx, &view).await?;
    view.update(cx, |app, cx| app.select_entity("alpha-agent", cx));
    quiet(cx, &view).await?;
    views.push(capture_view(cx, handle, &view, narrow, secrets, output)?);
    Ok((
        handle,
        json!({ "screenshot_views": views, "focus_lines": lines }),
    ))
}

/// Screenshots of the real shell, drawn in process by GPUI's own renderer
/// (`Window::render_to_image`: the scene drawn to the window's own D3D11
/// target and read back, never presented, never read from the screen).
/// Every element that shows the checkout path is masked before anything is
/// written. No OS input, foreground change, clipboard or screen read.
fn screenshots_child(backend: String, output: PathBuf) -> Result<(), String> {
    if backend != "windows" || !compatible_host(&backend) {
        return Err(screenshots_unsupported(&backend));
    }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = catalog_checkout(temp.path())?;
    let root = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let secrets = screenshot_secrets(&[&saved, &root]);
    let foreground = thread::current().id();
    let OwnedHost {
        client,
        owner,
        finish,
    } = own_host()?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    let sink = output.clone();
    // As in catalog_watch: the owner moves into the run once; a failure
    // before the join leaves the host to the owner's Cancel on drop.
    let joining = Rc::new(RefCell::new(Some((owner, finish))));
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            // Kit's init keeps the mode Light whatever the host shows; the
            // application's Light colors are added, as its own init adds them.
            gpui_kit::init(cx);
            vfa_desktop::apply_light_contrast(cx);
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let (handle, mut value) =
                        screenshot_steps(cx, &saved, &secrets, &sink, &client).await?;
                    let stopped = client.request_shutdown(ShutdownChoice::Wait).wait().await;
                    value["shutdown_ok"] = json!(stopped.is_ok());
                    let (owner, finish) = joining.borrow_mut().take().ok_or("single host join")?;
                    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
                    value["engine_host_joined_off_foreground"] = json!(true);
                    value["join_owner_thread"] = json!(format!("{joined:?}"));
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without a screenshots record",
    )
}

/// The parent alone judges the screenshots: every view captured, masked,
/// verified and written, its mark matched and its negative rejected.
fn screenshots_failures(value: &Value, _child_ms: f64) -> Vec<String> {
    let mut failed = Vec::new();
    let mut expect = |what: String, ok: bool| {
        if !ok {
            failed.push(what);
        }
    };
    let views = value["screenshot_views"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    expect(
        "four views in order".into(),
        views.iter().map(|v| v["view"].as_str()).collect::<Vec<_>>()
            == SCREEN_VIEWS.map(|(name, ..)| Some(name)),
    );
    let lines = value["focus_lines"].as_array().cloned().unwrap_or_default();
    expect(
        "a focus line read for each button without a visible border".into(),
        lines.iter().map(|l| l["id"].as_str()).collect::<Vec<_>>() == FOCUS_LINE_BUTTONS.map(Some),
    );
    for line in &lines {
        let id = line["id"].as_str().unwrap_or("?");
        expect(
            format!("{id}: no ring color on its left and top edges at rest"),
            no_ring_at_rest(line),
        );
        expect(
            format!("{id}: Tab reaches it and it has the focus"),
            line["reached_by_tab"] == true && line["focused"] == true,
        );
        expect(
            format!("{id}: the ring color is drawn on its left and top edges when focused"),
            line["ring_on_left_edge"] == true && line["ring_on_top_edge"] == true,
        );
    }
    for view in &views {
        let name = view["view"].as_str().unwrap_or("?");
        let check = |what: &str| format!("{name}: {what}");
        expect(check("written"), view["written"] == true);
        expect(check("masks verified"), view["masks_verified"] == true);
        expect(
            check("PNG free of secrets"),
            view["png_secret_free"] == true,
        );
        expect(
            check("no required path element missing"),
            view["required_missing"]
                .as_array()
                .is_some_and(Vec::is_empty),
        );
        expect(check("mark matched"), view["logo"]["matched"] == true);
        expect(
            check("empty region rejected"),
            view["logo"]["negative"]["matched"] == false,
        );
        expect(
            check("mark without its chevron rejected"),
            view["logo"]["near_miss"]["matched"] == false,
        );
        let scale = view["facts"]["scale_factor"].as_f64().unwrap_or(0.);
        let device = |i: usize| view["facts"]["viewport"][i].as_f64().unwrap_or(0.) * scale;
        expect(
            check("capture is the window at device scale"),
            (0..2).all(|i| (view["capture"][i].as_f64().unwrap_or(-9.) - device(i)).abs() <= 1.),
        );
        expect(
            check("PNG at most the maximum width"),
            view["png"][0]
                .as_u64()
                .is_some_and(|w| w <= u64::from(SCREEN_MAX_WIDTH)),
        );
        let masked: Vec<&str> = view["masked"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["id"].as_str())
            .collect();
        let state = &view["state"];
        match name {
            "empty-start" => {
                expect(check("no checkout loaded"), state["loaded"] == false);
                expect(check("nothing to mask"), masked.is_empty());
            }
            _ => {
                expect(check("checkout loaded"), state["loaded"] == true);
                expect(
                    check("path elements masked"),
                    PATH_SHOWN_WHEN_LOADED.iter().all(|id| masked.contains(id)),
                );
                expect(check("Agents shown"), state["collection"] == "Agents");
                expect(
                    check("automatic refresh on"),
                    view["auto_refresh"] == "Automatic refresh: on",
                );
            }
        }
        match name {
            "catalog-agents" | "narrow" => {
                expect(
                    check("alpha-agent selected"),
                    state["selected"] == "alpha-agent",
                );
            }
            "filters-in-use" => {
                expect(check("search text kept"), state["filter_text"] == "review");
                expect(check("a provider chosen"), state["provider"].is_string());
            }
            _ => {}
        }
        if name == "narrow" {
            expect(
                check("list and details stacked"),
                view["facts"]["stacked"] == true,
            );
        } else if name != "empty-start" {
            expect(
                check("list and details side by side"),
                view["facts"]["stacked"] == false,
            );
        }
    }
    expect(
        "Wait shutdown acknowledged".into(),
        value["shutdown_ok"] == true,
    );
    expect(
        "engine host joined off the foreground".into(),
        value["engine_host_joined_off_foreground"] == true,
    );
    failed
}

/// After a PASS, the parent re-reads every written image, checks its digest
/// and its bytes against the secrets it knows, and only then copies them to
/// `VFA_SCREENSHOT_DIR` (relative to the repository root), replacing older
/// copies. Returns the published names and the directory, repository-relative.
fn publish_screenshots(
    observation: &Value,
    record: &Path,
    secrets: &[String],
) -> Result<Value, String> {
    let views = observation["screenshot_views"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut images = Vec::new();
    for view in &views {
        let (Some(file), Some(sha)) = (view["png_file"].as_str(), view["png_sha256"].as_str())
        else {
            return Err("a view has no written image".into());
        };
        let bytes = fs::read(record.with_file_name(file)).map_err(|e| e.to_string())?;
        if digest(&bytes) != sha {
            return Err(format!("{file} does not match its recorded digest"));
        }
        if bytes_hold_secret(&bytes, secrets) {
            return Err(format!("{file} holds a secret"));
        }
        images.push((view["view"].as_str().unwrap_or("?").to_string(), bytes));
    }
    let Some(target) = std::env::var_os("VFA_SCREENSHOT_DIR") else {
        return Ok(json!({ "published": false, "checked": images.len() }));
    };
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let target = repo.join(PathBuf::from(target));
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let target = target.canonicalize().map_err(|e| e.to_string())?;
    let mut names = Vec::new();
    for (view, bytes) in &images {
        let name = format!("{view}.png");
        fs::write(target.join(&name), bytes).map_err(|e| e.to_string())?;
        names.push(name);
    }
    let shown = target.strip_prefix(&repo).map_or_else(
        |_| "<outside repository>".to_string(),
        |relative| relative.display().to_string().replace('\\', "/"),
    );
    Ok(json!({ "published": true, "checked": images.len(), "directory": shown, "files": names }))
}

/// The two captures of the appearance scenario, in order: pass A in the mode
/// the application takes from the OS, pass B in the other one.
const APPEARANCE_PASSES: [(&str, f32, f32); 2] = [
    ("appearance-os", 1280., 800.),
    ("appearance-other", 1280., 800.),
];
/// Absolute bounds on the relative luminance (WCAG 2.x, 0 to 1) of every
/// pixel in an empty stretch of the sidebar. They are not taken from the
/// theme, so a mode whose colors were never loaded cannot meet them.
const LIGHT_LUMINANCE_ABOVE: f64 = 0.8;
const DARK_LUMINANCE_BELOW: f64 = 0.2;

fn appearance_unsupported(backend: &str) -> String {
    format!(
        "--scenario appearance is not implemented on the {backend} target: it captures with \
         GPUI's in-process render_to_image, which this snapshot implements for Windows; it \
         runs only with --backend windows on Windows and is not a PASS anywhere else"
    )
}

/// Relative luminance of one opaque sRGB pixel, as WCAG 2.x defines it.
fn luminance(pixel: &image::Rgba<u8>) -> f64 {
    let linear = |channel: u8| {
        let c = f64::from(channel) / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(pixel[0]) + 0.7152 * linear(pixel[1]) + 0.0722 * linear(pixel[2])
}

/// The darkest and lightest pixel of an empty stretch of the sidebar in the
/// raw frame: four rems tall, two rems below the last surface item, one
/// quarter rem inside the sidebar's edges.
fn sidebar_luminance(capture: &image::RgbaImage, window: &Window) -> Result<Value, String> {
    let scale = window.scale_factor();
    let rem = f32::from(window.rem_size());
    let nav = window
        .try_find("surface-nav")
        .ok_or("no surface-nav")?
        .bounds();
    let current = window
        .try_find("nav-validation")
        .ok_or("no nav-validation")?
        .bounds();
    let left = f32::from(nav.origin.x) + rem * 0.25;
    let right = f32::from(nav.origin.x + nav.size.width) - rem * 0.25;
    let top = f32::from(current.origin.y + current.size.height) + rem * 2.;
    let bottom = top + rem * 4.;
    if right <= left || bottom > f32::from(nav.origin.y + nav.size.height) {
        return Err("no empty sidebar stretch to measure".into());
    }
    let device = |logical: f32| (logical * scale).round().max(0.) as u32;
    let (x0, y0, x1, y1) = (device(left), device(top), device(right), device(bottom));
    let (mut darkest, mut lightest) = (f64::INFINITY, f64::NEG_INFINITY);
    for y in y0..y1 {
        for x in x0..x1 {
            let pixel = capture
                .get_pixel_checked(x, y)
                .ok_or("sidebar outside the capture")?;
            let value = luminance(pixel);
            darkest = darkest.min(value);
            lightest = lightest.max(value);
        }
    }
    Ok(json!({
        "device": [x0, y0, x1, y1],
        "darkest": darkest,
        "lightest": lightest,
    }))
}

async fn appearance_steps(
    cx: &mut AsyncApp,
    saved: &Path,
    secrets: &[String],
    output: &Path,
    client: &EngineClient,
) -> Result<(AnyWindowHandle, Value), String> {
    use gpui_kit::component::theme::{Theme, ThemeMode};
    let [os, other] = APPEARANCE_PASSES;
    // Read with the frame itself, so mode, appearance and pixels are of one
    // moment.
    let measure = |raw: &image::RgbaImage, window: &Window, cx: &App| {
        Ok(json!({
            "os_appearance": format!("{:?}", cx.window_appearance()),
            "theme_mode": Theme::global(cx).mode.name(),
            "sidebar": sidebar_luminance(raw, window)?,
        }))
    };
    brand_mark_loaded(cx).await?;
    let (handle, view) = open_screen(cx, (os.1, os.2), Some(saved.to_path_buf()), client)?;
    settled(cx, &view).await?;
    armed(cx, handle).await?;
    quiet(cx, &view).await?;
    view.update(cx, |app, cx| app.select_entity("alpha-agent", cx));
    quiet(cx, &view).await?;
    // Pass A: the mode set by vfa_desktop::init. Its observer has already run
    // once for this window, so the child records the mode before it opened too.
    let first = capture_measured(cx, handle, &view, os, secrets, output, measure)?;

    // Pass B: the same window, redrawn in the other mode.
    cx.update(|cx| {
        let opposite = match Theme::global(cx).mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        Theme::change(opposite, None, cx);
    });
    act(handle, cx, |window, cx| window.render_frame(cx))?;
    quiet(cx, &view).await?;
    let second = capture_measured(cx, handle, &view, other, secrets, output, measure)?;

    // The observer: GPUI reports the appearance of every window it opens to that
    // window's observers, by the function a live OS change reaches. A second
    // window therefore runs the application's observer, and the first window
    // has to follow. The OS value itself does not change. Only the mode and
    // the sidebar are read; no image is kept.
    let opened = cx.update(|cx| {
        let options = WindowOptions {
            focus: false,
            ..Default::default()
        };
        vfa_desktop::open_bootstrap(cx, options)
    })?;
    opened
        .0
        .update(cx, |_, window, _| window.remove_window())
        .map_err(|error| error.to_string())?;
    act(handle, cx, |window, cx| window.render_frame(cx))?;
    quiet(cx, &view).await?;
    let followed = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            let raw = window
                .render_to_image()
                .map_err(|e| format!("render_to_image: {e}"))?;
            measure(&raw, window, cx)
        })
        .map_err(|error| error.to_string())??;

    // The focus line in Dark, last, so the focus and the filter change nothing
    // judged above. On a Dark host the mode is already the OS's own; on a
    // Light host it is set in process, as pass B sets it.
    let set_in_process = cx.update(|cx| {
        let light = Theme::global(cx).mode != ThemeMode::Dark;
        if light {
            Theme::change(ThemeMode::Dark, None, cx);
        }
        light
    });
    act(handle, cx, |window, cx| window.render_frame(cx))?;
    quiet(cx, &view).await?;
    let mut lines = vec![focus_line(cx, handle, FOCUS_LINE_BUTTONS[0])?];
    // "Clear filters" is enabled only with a filter in use.
    act(handle, cx, |window, cx| {
        window.click("catalog-search", cx);
        window.input("review", cx);
    })?;
    until(cx, Duration::from_secs(2), "The search text", |cx| {
        Ok(view.update(cx, |app, _| app.filters().text == "review"))
    })
    .await?;
    quiet(cx, &view).await?;
    lines.push(focus_line(cx, handle, FOCUS_LINE_BUTTONS[1])?);
    Ok((
        handle,
        json!({
            "appearance_passes": [first, second], "observer": followed,
            "focus_lines": lines, "focus_lines_mode_set_in_process": set_in_process,
        }),
    ))
}

/// The shell drawn in both of Kit's default modes in one real window, shown
/// without activation and captured in process as the screenshots are, after
/// the initialisation `vfa_desktop::run` itself calls. The images stay in the
/// evidence directory; nothing is published.
fn appearance_child(backend: String, output: PathBuf) -> Result<(), String> {
    if backend != "windows" || !compatible_host(&backend) {
        return Err(appearance_unsupported(&backend));
    }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = catalog_checkout(temp.path())?;
    let root = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let secrets = screenshot_secrets(&[&saved, &root]);
    let foreground = thread::current().id();
    let OwnedHost {
        client,
        owner,
        finish,
    } = own_host()?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    let sink = output.clone();
    // As in catalog_watch: the owner moves into the run once; a failure
    // before the join leaves the host to the owner's Cancel on drop.
    let joining = Rc::new(RefCell::new(Some((owner, finish))));
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            vfa_desktop::init(cx);
            // Before any window: the observer has not run yet.
            let startup = json!({
                "os_appearance": format!("{:?}", cx.window_appearance()),
                "theme_mode": gpui_kit::component::theme::Theme::global(cx).mode.name(),
            });
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let (handle, mut value) =
                        appearance_steps(cx, &saved, &secrets, &sink, &client).await?;
                    value["startup"] = startup;
                    let stopped = client.request_shutdown(ShutdownChoice::Wait).wait().await;
                    value["shutdown_ok"] = json!(stopped.is_ok());
                    let (owner, finish) = joining.borrow_mut().take().ok_or("single host join")?;
                    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
                    value["engine_host_joined_off_foreground"] = json!(true);
                    value["join_owner_thread"] = json!(format!("{joined:?}"));
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without an appearance record",
    )
}

/// The theme mode name an OS appearance asks for.
fn followed_mode(appearance: &Value) -> Option<&'static str> {
    match appearance.as_str() {
        Some("Light" | "VibrantLight") => Some("light"),
        Some("Dark" | "VibrantDark") => Some("dark"),
        _ => None,
    }
}

/// Whether the measured sidebar is as light or dark as the theme mode says.
fn sidebar_agrees(measured: &Value) -> bool {
    let bound = |edge: &str| measured["sidebar"][edge].as_f64();
    match measured["theme_mode"].as_str() {
        Some("light") => bound("darkest").is_some_and(|l| l > LIGHT_LUMINANCE_ABOVE),
        Some("dark") => bound("lightest").is_some_and(|l| l < DARK_LUMINANCE_BELOW),
        _ => false,
    }
}

/// The parent alone judges the modes: the mode follows the OS at startup and
/// in pass A, is the other one in pass B, follows the OS again once the
/// observer ran, and the drawn sidebar is as light or dark as it says. In a
/// Dark frame, each button without a visible border shows its focus line when
/// focused and none at rest.
fn appearance_failures(value: &Value, _child_ms: f64) -> Vec<String> {
    let mut failed = Vec::new();
    let mut expect = |what: String, ok: bool| {
        if !ok {
            failed.push(what);
        }
    };
    let passes = value["appearance_passes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    expect(
        "two passes in order".into(),
        passes
            .iter()
            .map(|v| v["view"].as_str())
            .collect::<Vec<_>>()
            == APPEARANCE_PASSES.map(|(name, ..)| Some(name)),
    );
    let startup = followed_mode(&value["startup"]["os_appearance"]);
    expect(
        "appearance-os: theme mode is the OS appearance's before a window opens".into(),
        startup.is_some() && value["startup"]["theme_mode"].as_str() == startup,
    );
    let observer = &value["observer"];
    let reported = followed_mode(&observer["os_appearance"]);
    expect(
        "observer: theme mode is the OS appearance's again".into(),
        reported.is_some() && observer["theme_mode"].as_str() == reported,
    );
    expect(
        "observer: drawn sidebar agrees with the theme mode".into(),
        sidebar_agrees(observer),
    );
    let lines = value["focus_lines"].as_array().cloned().unwrap_or_default();
    expect(
        "a Dark focus line read for each button without a visible border".into(),
        lines.iter().map(|l| l["id"].as_str()).collect::<Vec<_>>() == FOCUS_LINE_BUTTONS.map(Some),
    );
    for line in &lines {
        let id = line["id"].as_str().unwrap_or("?");
        expect(
            format!("{id}: its focus line is read in a frame drawn in Dark"),
            line["theme_mode"] == "dark" && sidebar_agrees(line),
        );
        expect(
            format!("{id}: no ring color on its left and top edges at rest"),
            no_ring_at_rest(line),
        );
        expect(
            format!("{id}: Tab reaches it and it has the focus in Dark"),
            line["reached_by_tab"] == true && line["focused"] == true,
        );
        expect(
            format!(
                "{id}: the Dark theme's ring color is drawn on its left and top edges when focused"
            ),
            line["ring_on_left_edge"] == true && line["ring_on_top_edge"] == true,
        );
    }
    for (index, pass) in passes.iter().enumerate() {
        let name = pass["view"].as_str().unwrap_or("?");
        let check = |what: &str| format!("{name}: {what}");
        let measured = &pass["measured"];
        let followed = followed_mode(&measured["os_appearance"]);
        expect(check("OS appearance known"), followed.is_some());
        let (what, wanted) = match (index, followed) {
            (0, mode) => ("theme mode is the OS appearance's", mode),
            (_, Some("light")) => ("theme mode is the other one", Some("dark")),
            (_, Some(_)) => ("theme mode is the other one", Some("light")),
            (_, None) => ("theme mode is the other one", None),
        };
        let mode = measured["theme_mode"].as_str();
        expect(check(what), wanted.is_some() && mode == wanted);
        expect(
            check("drawn sidebar agrees with the theme mode"),
            sidebar_agrees(measured),
        );
        expect(check("written"), pass["written"] == true);
        expect(check("masks verified"), pass["masks_verified"] == true);
        expect(
            check("PNG free of secrets"),
            pass["png_secret_free"] == true,
        );
        expect(
            check("no required path element missing"),
            pass["required_missing"]
                .as_array()
                .is_some_and(Vec::is_empty),
        );
        let masked: Vec<&str> = pass["masked"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["id"].as_str())
            .collect();
        expect(
            check("path elements masked"),
            PATH_SHOWN_WHEN_LOADED.iter().all(|id| masked.contains(id)),
        );
        let state = &pass["state"];
        expect(check("checkout loaded"), state["loaded"] == true);
        expect(check("Agents shown"), state["collection"] == "Agents");
        expect(
            check("alpha-agent selected"),
            state["selected"] == "alpha-agent",
        );
        let scale = pass["facts"]["scale_factor"].as_f64().unwrap_or(0.);
        let device = |i: usize| pass["facts"]["viewport"][i].as_f64().unwrap_or(0.) * scale;
        expect(
            check("capture is the window at device scale"),
            (0..2).all(|i| (pass["capture"][i].as_f64().unwrap_or(-9.) - device(i)).abs() <= 1.),
        );
        // The LOGO_* bounds were measured in Light. They hold unchanged in
        // Dark, where at 150% the mark gives 4.7 and 1.6% and the mark
        // without its chevron 10.0 and 5.8%, so both modes are judged.
        let logo = &pass["logo"];
        expect(check("mark matched"), logo["matched"] == true);
        expect(
            check("empty region rejected"),
            logo["negative"]["matched"] == false,
        );
        expect(
            check("mark without its chevron rejected"),
            logo["near_miss"]["matched"] == false,
        );
    }
    expect(
        "Wait shutdown acknowledged".into(),
        value["shutdown_ok"] == true,
    );
    expect(
        "engine host joined off the foreground".into(),
        value["engine_host_joined_off_foreground"] == true,
    );
    failed
}

/// The parent's own look at the images the captures of `appearance` and
/// `reflow` wrote: each matches its recorded digest and holds no secret.
/// Nothing is copied anywhere.
fn check_unpublished_images<'a>(
    captures: impl IntoIterator<Item = &'a Value>,
    record: &Path,
    secrets: &[String],
) -> Result<Value, String> {
    let mut checked = 0;
    for pass in captures {
        let (Some(file), Some(sha)) = (pass["png_file"].as_str(), pass["png_sha256"].as_str())
        else {
            return Err("a capture has no written image".into());
        };
        let bytes = fs::read(record.with_file_name(file)).map_err(|e| e.to_string())?;
        if digest(&bytes) != sha {
            return Err(format!("{file} does not match its recorded digest"));
        }
        if bytes_hold_secret(&bytes, secrets) {
            return Err(format!("{file} holds a secret"));
        }
        checked += 1;
    }
    if checked == 0 {
        return Err("no captures".into());
    }
    Ok(json!({ "published": false, "checked": checked }))
}

/// The layouts the reflow scenario judges: name, logical size and rem size.
/// The second and third are R13.6's two readings that this host allows. The
/// last is no 200% geometry: it keeps the list and details side by side in a
/// window too short for them, the one layout the others do not reach.
const REFLOW_CASES: [(&str, f32, f32, f32); 4] = [
    ("reflow-default", 1280., 800., 16.),
    ("reflow-doubled-text", 1280., 800., 32.),
    ("reflow-640x400", 640., 400., 16.),
    ("reflow-short", 860., 360., 16.),
];
/// Two real windows wider than every judged one. A button's width is its
/// intrinsic width when both give the same.
const REFLOW_WIDE: [(f32, f32); 2] = [(1440., 800.), (1600., 800.)];
/// The rem sizes of [`REFLOW_CASES`], each measured in both wide windows.
const REFLOW_REMS: [f32; 2] = [16., 32.];
/// The row clicked last, and the title the details then show.
const REFLOW_ROW: (&str, &str, &str) = ("row-agents-Beta-agent", "Beta-agent", "Beta");

fn reflow_unsupported(backend: &str) -> String {
    format!(
        "--scenario reflow is not implemented on the {backend} target: it judges real windows \
         with Windows text metrics and GPUI's in-process render_to_image, which this snapshot \
         implements for Windows; it runs only with --backend windows on Windows and is not a \
         PASS anywhere else"
    )
}

/// The loaded shell in a window of `logical` size, with one agent selected
/// and the theme's font size at `rem`, which Kit's Root applies as the
/// window's rem size. The text size is set last, so nothing the application's
/// appearance observer reloads for a new window can undo it.
async fn reflow_window(
    cx: &mut AsyncApp,
    logical: (f32, f32),
    rem: f32,
    saved: &Path,
    client: &EngineClient,
) -> Result<(AnyWindowHandle, Entity<DesktopApp>), String> {
    let (handle, view) = open_screen(cx, logical, Some(saved.to_path_buf()), client)?;
    settled(cx, &view).await?;
    armed(cx, handle).await?;
    quiet(cx, &view).await?;
    view.update(cx, |app, cx| app.select_entity("alpha-agent", cx));
    quiet(cx, &view).await?;
    set_text_size(cx, handle, rem)?;
    Ok((handle, view))
}

fn set_text_size(cx: &mut AsyncApp, handle: AnyWindowHandle, rem: f32) -> Result<(), String> {
    cx.update(|cx| {
        gpui_kit::component::theme::Theme::global_mut(cx).font_size = gpui_kit::px(rem);
        cx.refresh_windows();
    });
    act(handle, cx, |window, cx| window.render_frame(cx))
}

/// The window's own geometry in its last drawn frame.
fn reflow_facts(window: &Window) -> Value {
    let viewport = window.viewport_size();
    json!({
        "viewport": [f32::from(viewport.width), f32::from(viewport.height)],
        "scale_factor": window.scale_factor(),
        "rem": f32::from(window.rem_size()),
        "window_active": window.is_window_active(),
        "backend": backend_of(window),
    })
}

fn logical_rect(bounds: gpui_kit::Bounds<gpui_kit::Pixels>) -> [f32; 4] {
    [
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    ]
}

/// A recorded `[x, y, width, height]` rectangle in logical pixels.
fn rect_of(value: &Value) -> Option<[f64; 4]> {
    let side = |index: usize| value[index].as_f64();
    Some([side(0)?, side(1)?, side(2)?, side(3)?])
}

/// Whether `inner` lies wholly in `outer`, to the edge tolerance the shared
/// predicates use.
fn rect_inside(inner: [f64; 4], outer: [f64; 4]) -> bool {
    let edge = f64::from(reachability::EDGE);
    inner[0] >= outer[0] - edge
        && inner[1] >= outer[1] - edge
        && inner[0] + inner[2] <= outer[0] + outer[2] + edge
        && inner[1] + inner[3] <= outer[1] + outer[3] + edge
}

/// Brings one control into view, by wheel events when it is not already
/// there, and records where it was, what that took and why it failed.
fn reach_recorded(
    window: &mut Window,
    cx: &mut App,
    control: &reachability::Control,
    intrinsic: &reachability::Intrinsic,
) -> Value {
    let before = window.find(control.id.clone()).bounds();
    let reached = reachability::reach(window, cx, control, intrinsic);
    json!({
        "id": control.id.as_ref(),
        "home": format!("{:?}", control.home),
        "kind": format!("{:?}", control.kind),
        "intrinsic_width": intrinsic.get(&control.id).map(|width| f32::from(*width)),
        "before": logical_rect(before),
        "wheel_steps": reached.as_ref().ok(),
        "reached": logical_rect(window.find(control.id.clone()).bounds()),
        "problem": reached.err(),
    })
}

/// The product name as the sidebar shows it (`src/app.rs`).
const BRAND_NAME: &str = "Vanguard Frontier";
/// The narrowest strip, in device pixels, in which painted text would show.
const GAP_STRIP_MIN: u64 = 8;
/// How much wider than its shaped word, in logical pixels, a word's box may
/// be. The text measure rounds the word up to a whole logical pixel and the
/// layout then to a device pixel, so the box is less than 1 + 1/scale wider
/// at any display scale from 100%: up to 1.3 on the reference host, where a
/// space is 3.8.
const WORD_SLACK: f64 = 2.;

/// Facts the name's box cannot give, since a name that does not fit still
/// has a box that does. Its natural widths: the name, and each of its words,
/// shaped by the window's text system in the theme's font at the sidebar's
/// size and weight (`text_sm`, semibold), so a box narrower than the name is
/// not one whole line, and a word's box narrower than the word does not hold
/// it. And the raw frame, before any mask, between the sidebar's edge and the first
/// content of the main area over the name's height: one colour there means
/// no glyph was painted past the edge, which the box alone would not show if
/// its clip were lost.
fn sidebar_name_measure(
    raw: &image::RgbaImage,
    window: &Window,
    cx: &App,
) -> Result<Value, String> {
    use gpui_kit::component::theme::ActiveTheme as _;
    let mut font = gpui_kit::font(cx.theme().font_family.clone());
    font.weight = gpui_kit::FontWeight::SEMIBOLD;
    let shaped = |text: &'static str| {
        let run = gpui_kit::TextRun {
            len: text.len(),
            font: font.clone(),
            color: gpui_kit::Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            window
                .text_system()
                .shape_line(text.into(), window.rem_size() * 0.875, &[run], None);
        f32::from(line.width)
    };
    let natural = shaped(BRAND_NAME);
    let words: Vec<f32> = BRAND_NAME.split(' ').map(shaped).collect();
    let scale = window.scale_factor();
    let nav = window.find("surface-nav").bounds();
    let name = window.find("brand-name").bounds();
    let next = window.find("context-identity").bounds();
    let device = |logical: gpui_kit::Pixels| f32::from(logical) * scale;
    let x0 = device(nav.origin.x + nav.size.width).ceil() as u32;
    let x1 = (device(next.origin.x).floor() as u32).min(raw.width());
    let y0 = device(name.origin.y).floor() as u32;
    let y1 = (device(name.origin.y + name.size.height).ceil() as u32).min(raw.height());
    let mut colours = std::collections::BTreeSet::new();
    for y in y0..y1 {
        for x in x0..x1 {
            colours.insert(raw.get_pixel(x, y).0);
        }
    }
    Ok(json!({
        "name_natural_width": natural,
        "name_word_widths": words,
        "gap_strip_device": [x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)],
        "gap_strip_colours": colours.len(),
    }))
}

/// Every critical control, in one foreground turn: first those in view with
/// the main area at its top, as the window opens, then the rest, each after
/// the wheel events that bring it into view.
fn judge_reflow(
    window: &mut Window,
    cx: &mut App,
    intrinsic: &reachability::Intrinsic,
) -> Result<Value, String> {
    window.render_frame(cx);
    let facts = reflow_facts(window);
    let main = logical_rect(reachability::region(window, reachability::Home::Main));
    let controls = reachability::critical(true);
    let (seen, hidden): (Vec<_>, Vec<_>) = controls
        .iter()
        .partition(|control| reachability::inside(window, control));
    let list = window.find("entity-list-region").bounds();
    let details = window.find("entity-details").bounds();
    let mut records = Vec::new();
    for control in seen.into_iter().chain(hidden) {
        records.push(reach_recorded(window, cx, control, intrinsic));
    }
    Ok(json!({
        "facts": facts,
        "main_region": main,
        "side_by_side": list.origin.y == details.origin.y,
        "controls": records,
        // Not a critical control: the name must not leave the fixed-width
        // sidebar, whose right edge is where the main area starts.
        "sidebar_name": logical_rect(window.find("brand-name").bounds()),
        "sidebar_mark": logical_rect(window.find("brand-mark").bounds()),
        "sidebar_name_words": [
            logical_rect(window.find("brand-name-first").bounds()),
            logical_rect(window.find("brand-name-second").bounds()),
        ],
        "sidebar_name_problem": reachability::name_outside_sidebar(window),
        // Judged at doubled text only: at the default size the name is on
        // one line beside the mark, which is this predicate's failure.
        "sidebar_name_stack_problem": reachability::name_not_stacked(window),
    }))
}

/// One wide window: each button's width at every judged rem size.
async fn reflow_widths(
    cx: &mut AsyncApp,
    logical: (f32, f32),
    saved: &Path,
    client: &EngineClient,
) -> Result<(Vec<reachability::Intrinsic>, Value), String> {
    let (handle, _) = reflow_window(cx, logical, REFLOW_REMS[0], saved, client).await?;
    let mut widths = Vec::new();
    let mut records = Vec::new();
    for rem in REFLOW_REMS {
        set_text_size(cx, handle, rem)?;
        let (measured, facts) = handle
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                (
                    reachability::button_widths(window, true),
                    reflow_facts(window),
                )
            })
            .map_err(|error| error.to_string())?;
        let shown: serde_json::Map<String, Value> = measured
            .iter()
            .map(|(id, width)| (id.to_string(), json!(f32::from(*width))))
            .collect();
        records.push(json!({ "facts": facts, "button_widths": shown }));
        widths.push(measured);
    }
    close_screen(handle, cx)?;
    Ok((
        widths,
        json!({ "requested_logical": [logical.0, logical.1], "rems": records }),
    ))
}

async fn reflow_steps(
    cx: &mut AsyncApp,
    saved: &Path,
    secrets: &[String],
    output: &Path,
    client: &EngineClient,
) -> Result<(AnyWindowHandle, Value), String> {
    brand_mark_loaded(cx).await?;
    // The intrinsic widths come from separate windows: GPUI's own
    // Window::resize calls SetWindowPos without SWP_NOACTIVATE on Windows,
    // which would activate the window.
    let mut wide = Vec::new();
    let mut intrinsic = Vec::new();
    for logical in REFLOW_WIDE {
        let (widths, record) = reflow_widths(cx, logical, saved, client).await?;
        intrinsic = widths;
        wide.push(record);
    }
    let mut cases = Vec::new();
    let mut last = None;
    for (name, width, height, rem) in REFLOW_CASES {
        if let Some(handle) = last.take() {
            close_screen(handle, cx)?;
        }
        let (handle, view) = reflow_window(cx, (width, height), rem, saved, client).await?;
        last = Some(handle);
        let widths = REFLOW_REMS
            .iter()
            .position(|measured| *measured == rem)
            .and_then(|index| intrinsic.get(index))
            .ok_or("no intrinsic widths at this rem size")?;
        let screen = (name, width, height);
        let capture = capture_measured(
            cx,
            handle,
            &view,
            screen,
            secrets,
            output,
            sidebar_name_measure,
        )?;
        let mut case = handle
            .update(cx, |_, window, cx| judge_reflow(window, cx, widths))
            .map_err(|error| error.to_string())??;
        // The list takes a pointer selection where it was reached, and the
        // details then show it. A row out of reach is recorded, not clicked.
        let main =
            |id: &'static str, kind| reachability::control(id, reachability::Home::Main, kind);
        let row = main(REFLOW_ROW.0, reachability::Kind::Row);
        case["row"] = handle
            .update(cx, |_, window, cx| {
                let record = reach_recorded(window, cx, &row, widths);
                if record["problem"].is_null() {
                    window.click(row.id.clone(), cx);
                }
                record
            })
            .map_err(|error| error.to_string())?;
        quiet(cx, &view).await?;
        case["selected"] = view.update(cx, |app, _| {
            json!(app.browser().selected().map(|selected| selected.id.clone()))
        });
        let title = main("entity-title", reachability::Kind::Text);
        case["title"] = handle
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                let mut record = reach_recorded(window, cx, &title, widths);
                record["text"] = json!(window.find("entity-title").label());
                record
            })
            .map_err(|error| error.to_string())?;
        case["case"] = json!(name);
        case["capture"] = capture;
        cases.push(case);
    }
    Ok((
        last.ok_or("no reflow window")?,
        json!({ "reflow_wide": wide, "reflow_cases": cases }),
    ))
}

/// The shell's critical controls in real windows with real text metrics:
/// at the default size, with doubled text, and in the logical space a 200%
/// UI scale would leave. Shown without activation, driven by GPUI dispatch
/// only; the images stay in the evidence directory.
fn reflow_child(backend: String, output: PathBuf) -> Result<(), String> {
    if backend != "windows" || !compatible_host(&backend) {
        return Err(reflow_unsupported(&backend));
    }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let saved = shell_checkout(temp.path(), reachability::LONG_NAME)?;
    let root = fs::canonicalize(&saved).map_err(|e| e.to_string())?;
    let secrets = screenshot_secrets(&[&saved, &root]);
    let foreground = thread::current().id();
    let OwnedHost {
        client,
        owner,
        finish,
    } = own_host()?;
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    let sink = output.clone();
    // As in catalog_watch: the owner moves into the run once; a failure
    // before the join leaves the host to the owner's Cancel on drop.
    let joining = Rc::new(RefCell::new(Some((owner, finish))));
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            vfa_desktop::init(cx);
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let (handle, mut value) =
                        reflow_steps(cx, &saved, &secrets, &sink, &client).await?;
                    let stopped = client.request_shutdown(ShutdownChoice::Wait).wait().await;
                    value["shutdown_ok"] = json!(stopped.is_ok());
                    let (owner, finish) = joining.borrow_mut().take().ok_or("single host join")?;
                    let joined = join_off_foreground(owner, finish, foreground, cx).await?;
                    value["engine_host_joined_off_foreground"] = json!(true);
                    value["join_owner_thread"] = json!(format!("{joined:?}"));
                    close_after_frame(handle, cx, backend, value, captured.clone())
                }
                .await;
                if let Err(error) = result {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.update(|cx| cx.quit());
                }
            }));
        });
    drop(temp);
    write_observation(
        observation,
        &output,
        "Event loop returned without a reflow record",
    )
}

/// Whether the window had the geometry the case asks for: the viewport
/// within one device pixel, the rem size, and the same display scale as
/// every other window. A window Windows clamped is refused here.
fn reflow_geometry(facts: &Value, logical: (f32, f32), rem: f32, scale: Option<f64>) -> bool {
    let Some(scale) = scale.filter(|scale| *scale > 0.) else {
        return false;
    };
    facts["scale_factor"].as_f64() == Some(scale)
        && facts["rem"].as_f64() == Some(f64::from(rem))
        && [logical.0, logical.1]
            .iter()
            .enumerate()
            .all(|(i, wanted)| {
                facts["viewport"][i]
                    .as_f64()
                    .is_some_and(|size| (size - f64::from(*wanted)).abs() <= 1. / scale)
            })
}

/// The child decides reachability and usability with the shared predicates.
/// The parent judges the recorded facts: each window's geometry, intrinsic
/// widths two wide windows agree on, no critical control without its record
/// or with a problem, each control's recorded rectangle inside its region,
/// the wheel guards and the row click.
fn reflow_failures(value: &Value, _child_ms: f64) -> Vec<String> {
    let mut failed = Vec::new();
    let mut expect = |what: String, ok: bool| {
        if !ok {
            failed.push(what);
        }
    };
    let array = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let critical = reachability::critical(true);
    let buttons: Vec<&str> = critical
        .iter()
        .filter(|c| c.kind == reachability::Kind::Button)
        .map(|c| c.id.as_ref())
        .collect();
    let wide = array(&value["reflow_wide"]);
    let scale = wide
        .first()
        .and_then(|window| window["rems"][0]["facts"]["scale_factor"].as_f64());
    expect("two wide windows".into(), wide.len() == REFLOW_WIDE.len());
    for (window, logical) in wide.iter().zip(REFLOW_WIDE) {
        for (index, rem) in REFLOW_REMS.into_iter().enumerate() {
            expect(
                format!("wide {}x{}, rem {rem}: geometry", logical.0, logical.1),
                reflow_geometry(&window["rems"][index]["facts"], logical, rem, scale),
            );
        }
    }
    for (index, rem) in REFLOW_REMS.into_iter().enumerate() {
        for id in &buttons {
            let widths: Vec<f64> = wide
                .iter()
                .filter_map(|window| window["rems"][index]["button_widths"][*id].as_f64())
                .collect();
            expect(
                format!("{id}, rem {rem}: the same width in both wide windows, got {widths:?}"),
                widths.len() == REFLOW_WIDE.len()
                    && widths[0] > 0.
                    && widths
                        .iter()
                        .all(|width| (width - widths[0]).abs() <= f64::from(reachability::EDGE)),
            );
        }
    }
    let cases = array(&value["reflow_cases"]);
    expect(
        "four cases in order".into(),
        cases.iter().map(|c| c["case"].as_str()).collect::<Vec<_>>()
            == REFLOW_CASES.map(|(name, ..)| Some(name)),
    );
    for (case, (name, width, height, rem)) in cases.iter().zip(REFLOW_CASES) {
        let check = |what: &str| format!("{name}: {what}");
        expect(
            check("viewport, rem and display scale as asked"),
            reflow_geometry(&case["facts"], (width, height), rem, scale),
        );
        let controls = array(&case["controls"]);
        let mut recorded: Vec<&str> = controls.iter().filter_map(|c| c["id"].as_str()).collect();
        let mut wanted: Vec<&str> = critical.iter().map(|c| c.id.as_ref()).collect();
        recorded.sort_unstable();
        wanted.sort_unstable();
        expect(
            check("every critical control judged once"),
            recorded == wanted,
        );
        for control in controls.iter().chain([&case["row"], &case["title"]]) {
            let id = control["id"].as_str().unwrap_or("?");
            let problem = control["problem"].as_str().unwrap_or("no outcome recorded");
            expect(
                check(&format!("{id} not reachable or not usable: {problem}")),
                control["problem"].is_null() && control["wheel_steps"].is_u64(),
            );
            // The child's own verdict is not taken alone: the rectangle it
            // recorded must lie in the main area, or for a bar control in
            // the viewport.
            let region = if control["home"] == "Main" {
                rect_of(&case["main_region"])
            } else {
                let viewport = &case["facts"]["viewport"];
                match (viewport[0].as_f64(), viewport[1].as_f64()) {
                    (Some(width), Some(height)) => Some([0., 0., width, height]),
                    _ => None,
                }
            };
            expect(
                check(&format!("{id} recorded inside its region")),
                match (rect_of(&control["reached"]), region) {
                    (Some(at), Some(region)) => rect_inside(at, region),
                    _ => false,
                },
            );
        }
        // The child's verdict, and the rectangle it recorded: the name's box
        // lies in the sidebar, the part of the viewport left of the main
        // area and below the bar. Both rectangles are the child's layout,
        // so this guards the record, not the layout engine.
        let brand = rect_of(&case["sidebar_name"]);
        let main_area = rect_of(&case["main_region"]);
        let viewport_height = case["facts"]["viewport"][1].as_f64();
        expect(
            check("the sidebar name stays inside the sidebar"),
            case["sidebar_name_problem"].is_null()
                && match (brand, main_area, viewport_height) {
                    (Some(brand), Some(main_area), Some(bottom)) => {
                        brand[2] > 0.
                            && brand[3] > 0.
                            && rect_inside(
                                brand,
                                [0., main_area[1], main_area[0], bottom - main_area[1]],
                            )
                    }
                    _ => false,
                },
        );
        // What the box cannot show. No glyph past the sidebar's edge: the
        // raw frame between that edge and the main area's content is one
        // colour over the name's height.
        let measured = &case["capture"]["measured"];
        let strip = |index: usize| measured["gap_strip_device"][index].as_u64();
        expect(
            check("nothing is painted between the sidebar and the main area's content"),
            strip(2).is_some_and(|width| width >= GAP_STRIP_MIN)
                && strip(3).is_some_and(|height| height > 0)
                && measured["gap_strip_colours"] == 1,
        );
        // Where each word is. A word's box does not shrink, so a word that
        // does not fit is one whose box leaves the name's box, where it is
        // cut; a cut of less than the edge tolerance is not noticed. The box
        // is the shaped word rounded up to a whole logical pixel by GPUI's
        // text measure and then to a device pixel, so it is less than
        // 1 + 1/scale px wider: one more than WORD_SLACK wider holds
        // something else, such as a leading space.
        let mark = rect_of(&case["sidebar_mark"]);
        let words: Vec<[f64; 4]> = array(&case["sidebar_name_words"])
            .iter()
            .filter_map(rect_of)
            .collect();
        let shaped: Vec<f64> = array(&measured["name_word_widths"])
            .iter()
            .filter_map(Value::as_f64)
            .collect();
        let edge = f64::from(reachability::EDGE);
        expect(
            check(
                "each word of the sidebar name is whole: inside the name's box and as wide as the shaped word",
            ),
            match brand {
                Some(brand) if words.len() == 2 && shaped.len() == 2 => {
                    words.iter().zip(&shaped).all(|(word, shaped)| {
                        *shaped > 0.
                            && word[2] + 0.05 >= *shaped
                            && word[2] <= *shaped + WORD_SLACK
                            && rect_inside(*word, brand)
                    })
                }
                _ => false,
            },
        );
        // The mark's pixels, at either text size and wherever the row put
        // it, with the tolerances of the screenshots scenario.
        let logo = &case["capture"]["logo"];
        expect(
            check("the sidebar mark is drawn in its box"),
            logo["matched"] == true
                && logo["negative"]["matched"] == false
                && logo["near_miss"]["matched"] == false,
        );
        if rem == REFLOW_REMS[0] {
            // At the default text size the name is one whole line beside
            // the mark: its box starts right of the mark, on the mark's line,
            // and is as wide as the shaped name, and its second word follows
            // the first on one line. The width is stricter than the eye: a
            // box 0.6 px short still showed the whole name here.
            expect(
                check(
                    "the box of the sidebar name is as wide as the shaped name at the default text size",
                ),
                match (brand, measured["name_natural_width"].as_f64()) {
                    (Some(brand), Some(natural)) => natural > 0. && brand[2] + 0.05 >= natural,
                    _ => false,
                },
            );
            expect(
                check("the sidebar name is on one line beside the mark at the default text size"),
                match (brand, mark, words.as_slice()) {
                    (Some(brand), Some(mark), [first, second]) => {
                        mark[2] > 0.
                            && brand[0] >= mark[0] + mark[2] - edge
                            && brand[1] < mark[1] + mark[3]
                            && brand[1] + brand[3] > mark[1]
                            && (first[1] - second[1]).abs() <= edge
                            && second[0] >= first[0] + first[2] - edge
                    }
                    _ => false,
                },
            );
        } else {
            // At doubled text the name is below the mark, its two words one
            // above the other from the same left edge: the child's verdict by
            // the predicate the headless test uses, and the recorded boxes.
            expect(
                check("the sidebar name is below the mark at doubled text"),
                match (brand, mark) {
                    (Some(brand), Some(mark)) => {
                        mark[3] > 0. && brand[1] >= mark[1] + mark[3] - edge
                    }
                    _ => false,
                },
            );
            expect(
                check("the two words of the sidebar name are one above the other at doubled text"),
                match words.as_slice() {
                    [first, second] => {
                        case["sidebar_name_stack_problem"].is_null()
                            && first[3] > 0.
                            && (first[0] - second[0]).abs() <= edge
                            && second[1] >= first[1] + first[3] - edge
                    }
                    _ => false,
                },
            );
        }
        // As the headless test asks at 1280x800; the smaller windows and the
        // doubled text must need the wheel, or scrolling was never judged.
        let scrolled = controls
            .iter()
            .filter(|c| c["wheel_steps"].as_u64().is_some_and(|steps| steps > 0))
            .count();
        if name == "reflow-default" {
            expect(check("every control in view unscrolled"), scrolled == 0);
        } else {
            expect(check("some control reached by scrolling"), scrolled > 0);
        }
        if name == "reflow-short" {
            expect(
                check("list and details side by side"),
                case["side_by_side"] == true,
            );
        }
        expect(
            check("the clicked row is selected"),
            case["selected"] == REFLOW_ROW.1,
        );
        expect(
            check("the details show the clicked row"),
            case["title"]["text"] == REFLOW_ROW.2,
        );
        let capture = &case["capture"];
        expect(check("image written"), capture["written"] == true);
        expect(check("masks verified"), capture["masks_verified"] == true);
        expect(
            check("PNG free of secrets"),
            capture["png_secret_free"] == true,
        );
    }
    expect(
        "Wait shutdown acknowledged".into(),
        value["shutdown_ok"] == true,
    );
    expect(
        "engine host joined off the foreground".into(),
        value["engine_host_joined_off_foreground"] == true,
    );
    failed
}

fn native_child(backend: String, output: PathBuf) -> Result<(), String> {
    if !compatible_host(&backend) {
        return Err("Requested backend does not match this native host".into());
    }
    let observation = Rc::new(RefCell::new(None));
    let captured = observation.clone();
    let early = output.clone();
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let opened = vfa_desktop::open_bootstrap(cx, WindowOptions::default());
            let (handle, _) = match opened {
                Ok(opened) => opened,
                Err(error) => {
                    *captured.borrow_mut() = Some(Err(error));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
            };
            let failed = captured.clone();
            if let Err(error) = handle.update(cx, move |_, window, cx| {
                let observed = backend_of(window);
                if observed != backend {
                    *captured.borrow_mut() = Some(Err(format!(
                        "Requested {backend}, actual native handle is {observed}"
                    )));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
                after_draw_turn(window, move |window, cx| {
                    let painted_quads = window.painted_quads().len();
                    if painted_quads == 0
                        || (cfg!(target_os = "linux") && window.gpu_specs().is_none())
                    {
                        *captured.borrow_mut() =
                            Some(Err("No native scene or Linux renderer was observed".into()));
                        cx.quit();
                        return;
                    }
                    let mut value = json!({
                        "observed_backend": observed,
                        "platform": format!("{:?}", cx.platform_info()),
                        "compositor": cx.compositor_name(),
                        "native_frame_progress_observed": true,
                        "painted_quads": painted_quads,
                        "gpu": gpu_record(window),
                    });
                    // cx.quit() ends in -[NSApplication terminate:], which exits
                    // inside the event loop (src/lib.rs): nothing after run()
                    // executes on macOS, so its evidence is written here.
                    if cfg!(target_os = "macos") {
                        value["quit_requested"] = json!(true);
                        if let Err(error) = write_new(&early, &value) {
                            eprintln!("native_smoke: {error}");
                            std::process::exit(1);
                        }
                    }
                    *captured.borrow_mut() = Some(Ok(value));
                    window.remove_window();
                    cx.quit();
                });
            }) {
                *failed.borrow_mut() = Some(Err(format!("Native window update failed: {error}")));
                cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
            }
        });
    let mut value = observation
        .take()
        .ok_or("Event loop returned without observing a native frame")??;
    if value["quit_requested"] == true {
        return Ok(()); // Already written before quit, should macOS ever return.
    }
    value["event_loop_returned"] = json!(true);
    write_new(&output, &value)
}

fn text(value: OsString) -> Result<String, String> {
    value
        .into_string()
        .map_err(|_| "Non-UTF8 option value".into())
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--native-child")) {
        let scenario = text(args.next().ok_or("Missing child scenario")?)?;
        let backend = text(args.next().ok_or("Missing child backend")?)?;
        let output = PathBuf::from(args.next().ok_or("Missing child evidence destination")?);
        if args.next().is_some() {
            return Err("Unexpected native child argument".into());
        }
        return match scenario.as_str() {
            "bootstrap" => native_child(backend, output),
            "bridge" => bridge_child(backend, output),
            "admission" => admission_child(backend, output),
            "worker_shutdown" => worker_shutdown_child(backend, output),
            "shell" => shell_child(backend, output),
            "catalog" => catalog_child(backend, output),
            "catalog_watch" => catalog_watch_child(backend, output),
            "a11y" => a11y_child(backend, output),
            "screenshots" => screenshots_child(backend, output),
            "appearance" => appearance_child(backend, output),
            "reflow" => reflow_child(backend, output),
            _ => Err("Unsupported native child scenario".into()),
        };
    }
    let mut args = std::env::args_os().skip(1);
    let (mut scenario, mut backend, mut evidence) = (None, None, None);
    while let Some(arg) = args.next() {
        let destination = match arg.to_str() {
            Some("--scenario") if scenario.is_none() => &mut scenario,
            Some("--backend") if backend.is_none() => &mut backend,
            Some("--evidence-dir") if evidence.is_none() => &mut evidence,
            _ => {
                return Err(
                    "Expected unique --scenario, --backend and --evidence-dir options".into(),
                );
            }
        };
        *destination = Some(args.next().ok_or("Missing option value")?);
    }
    let scenario = text(scenario.ok_or("Missing --scenario")?)?;
    if !matches!(
        scenario.as_str(),
        "bootstrap"
            | "bridge"
            | "admission"
            | "worker_shutdown"
            | "shell"
            | "catalog"
            | "catalog_watch"
            | "a11y"
            | "screenshots"
            | "appearance"
            | "reflow"
            | "app_launch"
    ) {
        return Err(
            "Unknown --scenario; choose bootstrap, bridge, admission, worker_shutdown, shell, \
             catalog, catalog_watch, a11y, screenshots, appearance, reflow or app_launch"
                .into(),
        );
    }
    let backend = text(backend.ok_or("Missing --backend")?)?;
    // Before the host check, so every other backend names admission's own limit.
    if scenario == "admission" && backend != "windows" {
        return Err(admission_unsupported(&backend));
    }
    if scenario == "worker_shutdown" && backend != "windows" {
        return Err(worker_shutdown_unsupported(&backend));
    }
    if scenario == "a11y" && backend != "windows" {
        return Err(a11y_unsupported(&backend));
    }
    if scenario == "catalog_watch" && backend != "windows" {
        return Err(catalog_watch_unsupported(&backend));
    }
    if scenario == "screenshots" && backend != "windows" {
        return Err(screenshots_unsupported(&backend));
    }
    if scenario == "appearance" && backend != "windows" {
        return Err(appearance_unsupported(&backend));
    }
    if scenario == "reflow" && backend != "windows" {
        return Err(reflow_unsupported(&backend));
    }
    if scenario == "app_launch" && backend != "windows" {
        return Err(app_launch_unsupported(&backend));
    }
    if !compatible_host(&backend) {
        return Err(
            "Choose x11/wayland, macos ARM64 or windows x64 MSVC on that native host".into(),
        );
    }
    let directory = PathBuf::from(evidence.ok_or("Missing --evidence-dir")?);
    fs::create_dir_all(&directory).map_err(|error| format!("Evidence directory: {error}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    if scenario == "bridge" && !matches!(backend.as_str(), "x11" | "wayland" | "windows") {
        return Err(
            "The foreground bridge supports x11/wayland on Linux and windows on Windows".into(),
        );
    }
    // Like the bridge, the shell writes its evidence after the event loop
    // returns, which macOS never does (its quit exits inside the loop).
    if matches!(scenario.as_str(), "shell" | "catalog")
        && !matches!(backend.as_str(), "x11" | "wayland" | "windows")
    {
        return Err(format!(
            "The {scenario} scenario supports x11/wayland on Linux and windows on Windows"
        ));
    }
    // Compile (or reuse) the helper before the child's own budget starts.
    let admission_helper = (scenario == "admission").then(helper);
    let helper_binary = admission_helper.as_deref().map(file_digest).transpose()?;
    let budget = Duration::from_secs(match scenario.as_str() {
        // Admission runs two children, each with this budget to itself.
        "admission" | "catalog" | "catalog_watch" => 30,
        "a11y" => 40,
        "screenshots" => 60,
        // Two captures, a third frame read and a briefly opened second
        // window, against three windows and four captures.
        "appearance" => 45,
        // Six windows, one after the other, and four captures.
        "reflow" => 60,
        // Counted from the application's start, not the reader's, and equal to
        // the sum of the scenario's own bounds. Measured: 3 to 18 s.
        "app_launch" => 75,
        _ => 10,
    });
    let prefix = format!("{scenario}-{backend}-{}-{stamp}", std::process::id());
    let record = directory.join(format!("{prefix}-observation.json"));
    let log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(format!("{prefix}.log")))
        .map_err(|e| e.to_string())?;
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    // app_launch only: the shipped binary with no arguments, in an unrelated
    // empty directory, and a reader that is already waiting for it.
    let mut launch = match scenario.as_str() {
        "app_launch" => Some((
            tempfile::tempdir().map_err(|e| e.to_string())?,
            LaunchReader::start()?,
        )),
        _ => None,
    };
    let mut command = match &launch {
        Some((directory, _)) => {
            let mut command = Command::new(APPLICATION);
            command.current_dir(directory.path());
            // A profile of its own, so the launch never opens the profile of
            // whoever runs the test (design D8).
            command
                .arg(vfa_desktop::engine_start::PROFILE_OPTION)
                .arg(directory.path().join("profile"));
            command
        }
        None => {
            let mut command = Command::new(&executable);
            command.args([
                OsString::from("--native-child"),
                OsString::from(&scenario),
                OsString::from(&backend),
                record.as_os_str().to_owned(),
            ]);
            command
        }
    };
    command
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log);
    if let Some(helper) = &admission_helper {
        command.env(ADMISSION_HELPER, helper);
    }
    // Disable the other Linux selector rather than silently accepting XWayland.
    if backend == "x11" {
        command.env_remove("WAYLAND_DISPLAY");
    }
    if backend == "wayland" {
        command.env_remove("DISPLAY");
    }
    let started = Instant::now();
    let mut owned = OwnedProcess(
        command
            .spawn()
            .map_err(|e| format!("Cannot launch native probe: {e}"))?,
    );
    let mut launched: Option<Value> = None;
    let mut timed_out = false;
    // a11y only: the UIA reading of the held window, and what to redact.
    let mut uia: Option<Value> = None;
    let mut redactions: Vec<(String, &str)> = Vec::new();
    let status = loop {
        if let Some((_directory, reader)) = launch.take() {
            // Bounded by its own steps.
            let (status, value) = observe_launch(&mut owned, reader, started)?;
            timed_out = started.elapsed() >= budget;
            launched = Some(value);
            break status;
        }
        let child = &mut owned.0;
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if scenario == "a11y" && uia.is_none() {
            let ready = fs::read(ready_path(&record))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
            if let Some(ready) = ready {
                for text in ready["redact"].as_array().into_iter().flatten() {
                    if let Some(text) = text.as_str() {
                        redactions.push((text.to_string(), "<checkout>"));
                    }
                }
                redactions.push((std::env::temp_dir().display().to_string(), "<temp>"));
                uia = Some(
                    uia_read(child.id(), &ready, &executable)
                        .unwrap_or_else(|error| json!({ "error": error })),
                );
                // The ready file names the temporary checkout.
                fs::remove_file(ready_path(&record)).map_err(|e| e.to_string())?;
                fs::write(release_path(&record), b"").map_err(|e| e.to_string())?;
            }
        }
        if started.elapsed() >= budget {
            timed_out = true;
            child.kill().map_err(|e| e.to_string())?;
            break child.wait().map_err(|e| e.to_string())?;
        }
        thread::sleep(Duration::from_millis(20));
    };
    // The parent's own clock: it started before the child, so it bounds the
    // child's self-reported times from above.
    let child_ms = ms(started.elapsed());
    let mut observation = fs::read(&record)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    if let (Some(helper), Some(observation)) = (&admission_helper, observation.as_mut()) {
        let base = directory.join(format!("{prefix}-inherited"));
        observation["inherited_job"] =
            admission_inherited(&executable, helper, &backend, &base, budget)
                .unwrap_or_else(|error| json!({ "error": error }));
    }
    if let Some(mut value) = launched {
        let secrets = screenshot_secrets(&[Path::new(APPLICATION), Path::new(BRAND_ICON)]);
        redact(
            &mut value,
            &secrets
                .iter()
                .map(|secret| (secret.clone(), "<redacted>"))
                .collect::<Vec<_>>(),
        );
        write_new(&record, &value)?;
        observation = Some(value);
    }
    if scenario == "a11y" {
        let _ = fs::remove_file(release_path(&record));
        if let Some(observation) = observation.as_mut() {
            observation["uia"] = uia
                .take()
                .unwrap_or_else(|| json!({ "error": "no reading" }));
            redact(observation, &redactions);
        }
    }
    // The images are checked again here; only screenshots publishes them.
    let screen_secrets = screenshot_secrets(&[]);
    let mut published = None;
    if matches!(scenario.as_str(), "screenshots" | "appearance" | "reflow")
        && let Some(observation) = observation.as_mut()
    {
        redact(
            observation,
            &screen_secrets
                .iter()
                .map(|secret| (secret.clone(), "<redacted>"))
                .collect::<Vec<_>>(),
        );
    }
    let judge: Option<fn(&Value, f64) -> Vec<String>> = match scenario.as_str() {
        "admission" => Some(admission_failures),
        "worker_shutdown" => Some(worker_shutdown_failures),
        "shell" => Some(shell_failures),
        "catalog" => Some(catalog_failures),
        "catalog_watch" => Some(catalog_watch_failures),
        "a11y" => Some(a11y_failures),
        "screenshots" => Some(screenshots_failures),
        "appearance" => Some(appearance_failures),
        "reflow" => Some(reflow_failures),
        "app_launch" => Some(app_launch_failures),
        _ => None,
    };
    let failed_checks = judge.map(|judge| {
        observation.as_ref().map_or_else(
            || vec![format!("no {scenario} record")],
            |value| judge(value, child_ms),
        )
    });
    // The shipped application records nothing and is ended by a kill, so its
    // checks above are all there is; every other child reports its own frame.
    let child_reported = status.success()
        && observation.as_ref().is_some_and(|value| {
            value["observed_backend"] == backend
                && value["native_frame_progress_observed"] == true
                && value["painted_quads"]
                    .as_u64()
                    .is_some_and(|count| count > 0)
                && (value["event_loop_returned"] == true
                    // macOS exits inside its event loop; exit 0 is checked above.
                    || (backend == "macos" && value["quit_requested"] == true))
                && (scenario != "bridge"
                    || (value["foreground_report_delivered"] == true
                        && value["runtime_stopped"] == true
                        && value["engine_host_joined_off_foreground"] == true))
        });
    let passed = !timed_out
        && (child_reported || scenario == "app_launch")
        && failed_checks.as_ref().is_none_or(Vec::is_empty);
    let mut passed = passed;
    if passed && scenario == "screenshots" {
        let checked = observation
            .as_ref()
            .ok_or_else(|| "no screenshots record".to_string())
            .and_then(|value| publish_screenshots(value, &record, &screen_secrets));
        passed = checked.is_ok();
        published = Some(checked.unwrap_or_else(|error| json!({ "error": error })));
    }
    if passed && scenario == "appearance" {
        let checked = observation
            .as_ref()
            .ok_or_else(|| "no appearance record".to_string())
            .and_then(|value| {
                let passes = value["appearance_passes"].as_array().into_iter().flatten();
                check_unpublished_images(passes, &record, &screen_secrets)
            });
        passed = checked.is_ok();
        published = Some(checked.unwrap_or_else(|error| json!({ "error": error })));
    }
    if passed && scenario == "reflow" {
        let checked = observation
            .as_ref()
            .ok_or_else(|| "no reflow record".to_string())
            .and_then(|value| {
                let cases = value["reflow_cases"].as_array().into_iter().flatten();
                check_unpublished_images(
                    cases.map(|case| &case["capture"]),
                    &record,
                    &screen_secrets,
                )
            });
        passed = checked.is_ok();
        published = Some(checked.unwrap_or_else(|error| json!({ "error": error })));
    }
    let limits = match scenario.as_str() {
        "admission" => {
            "Windows-only native admission in one real bootstrap window: EngineBridge on persistent \
             EngineHosts, Wait and Cancel shutdown, timeout, prelaunch cancel, an executable \
             that vanished after admission and a root that exits before its descendant, judged from \
             engine-reported terminals and cleanup flags; then the same steps in a second child \
             inside a job the parent owns; the steps are self-reported by the \
             child, so impossible values are rejected but plausible fabricated values cannot be \
             detected, and there is no independent OS process census of the first run; for the \
             second the parent counts the live processes in its job (sampled, not identified); a \
             missing renderer, session or toolchain is not produced; not pixels/compositor \
             display, AT, IME, clipboard or full application shutdown; macOS and Linux native \
             admission remain DEFERRED/UNVERIFIED"
        }
        "worker_shutdown" => {
            "Windows-only native worker shutdown in one real bootstrap window: a foreground cancel \
             of a real scan through EngineBridge, then a Wait shutdown of a host that owns a real \
             evidence controller on a temporary profile, judged from the delivered outcome, the \
             profile lock before and after the acknowledgment and the reopened evidence; the \
             evidence is self-reported by the child; the public API cannot hold a scan running, so \
             a scan that finishes first fails the run rather than passing; not pixels/compositor \
             display, AT, IME or full application shutdown; macOS and Linux native worker \
             shutdown remain DEFERRED/UNVERIFIED"
        }
        "shell" => {
            "The shell in one real window: a saved checkout loaded by the shared engine off the \
             foreground, then a missing checkout refused while the loaded context stays, judged \
             from the child's recorded state; self-reported by the child; keyboard, pointer, \
             native folder dialog, AT, 200% scale and pixels/compositor display are not driven or \
             observed natively here"
        }
        "catalog" => {
            "The catalog in one real window: typed queries (Unicode included), text with a \
             key-driven provider and harness choice, 21 rounds of keystrokes around a refresh \
             in three fixed orders on the real executors (four after a catalog edit), a \
             changed and a failed refresh; every shown list is judged against an independent \
             engine session that shares the engine's matcher and ranker; self-reported by the \
             child; input is GPUI-level dispatch into the native window, not OS input, and real \
             OS input during the run can disturb it; AT, IME, 200% scale and pixels/compositor \
             display are not observed; the scale factor and appearance are recorded, not judged"
        }
        "catalog_watch" => {
            "Windows only: the catalog in one real window over a persistent engine host owned \
             by its own thread; real file writes to the watched checkout (an added agent, then \
             a broken skills.json) are applied with no click, judged against an independent \
             engine session; then a Wait shutdown whose source feed ends with Idle before the \
             acknowledgement and a host join off the foreground; self-reported by the child; \
             one GPUI-level selection click, never OS input; whether renaming the watched root \
             is refused is recorded, not judged; the rate of automatic refreshes under \
             continuous writes (R14.3, R14.5) is not measured; AT, 200% scale and \
             pixels/compositor display are not observed; macOS and Linux file notification \
             remain DEFERRED/UNVERIFIED"
        }
        "a11y" => {
            "Windows only: the shell in one real window, loaded from a path typed with Enter \
             through GPUI-level dispatch (not OS input) and an entry selected; the window is \
             held while an in-box Windows PowerShell reads its UI Automation tree read-only, \
             starting from the reported window handle after validating the process ID, parent \
             process, executable, window handle and title, and aborting on any mismatch; no \
             input, focus change, pattern invocation, clipboard or foreground change is made; \
             keyboard focus on the path field is judged whenever GPUI reported the window active \
             before and after the read, and otherwise the result lists the check under not_judged; \
             the reader also says whether the window was the OS foreground window, which the \
             desktop decides, and a focus failure in the background says so without being excused; \
             UIA focus on any other element fails wherever the window is; \
             UIA tree inspection is not native keyboard or screen-reader acceptance (R13.7), \
             no live-region announcement is observed, and checkout paths are redacted"
        }
        "screenshots" => {
            "Windows only: the shell in real windows shown without activation, captured in \
             process with GPUI's render_to_image (the scene drawn to the window's own D3D11 \
             target and read back, never presented and never read from the screen); no OS \
             input, foreground change, clipboard, PrintWindow, Graphics Capture or desktop \
             duplication; every element whose text, label or value holds the checkout, temporary \
             or home directory or the user name is masked with a bordered fill before any image \
             is written, and the image is refused when a known path element is not found; the \
             sidebar mark is compared with the embedded SVG drawn by resvg at device size, and \
             neither an empty sidebar stretch nor the mark without its chevron may match; after \
             the images, Tab dispatched in process moves the focus to each of the two buttons \
             without a visible border, and the drawn frame must show the ring color at the middle \
             of its left and top edges, where a frame read before that Tab must not (Light only, at this display scale; the line's thickness \
             and its contrast are not judged here); the images show GPUI's drawn frame, not \
             what the compositor displays, the window frame or the taskbar"
        }
        "appearance" => {
            "Windows only: the loaded shell in one real window shown without activation, captured \
             in process with GPUI's render_to_image in the mode the application takes from the OS \
             appearance (pass A) and in the other mode (pass B), then read once more, with no \
             image kept, after the application's appearance observer ran again; no OS input, \
             foreground change, clipboard, screen read or system setting; path elements are \
             masked as in the screenshots scenario and the images stay in the evidence directory, unpublished; the theme mode \
             is judged against the OS appearance, and an empty sidebar stretch of the raw frame \
             against absolute luminance bounds; the sidebar mark is compared in both modes with \
             the tolerances of the screenshots scenario; this is GPUI's own frame, not the \
             compositor's output; the child calls vfa_desktop::init, the function the shipped \
             run() calls, so its startup sync and observer are exercised, but NOT run() itself, \
             the call to init inside it or the shipped process; pass B is an in-process override, \
             so an OS set to the other appearance was not observed (on a Dark host: no OS set to \
             Light, where a mode fixed to Dark would pass); the observer runs again because \
             GPUI reports the appearance of a second window as it opens, so NO live OS change, \
             and no OS notification of one, was observed; text contrast is NOT measured: \
             the shell's raw text exposes no observable rectangles; last, in Dark (set in process \
             on a Light host), Tab dispatched in process moves the focus to each of the two \
             buttons without a visible border, and the drawn frame must show the ring color at \
             the middle of its left and top edges, where a frame read before that Tab must not, \
             at this display scale only; the pixels either \
             side of that line are recorded, but its contrast and thickness are not judged; hover \
             states and every other control's focus ring are not judged; not R13.8 acceptance"
        }
        "reflow" => {
            "Windows only: the loaded shell with one agent selected, in real windows shown without \
             activation at the host's own display scale (recorded; 150% on the reference host, \
             NOT 200%), laid out with GPUI's real DirectWrite text metrics: 1280x800 logical at \
             the default rem, 1280x800 with the rem doubled, 640x400 (what a 200% UI scale \
             leaves of 1280x800) and 860x360, a short side-by-side layout that is not a 200% \
             geometry; every control tests/ui/scale.rs calls critical must be wholly inside its \
             region or be brought there by GPUI-dispatched wheel events on the main area, and be \
             usable by kind, with the predicates scale.rs uses; a button's intrinsic width is the \
             width it has in two wider real windows that must agree, so a button cut to the same \
             width at every window size is not noticed; doubled text is a rem override in \
             process, NOT the Windows text-size setting and NOT a DPI change; the facts are \
             GPUI's own layout and its own frame, captured in process and never read from the \
             screen, not the compositor's output; only one list row is clicked, so the other \
             controls are shown to be reachable, not to work; a control partly clipped by a \
             container nested inside the main area is not noticed, and overlap and overpainting \
             are not judged, except for the sidebar's product name: its box must lie inside the \
             sidebar, the raw frame between the sidebar's edge and the main area's content must be \
             one colour over the name's height, each of its two words must have a box inside the \
             name's box that is as wide as the word shaped in the theme's font and at most 2 px wider, at the default text \
             size the name must be on one line beside the mark and as wide as the whole name shaped \
             the same way, and at doubled text below the mark with one word above the other; the \
             drawn words themselves are not read, a word cut by less than half a pixel is not \
             noticed, and no text size between the default and the doubled one is judged; the \
             sidebar mark's pixels are compared as in the screenshots scenario, with tolerances \
             measured at 150% that may not hold at another display scale; Agents only, with a loaded checkout; self-reported by the child; no OS input, foreground change, clipboard, \
             screen read or system setting; NOT R13.6 acceptance"
        }
        "app_launch" => {
            "Windows only: the application binary Cargo built for this test (debug profile, not a \
             package) started with no arguments in an unrelated empty directory; whether its entry \
             point run() reached its empty start in a real window is judged from outside the \
             process by an in-box Windows PowerShell that finds the window by the launched process ID, \
             validates the process ID, parent process, executable, window handle and title and \
             aborts on any mismatch, then reads the UI Automation tree read-only; UIA tree \
             evidence only, not keyboard or screen-reader acceptance (R13.7); the harness sends \
             no input and no window message of its own and does nothing to the foreground, but \
             the launched window activates like any application launch; the theme and pixels of \
             that window are not observed, because out-of-process pixel reads are refused; the \
             class icon and the icon images stored in the binary are compared in memory, not what \
             Windows draws in the title bar or the taskbar; no checkout can be loaded without \
             input, and the empty start does not show whether the engine host started; the end is \
             a kill (TerminateProcess), so closing the window and the application's own shutdown \
             through the shipped binary stay unverified; the time is one recorded sample, an \
             upper bound, not an R14.2 measurement; not a packaged launch (V10)"
        }
        _ => {
            "Native handle/scene and optional read-only foreground bridge only; not pixels/compositor display, AT, IME, clipboard, full application shutdown or runtime/process admission"
        }
    };
    // A check that did not apply to this run is named, so that a PASS
    // without it reads differently from a PASS with it.
    let not_judged: Vec<&str> = match observation.as_ref() {
        Some(value) if scenario == "a11y" && !a11y_focus_judged(value) => vec![A11Y_FOCUS_CHECK],
        _ => Vec::new(),
    };
    for check in &not_judged {
        eprintln!("{scenario}: not judged in this run: {check}");
    }
    let result = json!({
        "scenario": scenario, "outcome": if passed { "PASS" } else { "FAIL" },
        "requested_backend": backend, "observation": observation,
        "timed_out": timed_out, "child_exit_code": status.code(),
        "failed_checks": failed_checks,
        "not_judged": not_judged,
        "published": published,
        "elapsed_ms": started.elapsed().as_millis(), "budget_ms": budget.as_millis(),
        "binary_sha256": file_digest(&executable)?,
        "helper_binary_sha256": helper_binary,
        "helper_source_sha256": digest(include_bytes!("../../vfa-engine/tests/support/process_helper.rs")),
        "lockfile_sha256": digest(include_bytes!("../Cargo.lock")),
        "bootstrap_source_sha256": digest(include_bytes!("../src/lib.rs")),
        "bridge_source_sha256": digest(include_bytes!("../src/engine_bridge.rs")),
        "shell_source_sha256": digest(include_bytes!("../src/app.rs")),
        "catalog_source_sha256": [
            digest(include_bytes!("../src/catalog/mod.rs")),
            digest(include_bytes!("../src/catalog/search.rs")),
            digest(include_bytes!("../src/catalog/filters.rs")),
            digest(include_bytes!("../src/catalog/freshness.rs")),
            digest(include_bytes!("../src/catalog/details.rs")),
        ],
        "picker_source_sha256": digest(include_bytes!("../src/checkout_picker.rs")),
        "toolkit_provenance_sha256": digest(include_bytes!("../provenance/toolkit.json")),
        "platform_os": std::env::consts::OS, "platform_arch": std::env::consts::ARCH,
        "observed_at_unix_ns": stamp,
        "limits": limits,
    });
    write_new(&directory.join(format!("{prefix}.json")), &result)?;
    if passed {
        Ok(())
    } else {
        Err("Native probe failed; inspect selected evidence directory".into())
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("native_smoke: {error}");
        std::process::exit(1);
    }
}
