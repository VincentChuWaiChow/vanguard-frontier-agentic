//! Explicit real-window probes: the bootstrap, the foreground bridge and, on
//! Windows only, native process admission. Every other admission target fails closed.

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
    io::{Read, Write},
    path::{Path, PathBuf},
    pin::pin,
    process::{Command, Stdio},
    rc::Rc,
    sync::{Arc, mpsc},
    task::{Context, Poll, Waker},
    thread::{self, JoinHandle, ThreadId},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vfa_desktop::engine_bridge::EngineBridge;
use vfa_engine::{
    engine::{
        contracts::{ReportCompletion, ReportOutcome, RequestId, ShutdownChoice},
        operations::{ProcessOutput, ProcessStreams},
        runtime::{EngineClient, EngineHost},
    },
    headless::{ReportProducer, ReportRequest},
    models::report::{OutputFormat, ReportType},
    subprocess::{bounded::OutputProtocol, program::ProgramSpec},
};

// TUI owns this source's edition-2021 formatting; Desktop uses edition 2024.
#[rustfmt::skip]
#[path = "../../vfa-engine/tests/support/fixture_dir.rs"]
mod fixture_dir;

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
    let (ready, client) = mpsc::sync_channel(1);
    let (finish, finished) = mpsc::channel::<()>();
    let owner = thread::spawn(move || {
        let (host, client) = EngineHost::start().map_err(|error| error.to_string())?;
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
        .with_assets(gpui_kit::assets::Assets)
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

/// A Wait shutdown of a held root on one host, then timeout, prelaunch cancel
/// and a Cancel shutdown of a live tree on a second, each observed by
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

    // b3. A live root with an unjoined descendant, then a Cancel shutdown.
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
    let foreground = thread::current().id();
    let helper = helper();
    let hosts = [own_host()?, own_host()?];
    let observation: Observation = Rc::default();
    let captured = observation.clone();
    // Own the application task until the event loop returns.
    let task = Rc::new(RefCell::new(None));
    let retained_task = task.clone();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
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

/// The parent alone judges admission from the child's recorded facts: the four
/// steps in order, their exact terminals and facts, the event order inside
/// each shutdown step and the time bounds, cross-checked against `child_ms`,
/// the parent's own wall-clock measure of the child. Returns the failed checks.
/// Terminals, `cancellation_requested` and the timeout gap test the engine; the
/// in-step order checks mostly guard the probe's own request sequence.
fn admission_failures(value: &Value, child_ms: f64) -> Vec<String> {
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
        return vec!["exactly four admission steps".into()];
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
    let [wait, timed, _, cancel] = [&steps[0], &steps[1], &steps[2], &steps[3]];
    check(
        at(wait, "waiting_seen_at_ms") < at(wait, "shutdown_requested_at_ms")
            && at(wait, "shutdown_requested_at_ms") <= at(wait, "completed_at_ms"),
        "wait-shutdown: waiting < shutdown request <= completion".into(),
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

fn native_child(backend: String, output: PathBuf) -> Result<(), String> {
    if !compatible_host(&backend) {
        return Err("Requested backend does not match this native host".into());
    }
    let observation = Rc::new(RefCell::new(None));
    let captured = observation.clone();
    let early = output.clone();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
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
    if !matches!(scenario.as_str(), "bootstrap" | "bridge" | "admission") {
        return Err("Unknown --scenario; choose bootstrap, bridge or admission".into());
    }
    let backend = text(backend.ok_or("Missing --backend")?)?;
    // Before the host check, so every other backend names admission's own limit.
    if scenario == "admission" && backend != "windows" {
        return Err(admission_unsupported(&backend));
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
    // Compile (or reuse) the helper before the child's own budget starts.
    let helper_binary = match scenario.as_str() {
        "admission" => Some(file_digest(&helper())?),
        _ => None,
    };
    let budget = Duration::from_secs(if scenario == "admission" { 30 } else { 10 });
    let prefix = format!("{scenario}-{backend}-{}-{stamp}", std::process::id());
    let record = directory.join(format!("{prefix}-observation.json"));
    let log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(format!("{prefix}.log")))
        .map_err(|e| e.to_string())?;
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = Command::new(&executable);
    command
        .args([
            OsString::from("--native-child"),
            OsString::from(&scenario),
            OsString::from(&backend),
            record.as_os_str().to_owned(),
        ])
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log);
    // Disable the other Linux selector rather than silently accepting XWayland.
    if backend == "x11" {
        command.env_remove("WAYLAND_DISPLAY");
    }
    if backend == "wayland" {
        command.env_remove("DISPLAY");
    }
    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|e| format!("Cannot launch native probe: {e}"))?;
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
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
    let observation = fs::read(&record)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let admission_failed_checks = (scenario == "admission").then(|| {
        observation.as_ref().map_or_else(
            || vec!["no admission record".to_string()],
            |value| admission_failures(value, child_ms),
        )
    });
    let passed = !timed_out
        && status.success()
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
        })
        && admission_failed_checks.as_ref().is_none_or(Vec::is_empty);
    let limits = match scenario.as_str() {
        "admission" => {
            "Windows-only native admission in one real bootstrap window: EngineBridge on persistent \
             EngineHosts, Wait and Cancel shutdown, timeout and prelaunch cancel, judged from \
             engine-reported terminals and cleanup flags; the evidence is self-reported by the \
             child, so impossible values are rejected but plausible fabricated values cannot be \
             detected, and there is no independent OS process census; not pixels/compositor \
             display, AT, IME, clipboard or full application shutdown; macOS and Linux native \
             admission remain DEFERRED/UNVERIFIED"
        }
        _ => {
            "Native handle/scene and optional read-only foreground bridge only; not pixels/compositor display, AT, IME, clipboard, full application shutdown or runtime/process admission"
        }
    };
    let result = json!({
        "scenario": scenario, "outcome": if passed { "PASS" } else { "FAIL" },
        "requested_backend": backend, "observation": observation,
        "timed_out": timed_out, "child_exit_code": status.code(),
        "admission_failed_checks": admission_failed_checks,
        "elapsed_ms": started.elapsed().as_millis(), "budget_ms": budget.as_millis(),
        "binary_sha256": file_digest(&executable)?,
        "helper_binary_sha256": helper_binary,
        "helper_source_sha256": digest(include_bytes!("../../vfa-engine/tests/support/process_helper.rs")),
        "lockfile_sha256": digest(include_bytes!("../Cargo.lock")),
        "bootstrap_source_sha256": digest(include_bytes!("../src/lib.rs")),
        "bridge_source_sha256": digest(include_bytes!("../src/engine_bridge.rs")),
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
