//! Scoped preparation of task 7.3: the fixed 10,000-entity corpus, the R14.1
//! report, and the startup (R14.2) and search (R14.3) measurements on Windows.
//! A run is a measurement on one host, never performance acceptance; see
//! `LIMITS`. Every other backend and the navigation protocol (R14.5) fail
//! closed. The helper patterns come from tests/native_smoke.rs.

use gpui_kit::component::theme::Theme;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, ElementId, Entity, KeyDownEvent, KeyUpEvent,
    Keystroke, PlatformInput, QuitMode, Role, Window, WindowOptions,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::BTreeSet,
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions},
    io::{BufRead as _, BufReader, Read as _, Write as _},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    rc::Rc,
    sync::mpsc,
    thread::{self, JoinHandle, ThreadId},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vfa_desktop::app::DesktopApp;
use vfa_engine::engine::{
    catalog::{CatalogController, SearchQuery},
    contracts::ShutdownChoice,
    runtime::{EngineClient, EngineHost},
    session::SourceSession,
    snapshot::{CatalogSnapshot, CollectionKind, CollectionStatus},
};

#[path = "fixtures/performance/generator.rs"]
mod generator;

const HASHES: &str = include_str!("fixtures/performance/hashes.json");
const CORPUS: &str = include_str!("fixtures/performance/search-corpus.json");

/// The protocol's entity counts, stated here apart from the generator's.
const PROTOCOL_COUNTS: [(&str, usize); 5] = [
    ("agents", 5_000),
    ("skills", 4_000),
    ("roles", 200),
    ("mcp_references", 400),
    ("rules", 400),
];
/// The protocol's search mix.
const PROTOCOL_MIX: [(&str, usize); 5] = [
    ("exact-id", 25),
    ("substring", 25),
    ("unicode", 20),
    ("no-match", 20),
    ("empty", 10),
];
const STARTUP_SAMPLES: usize = 20;
const STARTUP_WARMUPS: usize = 3;
const STARTUP_BUDGET_MS: f64 = 5_000.;
const SEARCH_SAMPLES: usize = 100;
const SEARCH_BUDGET_MS: f64 = 250.;
/// One query per second, between the first input events of two entries.
/// Counting from the final event would add each entry's typing to the pace.
const PACE: Duration = Duration::from_secs(1);
/// A judged search run holds the pace: no two first events further apart.
const PACE_SLACK_MS: f64 = 500.;
/// How often a child looks at the last drawn frame.
const POLL: Duration = Duration::from_millis(2);
/// Bounds for one wait in a child, one launch, and the whole search child.
const WAIT_BOUND: Duration = Duration::from_secs(20);
const LAUNCH_BOUND: Duration = Duration::from_secs(60);
/// An unoptimised build searches many times slower and is never judged.
const SEARCH_BOUND: Duration =
    Duration::from_secs(if cfg!(debug_assertions) { 1_500 } else { 420 });
/// Expected IDs handed to the search child: more rows than a window shows.
const FIRST_ROWS: usize = 200;
/// Fewer drawn rows than this is not a populated list.
const MIN_DRAWN_ROWS: usize = 5;
const READY: &str = "VFA-PERF-READY ";

const STARTUP_METHOD: &str = "clock: std::time::Instant (monotonic) in the parent process only; \
    start: immediately before the child process is spawned; stop: the parent reads a line the child \
    writes to its stdout pipe once the last frame GPUI drew by itself shows the loaded fixture \
    (Agents tab CURRENT with the fixture's count, the list's own count, rows equal to the engine's \
    first rows); the child looks at the last drawn frame every 2 ms and never forces a draw before \
    the signal, so a sample is an upper bound; the frame is proven populated, not proven \
    interactive: a row click is checked only afterwards, untimed, once the refresh that arming the \
    source watch causes has finished, and selections are ignored during that refresh";
const SEARCH_METHOD: &str = "clock: std::time::Instant (monotonic) in the child process only; \
    start: immediately before the in-process GPUI dispatch of the entry's final input event (the \
    last character into the search field, or Enter on the last filter choice), all earlier \
    characters having been dispatched back to back; stop: the start of the first look at which no \
    search is pending, the list state equals the oracle's whole answer, and the last frame GPUI \
    drew by itself shows this entry's text and filters, the answer's count and its first rows, and \
    no updating notice; the child looks every 2 ms and forces no draw between start and stop beyond \
    the one GPUI itself makes when it dispatches a key to a dirty window, so a sample is an upper \
    bound; late_by_at_most_ms bounds the excess of each sample; the pace of \
    one query per second is counted between the first input events of two entries; the oracle \
    is the engine's answer from a separate session in the parent process";

/// What every record says about itself.
const LIMITS: &str = "A measurement under the R14 protocol on one Windows host, NOT performance \
    acceptance. The owner approved this host as the Windows reference machine on 2026-12-22; the \
    4-core, 16 GiB and SSD floor is not judged here (the disk type is not recorded). Task 7.3 depends on tasks 6.6 and 6.9, \
    which are not built, and R14.5 (navigation under scan and output pressure) is not measured. The \
    timed child is this harness, not vfa-desktop.exe: the shipped binary has no saved-source store \
    and cannot start into a populated browse. Input is in-process GPUI dispatch, so the operating \
    system's input path and IME are not included. A frame is GPUI's own drawn frame, not what the \
    compositor displays, and drawn rows are element facts of that frame, not pixels. The window is \
    not activated, and a run fails if it is found active when a search sample ends or when a \
    child's window facts are read at its end; for startup that reading comes after the timed \
    interval, so activity is sampled, not watched. GPUI may hold an inactive window's frames \
    to one per 33.3 ms, except for about 1 s after a burst of input; which applied to a sample is \
    not recorded. The startup stop event is the first populated frame; that it takes input at that \
    moment is not shown, so the \"interactive\" of R14.2 is only partly covered. The pace of one \
    query per second is counted between first input events, so final events can be closer, and \
    gaps of up to 1,500 ms pass; the owner approved counting from first events on 2026-12-22. This \
    target is linted by name in CI, on Linux and (for its Windows-only code) on Windows, and never \
    run there. The .log file beside a record is the child's raw stderr and is \
    not redacted. Search covers the Agents collection. The harness makes no network request, but the absence of \
    network use is not observed. The fixture is generated and checked against committed hashes, not \
    committed itself; the owner approved that as \"version and commit the fixture\" on 2026-12-22. \
    The child reports its own facts, which the parent judges. No other platform is covered.";

type Observation = Rc<RefCell<Option<Result<Value, String>>>>;

// ---------------------------------------------------------------------------
// Small helpers, most copied from tests/native_smoke.rs.
// ---------------------------------------------------------------------------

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

/// One digest for a whole ordered answer.
fn rows_digest(ids: &[String]) -> String {
    digest(ids.join("\n").as_bytes())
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

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}

fn compatible_host() -> bool {
    cfg!(all(
        target_os = "windows",
        target_arch = "x86_64",
        target_env = "msvc"
    ))
}

fn backend_of(window: &Window) -> &'static str {
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(_)) => "windows",
        _ => "unsupported",
    }
}

fn gpu_record(window: &Window) -> Option<Value> {
    window.gpu_specs().map(|gpu| {
        json!({
            "device": gpu.device_name, "driver": gpu.driver_name,
            "driver_info": gpu.driver_info,
            "software_emulated": gpu.is_software_emulated,
        })
    })
}

/// A persistent engine host owned by its own OS thread, as the application's.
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

fn act<T>(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut Window, &mut App) -> T,
) -> Result<T, String> {
    handle
        .update(cx, |_, window, cx| f(window, cx))
        .map_err(|error| error.to_string())
}

/// Text that must never reach a record: the temporary and home directories,
/// the user name and the host name.
fn secrets() -> Vec<String> {
    let mut found = vec![std::env::temp_dir().display().to_string()];
    for name in [
        "USERPROFILE",
        "HOME",
        "USERNAME",
        "USER",
        "COMPUTERNAME",
        "HOSTNAME",
    ] {
        if let Some(value) = std::env::var_os(name) {
            found.push(value.to_string_lossy().into_owned());
        }
    }
    let mut secrets = Vec::new();
    for text in found {
        let text = text.trim_end_matches(['\\', '/']);
        for variant in [text.to_string(), text.replace('\\', "/")] {
            if !variant.is_empty() && !secrets.contains(&variant) {
                secrets.push(variant);
            }
        }
    }
    secrets
}

