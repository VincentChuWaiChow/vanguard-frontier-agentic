//! Native process tests, using only explicitly selected temporary fixture roots.

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use vfa_engine::engine::profile::{ProfileError, ProfileOwner, ProfilePaths};

#[cfg(unix)]
use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};

const JOURNAL: &[u8] = b"nonterminal job belongs to live first session; do not recover";
const PREFERENCES: &[u8] = b"private preferences: unchanged";
const LOCK_CONTENT: &[u8] = b"stale PID is not ownership proof; never truncate this file";
const CHILD_MODE: &str = "VFA_PROFILE_OWNERSHIP_TEST_MODE";
const CHILD_ROOT: &str = "VFA_PROFILE_OWNERSHIP_TEST_ROOT";
const CHILD_CONTROL: &str = "VFA_PROFILE_OWNERSHIP_TEST_CONTROL";

fn fixture() -> (TempDir, PathBuf) {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture
        .path()
        .canonicalize()
        .unwrap()
        .join("profile Ω 空 spaces");
    (fixture, root)
}

fn prepared(root: &Path) -> ProfilePaths {
    let paths = ProfilePaths::resolve(Some(root)).unwrap();
    let owner = ProfileOwner::acquire(paths.clone()).unwrap();
    fs::write(owner.paths().journal(), JOURNAL).unwrap();
    fs::write(owner.paths().preferences(), PREFERENCES).unwrap();
    drop(owner);
    fs::write(paths.lock_file(), LOCK_CONTENT).unwrap();
    paths
}

fn child_command(root: &Path, mode: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "ownership_child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_MODE, mode)
        .env(CHILD_ROOT, root);
    command
}

