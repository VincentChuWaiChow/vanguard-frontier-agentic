//! Standalone std-only controlled helper, compiled into a test-owned directory.
//! Not a Cargo target. Finite descendants only; no OS cleanup acceptance. The
//! `output-descendant` mode alone leaves its descendant unjoined, on purpose.

// deny, not forbid: `job_modes::disinherit_output` alone needs one Win32 call
// (std's `CommandExt::inherit_handles` is nightly-only) and opts in locally.
#![deny(unsafe_code)]

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

fn tree_record(record: String) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(format!("{record}\n").as_bytes())
        .and_then(|_| stdout.flush())
        .map_err(|error| error.to_string())
}

fn finite_tree(depth: u8, code: u8) -> Result<u8, String> {
    let pid = std::process::id();
    tree_record(format!(
        "{{\"event\":\"started\",\"pid\":{pid},\"depth\":{depth}}}"
    ))?;
    if depth > 0 {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let mut child = Command::new(executable)
            .args(["tree".to_owned(), (depth - 1).to_string(), code.to_string()])
            .stdin(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        let child_pid = child.id();
        // A failed observer must not drop an un-waited Child. These children
        // are finite and cannot wait for input; join even if stdout is closed.
        let spawned = tree_record(format!(
            "{{\"event\":\"spawned\",\"pid\":{pid},\"depth\":{depth},\"child\":{child_pid}}}"
        ));
        let status = child.wait().map_err(|error| error.to_string())?;
        spawned?;
        let observed = status.code().ok_or("child did not exit normally")?;
        tree_record(format!(
            "{{\"event\":\"joined\",\"pid\":{pid},\"depth\":{depth},\"child\":{child_pid},\"code\":{observed}}}"
        ))?;
        if observed != i32::from(code) {
            return Err("unexpected child exit".into());
        }
    }
    tree_record(format!(
        "{{\"event\":\"exiting\",\"pid\":{pid},\"depth\":{depth},\"code\":{code}}}"
    ))?;
    Ok(code)
}

fn quote(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                use std::fmt::Write;
                write!(output, "\\u{:04x}", character as u32).unwrap();
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn text(value: &OsString) -> Result<&str, String> {
    value
        .to_str()
        .ok_or_else(|| "unrepresentable helper input".into())
}

// Bounded, finite output pressure fixtures. Existing process/tree modes below
// remain unchanged; only `output-descendant` spawns a (finite) descendant.
fn output_size(value: &OsString, max: usize) -> Result<usize, String> {
    let count = text(value)?
        .parse::<usize>()
        .map_err(|_| "invalid output size")?;
    if count == 0 || count > max {
        return Err("output size outside finite limit".into());
    }
    Ok(count)
}

fn output_blocks(mut stream: impl Write, count: usize, lines: bool) -> io::Result<()> {
    let mut block = [b'x'; 4096];
    if lines {
        block[4095] = b'\n';
    }
    for _ in 0..count / block.len() {
        stream.write_all(&block)?;
    }
    stream.write_all(&block[..count % block.len()])?;
    stream.flush()
}

fn output_export(mode: &str) -> Result<u8, String> {
    if !["valid", "overflow", "invalid", "hostile", "wire-overflow"].contains(&mode) {
        return Err("invalid export fixture mode".into());
    }
    io::stderr()
        .write_all(b"export fixture\n")
        .map_err(|e| e.to_string())?;
    let pressure = std::thread::spawn(|| output_blocks(io::stderr().lock(), 1024 * 1024, true));
    let result = (|| -> io::Result<()> {
        let mut out = io::stdout().lock();
        let digest = "a".repeat(64);
        let hash = "b".repeat(64);
        let count = if mode == "wire-overflow" { 200 } else { 1 };
        writeln!(out, "{{\"type\":\"apply-start\",\"protocol\":\"vfa-export/1\",\"plan_digest\":\"{digest}\",\"seq\":1,\"file_count\":{count}}}")?;
        for index in 0..count {
            let path = if index == 0 {
                "result.txt".into()
            } else {
                format!("f{index}")
            };
            let record = format!("{{\"type\":\"file-outcome\",\"protocol\":\"vfa-export/1\",\"plan_digest\":\"{digest}\",\"seq\":{},\"file_index\":{index},\"path\":\"{path}\",\"status\":\"WRITTEN\",\"final\":{{\"sha256\":\"{hash}\",\"size\":7,\"mode\":420}}}}", index + 2);
            out.write_all(record.as_bytes())?;
            if mode == "wire-overflow" {
                let spaces = [b' '; 4096];
                let padding = 65535 - record.len();
                for _ in 0..padding / spaces.len() {
                    out.write_all(&spaces)?;
                }
                out.write_all(&spaces[..padding % spaces.len()])?;
            }
            out.write_all(b"\n")?;
        }
        match mode {
            "overflow" => output_blocks(&mut out, 131072, false)?,
            "invalid" => out.write_all(b"not-json\n")?,
            "hostile" => {
                out.write_all(b"{\"type\":\"apply-summary\",\"")?;
                for _ in 0..10000 { out.write_all(b"\\u007f")?; }
                out.write_all(b"\":0}\n")?;
            }
            "valid" => writeln!(out, "{{\"type\":\"apply-summary\",\"protocol\":\"vfa-export/1\",\"plan_digest\":\"{digest}\",\"seq\":3,\"status\":\"SUCCEEDED\",\"planned\":1,\"written\":1,\"failed_index\":null,\"unattempted\":0,\"uncertain\":false,\"code\":null}}")?,
            _ => {}
        }
        out.flush()
    })();
    let pressure = pressure.join().map_err(|_| "output writer panicked")?;
    result.and(pressure).map_err(|e| e.to_string())?;
    Ok(0)
}

fn valid_export(mut out: impl Write) -> io::Result<()> {
    let digest = "a".repeat(64);
    let hash = "b".repeat(64);
    writeln!(out, "{{\"type\":\"apply-start\",\"protocol\":\"vfa-export/1\",\"plan_digest\":\"{digest}\",\"seq\":1,\"file_count\":1}}")?;
    writeln!(out, "{{\"type\":\"file-outcome\",\"protocol\":\"vfa-export/1\",\"plan_digest\":\"{digest}\",\"seq\":2,\"file_index\":0,\"path\":\"result.txt\",\"status\":\"WRITTEN\",\"final\":{{\"sha256\":\"{hash}\",\"size\":7,\"mode\":420}}}}")?;
    writeln!(out, "{{\"type\":\"apply-summary\",\"protocol\":\"vfa-export/1\",\"plan_digest\":\"{digest}\",\"seq\":3,\"status\":\"SUCCEEDED\",\"planned\":1,\"written\":1,\"failed_index\":null,\"unattempted\":0,\"uncertain\":false,\"code\":null}}")?;
    out.flush()
}

fn millis(value: &OsString) -> Result<u64, String> {
    let millis = text(value)?
        .parse::<u64>()
        .map_err(|_| "invalid milliseconds")?;
    if millis > 60000 {
        return Err("duration outside finite limit".into());
    }
    Ok(millis)
}

// Holds the inherited pipes for at most `limit` ms. The heartbeat goes to
// stderr (never stdout, which may carry protocol records), so once every reader
// has closed, the next write fails and an abandoned holder exits early.
fn hold(limit: u64) -> Result<u8, String> {
    let start = Instant::now();
    let mut err = io::stderr();
    while start.elapsed() < Duration::from_millis(limit) {
        std::thread::sleep(Duration::from_millis(100));
        if err.write_all(b".").and_then(|_| err.flush()).is_err() {
            break;
        }
    }
    Ok(0)
}

// Waits until the test creates `name` in this process's cwd, polling every
// 10 ms; fails after `limit` ms, so an unreleased helper is always finite.
fn await_release(name: &str, limit: u64) -> Result<(), String> {
    let start = Instant::now();
    while !std::path::Path::new(name).exists() {
        if start.elapsed() >= Duration::from_millis(limit) {
            return Err(format!("{name} was never created"));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

// Root with no descendant that reports `waiting` on stdout, then exits 0 only
// once the test creates `release` in its cwd: it cannot finish on its own
// before the test decides, so a test can order events around it. Each run adds a
// line to `runs` there.
fn release(limit: u64) -> Result<u8, String> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("runs")
        .and_then(|mut runs| runs.write_all(b"run\n"))
        .map_err(|e| e.to_string())?;
    let mut out = io::stdout().lock();
    out.write_all(b"waiting\n")
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())?;
    await_release("release", limit)?;
    Ok(0)
}

// Root that starts an UNJOINED finite descendant inheriting stdout/stderr, then
// lives `root` ms. `own` moves the descendant into its own process group (Unix
// only), out of reach of a signal to the root's group.
fn descendant(arguments: &[OsString]) -> Result<u8, String> {
    let limit = millis(&arguments[1])?;
    let root = millis(&arguments[2])?;
    let own_group = match text(&arguments[3])? {
        "shared" => false,
        "own" => true,
        _ => return Err("invalid descendant group".into()),
    };
    let export = match text(&arguments[4])? {
        "text" => false,
        "export" => true,
        _ => return Err("invalid descendant output".into()),
    };
    if export {
        valid_export(io::stdout().lock()).map_err(|e| e.to_string())?;
    }
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command
        .args(["output-hold".to_owned(), limit.to_string()])
        .stdin(Stdio::null());
    #[cfg(unix)]
    if own_group {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(not(unix))]
    let _ = own_group;
    let spawned = command.spawn().map_err(|error| error.to_string())?;
    // Windows only: the descendant's pid, so a test can observe the Job Object
    // stop reach it. On stderr, never stdout, which may carry protocol records;
    // one write, so the holder's heartbeat dots can only precede or follow it.
    #[cfg(windows)]
    {
        let record = format!("descendant {}\n", spawned.id());
        let mut err = io::stderr().lock();
        err.write_all(record.as_bytes())
            .and_then(|_| err.flush())
            .map_err(|e| e.to_string())?;
    }
    // Deliberately not waited: dropping a std Child neither kills nor reaps it.
    drop(spawned);
    if !export {
        let mut out = io::stdout().lock();
        // The second record names this root, so a test can observe whether the
        // supervisor has reaped it.
        #[cfg(not(windows))]
        let root_record = format!("root {}\n", std::process::id());
        // Windows also reports this root's own stdout and stderr handle
        // values, so a test can duplicate them out of the live root.
        #[cfg(windows)]
        let root_record = {
            use std::os::windows::io::AsRawHandle;
            format!(
                "root {} stdout {} stderr {}\n",
                std::process::id(),
                out.as_raw_handle() as usize,
                io::stderr().as_raw_handle() as usize
            )
        };
        out.write_all(b"descendant-started\n")
            .and_then(|_| out.write_all(root_record.as_bytes()))
            .and_then(|_| out.flush())
            .map_err(|e| e.to_string())?;
    }
    std::thread::sleep(Duration::from_millis(root));
    Ok(0)
}

// Job Object fixtures. They only make sense where the engine owns a Job, so
// every other platform rejects them before any process starts.
#[cfg(windows)]
mod job_modes {
    use super::{await_release, hold, tree_record};
    use std::io::{self, BufRead};
    use std::process::{Command, Stdio};

    // Root of a three-level tree that exits FIRST: it reports the PIDs of a
    // live child and grandchild, then returns without waiting either one.
    pub fn job_tree(limit: u64) -> Result<u8, String> {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let mut child = Command::new(executable)
            .args(["job-child".to_owned(), limit.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| error.to_string())?;
        let child_pid = child.id();
        let grandchild = (|| -> Result<u32, String> {
            let stdout = child.stdout.take().ok_or("job child stdout missing")?;
            let mut line = String::new();
            io::BufReader::new(stdout)
                .read_line(&mut line)
                .map_err(|error| error.to_string())?;
            line.trim()
                .parse()
                .map_err(|_| "invalid grandchild pid".to_owned())
        })();
        let grandchild = match grandchild {
            Ok(pid) => pid,
            Err(error) => {
                // A failed observation must not leave a holder running unseen.
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };
        tree_record(format!(
            "{{\"root\":{},\"child\":{child_pid},\"grandchild\":{grandchild}}}",
            std::process::id()
        ))?;
        // Deliberately not waited: dropping a std Child neither kills nor
        // reaps it, so this root exits while both descendants still hold.
        drop(child);
        Ok(0)
    }

    // This root's stdout and stderr are the engine's pipes, inherited, so
    // they are inheritable here too, and std spawns every child with
    // bInheritHandles: even a child whose stdio is all null would hold them
    // open as stray handles. Clearing HANDLE_FLAG_INHERIT on both keeps them
    // out of every later child; this process can still write to them.
    #[allow(unsafe_code)]
    fn disinherit_output() -> Result<(), String> {
        use std::os::windows::io::AsRawHandle;
        const HANDLE_FLAG_INHERIT: u32 = 0x0000_0001;
        #[link(name = "kernel32")]
        extern "system" {
            fn SetHandleInformation(handle: *mut std::ffi::c_void, mask: u32, flags: u32) -> i32;
        }
        for handle in [io::stdout().as_raw_handle(), io::stderr().as_raw_handle()] {
            // SAFETY: SetHandleInformation only reads its plain arguments; the
            // handle is this process's own std handle, which stays open for
            // the whole process, and only its inherit flag is changed.
            if unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) } == 0 {
                return Err(io::Error::last_os_error().to_string());
            }
        }
        Ok(())
    }

    // Root that exits FIRST, on its own, leaving one held descendant that
    // does not hold the engine's output pipes (null stdio, and the root's own
    // pipe handles made non-inheritable first): the pipes reach EOF and the
    // root is reaped while the descendant is alive. The root reports both
    // PIDs, then exits only once the test creates `job-orphan-release` in its
    // cwd, so the test can open both processes first; an unreleased root
    // fails after `limit` ms.
    pub fn job_orphan(limit: u64) -> Result<u8, String> {
        disinherit_output()?;
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let descendant = Command::new(executable)
            .args(["output-hold".to_owned(), limit.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        tree_record(format!(
            "{{\"root\":{},\"descendant\":{}}}",
            std::process::id(),
            descendant.id()
        ))?;
        // Deliberately not waited: dropping a std Child neither kills nor
        // reaps it, so this root exits while the descendant still holds.
        drop(descendant);
        await_release("job-orphan-release", limit)?;
        Ok(0)
    }

    // Internal middle level of `job-tree`: reports its own held child's PID.
    pub fn job_child(limit: u64) -> Result<u8, String> {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let grandchild = Command::new(executable)
            .args(["output-hold".to_owned(), limit.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        tree_record(grandchild.id().to_string())?;
        drop(grandchild);
        hold(limit)
    }

    // Attempts to leave the Job. std-only, so the flag has no named binding:
    // 0x01000000 is CREATE_BREAKAWAY_FROM_JOB (Win32 process creation flags).
    pub fn breakaway(limit: u64) -> Result<u8, String> {
        use std::os::windows::process::CommandExt;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let attempt = Command::new(executable)
            .args(["output-hold".to_owned(), limit.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_BREAKAWAY_FROM_JOB)
            .spawn();
        // `root` is this process, so a test can tie the outcome to the engine
        // job's membership rather than to an ambient job around the test.
        let root = std::process::id();
        let record = match attempt {
            Ok(escaped) => {
                let pid = escaped.id();
                drop(escaped);
                format!("{{\"breakaway\":\"spawned\",\"root\":{root},\"pid\":{pid}}}")
            }
            Err(error) => format!(
                "{{\"breakaway\":\"denied\",\"root\":{root},\"code\":{}}}",
                error.raw_os_error().unwrap_or(-1)
            ),
        };
        tree_record(record)?;
        hold(limit)
    }
}

#[cfg(not(windows))]
mod job_modes {
    pub fn job_tree(_: u64) -> Result<u8, String> {
        Err("windows-only helper mode".into())
    }
    pub fn job_orphan(_: u64) -> Result<u8, String> {
        Err("windows-only helper mode".into())
    }
    pub fn job_child(_: u64) -> Result<u8, String> {
        Err("windows-only helper mode".into())
    }
    pub fn breakaway(_: u64) -> Result<u8, String> {
        Err("windows-only helper mode".into())
    }
}

fn redaction_case(case: &str) -> Result<u8, String> {
    let mut out = io::stdout().lock();
    match case {
        // The raw line fits the 4 KiB prefix; at EOF the unresolved token
        // prefix becomes a marker that overflows the safe projection.
        "eof-marker" => {
            out.write_all(&[b' '; 4080]).map_err(|e| e.to_string())?;
            out.write_all(concat!("sk", "-abc").as_bytes())
                .map_err(|e| e.to_string())?;
        }
        // The raw line exceeds the prefix; its projection is five bytes.
        "escapes" => {
            for _ in 0..1500 {
                out.write_all(b"\x1b[0m").map_err(|e| e.to_string())?;
            }
            out.write_all(b"hello\n").map_err(|e| e.to_string())?;
        }
        _ => return Err("invalid redaction case".into()),
    }
    out.flush().map_err(|e| e.to_string())?;
    Ok(0)
}

fn run() -> Result<u8, String> {
    let mut arguments: Vec<_> = std::env::args_os().skip(1).collect();
    // Started in Node's place for an export preview, the helper is given the
    // exporter's path and flag before its own mode.
    if arguments.get(1).is_some_and(|flag| flag == "--plan-json") {
        arguments.drain(..2);
    }
    let mode = arguments.first().ok_or("missing helper mode")?;
    match text(mode)? {
        "output-dual" if arguments.len() == 3 => {
            let count = output_size(&arguments[1], 64 * 1024 * 1024)?;
            let lines = match text(&arguments[2])? {
                "lines" => true,
                "plain" => false,
                _ => return Err("invalid output shape".into()),
            };
            let out = std::thread::spawn(move || output_blocks(io::stdout().lock(), count, lines));
            let err = std::thread::spawn(move || output_blocks(io::stderr().lock(), count, lines));
            let out = out.join().map_err(|_| "stdout writer panicked")?;
            let err = err.join().map_err(|_| "stderr writer panicked")?;
            out.and(err).map_err(|e| e.to_string())?;
            Ok(0)
        }
        "output-empty" if arguments.len() == 2 => {
            let count = output_size(&arguments[1], 100000)?;
            let mut out = io::stdout().lock();
            for _ in 0..count {
                out.write_all(b"\n").map_err(|e| e.to_string())?;
            }
            Ok(0)
        }
        "output-unicode" if arguments.len() == 1 => {
            let mut out = io::stdout().lock();
            out.write_all("hello Ω ".as_bytes())
                .map_err(|e| e.to_string())?;
            for byte in "🦀\n".as_bytes() {
                out.write_all(&[*byte])
                    .and_then(|_| out.flush())
                    .map_err(|e| e.to_string())?;
            }
            out.write_all(b"x\xffy\n").map_err(|e| e.to_string())?;
            out.write_all(&[b'a'; 4094]).map_err(|e| e.to_string())?;
            out.write_all("🦀\n".as_bytes())
                .map_err(|e| e.to_string())?;
            Ok(0)
        }
        "output-pause" if arguments.len() == 2 => {
            let millis = output_size(&arguments[1], 2000)?;
            std::thread::sleep(std::time::Duration::from_millis(millis as u64));
            Ok(0)
        }
        "output-export" if arguments.len() == 2 => output_export(text(&arguments[1])?),
        "output-hold" if arguments.len() == 2 => hold(millis(&arguments[1])?),
        "output-release" if arguments.len() == 2 => release(millis(&arguments[1])?),
        "output-descendant" if arguments.len() == 5 => descendant(&arguments),
        "output-redaction" if arguments.len() == 2 => redaction_case(text(&arguments[1])?),
        "job-tree" if arguments.len() == 2 => job_modes::job_tree(millis(&arguments[1])?),
        "job-child" if arguments.len() == 2 => job_modes::job_child(millis(&arguments[1])?),
        "job-orphan" if arguments.len() == 2 => job_modes::job_orphan(millis(&arguments[1])?),
        "breakaway" if arguments.len() == 2 => job_modes::breakaway(millis(&arguments[1])?),
        "output-marker" if arguments.len() == 1 => {
            std::fs::write("must-not-launch", b"launched").map_err(|e| e.to_string())?;
            Ok(0)
        }
        "tree" if arguments.len() == 3 => {
            let depth: u8 = text(&arguments[1])?
                .parse()
                .map_err(|_| "invalid tree depth")?;
            if depth > 3 {
                return Err("tree depth exceeds three descendant edges".into());
            }
            let code: u8 = text(&arguments[2])?
                .parse()
                .map_err(|_| "invalid exit code")?;
            finite_tree(depth, code)
        }
        "snapshot" => {
            let argv = arguments
                .iter()
                .skip(1)
                .map(|value| text(value).map(quote))
                .collect::<Result<Vec<_>, _>>()?
                .join(",");
            let directory = std::env::current_dir().map_err(|error| error.to_string())?;
            let cwd = directory.to_str().ok_or("unrepresentable helper cwd")?;
            let mut environment = Vec::new();
            for key in ["VFA_VISIBLE", "PATH", "AWS_SECRET_ACCESS_KEY"] {
                let value = match std::env::var_os(key) {
                    Some(value) => quote(text(&value)?),
                    None => "null".into(),
                };
                environment.push(format!("{}:{value}", quote(key)));
            }
            println!(
                "{{\"arguments\":[{argv}],\"cwd\":{},\"environment\":{{{}}}}}",
                quote(cwd),
                environment.join(",")
            );
            Ok(0)
        }
        "streams" if arguments.len() == 1 => {
            println!("stdout-one");
            eprintln!("stderr-one");
            println!("stdout-two");
            eprintln!("stderr-two");
            Ok(0)
        }
        "exit" | "gate-exit" if arguments.len() == 2 => {
            let code: u8 = text(&arguments[1])?
                .parse()
                .map_err(|_| "invalid exit code")?;
            if text(mode)? == "gate-exit" {
                println!("READY");
                io::stdout().flush().map_err(|error| error.to_string())?;
                let mut release = [0u8; 1];
                io::stdin()
                    .read_exact(&mut release)
                    .map_err(|error| error.to_string())?;
                if release != [b'G'] {
                    return Err("invalid release byte".into());
                }
                println!("RELEASED");
                io::stdout().flush().map_err(|error| error.to_string())?;
            }
            Ok(code)
        }
        _ => Err("unknown helper mode/arguments".into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("controlled process helper: {error}");
            ExitCode::from(64)
        }
    }
}
