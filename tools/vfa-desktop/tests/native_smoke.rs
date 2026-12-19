//! Explicit real-window bootstrap. Not the later runtime/process admission gate.

use gpui_kit::{AppContext as _, QuitMode, WindowOptions};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    rc::Rc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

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

fn bridge_child(backend: String, output: PathBuf) -> Result<(), String> {
    use vfa_desktop::engine_bridge::EngineBridge;
    use vfa_engine::{
        engine::{
            contracts::{ReportCompletion, ShutdownChoice},
            runtime::EngineHost,
        },
        headless::{ReportProducer, ReportRequest},
        models::report::{OutputFormat, ReportType},
    };
    // macOS exits inside its event loop (see native_child), so this scenario,
    // which writes after the loop returns, stays limited to X11, Wayland and Windows.
    if !matches!(backend.as_str(), "x11" | "wayland" | "windows") || !compatible_host(&backend) {
        return Err(
            "The foreground bridge supports x11/wayland on Linux and windows on Windows".into(),
        );
    }
    let foreground = thread::current().id();
    let (ready, client) = std::sync::mpsc::sync_channel(1);
    let (finish, finished) = std::sync::mpsc::channel::<()>();
    // This real OS thread owns the host from startup through its blocking join.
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
    let observation = Rc::new(RefCell::new(None));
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
                            finish.send(()).map_err(|error| error.to_string())?;
                            let joined = cx.background_spawn(async move {
                                owner.join().map_err(|_| "Join owner panicked".to_string())?
                            }).await?;
                            if joined == foreground { return Err("Engine joined on foreground".to_string()); }
                            bridge.update(cx, |bridge, _| bridge.release(id))
                                .map_err(|error| error.to_string())?;
                            let observed = captured.clone();
                            handle.update(cx, move |_, window, _| {
                                window.on_next_frame(move |window, _| {
                                    window.refresh();
                                    window.on_next_frame(move |window, cx| {
                                        let actual = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
                                            Ok(RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)) => "x11",
                                            Ok(RawWindowHandle::Wayland(_)) => "wayland",
                                            Ok(RawWindowHandle::Win32(_)) => "windows",
                                            _ => "unsupported",
                                        };
                                        let quads = window.painted_quads().len();
                                        if actual != backend || quads == 0 || window.gpu_specs().is_none() {
                                            *observed.borrow_mut() = Some(Err("Native bridge frame/backend observation failed".into()));
                                        } else {
                                            *observed.borrow_mut() = Some(Ok(json!({
                                                "observed_backend": actual, "native_frame_progress_observed": true,
                                                "painted_quads": quads, "foreground_report_delivered": true,
                                                "runtime_stopped": true, "engine_host_joined_off_foreground": true,
                                                "foreground_thread": format!("{foreground:?}"), "join_owner_thread": format!("{joined:?}"),
                                                "request_id": id.get(),
                                            })));
                                        }
                                        window.remove_window();
                                        cx.quit();
                                    });
                                });
                            }).map_err(|error| error.to_string())?;
                            Ok::<_, String>(())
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
    let mut value = observation
        .take()
        .ok_or("Event loop returned without a foreground report")??;
    value["event_loop_returned"] = json!(true);
    write_new(&output, &value)
}

struct BridgeProbeEntity {
    _entity: gpui_kit::Entity<vfa_desktop::engine_bridge::EngineBridge>,
}
impl gpui_kit::Global for BridgeProbeEntity {}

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
                let observed = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
                    Ok(RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)) => "x11",
                    Ok(RawWindowHandle::Wayland(_)) => "wayland",
                    Ok(RawWindowHandle::AppKit(_)) => "macos",
                    Ok(RawWindowHandle::Win32(_)) => "windows",
                    _ => "unsupported",
                };
                if observed != backend {
                    *captured.borrow_mut() = Some(Err(format!(
                        "Requested {backend}, actual native handle is {observed}"
                    )));
                    cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
                    return;
                }
                // In this snapshot callbacks run BEFORE draw/present, despite
                // the API comment. Force a draw turn, then observe the next turn.
                window.on_next_frame(move |window, _| {
                    window.refresh();
                    window.on_next_frame(move |window, cx| {
                        let painted_quads = window.painted_quads().len();
                        if painted_quads == 0
                            || (cfg!(target_os = "linux") && window.gpu_specs().is_none())
                        {
                            *captured.borrow_mut() =
                                Some(Err("No native scene or Linux renderer was observed".into()));
                            cx.quit();
                            return;
                        }
                        let gpu = window.gpu_specs().map(|gpu| {
                            // WARP is listed as "Microsoft Basic Render Driver" and can
                            // arrive without the software flag (research.md, "Native
                            // acceptance host evaluation"), so the name counts too.
                            let software_render = gpu.is_software_emulated
                                || gpu.device_name == "Microsoft Basic Render Driver";
                            json!({
                                "device": gpu.device_name, "driver": gpu.driver_name,
                                "driver_info": gpu.driver_info,
                                "software_emulated": gpu.is_software_emulated,
                                "software_render": software_render,
                            })
                        });
                        let mut value = json!({
                            "observed_backend": observed,
                            "platform": format!("{:?}", cx.platform_info()),
                            "compositor": cx.compositor_name(),
                            "native_frame_progress_observed": true,
                            "painted_quads": painted_quads,
                            "gpu": gpu,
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
    if !matches!(scenario.as_str(), "bootstrap" | "bridge") {
        return Err(
            "Only --scenario bootstrap/bridge are implemented; admission is a later task".into(),
        );
    }
    let backend = text(backend.ok_or("Missing --backend")?)?;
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
        if started.elapsed() >= Duration::from_secs(10) {
            timed_out = true;
            child.kill().map_err(|e| e.to_string())?;
            break child.wait().map_err(|e| e.to_string())?;
        }
        thread::sleep(Duration::from_millis(20));
    };
    let observation = fs::read(&record)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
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
        });
    let result = json!({
        "scenario": scenario, "outcome": if passed { "PASS" } else { "FAIL" },
        "requested_backend": backend, "observation": observation,
        "timed_out": timed_out, "child_exit_code": status.code(),
        "elapsed_ms": started.elapsed().as_millis(),
        "binary_sha256": file_digest(&executable)?,
        "lockfile_sha256": digest(include_bytes!("../Cargo.lock")),
        "bootstrap_source_sha256": digest(include_bytes!("../src/lib.rs")),
        "bridge_source_sha256": digest(include_bytes!("../src/engine_bridge.rs")),
        "toolkit_provenance_sha256": digest(include_bytes!("../provenance/toolkit.json")),
        "platform_os": std::env::consts::OS, "platform_arch": std::env::consts::ARCH,
        "observed_at_unix_ns": stamp,
        "limits": "Native handle/scene and optional read-only foreground bridge only; not pixels/compositor display, AT, IME, clipboard, full application shutdown or runtime/process admission",
    });
    write_new(&directory.join(format!("{prefix}.json")), &result)?;
    if passed {
        Ok(())
    } else {
        Err("Native bootstrap failed; inspect selected evidence directory".into())
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("native_smoke: {error}");
        std::process::exit(1);
    }
}