fn child_succeeds(root: &Path, mode: &str) {
    let output = bounded_output(child_command(root, mode));
    assert!(
        output.status.success(),
        "child {mode} failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn bounded_output(mut command: Command) -> Output {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            let output = child.wait_with_output().unwrap();
            panic!(
                "profile child timed out: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

struct OwnerProcess {
    child: Child,
    control: PathBuf,
}

impl OwnerProcess {
    fn start(root: &Path, control: PathBuf) -> Self {
        let child = child_command(root, "hold")
            .env(CHILD_CONTROL, &control)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut process = Self { child, control };
        process.wait_for("owned");
        process
    }

    fn wait_for(&mut self, expected: &str) {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if fs::read_to_string(&self.control).ok().as_deref() == Some(expected) {
                return;
            }
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "owner exited early"
            );
            assert!(Instant::now() < deadline, "owner handshake timed out");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn release(&mut self) {
        let input = self.child.stdin.as_mut().unwrap();
        writeln!(input, "release").unwrap();
        input.flush().unwrap();
        self.wait_for("released");
        assert!(self.child.try_wait().unwrap().is_none());
    }

    fn finish(&mut self) {
        self.child.stdin.take();
        assert!(self.child.wait().unwrap().success());
    }
}

impl Drop for OwnerProcess {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn assert_data_unchanged(paths: &ProfilePaths) {
    assert_eq!(fs::read(paths.journal()).unwrap(), JOURNAL);
    assert_eq!(fs::read(paths.preferences()).unwrap(), PREFERENCES);
    assert!(!paths.root().join("recovered-by-second-instance").exists());
}

/// The lock's metadata and, on Windows, its native identity: std `Metadata`
/// has no stable Windows file identifier, so it is read through the engine's.
struct LockSnapshot {
    metadata: fs::Metadata,
    #[cfg(windows)]
    id: vfa_engine::fs_identity::WindowsFileId,
}

impl std::ops::Deref for LockSnapshot {
    type Target = fs::Metadata;
    fn deref(&self) -> &fs::Metadata {
        &self.metadata
    }
}

#[cfg(windows)]
fn lock_id(paths: &ProfilePaths) -> vfa_engine::fs_identity::WindowsFileId {
    use vfa_engine::fs_identity::{id_of_path_no_follow, NodeKind};
    id_of_path_no_follow(paths.lock_file(), NodeKind::File).unwrap()
}

fn lock_snapshot(paths: &ProfilePaths) -> LockSnapshot {
    LockSnapshot {
        metadata: fs::metadata(paths.lock_file()).unwrap(),
        #[cfg(windows)]
        id: lock_id(paths),
    }
}

fn assert_same_lock(paths: &ProfilePaths, before: &LockSnapshot) {
    let after = fs::symlink_metadata(paths.lock_file()).unwrap();
    assert_eq!(before.len(), after.len());
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    #[cfg(unix)]
    {
        assert_eq!(before.dev(), after.dev());
        assert_eq!(before.ino(), after.ino());
    }
    // Volume serial number and 128-bit file identifier, read no-follow.
    #[cfg(windows)]
    assert_eq!(lock_id(paths), before.id);
}

#[test]
fn canonical_private_paths_and_owner_are_native_and_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ProfileOwner>();
    let (_fixture, root) = fixture();
    let paths = ProfilePaths::resolve(Some(&root)).unwrap();
    assert_eq!(paths.root(), root.canonicalize().unwrap());
    assert_eq!(paths.journal(), paths.root().join("operations.sqlite"));
    assert_eq!(paths.preferences(), paths.root().join("preferences.json"));
    assert!(!paths.journal().exists());
    assert!(!paths.preferences().exists());
    assert!(
        !paths.lock_file().exists(),
        "directory creation is not ownership"
    );
    let alias = root.join("..").join(root.file_name().unwrap());
    let alias_paths = ProfilePaths::resolve(Some(&alias)).unwrap();
    assert_eq!(alias_paths, paths);
    let owner = ProfileOwner::acquire(paths.clone()).unwrap();
    assert_eq!(owner.paths(), &paths);
    assert!(matches!(
        ProfileOwner::acquire(alias_paths),
        Err(ProfileError::Busy { .. })
    ));
    #[cfg(unix)]
    {
        assert_eq!(fs::metadata(paths.root()).unwrap().mode() & 0o777, 0o700);
        assert_eq!(
            fs::metadata(paths.lock_file()).unwrap().mode() & 0o777,
            0o600
        );
        // SAFETY: geteuid has no preconditions or side effects.
        assert_eq!(fs::metadata(paths.root()).unwrap().uid(), unsafe {
            libc::geteuid()
        });
    }
}

#[test]
fn two_process_exclusion_and_normal_drop_preserve_owned_data() {
    let (fixture, root) = fixture();
    let paths = prepared(&root);
    let before = lock_snapshot(&paths);
    let mut first = OwnerProcess::start(&root, fixture.path().join("owner state"));
    let alias = root.join("..").join(root.file_name().unwrap());
    child_succeeds(&alias, "busy");
    assert_data_unchanged(&paths);
    assert_same_lock(&paths, &before);
    first.release();
    child_succeeds(&root, "available");
    assert_data_unchanged(&paths);
    assert_eq!(fs::read(paths.lock_file()).unwrap(), LOCK_CONTENT);
    assert_same_lock(&paths, &before);
    first.finish();
}

#[test]
fn forced_owner_death_releases_the_same_os_lock() {
    let (fixture, root) = fixture();
    let paths = prepared(&root);
    let before = lock_snapshot(&paths);
    let mut first = OwnerProcess::start(&root, fixture.path().join("owner state"));
    child_succeeds(&root, "busy");
    first.child.kill().unwrap();
    assert!(!first.child.wait().unwrap().success());
    child_succeeds(&root, "available");
    assert_data_unchanged(&paths);
    assert_eq!(fs::read(paths.lock_file()).unwrap(), LOCK_CONTENT);
    assert_same_lock(&paths, &before);
}

#[test]
fn invalid_roots_never_fallback_or_modify_existing_content() {
    let (fixture, root) = fixture();
    assert!(matches!(
        ProfilePaths::resolve(Some(Path::new("relative profile"))),
        Err(ProfileError::RelativeRoot(_))
    ));
    assert!(matches!(
        ProfilePaths::resolve(Some(Path::new(""))),
        Err(ProfileError::RelativeRoot(_))
    ));
    fs::write(&root, b"not a directory").unwrap();
    assert!(ProfilePaths::resolve(Some(&root)).is_err());
    assert!(ProfilePaths::resolve(Some(&root.join("child"))).is_err());
    assert_eq!(fs::read(&root).unwrap(), b"not a directory");
    assert_eq!(fs::read_dir(fixture.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn missing_roots_follow_ancestor_links_but_never_create_before_dotdot() {
    let (fixture, _) = fixture();
    let base = fixture.path().canonicalize().unwrap();
    fs::create_dir(base.join("real")).unwrap();
    symlink(base.join("real"), base.join("link")).unwrap();
    let paths = ProfilePaths::resolve(Some(&base.join("link/missing/profile"))).unwrap();
    assert_eq!(paths.root(), base.join("real/missing/profile"));
    for root in [
        base.join("new").join(".."),
        base.join("new").join("..").join("x"),
    ] {
        assert!(
            ProfilePaths::resolve(Some(&root)).is_err(),
            "{}",
            root.display()
        );
    }
    assert!(!base.join("new").exists() && !base.join("x").exists());
}

#[cfg(unix)]
#[test]
fn a_narrow_umask_still_creates_a_usable_private_profile() {
    let (_fixture, root) = fixture();
    let root = root.join("profile");
    child_succeeds(&root, "umask");
    child_succeeds(&root, "umask");
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(root.parent().unwrap()), 0o700);
    assert_eq!(mode(&root), 0o700);
    assert_eq!(mode(&root.join(".owner.lock")), 0o600);
    assert_eq!(mode(&root.join("operations.sqlite")), 0o600);
}

#[test]
fn nonregular_lock_is_rejected_without_deleting_it() {
    let (_fixture, root) = fixture();
    let paths = ProfilePaths::resolve(Some(&root)).unwrap();
    fs::create_dir(paths.lock_file()).unwrap();
    let sentinel = paths.lock_file().join("keep");
    fs::write(&sentinel, b"unchanged").unwrap();
    assert!(matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(ProfileError::UnsafeLock { .. })
    ));
    assert_eq!(fs::read(sentinel).unwrap(), b"unchanged");
    assert!(paths.lock_file().is_dir());
}

/// Windows: the owner's lock handle shares no delete access, so the lock path
/// cannot be renamed or deleted while it is owned, and the open-versus-named
/// identity check therefore has no window to observe from outside `acquire`.
/// That check itself is driven directly by the engine's unit test
/// `engine::profile::windows_tests`. Released, the same file can be replaced,
/// and the next owner takes the new one.
#[cfg(windows)]
#[test]
fn owned_lock_cannot_be_replaced_while_held() {
    let (_fixture, root) = fixture();
    let paths = ProfilePaths::resolve(Some(&root)).unwrap();
    let owner = ProfileOwner::acquire(paths.clone()).unwrap();
    let held = lock_snapshot(&paths);
    let moved = paths.root().join("moved.lock");
    assert!(fs::rename(paths.lock_file(), &moved).is_err());
    assert!(fs::remove_file(paths.lock_file()).is_err());
    assert_same_lock(&paths, &held);
    drop(owner);
    fs::rename(paths.lock_file(), &moved).unwrap();
    fs::write(paths.lock_file(), b"").unwrap();
    assert_ne!(lock_id(&paths), held.id);
    let owner = ProfileOwner::acquire(paths.clone()).unwrap();
    assert_ne!(lock_id(owner.paths()), held.id);
}

#[cfg(unix)]
#[test]
fn unsafe_unix_modes_symlinks_and_hardlinks_are_rejected_without_repairs() {
    let (fixture, root) = fixture();
    let parent_mode = fs::metadata(fixture.path()).unwrap().mode();
    let paths = ProfilePaths::resolve(Some(&root)).unwrap();
    for mode in [0o755, 0o500] {
        fs::set_permissions(&root, fs::Permissions::from_mode(mode)).unwrap();
        assert!(ProfilePaths::resolve(Some(&root)).is_err());
        assert_eq!(fs::metadata(&root).unwrap().mode() & 0o777, mode);
        assert!(!paths.lock_file().exists());
    }
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(fs::metadata(fixture.path()).unwrap().mode(), parent_mode);
    let root_alias = fixture.path().join("symlink profile");
    symlink(&root, &root_alias).unwrap();
    assert!(ProfilePaths::resolve(Some(&root_alias)).is_err());
    let target = fixture.path().join("foreign lock target");
    fs::write(&target, b"do not modify target").unwrap();
    symlink(&target, paths.lock_file()).unwrap();
    assert!(matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(ProfileError::UnsafeLock { .. })
    ));
    assert_eq!(fs::read(&target).unwrap(), b"do not modify target");
    assert!(fs::symlink_metadata(paths.lock_file())
        .unwrap()
        .file_type()
        .is_symlink());
    fs::remove_file(paths.lock_file()).unwrap(); // Fixture teardown, never an owned lock.
    fs::hard_link(&target, paths.lock_file()).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(ProfileError::UnsafeLock { .. })
    ));
    assert_eq!(fs::metadata(paths.lock_file()).unwrap().nlink(), 2);
    fs::remove_file(paths.lock_file()).unwrap();
    fs::write(paths.lock_file(), LOCK_CONTENT).unwrap();
    fs::set_permissions(paths.lock_file(), fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(ProfileError::UnsafeLock { .. })
    ));
    assert_eq!(
        fs::metadata(paths.lock_file()).unwrap().mode() & 0o777,
        0o644
    );
    assert_eq!(fs::read(paths.lock_file()).unwrap(), LOCK_CONTENT);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_discovery_uses_xdg_then_home_local_share_and_never_tmp() {
    let (fixture, root) = fixture();
    let base = fixture.path().canonicalize().unwrap();
    // Neither an absolute XDG_DATA_HOME nor an existing absolute HOME: refused,
    // and nothing is created (a missing HOME is not made).
    for home in [None, Some(""), Some("relative home"), Some("missing home")] {
        let mut command = child_command(&root, "discovery-error");
        command
            .env_remove("XDG_DATA_HOME")
            .env_remove("HOME")
            .env("TMPDIR", base.join("unused tmp"));
        match home {
            Some("missing home") => {
                command.env("HOME", base.join("missing home"));
            }
            Some(value) => {
                command.env("HOME", value);
            }
            None => {}
        }
        let output = bounded_output(command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read_dir(fixture.path()).unwrap().count(), 0);
    }
    // Another user's HOME (as under `sudo -E`) is refused before anything is
    // made in it. Only root can make such a directory, so other runs skip it.
    // SAFETY: geteuid has no preconditions or side effects.
    if unsafe { libc::geteuid() } == 0 {
        let foreign = base.join("foreign home");
        fs::create_dir(&foreign).unwrap();
        std::os::unix::fs::chown(&foreign, Some(65534), Some(65534)).unwrap();
        let mut command = child_command(&root, "discovery-error");
        command
            .env_remove("XDG_DATA_HOME")
            .env("HOME", &foreign)
            .env("TMPDIR", base.join("unused tmp"));
        let output = bounded_output(command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read_dir(&foreign).unwrap().count(), 0);
    }
    // An unset, empty or relative XDG_DATA_HOME is ignored: the XDG default.
    for (index, xdg) in [None, Some(""), Some("relative data")]
        .into_iter()
        .enumerate()
    {
        let home = base.join(format!("home {index} Ω"));
        fs::create_dir(&home).unwrap();
        let mut command = child_command(&root, "discovery-home");
        command
            .env_remove("XDG_DATA_HOME")
            .env("HOME", &home)
            .env("TMPDIR", base.join("unused tmp"));
        if let Some(value) = xdg {
            command.env("XDG_DATA_HOME", value);
        }
        let output = bounded_output(command);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(home
            .join(".local/share/vanguard-frontier-agentic/desktop")
            .is_dir());
    }
    // An absolute XDG_DATA_HOME wins over HOME.
    let unused_home = base.join("unused home");
    fs::create_dir(&unused_home).unwrap();
    let data = base.join("XDG private data Ω");
    let mut command = child_command(&root, "discovery-valid");
    command
        .env("XDG_DATA_HOME", &data)
        .env("HOME", &unused_home);
    let output = bounded_output(command);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(data.join("vanguard-frontier-agentic/desktop").is_dir());
    let mut command = child_command(&root, "explicit-override");
    command.env("XDG_DATA_HOME", "invalid relative");
    let output = bounded_output(command);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(root.is_dir());
    assert_eq!(fs::read_dir(&unused_home).unwrap().count(), 0);
    assert!(!base.join("unused tmp").exists());
}

/// The same integration test executable is the only child helper; no helper
/// binary or automatic real-user profile access is installed or published.
#[test]
fn ownership_child() {
    let Some(mode) = std::env::var_os(CHILD_MODE) else {
        return;
    };
    let root = PathBuf::from(std::env::var_os(CHILD_ROOT).unwrap());
    match mode.to_str().unwrap() {
        "discovery-error" => {
            assert!(ProfilePaths::resolve(None).is_err());
        }
        "discovery-home" => {
            let expected = PathBuf::from(std::env::var_os("HOME").unwrap())
                .join(".local/share/vanguard-frontier-agentic/desktop");
            let paths = ProfilePaths::resolve(None).unwrap();
            assert_eq!(paths.root(), expected.canonicalize().unwrap());
        }
        "discovery-valid" => {
            let expected = PathBuf::from(std::env::var_os("XDG_DATA_HOME").unwrap())
                .join("vanguard-frontier-agentic/desktop");
            let paths = ProfilePaths::resolve(None).unwrap();
            assert_eq!(paths.root(), expected.canonicalize().unwrap());
            assert!(!paths.lock_file().exists());
        }
        "explicit-override" => {
            ProfilePaths::resolve(Some(&root)).unwrap();
        }
        "hold" => {
            let paths = ProfilePaths::resolve(Some(&root)).unwrap();
            let owner = ProfileOwner::acquire(paths).unwrap();
            let control = PathBuf::from(std::env::var_os(CHILD_CONTROL).unwrap());
            fs::write(&control, "owned").unwrap();
            let mut input = io::stdin().lock();
            let mut line = String::new();
            input.read_line(&mut line).unwrap();
            assert_eq!(line.trim(), "release");
            drop(owner);
            fs::write(control, "released").unwrap();
            line.clear();
            input.read_line(&mut line).unwrap();
        }
        "busy" => {
            let paths = ProfilePaths::resolve(Some(&root)).unwrap();
            match ProfileOwner::acquire(paths) {
                Err(ProfileError::Busy { .. }) => {}
                Ok(owner) => {
                    // A broken lock mutates all three sentinels and fails. The
                    // parent independently checks no recovery/write occurred.
                    fs::write(owner.paths().journal(), b"incorrect recovered job").unwrap();
                    fs::write(owner.paths().preferences(), b"incorrect preferences").unwrap();
                    fs::write(
                        owner.paths().root().join("recovered-by-second-instance"),
                        b"incorrect recovery",
                    )
                    .unwrap();
                    panic!("second process acquired a live profile");
                }
                Err(error) => panic!("expected named Busy, got {error}"),
            }
        }
        "available" => {
            let paths = ProfilePaths::resolve(Some(&root)).unwrap();
            let owner = ProfileOwner::acquire(paths).unwrap();
            assert_data_unchanged(owner.paths());
            let paths = owner.paths().clone();
            drop(owner);
            // Windows byte-range locks intentionally reject reads through any
            // second handle; inspect lock contents only after ownership ends.
            assert_eq!(fs::read(paths.lock_file()).unwrap(), LOCK_CONTENT);
        }
        #[cfg(unix)]
        "umask" => {
            // SAFETY: umask has no preconditions; this child only runs this mode.
            unsafe { libc::umask(0o277) };
            let paths = ProfilePaths::resolve(Some(&root)).unwrap();
            let owner = std::sync::Arc::new(ProfileOwner::acquire(paths).unwrap());
            vfa_engine::persistence::operations::OperationJournal::open(owner)
                .unwrap()
                .close()
                .unwrap();
        }
        other => panic!("unknown child mode: {other}"),
    }
}