fn redact(value: &mut Value, secrets: &[String]) {
    match value {
        Value::String(text) => {
            for secret in secrets {
                if text.contains(secret.as_str()) {
                    *text = text.replace(secret.as_str(), "<redacted>");
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| redact(item, secrets)),
        Value::Object(map) => map.values_mut().for_each(|item| redact(item, secrets)),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// The R14.1 report block.
// ---------------------------------------------------------------------------

/// Two read-only, in-process queries of the operating system.
#[cfg(windows)]
mod system {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    #[repr(C)]
    struct OsVersionInfo {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        service_pack: [u16; 128],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> i32;
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
    }

    pub fn ram_bytes() -> Option<u64> {
        let mut status = MemoryStatusEx {
            length: size_of::<MemoryStatusEx>() as u32,
            memory_load: 0,
            total_phys: 0,
            avail_phys: 0,
            total_page_file: 0,
            avail_page_file: 0,
            total_virtual: 0,
            avail_virtual: 0,
            avail_extended_virtual: 0,
        };
        // SAFETY: `status` is a live, fully initialised MEMORYSTATUSEX with
        // its length set; the call writes only into it and keeps no pointer.
        let read = unsafe { GlobalMemoryStatusEx(&mut status) };
        (read != 0).then_some(status.total_phys)
    }

    pub fn os_build() -> Option<String> {
        let mut info = OsVersionInfo {
            size: size_of::<OsVersionInfo>() as u32,
            major: 0,
            minor: 0,
            build: 0,
            platform: 0,
            service_pack: [0; 128],
        };
        // SAFETY: `info` is a live, fully initialised OSVERSIONINFOW with its
        // size set; the call writes only into it and keeps no pointer.
        let status = unsafe { RtlGetVersion(&mut info) };
        (status == 0).then(|| format!("{}.{}.{}", info.major, info.minor, info.build))
    }
}

#[cfg(not(windows))]
mod system {
    pub fn ram_bytes() -> Option<u64> {
        None
    }
    pub fn os_build() -> Option<String> {
        None
    }
}

/// The processor's own brand string.
#[cfg(target_arch = "x86_64")]
fn cpu_name() -> Option<String> {
    use std::arch::x86_64::__cpuid;
    const BRAND: u32 = 0x8000_0002;
    if __cpuid(0x8000_0000).eax < BRAND + 2 {
        return None;
    }
    let mut bytes = Vec::new();
    for leaf in BRAND..=BRAND + 2 {
        let part = __cpuid(leaf);
        for register in [part.eax, part.ebx, part.ecx, part.edx] {
            bytes.extend(register.to_le_bytes());
        }
    }
    let name = String::from_utf8_lossy(&bytes);
    let name = name.trim_matches(['\0', ' ']);
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(not(target_arch = "x86_64"))]
fn cpu_name() -> Option<String> {
    None
}

fn git(args: &[&str]) -> Result<String, String> {
    // No optional locks: a read must not rewrite the index.
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if !output.status.success() {
        return Err(format!("git {} failed", args.join(" ")));
    }
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}

/// How this binary was built. Both facts must say release for a verdict: a
/// profile override can clear debug assertions without optimising.
fn build_profile() -> Value {
    let directory = std::env::current_exe().ok().and_then(|path| {
        path.ancestors()
            .filter_map(Path::file_name)
            .find(|name| *name == "release" || *name == "debug")
            .map(|name| name.to_string_lossy().into_owned())
    });
    json!({
        "debug_assertions": cfg!(debug_assertions),
        "profile_directory": directory,
        "toolchain": option_env!("RUSTUP_TOOLCHAIN"),
    })
}

fn is_release(build: &Value) -> bool {
    build["debug_assertions"] == false && build["profile_directory"] == "release"
}

/// The R14.1 block. An unreadable value is "unavailable", never left out.
fn report(backend: &str, method: &str, fixture: &Value, gpu: Value) -> Result<Value, String> {
    let known = |value: Option<Value>| value.unwrap_or_else(|| json!("unavailable"));
    let head = git(&["rev-parse", "HEAD"])?;
    let changes = git(&["status", "--porcelain"])?;
    let cores = thread::available_parallelism().ok();
    Ok(json!({
        "os": {
            "name": std::env::consts::OS, "arch": std::env::consts::ARCH,
            "build": known(system::os_build().map(Value::from)),
        },
        "backend": backend,
        "cpu": {
            "identifier": known(cpu_name().map(Value::from)),
            "logical_cores": known(cores.map(|cores| json!(cores.get()))),
        },
        "ram_bytes": known(system::ram_bytes().map(Value::from)),
        "disk_type": "not recorded",
        "gpu": gpu,
        "fixture": {
            "files": fixture["files"], "counts": fixture["counts"],
            "hashes_sha256": digest(HASHES.as_bytes()),
            "search_corpus_sha256": digest(CORPUS.as_bytes()),
        },
        "commit": { "head": head.trim(), "dirty": !changes.trim().is_empty() },
        "lockfile_sha256": digest(include_bytes!("../Cargo.lock")),
        "build": build_profile(),
        "method": method,
    }))
}

/// What R14.1 asks for and the block does not hold.
fn report_gaps(report: &Value, opens_window: bool) -> Vec<String> {
    let mut wanted = vec![
        "/os/name",
        "/os/build",
        "/backend",
        "/cpu/identifier",
        "/cpu/logical_cores",
        "/ram_bytes",
        "/fixture/hashes_sha256",
        "/fixture/search_corpus_sha256",
        "/fixture/files/catalog~1agents.json/sha256",
        "/commit/head",
        "/commit/dirty",
        "/lockfile_sha256",
        "/build/debug_assertions",
        "/build/profile_directory",
        "/method",
    ];
    if opens_window {
        wanted.extend(["/gpu/device", "/gpu/driver", "/gpu/driver_info"]);
    }
    let present = |path: &str| match report.pointer(path) {
        Some(Value::String(text)) => !text.is_empty() && text != "unavailable",
        Some(Value::Number(number)) => number.as_u64().is_some_and(|number| number > 0),
        Some(Value::Bool(_)) => true,
        _ => false,
    };
    wanted
        .into_iter()
        .filter(|path| !present(path))
        .map(|path| format!("the R14.1 report lacks {path}"))
        .collect()
}

// ---------------------------------------------------------------------------
// Fixture, corpus and oracle.
// ---------------------------------------------------------------------------

/// Compare the checkout on disk with the committed hashes and the protocol's
/// counts, reading the files again rather than trusting the generator.
fn verify_fixture(root: &Path, committed: &str) -> Result<Value, String> {
    let committed: Value = serde_json::from_str(committed).map_err(|e| e.to_string())?;
    let expected = committed["files"]
        .as_object()
        .ok_or("hashes.json lists no files")?;
    let mut present = BTreeSet::from(["package.json".to_string()]);
    for entry in fs::read_dir(root.join("catalog")).map_err(|e| e.to_string())? {
        let name = entry.map_err(|e| e.to_string())?.file_name();
        present.insert(format!("catalog/{}", name.to_string_lossy()));
    }
    if present != expected.keys().cloned().collect() {
        return Err(format!(
            "the fixture's files are {present:?}, not those of hashes.json"
        ));
    }
    let mut counts = serde_json::Map::new();
    for (path, wanted) in expected {
        let bytes = fs::read(root.join(path)).map_err(|e| format!("{path}: {e}"))?;
        let found = json!({ "sha256": digest(&bytes), "bytes": bytes.len() });
        if found != *wanted {
            return Err(format!(
                "{path} does not match hashes.json: found {found}, expected {wanted}"
            ));
        }
        let parsed: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?;
        let (name, count) = match path.as_str() {
            "catalog/agents.json" => ("agents", parsed.as_array().map(Vec::len)),
            "catalog/skills.json" => ("skills", parsed.as_array().map(Vec::len)),
            "catalog/mcp-references.json" => ("mcp_references", parsed.as_array().map(Vec::len)),
            "catalog/rules.json" => ("rules", parsed.as_array().map(Vec::len)),
            "catalog/install-roles.json" => (
                "roles",
                parsed["roles"].as_object().map(serde_json::Map::len),
            ),
            _ => continue,
        };
        counts.insert(name.into(), json!(count));
    }
    let counts = Value::Object(counts);
    let protocol = PROTOCOL_COUNTS
        .iter()
        .map(|(name, count)| (name.to_string(), json!(count)))
        .collect::<serde_json::Map<_, _>>();
    if counts != Value::Object(protocol) || counts != committed["counts"] {
        return Err(format!(
            "the fixture holds {counts}, hashes.json says {}, and the protocol wants \
             {PROTOCOL_COUNTS:?}",
            committed["counts"]
        ));
    }
    Ok(json!({ "files": committed["files"], "counts": counts }))
}

/// The engine's own answers, from a session no window shares.
struct Oracle {
    session: SourceSession,
    controller: CatalogController,
}

impl Oracle {
    fn load(root: &Path) -> Result<Self, String> {
        let mut session = SourceSession::new();
        session.select(root).map_err(|e| e.to_string())?;
        Ok(Self {
            session,
            controller: CatalogController::new(),
        })
    }

    fn snapshot(&self) -> Result<std::sync::Arc<CatalogSnapshot>, String> {
        self.session.snapshot().ok_or("no oracle snapshot".into())
    }

    fn agents(&mut self, entry: &Entry) -> Result<Vec<String>, String> {
        let query = SearchQuery {
            collection: CollectionKind::Agents,
            text: entry.text.clone(),
            provider: entry.provider.clone(),
            harness: entry.harness.clone(),
        };
        let response = self
            .controller
            .request(&self.session, query)
            .map_err(|e| e.to_string())?
            .execute();
        Ok(response.entities().iter().map(|e| e.id.clone()).collect())
    }
}

/// What the engine's real loader makes of the fixture: every collection
/// CURRENT with no problem reported, unique IDs, exact summary lengths and
/// the share of non-ASCII display strings.
fn check_loaded(snapshot: &CatalogSnapshot) -> Result<Value, String> {
    let kinds = [
        CollectionKind::Agents,
        CollectionKind::Skills,
        CollectionKind::Roles,
        CollectionKind::McpReferences,
        CollectionKind::Rules,
    ];
    for (kind, (name, count)) in kinds.into_iter().zip(PROTOCOL_COUNTS) {
        let state = snapshot.collection(kind);
        if state.status != CollectionStatus::Current
            || state.count != count
            || !state.issues.is_empty()
        {
            return Err(format!(
                "the engine loaded {name} as {:?} with {} entries and {} problems",
                state.status,
                state.count,
                state.issues.len()
            ));
        }
    }
    if snapshot.collection(CollectionKind::Integrity).status != CollectionStatus::Current
        || !snapshot.is_current_data()
    {
        return Err("the engine does not report the fixture as current data".into());
    }
    let store = snapshot.catalog();
    let mut entities: Vec<(&str, &str, &str)> = Vec::new();
    entities.extend(store.agents.iter().map(|a| {
        let (id, name, summary) = (&a.id, &a.name, &a.summary);
        (id.as_str(), name.as_str(), summary.as_str())
    }));
    entities.extend(store.skills.iter().map(|s| {
        let (id, name, summary) = (&s.id, &s.name, &s.summary);
        (id.as_str(), name.as_str(), summary.as_str())
    }));
    entities.extend(store.roles.iter().map(|(id, role)| {
        let (name, summary) = (&role.label, &role.description);
        (id.as_str(), name.as_str(), summary.as_str())
    }));
    entities.extend(store.mcp_refs.iter().map(|m| {
        let (id, name, summary) = (&m.id, &m.name, &m.summary);
        (id.as_str(), name.as_str(), summary.as_str())
    }));
    entities.extend(store.rules.iter().map(|r| {
        let (id, name, summary) = (&r.id, &r.name, &r.summary);
        (id.as_str(), name.as_str(), summary.as_str())
    }));
    let unique: BTreeSet<&str> = entities.iter().map(|(id, ..)| *id).collect();
    if unique.len() != 10_000 || entities.len() != 10_000 {
        return Err(format!(
            "{} entities with {} distinct IDs, not 10,000",
            entities.len(),
            unique.len()
        ));
    }
    if entities
        .iter()
        .any(|(.., summary)| summary.chars().count() != generator::SUMMARY_CHARS)
    {
        return Err("a summary is not 256 characters long".into());
    }
    let strings = entities.len() * 2;
    let non_ascii = entities
        .iter()
        .flat_map(|(_, name, summary)| [name, summary])
        .filter(|text| !text.is_ascii())
        .count();
    if non_ascii * 10 < strings {
        return Err(format!(
            "only {non_ascii} of {strings} display strings hold non-ASCII text"
        ));
    }
    Ok(json!({
        "every_collection": "CURRENT",
        "distinct_ids": unique.len(),
        "summary_chars": generator::SUMMARY_CHARS,
        "display_strings": strings,
        "non_ascii_display_strings": non_ascii,
        "non_ascii_share": non_ascii as f64 / strings as f64,
    }))
}

/// One search corpus entry. Filters are set before the timed event unless
/// the text is empty: then the last filter choice is the timed event.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Entry {
    text: String,
    provider: Option<String>,
    harness: Option<String>,
    kind: String,
}

fn corpus_entries(corpus: &str) -> Result<Vec<Entry>, String> {
    let entries: Value = serde_json::from_str(corpus).map_err(|e| e.to_string())?;
    entries
        .as_array()
        .ok_or("the search corpus is not an array")?
        .iter()
        .map(|entry| {
            let optional = |key: &str| entry[key].as_str().map(str::to_string);
            Ok(Entry {
                text: optional("text").ok_or("an entry has no text")?,
                kind: optional("kind").ok_or("an entry has no kind")?,
                provider: optional("provider"),
                harness: optional("harness"),
            })
        })
        .collect()
}

/// The corpus mix, its distinctness and what each kind means against the
/// oracle's answers.
fn check_corpus(
    entries: &[Entry],
    answers: &[Vec<String>],
    snapshot: &CatalogSnapshot,
) -> Result<(), String> {
    if entries.len() != SEARCH_SAMPLES || answers.len() != entries.len() {
        return Err(format!(
            "{} corpus entries, not {SEARCH_SAMPLES}",
            entries.len()
        ));
    }
    for (kind, count) in PROTOCOL_MIX {
        let found = entries.iter().filter(|entry| entry.kind == kind).count();
        if found != count {
            return Err(format!("{found} {kind} entries, not {count}"));
        }
    }
    let distinct: BTreeSet<_> = entries
        .iter()
        .map(|entry| (&entry.text, &entry.provider, &entry.harness))
        .collect();
    if distinct.len() != entries.len() {
        return Err("the corpus repeats an entry".into());
    }
    let agents = &snapshot.catalog().agents;
    let within = |text: &str| {
        agents.iter().any(|a| {
            [&a.id, &a.name, &a.summary]
                .iter()
                .any(|s| s.contains(text))
        })
    };
    for (entry, answer) in entries.iter().zip(answers) {
        let text = entry.text.as_str();
        let holds = match entry.kind.as_str() {
            "exact-id" => answer.first().is_some_and(|id| id == text),
            "substring" => {
                text.is_ascii()
                    && within(text)
                    && !answer.is_empty()
                    && agents.iter().all(|a| a.id != text)
            }
            "unicode" => !text.is_ascii() && within(text) && !answer.is_empty(),
            "no-match" => !text.is_empty() && answer.is_empty(),
            _ => {
                text.is_empty()
                    && (entry.provider.is_some() || entry.harness.is_some())
                    && !answer.is_empty()
            }
        };
        if !holds {
            return Err(format!(
                "the {} entry {text:?} does not behave as its kind says ({} matches)",
                entry.kind,
                answer.len()
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The child: the real window, observed without forcing a frame.
// ---------------------------------------------------------------------------

/// Accessibility facts of the last frame GPUI drew, read without drawing.
struct Drawn {
    search: String,
    provider: Option<String>,
    harness: Option<String>,
    updating: bool,
    list: Option<String>,
    empty: Option<String>,
    tab: Option<String>,
    rows: Vec<String>,
}

impl Drawn {
    fn read(window: &Window) -> Self {
        let value = |id: &'static str| {
            window
                .try_find(id)
                .and_then(|element| element.value().map(str::to_string))
        };
        let label = |id: &'static str| {
            window
                .try_find(id)
                .and_then(|element| element.label().map(str::to_string))
        };
        let rows = window
            .find_all_by_role(Role::ListBoxOption)
            .iter()
            .filter(|element| element.visible())
            .filter_map(|element| match element.path().last() {
                Some(ElementId::Name(name)) => name.strip_prefix("row-agents-").map(str::to_string),
                _ => None,
            })
            .collect();
        Self {
            search: value("catalog-search").unwrap_or_default(),
            provider: value("filter-provider"),
            harness: value("filter-harness"),
            updating: window.try_find("list-updating").is_some(),
            list: label("entity-list-region"),
            empty: label("collection-state"),
            tab: label("collection-agents"),
            rows,
        }
    }

    fn record(&self) -> Value {
        json!({
            "search": self.search, "provider": self.provider, "harness": self.harness,
            "updating": self.updating, "list": self.list, "empty": self.empty,
            "tab": self.tab, "rows": self.rows,
        })
    }
}

/// Look again after `POLL`. The sleep runs on a background thread, where it
/// is finer than GPUI's timer on Windows; it orders nothing.
async fn tick(cx: &AsyncApp, wait: Duration) {
    cx.background_spawn(async move { thread::sleep(wait) })
        .await;
}

/// Poll `ready` until it yields, bounded by `WAIT_BOUND`.
async fn until<T>(
    cx: &mut AsyncApp,
    what: &str,
    mut ready: impl FnMut(&mut AsyncApp) -> Result<Option<T>, String>,
) -> Result<T, String> {
    let started = Instant::now();
    loop {
        if let Some(found) = ready(cx)? {
            return Ok(found);
        }
        if started.elapsed() >= WAIT_BOUND {
            return Err(format!("{what} did not happen within 20 s"));
        }
        tick(cx, POLL).await;
    }
}

fn busy(app: &DesktopApp) -> bool {
    app.state().is_loading() || app.is_refreshing() || app.browser().is_pending()
}

async fn quiet(cx: &mut AsyncApp, view: &Entity<DesktopApp>) -> Result<(), String> {
    until(cx, "a settled catalog", |cx| {
        Ok(view.update(cx, |app, _| (!busy(app)).then_some(())))
    })
    .await
}

/// The last drawn frame is the populated Agents list: rows drawn in it are
/// the loaded store's first rows, not only state behind an empty window.
fn populated(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
) -> Result<Option<Value>, String> {
    let wanted = view.update(cx, |app, _| {
        let snapshot = app.state().loaded()?;
        (app.state().status().word() == "CURRENT" && !busy(app)).then(|| {
            let first = snapshot.catalog().agents.iter().take(FIRST_ROWS);
            first.map(|agent| agent.id.clone()).collect::<Vec<_>>()
        })
    });
    let Some(wanted) = wanted else {
        return Ok(None);
    };
    let drawn = act(handle, cx, |window, _| Drawn::read(window))?;
    let count = generator::AGENTS;
    let shows = !drawn.updating
        && drawn.tab == Some(format!("Agents: {count}, CURRENT"))
        && drawn.list
            == Some(format!(
                "Agents entries, {count} shown. Arrow keys move the selection."
            ))
        && !drawn.rows.is_empty()
        && wanted.starts_with(&drawn.rows);
    Ok(shows.then(|| json!({ "status": "CURRENT", "drawn": drawn.record() })))
}

async fn startup_steps(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
) -> Result<Value, String> {
    let signal = until(cx, "a populated frame", |cx| populated(cx, handle, view)).await?;
    {
        let mut out = std::io::stdout().lock();
        writeln!(out, "{READY}{signal}").map_err(|e| e.to_string())?;
        out.flush().map_err(|e| e.to_string())?;
    }
    // Untimed: the window that was signalled takes an interaction. It waits
    // out the refresh that arming the source watch causes, which ignores
    // selections.
    quiet(cx, view).await?;
    let target = signal["drawn"]["rows"][1]
        .as_str()
        .ok_or("no second row to select")?
        .to_string();
    let row = ElementId::Name(format!("row-agents-{target}").into());
    act(handle, cx, |window, cx| window.click(row, cx))?;
    until(cx, "the clicked row's selection", |cx| {
        Ok(view.update(cx, |app, _| {
            let selected = app.browser().selected()?;
            (selected.id == target).then_some(())
        }))
    })
    .await?;
    Ok(json!({ "row_click_selected_it": true }))
}

/// One key event into the window's own dispatch tree, with no forced draw.
fn key_down(window: &mut Window, keystroke: Keystroke, cx: &mut App) {
    window.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
    window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
}

fn parse_key(key: &str, cx: &App) -> Result<Keystroke, String> {
    Keystroke::parse_with_os(key, cx.platform_info().os).map_err(|e| format!("{key:?}: {e}"))
}

/// Open a filter select and move to `value`; Enter would choose it.
async fn aim(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    select: &'static str,
    value: &str,
) -> Result<(), String> {
    let steps = view.update(cx, |app, _| {
        let options = app.filter_options();
        let values = if select == "filter-provider" {
            &options.providers
        } else {
            &options.harnesses
        };
        values.iter().position(|offered| offered == value)
    });
    let steps = steps.ok_or_else(|| format!("{select} does not offer {value}"))? + 1;
    act(handle, cx, |window, cx| {
        window.within(select).click("input", cx);
        window.render_frame(cx);
    })?;
    // Plain key events: Kit's `press` would force two draws for each step.
    for _ in 0..steps {
        act(handle, cx, |window, cx| {
            let down = parse_key("down", cx)?;
            key_down(window, down, cx);
            Ok::<_, String>(())
        })??;
    }
    Ok(())
}

/// Everything before the entry's timed input: clear, set the filters that
/// are not the timed event, and focus the field or aim the last filter.
async fn prepare(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    entry: &Entry,
) -> Result<(), String> {
    quiet(cx, view).await?;
    if !view.update(cx, |app, _| app.filters().is_empty()) {
        act(handle, cx, |window, cx| window.click("clear-filters", cx))?;
        quiet(cx, view).await?;
    }
    let mut filters = Vec::new();
    if let Some(provider) = &entry.provider {
        filters.push(("filter-provider", provider));
    }
    if let Some(harness) = &entry.harness {
        filters.push(("filter-harness", harness));
    }
    let timed = if entry.text.is_empty() {
        filters.pop()
    } else {
        None
    };
    for (select, value) in filters {
        aim(cx, handle, view, select, value).await?;
        act(handle, cx, |window, cx| window.press("enter", cx))?;
        until(cx, "a filter choice", |cx| {
            Ok(view.update(cx, |app, _| {
                let filters = app.filters();
                let chosen = if select == "filter-provider" {
                    &filters.provider
                } else {
                    &filters.harness
                };
                (chosen.as_ref() == Some(value)).then_some(())
            }))
        })
        .await?;
        quiet(cx, view).await?;
    }
    match timed {
        Some((select, value)) => aim(cx, handle, view, select, value).await?,
        None => act(handle, cx, |window, cx| window.click("catalog-search", cx))?,
    }
    quiet(cx, view).await
}

/// Dispatch the entry's input and return the instants before its first and
/// its final event. Each event is its own update, so its effects run before
/// the next one.
fn submit(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    entry: &Entry,
) -> Result<(Instant, Instant), String> {
    if entry.text.is_empty() {
        return act(handle, cx, |window, cx| {
            let enter = parse_key("enter", cx)?;
            let started = Instant::now();
            key_down(window, enter, cx);
            Ok((started, started))
        })?;
    }
    let first = Instant::now();
    let mut started = first;
    for character in entry.text.chars() {
        // The last character's instant is the one that stays.
        started = act(handle, cx, |window, cx| {
            let text = character.to_string();
            let mut key = parse_key(&text, cx)?;
            key.key_char = Some(text);
            let now = Instant::now();
            window.dispatch_keystroke(key, cx);
            Ok::<_, String>(now)
        })??;
    }
    Ok((first, started))
}

/// The oracle's answer as the child receives it.
struct Expected {
    count: usize,
    sha256: String,
    first: Vec<String>,
}

/// Wait for the first look at which the drawn frame and the list state are
/// this entry's answer. The drawn text and filters are this entry's only
/// from its final event on, and that event sets the pending flag the drawn
/// notice shows, so rows left from an earlier query never satisfy this.
async fn presented(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    entry: &Entry,
    expected: &Expected,
    started: Instant,
) -> Result<Value, String> {
    let provider = format!(
        "Provider: {}",
        entry.provider.as_deref().unwrap_or("All providers")
    );
    let harness = format!(
        "Harness: {}",
        entry.harness.as_deref().unwrap_or("All harnesses")
    );
    let mut previous = started;
    let mut looks = 0_u32;
    until(cx, &format!("the answer to {:?}", entry.text), |cx| {
        let look = Instant::now();
        let before = std::mem::replace(&mut previous, look);
        looks += 1;
        let current = view.update(cx, |app, _| {
            let filters = app.filters();
            !busy(app)
                && filters.text == entry.text
                && filters.provider == entry.provider
                && filters.harness == entry.harness
                && app.browser().rows().len() == expected.count
        });
        if !current {
            return Ok(None);
        }
        let (drawn, active) = act(handle, cx, |window, _| {
            (Drawn::read(window), window.is_window_active())
        })?;
        let shows_answer = if expected.count == 0 {
            drawn.rows.is_empty()
                && drawn.empty.as_ref().is_some_and(|text| {
                    text.starts_with("NO MATCH: ") && text.contains(&entry.text)
                })
        } else {
            let count = expected.count;
            !drawn.rows.is_empty()
                && expected.first.starts_with(&drawn.rows)
                && drawn.list
                    == Some(format!(
                        "Agents entries, {count} shown. Arrow keys move the selection."
                    ))
        };
        if drawn.updating
            || drawn.search != entry.text
            || drawn.provider.as_ref() != Some(&provider)
            || drawn.harness.as_ref() != Some(&harness)
            || !shows_answer
        {
            return Ok(None);
        }
        let state = view.update(cx, |app, _| {
            let ids: Vec<String> = app.browser().rows().iter().map(|r| r.id.clone()).collect();
            json!({
                "text": app.filters().text, "provider": app.filters().provider,
                "harness": app.filters().harness, "pending": app.browser().is_pending(),
                "count": ids.len(), "rows_sha256": rows_digest(&ids),
            })
        });
        if state["rows_sha256"] != expected.sha256.as_str() {
            return Ok(None);
        }
        Ok(Some(json!({
            "latency_ms": ms(look.duration_since(started)),
            "late_by_at_most_ms": ms(look.duration_since(before)),
            "looks": looks, "window_active": active,
            "drawn": drawn.record(), "state": state,
        })))
    })
    .await
}

async fn search_steps(
    cx: &mut AsyncApp,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    oracle: &Path,
) -> Result<Value, String> {
    let entries = corpus_entries(CORPUS)?;
    let answers: Value = serde_json::from_slice(&fs::read(oracle).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let expected: Vec<Expected> = answers
        .as_array()
        .ok_or("no oracle answers")?
        .iter()
        .map(|answer| Expected {
            count: answer["count"].as_u64().unwrap_or(u64::MAX) as usize,
            sha256: answer["sha256"].as_str().unwrap_or_default().to_string(),
            first: answer["first"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|id| id.as_str().map(str::to_string))
                .collect(),
        })
        .collect();
    if expected.len() != entries.len() {
        return Err("the oracle does not answer every corpus entry".into());
    }
    until(cx, "a populated frame", |cx| populated(cx, handle, view)).await?;
    // Arming the source watch re-reads the checkout once; measure after it.
    until(cx, "an armed source watch", |cx| {
        act(handle, cx, |window, _| {
            window
                .try_find("auto-refresh")
                .and_then(|line| line.label().map(|text| text == "Automatic refresh: on"))
                .unwrap_or(false)
                .then_some(())
        })
    })
    .await?;
    let warm_up = Instant::now();
    // Progress goes to the log, so a run that hits its bound says where.
    let progress = |phase: &str, index: usize| {
        if index.is_multiple_of(10) {
            eprintln!(
                "{phase} entry {index} after {:.0} ms",
                ms(warm_up.elapsed())
            );
        }
    };
    for (index, (entry, expected)) in entries.iter().zip(&expected).enumerate() {
        progress("warm-up", index);
        prepare(cx, handle, view, entry).await?;
        let (_, started) = submit(cx, handle, entry)?;
        presented(cx, handle, view, entry, expected, started).await?;
    }
    let warm_up_ms = ms(warm_up.elapsed());
    let origin = Instant::now();
    let mut due = origin;
    let mut samples = Vec::new();
    for (index, (entry, expected)) in entries.iter().zip(&expected).enumerate() {
        progress("timed", index);
        prepare(cx, handle, view, entry).await?;
        while let Some(left) = due.checked_duration_since(Instant::now()) {
            tick(cx, left.max(Duration::from_micros(100))).await;
        }
        let (first, started) = submit(cx, handle, entry)?;
        due = first + PACE;
        let mut sample = presented(cx, handle, view, entry, expected, started).await?;
        sample["index"] = json!(index);
        sample["submitted_at_ms"] = json!(ms(first.duration_since(origin)));
        sample["dispatched_at_ms"] = json!(ms(started.duration_since(origin)));
        samples.push(sample);
    }
    Ok(json!({ "warm_up_entries": entries.len(), "warm_up_ms": warm_up_ms, "samples": samples }))
}

/// The application's own startup, minus activation: an engine host on its own
/// thread, the same assets, theme sync and window options, and a checkout
/// passed as the saved one.
fn child(scenario: String, root: PathBuf, oracle: PathBuf, output: PathBuf) -> Result<(), String> {
    if !compatible_host() {
        return Err(unsupported(std::env::consts::OS));
    }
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
    gpui_kit::application()
        .with_assets(vfa_desktop::assets::DesktopAssets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            Theme::sync_system_appearance(None, cx);
            let options = WindowOptions {
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("Vanguard Frontier Agentic".into()),
                    ..Default::default()
                }),
                focus: false,
                ..Default::default()
            };
            let opened = vfa_desktop::app::open_desktop_with_engine(
                cx,
                options,
                Some(root),
                Ok(client.clone()),
            );
            *retained_task.borrow_mut() = Some(cx.spawn(async move |cx| {
                let result = async {
                    let (handle, view) = opened?;
                    let steps = if scenario == "startup" {
                        startup_steps(cx, handle, &view).await?
                    } else {
                        search_steps(cx, handle, &view, &oracle).await?
                    };
                    let facts = act(handle, cx, |window, _| {
                        let size = window.viewport_size();
                        json!({
                            "observed_backend": backend_of(window),
                            "painted_quads": window.painted_quads().len(),
                            "gpu": gpu_record(window),
                            "window_active": window.is_window_active(),
                            "scale_factor": window.scale_factor(),
                            "viewport": [f32::from(size.width), f32::from(size.height)],
                        })
                    })?;
                    let stopped = client.request_shutdown(ShutdownChoice::Wait).wait().await;
                    stopped.map_err(|error| error.to_string())?;
                    finish.send(()).map_err(|error| error.to_string())?;
                    let joined = cx
                        .background_spawn(async move {
                            owner
                                .join()
                                .map_err(|_| "the host owner panicked".to_string())?
                        })
                        .await?;
                    act(handle, cx, |window, _| window.remove_window())?;
                    Ok::<_, String>(json!({
                        "steps": steps, "window": facts,
                        "engine_host_joined_off_foreground": joined != foreground,
                    }))
                }
                .await;
                *captured.borrow_mut() = Some(result);
                cx.update(|cx| cx.quit());
            }));
        });
    let mut value = observation
        .take()
        .ok_or("the event loop returned without a record")??;
    value["event_loop_returned"] = json!(true);
    write_new(&output, &value)
}

// ---------------------------------------------------------------------------
// The parent: launches, judges and records.
// ---------------------------------------------------------------------------

/// Nearest-rank p95 and the verdict. Anything but the exact number of real
/// samples is refused, and only a release build is ever judged.
fn timing(samples: &[Option<f64>], wanted: usize, budget_ms: f64, build: &Value) -> Value {
    let rank = (95 * wanted).div_ceil(100);
    let mut sorted: Vec<f64> = samples
        .iter()
        .flatten()
        .copied()
        .filter(|sample| sample.is_finite() && *sample > 0.)
        .collect();
    sorted.sort_by(f64::total_cmp);
    let complete = samples.len() == wanted && sorted.len() == wanted;
    let p95 = complete.then(|| sorted[rank - 1]);
    let verdict = match p95 {
        None => format!(
            "refused: {} usable of {} samples, exactly {wanted} are required",
            sorted.len(),
            samples.len()
        ),
        Some(_) if !is_release(build) => {
            "unjudged: only a release build gets a timing verdict".to_string()
        }
        Some(p95) if p95 <= budget_ms => "within budget for this sample".to_string(),
        Some(_) => "over budget for this sample".to_string(),
    };
    json!({
        "samples_ms": samples, "required_samples": wanted,
        "percentile": "nearest rank, ceil(0.95 x N)", "rank": rank,
        "p95_ms": p95, "min_ms": sorted.first(), "max_ms": sorted.last(),
        "budget_ms": budget_ms, "verdict": verdict,
    })
}

/// The rows a drawn frame reports, if they are the first rows of `answer`
/// and as many as a populated list draws.
fn drawn_rows_failure(drawn: &Value, answer: &[String]) -> Option<String> {
    let rows: Vec<&str> = drawn["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if rows.len() < answer.len().min(MIN_DRAWN_ROWS) || rows.len() > answer.len() {
        return Some(format!(
            "{} rows drawn for an answer of {}",
            rows.len(),
            answer.len()
        ));
    }
    rows.iter()
        .zip(answer)
        .any(|(row, wanted)| row != wanted)
        .then(|| "the drawn rows are not the engine's first rows".into())
}

/// Judge one startup signal against the parent's own oracle.
fn signal_failures(signal: &Value, agents: &[String]) -> Vec<String> {
    let drawn = &signal["drawn"];
    let count = agents.len();
    let mut failed = Vec::new();
    if signal["status"] != "CURRENT" {
        failed.push(format!("the checkout is {}, not CURRENT", signal["status"]));
    }
    if drawn["tab"] != format!("Agents: {count}, CURRENT") {
        failed.push(format!("the drawn Agents tab says {}", drawn["tab"]));
    }
    let list = drawn["list"].as_str().unwrap_or_default();
    if !list.starts_with(&format!("Agents entries, {count} shown. ")) || drawn["updating"] != false
    {
        failed.push(format!("the drawn list says {list:?}"));
    }
    failed.extend(drawn_rows_failure(drawn, agents));
    failed
}

/// Judge one search sample against the parent's own oracle.
fn sample_failures(sample: &Value, entry: &Entry, answer: &[String]) -> Vec<String> {
    let (drawn, state) = (&sample["drawn"], &sample["state"]);
    let mut failed = Vec::new();
    let mut expect = |what: &str, ok: bool| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    let choice = |chosen: &Option<String>, prefix: &str, all: &str| {
        format!("{prefix}: {}", chosen.as_deref().unwrap_or(all))
    };
    expect(
        "the drawn field does not hold this entry's text",
        drawn["search"] == entry.text.as_str(),
    );
    expect(
        "the drawn filters are not this entry's",
        drawn["provider"] == choice(&entry.provider, "Provider", "All providers")
            && drawn["harness"] == choice(&entry.harness, "Harness", "All harnesses"),
    );
    expect(
        "the drawn frame was still waiting for a search",
        drawn["updating"] == false && state["pending"] == false,
    );
    expect(
        "the window was active during the sample",
        sample["window_active"] == false,
    );
    expect(
        "the list state is not this entry's",
        state["text"] == entry.text.as_str()
            && state["provider"] == json!(entry.provider)
            && state["harness"] == json!(entry.harness),
    );
    expect(
        "the list state is not the oracle's whole answer",
        state["count"] == answer.len() && state["rows_sha256"] == rows_digest(answer),
    );
    let shown = if answer.is_empty() {
        drawn["empty"].as_str().is_some_and(|text| {
            text.starts_with("NO MATCH: ") && text.contains(&format!("\"{}\"", entry.text))
        })
    } else {
        drawn["list"].as_str().is_some_and(|text| {
            text.starts_with(&format!("Agents entries, {} shown. ", answer.len()))
        })
    };
    expect("the drawn frame does not state the answer's count", shown);
    let time = |key: &str| sample[key].as_f64().filter(|time| *time >= 0.);
    expect(
        "the sample's times are impossible",
        time("latency_ms").is_some_and(|latency| {
            time("late_by_at_most_ms").is_some_and(|late| latency > 0. && late <= latency)
        }),
    );
    failed.extend(drawn_rows_failure(drawn, answer));
    failed
}

/// Every sample, its order and its pace.
fn search_failures(samples: &[Value], entries: &[Entry], answers: &[Vec<String>]) -> Vec<String> {
    let mut failed = Vec::new();
    if samples.len() != entries.len() {
        failed.push(format!(
            "{} samples for {} corpus entries",
            samples.len(),
            entries.len()
        ));
    }
    for (index, ((sample, entry), answer)) in samples.iter().zip(entries).zip(answers).enumerate() {
        if sample["index"] != index {
            failed.push(format!("sample {index} is out of order"));
        }
        for failure in sample_failures(sample, entry, answer) {
            failed.push(format!("sample {index} ({}): {failure}", entry.kind));
        }
    }
    let gaps = gaps(samples, "submitted_at_ms");
    // An unreadable time gives NaN, which must fail too.
    if !gaps.iter().all(|gap| *gap >= ms(PACE)) {
        failed.push("two queries were submitted less than 1 s apart".into());
    }
    if is_release(&build_profile()) && gaps.iter().any(|gap| *gap > ms(PACE) + PACE_SLACK_MS) {
        failed.push("the pace of one query per second was not held".into());
    }
    failed
}

/// Time between consecutive samples, by the first or the final input event.
fn gaps(samples: &[Value], event: &str) -> Vec<f64> {
    let at = |sample: &Value| sample[event].as_f64().unwrap_or(f64::NAN);
    samples
        .windows(2)
        .map(|pair| at(&pair[1]) - at(&pair[0]))
        .collect()
}

/// What a child's window record must hold, whatever was measured.
fn window_failures(child: &Value, backend: &str) -> Vec<String> {
    let window = &child["window"];
    let mut failed = Vec::new();
    for (what, ok) in [
        (
            "the requested backend",
            window["observed_backend"] == backend,
        ),
        (
            "a painted scene",
            window["painted_quads"].as_u64() > Some(0),
        ),
        ("a reported GPU", window["gpu"]["device"].is_string()),
        // The limits say the window is not activated: an active one could
        // take a person's input during the measurement.
        (
            "a window that was not active",
            window["window_active"] == false,
        ),
        (
            "an engine host joined off the foreground",
            child["engine_host_joined_off_foreground"] == true,
        ),
        (
            "an event loop that returned",
            child["event_loop_returned"] == true,
        ),
    ] {
        if !ok {
            failed.push(format!("the child record does not show {what}"));
        }
    }
    failed
}

/// Wait for a child this process started; kill only that child on timeout.
fn reap(
    child: &mut Child,
    started: Instant,
    bound: Duration,
) -> Result<(ExitStatus, bool), String> {
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok((status, false));
        }
        if started.elapsed() >= bound {
            child.kill().map_err(|e| e.to_string())?;
            return Ok((child.wait().map_err(|e| e.to_string())?, true));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

struct Run<'a> {
    scenario: &'a str,
    root: &'a Path,
    oracle: &'a Path,
    log: &'a File,
}

impl Run<'_> {
    /// Launch one child. The signal's time is taken where the parent reads it.
    fn launch(&self, record: &Path, bound: Duration) -> Result<Value, String> {
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut command = Command::new(executable);
        command
            .arg("--performance-child")
            .arg(self.scenario)
            .args([self.root, self.oracle, record])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(self.log.try_clone().map_err(|e| e.to_string())?);
        let started = Instant::now();
        let mut child = command
            .spawn()
            .map_err(|e| format!("Cannot launch the timed child: {e}"))?;
        let stdout = child.stdout.take().ok_or("no child stdout")?;
        let reader = thread::spawn(move || {
            let mut signals = Vec::new();
            for line in BufReader::new(stdout).lines() {
                let read = Instant::now();
                let Ok(line) = line else { break };
                if let Some(signal) = line.strip_prefix(READY) {
                    signals.push((read, signal.to_string()));
                }
            }
            signals
        });
        let (status, timed_out) = reap(&mut child, started, bound)?;
        let signals = reader.join().map_err(|_| "the pipe reader panicked")?;
        let signal = match signals.as_slice() {
            [(read, signal)] => json!({
                "sample_ms": ms(read.duration_since(started)),
                "signal": serde_json::from_str::<Value>(signal).unwrap_or(Value::Null),
            }),
            _ => json!({ "sample_ms": null, "signal": null }),
        };
        let observed = fs::read(record)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let _ = fs::remove_file(record);
        Ok(json!({
            "sample_ms": signal["sample_ms"], "signal": signal["signal"],
            "signals": signals.len(), "exit_code": status.code(), "timed_out": timed_out,
            "whole_run_ms": ms(started.elapsed()), "child": observed,
        }))
    }
}

/// Failures of one launch, startup or search.
fn launch_failures(launch: &Value, backend: &str) -> Vec<String> {
    let mut failed = Vec::new();
    if launch["timed_out"] != false || launch["exit_code"] != 0 {
        failed.push(format!(
            "the child ended with exit code {} (timed out: {})",
            launch["exit_code"], launch["timed_out"]
        ));
    }
    failed.extend(window_failures(&launch["child"], backend));
    failed
}

/// What a scenario found, before the report block is added.
struct Findings {
    observation: Value,
    timing: Option<Value>,
    gpu: Value,
    failed: Vec<String>,
}

fn startup(run: &Run, backend: &str, temp: &Path, agents: &[String]) -> Result<Findings, String> {
    let mut failed = Vec::new();
    let mut warm_ups = Vec::new();
    let mut launches = Vec::new();
    for index in 0..STARTUP_WARMUPS + STARTUP_SAMPLES {
        let launch = run.launch(&temp.join(format!("launch-{index}.json")), LAUNCH_BOUND)?;
        let warm = index < STARTUP_WARMUPS;
        let name = if warm {
            format!("warm-up {index}")
        } else {
            format!("sample {}", index - STARTUP_WARMUPS)
        };
        let mut failures = launch_failures(&launch, backend);
        if launch["signals"] != 1 {
            failures.push(format!("{} ready signals, not 1", launch["signals"]));
        }
        failures.extend(signal_failures(&launch["signal"], agents));
        if launch["child"]["steps"]["row_click_selected_it"] != true {
            failures.push("the signalled window did not take an interaction".into());
        }
        failed.extend(failures.iter().map(|failure| format!("{name}: {failure}")));
        if warm { &mut warm_ups } else { &mut launches }.push(launch);
    }
    let gpu = launches[0]["child"]["window"]["gpu"].clone();
    if launches
        .iter()
        .any(|launch| launch["child"]["window"]["gpu"] != gpu)
    {
        failed.push("the samples did not all run on one GPU".into());
    }
    let samples: Vec<_> = launches.iter().map(|l| l["sample_ms"].as_f64()).collect();
    let timing = timing(
        &samples,
        STARTUP_SAMPLES,
        STARTUP_BUDGET_MS,
        &build_profile(),
    );
    Ok(Findings {
        observation: json!({ "untimed_warm_ups": warm_ups, "launches": launches }),
        timing: Some(timing),
        gpu,
        failed,
    })
}

fn search(
    run: &Run,
    backend: &str,
    temp: &Path,
    entries: &[Entry],
    answers: &[Vec<String>],
) -> Result<Findings, String> {
    let summary: Vec<Value> = answers
        .iter()
        .map(|answer| {
            json!({
                "count": answer.len(), "sha256": rows_digest(answer),
                "first": answer.iter().take(FIRST_ROWS).collect::<Vec<_>>(),
            })
        })
        .collect();
    fs::write(run.oracle, json!(summary).to_string()).map_err(|e| e.to_string())?;
    let launch = run.launch(&temp.join("search.json"), SEARCH_BOUND)?;
    let mut failed = launch_failures(&launch, backend);
    let samples = launch["child"]["steps"]["samples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    failed.extend(search_failures(&samples, entries, answers));
    let latencies: Vec<_> = samples.iter().map(|s| s["latency_ms"].as_f64()).collect();
    let mut timing = timing(
        &latencies,
        SEARCH_SAMPLES,
        SEARCH_BUDGET_MS,
        &build_profile(),
    );
    // Only the pace is judged; the final events' gaps are there to be read.
    for (name, event) in [
        ("pace_gap", "submitted_at_ms"),
        ("final_event_gap", "dispatched_at_ms"),
    ] {
        let gaps = gaps(&samples, event);
        timing[format!("{name}_min_ms")] = json!(gaps.iter().copied().reduce(f64::min));
        timing[format!("{name}_max_ms")] = json!(gaps.iter().copied().reduce(f64::max));
    }
    Ok(Findings {
        gpu: launch["child"]["window"]["gpu"].clone(),
        observation: launch,
        timing: Some(timing),
        failed,
    })
}

/// Tampered inputs that each judge must refuse, checked in every fixture run
/// so a judge that stopped refusing is noticed without a mutant.
fn negative_controls(
    root: &Path,
    entries: &[Entry],
    answers: &[Vec<String>],
    report: &Value,
) -> Result<Value, String> {
    let release = json!({ "debug_assertions": false, "profile_directory": "release" });
    let debug = json!({ "debug_assertions": true, "profile_directory": "debug" });
    let refused = |samples: &[Option<f64>], wanted: usize| {
        let judged = timing(samples, wanted, 1e9, &release);
        judged["p95_ms"].is_null()
            && judged["verdict"]
                .as_str()
                .is_some_and(|verdict| verdict.starts_with("refused"))
    };
    let mut excluded = vec![Some(1.); STARTUP_SAMPLES];
    excluded[7] = None;

    // One byte of a generated file, then the original again.
    let agents = root.join("catalog").join("agents.json");
    let original = fs::read(&agents).map_err(|e| e.to_string())?;
    let mut changed = original.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 1;
    fs::write(&agents, &changed).map_err(|e| e.to_string())?;
    let changed_byte = verify_fixture(root, HASHES).is_err();
    fs::write(&agents, &original).map_err(|e| e.to_string())?;
    verify_fixture(root, HASHES)?;
    let mut counts: Value = serde_json::from_str(HASHES).map_err(|e| e.to_string())?;
    counts["counts"]["agents"] = json!(generator::AGENTS - 1);

    let mut no_ram = report.clone();
    no_ram
        .as_object_mut()
        .ok_or("the report is not an object")?
        .remove("ram_bytes");

    // A frame that shows an exact ID's answer, then the same rows under the
    // query one character earlier, and the same rows while still waiting.
    let (entry, answer) = (&entries[0], &answers[0]);
    let frame = |text: &str, waiting: bool| {
        json!({
            "latency_ms": 1., "late_by_at_most_ms": 1., "window_active": false,
            "drawn": {
                "search": text, "provider": "Provider: All providers",
                "harness": "Harness: All harnesses", "updating": waiting,
                "list": format!("Agents entries, {} shown. Arrow", answer.len()),
                "rows": answer.iter().take(FIRST_ROWS).collect::<Vec<_>>(),
            },
            "state": {
                "text": entry.text, "provider": null, "harness": null, "pending": waiting,
                "count": answer.len(), "rows_sha256": rows_digest(answer),
            },
        })
    };
    let shorter = &entry.text[..entry.text.len() - 1];
    let accepted = sample_failures(&frame(&entry.text, false), entry, answer);
    if !accepted.is_empty() {
        return Err(format!(
            "the search judge refuses a good frame: {accepted:?}"
        ));
    }
    let mut active = frame(&entry.text, false);
    active["window_active"] = json!(true);
    let early = json!({ "status": "CURRENT", "drawn": {
        "tab": "Agents: 5000, CURRENT", "list": null, "updating": false, "rows": [],
    }});
    Ok(json!({
        "changed_byte": changed_byte,
        "changed_count": verify_fixture(root, &counts.to_string()).is_err(),
        "report_without_ram": !report_gaps(&no_ram, false).is_empty(),
        "debug_build_judged": timing(&[Some(1.); STARTUP_SAMPLES], STARTUP_SAMPLES, 1e9, &debug)
            ["verdict"].as_str().is_some_and(|verdict| verdict.starts_with("unjudged")),
        "nineteen_launches": refused(&[Some(1.); 19], STARTUP_SAMPLES),
        "ninety_nine_queries": refused(&[Some(1.); 99], SEARCH_SAMPLES),
        "excluded_sample": refused(&excluded, STARTUP_SAMPLES),
        "previous_query_rows":
            !sample_failures(&frame(shorter, false), entry, answer).is_empty(),
        "rows_while_waiting":
            !sample_failures(&frame(&entry.text, true), entry, answer).is_empty(),
        "active_window": !sample_failures(&active, entry, answer).is_empty(),
        "signal_before_rows": !signal_failures(&early, &vec!["x".into(); 5_000]).is_empty(),
    }))
}

fn unsupported(backend: &str) -> String {
    format!(
        "performance is not implemented on the {backend} target: it runs only with --backend \
         windows on Windows x64 MSVC; Linux and macOS performance remain UNVERIFIED (R14.6)"
    )
}

fn text(value: OsString) -> Result<String, String> {
    value
        .into_string()
        .map_err(|_| "Non-UTF8 option value".into())
}

/// Everything a scenario needs, prepared and checked before any timing.
fn measure(scenario: &str, backend: &str, log: &File) -> Result<(Findings, Value), String> {
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let root = temp.path().join("checkout");
    fs::create_dir(&root).map_err(|e| e.to_string())?;
    generator::write(&root).map_err(|e| e.to_string())?;
    let fixture = verify_fixture(&root, HASHES)?;
    let mut oracle = Oracle::load(&root)?;
    let loaded = check_loaded(&*oracle.snapshot()?)?;
    let entries = corpus_entries(CORPUS)?;
    let answers = entries
        .iter()
        .map(|entry| oracle.agents(entry))
        .collect::<Result<Vec<_>, _>>()?;
    check_corpus(&entries, &answers, &*oracle.snapshot()?)?;
    let run = Run {
        scenario,
        root: &root,
        oracle: &temp.path().join("oracle.json"),
        log,
    };
    let mut findings = match scenario {
        "startup" => {
            let agents = oracle.agents(&Entry {
                text: String::new(),
                kind: String::new(),
                provider: None,
                harness: None,
            })?;
            startup(&run, backend, temp.path(), &agents)?
        }
        "search" => search(&run, backend, temp.path(), &entries, &answers)?,
        _ => {
            let not_seen = json!("not observed: this scenario opens no window");
            let block = report(backend, "no timing", &fixture, not_seen.clone())?;
            let controls = negative_controls(&root, &entries, &answers, &block)?;
            let failed = controls
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, refused)| **refused != true)
                .map(|(name, _)| format!("the {name} control was accepted"))
                .collect();
            Findings {
                observation: json!({
                    "loaded": loaded, "negative_controls_refused": controls,
                    "corpus_entries": entries.len(),
                    "corpus_matches": answers.iter().map(Vec::len).collect::<Vec<_>>(),
                }),
                timing: None,
                gpu: not_seen,
                failed,
            }
        }
    };
    // The measured checkout is still the committed one.
    if let Err(error) = verify_fixture(&root, HASHES) {
        findings.failed.push(format!("after the run: {error}"));
    }
    let method = match scenario {
        "startup" => STARTUP_METHOD,
        "search" => SEARCH_METHOD,
        _ => "no timing",
    };
    let block = report(backend, method, &fixture, findings.gpu.clone())?;
    findings
        .failed
        .extend(report_gaps(&block, scenario != "fixture"));
    Ok((findings, block))
}

/// PASS, FAIL or UNJUDGED. A debug build can never reach PASS with a timing.
fn outcome(failed: &[String], timing: Option<&Value>) -> &'static str {
    if !failed.is_empty() {
        return "FAIL";
    }
    match timing.map(|timing| timing["verdict"].as_str().unwrap_or_default()) {
        None => "PASS",
        Some(verdict) if verdict.starts_with("within budget") => "PASS",
        Some(verdict) if verdict.starts_with("unjudged") => "UNJUDGED",
        Some(_) => "FAIL",
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(OsStr::new("--performance-child")) {
        let scenario = text(args.next().ok_or("Missing child scenario")?)?;
        let mut path = || args.next().map(PathBuf::from).ok_or("Missing child path");
        let (root, oracle, output) = (path()?, path()?, path()?);
        return child(scenario, root, oracle, output);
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
    match scenario.as_str() {
        "fixture" | "startup" | "search" => {}
        "navigation" => {
            return Err(
                "navigation (R14.5) is not implemented: scan and output pressure need the \
                 surfaces of tasks 6.5, 6.6 and 6.9, which do not exist yet"
                    .into(),
            );
        }
        _ => {
            return Err(
                "Unknown --scenario; choose fixture, startup or search (navigation, R14.5, is \
                 not implemented)"
                    .into(),
            );
        }
    }
    let backend = text(backend.ok_or("Missing --backend")?)?;
    if backend != "windows" || !compatible_host() {
        return Err(unsupported(&backend));
    }
    let directory = PathBuf::from(evidence.ok_or("Missing --evidence-dir")?);
    fs::create_dir_all(&directory).map_err(|error| format!("Evidence directory: {error}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let prefix = format!("{scenario}-{backend}-{}-{stamp}", std::process::id());
    let log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(format!("{prefix}.log")))
        .map_err(|e| e.to_string())?;
    let started = Instant::now();
    let (outcome, mut result) = match measure(&scenario, &backend, &log) {
        Ok((mut findings, block)) => {
            // A run with failed checks carries its numbers as data only.
            if let (false, Some(timing)) = (findings.failed.is_empty(), findings.timing.as_mut()) {
                timing["verdict"] = json!(format!(
                    "not judged: {} failed checks",
                    findings.failed.len()
                ));
            }
            (
                outcome(&findings.failed, findings.timing.as_ref()),
                json!({
                    "report": block, "timing": findings.timing,
                    "failed_checks": findings.failed, "observation": findings.observation,
                }),
            )
        }
        // A changed fixture ends here, before any launch.
        Err(error) => ("FAIL", json!({ "failed_checks": [error] })),
    };
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    result["scenario"] = json!(scenario);
    result["outcome"] = json!(outcome);
    result["elapsed_ms"] = json!(ms(started.elapsed()));
    result["binary_sha256"] = json!(file_digest(&executable)?);
    result["observed_at_unix_ns"] = json!(stamp);
    result["limits"] = json!(LIMITS);
    redact(&mut result, &secrets());
    write_new(&directory.join(format!("{prefix}.json")), &result)?;
    let failures = result["failed_checks"].as_array().map_or(0, Vec::len);
    println!("performance {scenario}: {outcome}; {failures} failed checks");
    if let Some(verdict) = result["timing"]["verdict"].as_str() {
        println!("  p95 {} ms, {verdict}", result["timing"]["p95_ms"]);
    }
    let failed = result["failed_checks"].as_array().into_iter().flatten();
    for failure in failed.filter_map(Value::as_str).take(5) {
        println!("  {failure}");
    }
    match outcome {
        "PASS" => Ok(()),
        "UNJUDGED" => Err("a debug build never gets a timing verdict; use --release".into()),
        _ => Err("the scenario failed; inspect the selected evidence directory".into()),
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("performance: {error}");
        std::process::exit(1);
    }
}
