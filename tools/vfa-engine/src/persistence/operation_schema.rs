//! Separate Desktop journal identity and transactional, forward-only schema.
//!
//! Version 1 is the initial table layout; version 2 adds a session-event index.
//! These are initial implementation fixtures, not claims about deployed history.
//! This journal deliberately supports DELETE-format databases, not WAL stores.

use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::Path;
use std::sync::{PoisonError, RwLock, RwLockReadGuard};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior};

use super::operations::JournalError;

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};

pub(crate) const APPLICATION_ID: i32 = 0x5646_4a31;
pub(crate) const APPLICATION: &str = "vfa.desktop.operations";
pub(crate) const SCHEMA_VERSION: i32 = 2;
pub(crate) const BUSY_TIMEOUT: Duration = Duration::from_millis(250);

const META_TABLE: &str = "CREATE TABLE journal_meta (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    application TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    producer TEXT NOT NULL
)";

const EVENTS_TABLE: &str = "CREATE TABLE operation_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    operation_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    operation_kind TEXT NOT NULL,
    event_kind TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('QUEUED','RUNNING','CANCELLING','SUCCEEDED','FAILED','CANCELLED','TIMED_OUT','INTERRUPTED')),
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    observed_at TEXT NOT NULL,
    payload TEXT NOT NULL CHECK (length(CAST(payload AS BLOB)) <= 16384),
    UNIQUE (operation_id, sequence)
)";

const OPERATIONS_TABLE: &str = "CREATE TABLE operations (
    operation_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    operation_kind TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('QUEUED','RUNNING','CANCELLING','SUCCEEDED','FAILED','CANCELLED','TIMED_OUT','INTERRUPTED')),
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    observed_at TEXT NOT NULL,
    payload TEXT NOT NULL CHECK (length(CAST(payload AS BLOB)) <= 16384),
    last_event_id INTEGER NOT NULL REFERENCES operation_events(id)
)";

const SESSION_INDEX: &str =
    "CREATE INDEX operation_events_session ON operation_events(session_id, id)";

// ProfileOwner excludes other processes only. Two handles opened at once in
// this process would race the creation, preflight and migration in `open`,
// so opens hold this exclusively. Header inspection also closes descriptors of
// the database file, and close(2) drops every POSIX lock this process holds on
// it, SQLite's included, so each journal request holds this shared: an open
// never lands mid-transaction. Between requests SQLite holds no lock (DELETE
// journal, autocommit), so nothing is dropped then. The fence is process-wide:
// an open pauses the requests of every journal in this process while it runs.
static OPENING: RwLock<()> = RwLock::new(());

/// Held by a journal worker for each request it serves; see `OPENING`.
pub(crate) fn request_guard() -> RwLockReadGuard<'static, ()> {
    OPENING.read().unwrap_or_else(PoisonError::into_inner)
}

/// The worker already owns the profile guard when this function is called.
pub(crate) fn open(path: &Path) -> Result<Connection, JournalError> {
    let _opening = OPENING.write().unwrap_or_else(PoisonError::into_inner);
    match fs::symlink_metadata(path) {
        // A crash after `create` linked a new store in leaves the staging name as
        // its second link, which the single-link check below would refuse. Any
        // other file under that name is not a leftover of `create`, so it stays.
        #[cfg(not(windows))]
        Ok(published) => {
            if is_second_link(&staging(path), &published)? {
                discard_staging(path)?;
            }
        }
        // Windows identity comes from a no-follow handle, not from metadata.
        #[cfg(windows)]
        Ok(_) => {
            if is_second_link(&staging(path), path)? {
                discard_staging(path)?;
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            discard_staging(path)?;
            create(path)?;
        }
        Err(error) => return Err(JournalError::Io(error)),
    }
    let existing = preflight(path)?;
    let mut connection = writer(path)?;
    // Existing identity/schema was inspected read-only before these settings,
    // after SQLite replayed any hot rollback journal of an identified store.
    // No WAL setup or fallback connection is used, including on failures.
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| JournalError::sqlite("enable foreign keys", error))?;
    if existing != SCHEMA_VERSION {
        migrate(&mut connection, existing)?;
    }
    validate_schema(&connection, SCHEMA_VERSION)?;
    Ok(connection)
}

fn writer(path: &Path) -> Result<Connection, JournalError> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| JournalError::sqlite("open writer", error))?;
    connection
        .busy_timeout(BUSY_TIMEOUT)
        .map_err(|error| JournalError::sqlite("set busy timeout", error))?;
    connection
        .pragma_update(None, "synchronous", "FULL")
        .map_err(|error| JournalError::sqlite("set synchronous commits", error))?;
    Ok(connection)
}

/// The private name a new store is built under before it is published.
fn staging(path: &Path) -> std::path::PathBuf {
    sidecar(path, ".new")
}

/// Whether `staging` is a second link to the published store, as a crash
/// between `create`'s link and its unlink leaves it.
#[cfg(unix)]
fn is_second_link(staging: &Path, published: &fs::Metadata) -> Result<bool, JournalError> {
    match fs::symlink_metadata(staging) {
        Ok(link) => Ok(link.dev() == published.dev() && link.ino() == published.ino()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(JournalError::Io(error)),
    }
}

/// Windows: both names are opened without following a reparse point and their
/// volume serial numbers and 128-bit file identifiers compared. As on Unix, a
/// missing staging name, or anything there that is not the published store
/// (a directory, a reparse point, another file), is not a second link.
#[cfg(windows)]
fn is_second_link(staging: &Path, published: &Path) -> Result<bool, JournalError> {
    use crate::fs_identity::{id_of_path_no_follow, NoFollowError, NodeKind};
    let id = |path: &Path| {
        // A directory or link is never the store (and a directory would not
        // even open as a file), so only a regular file is identified.
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {}
            Ok(_) => return Ok(None),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(JournalError::Io(error)),
        }
        match id_of_path_no_follow(path, NodeKind::File) {
            Ok(id) => Ok(Some(id)),
            Err(error) if error.is_not_found() => Ok(None),
            Err(NoFollowError::Io(error)) => Err(JournalError::Io(error)),
            // Any other reparse point, or a name swapped since: not the store.
            Err(_) => Ok(None),
        }
    };
    match id(staging)? {
        Some(link) => Ok(id(published)? == Some(link)),
        None => Ok(false),
    }
}

/// Elsewhere file identity is not compared, so no second link is recognized;
/// the single-link check it would trip is Unix-only too. A crash between the
/// link and the unlink there leaves the staging name as a second link to the
/// store, which no open reads; it is removed once the journal path is absent.
#[cfg(not(any(unix, windows)))]
fn is_second_link(_: &Path, _: &fs::Metadata) -> Result<bool, JournalError> {
    Ok(false)
}

/// Removes the staging name and its SQLite sidecars: what an interrupted
/// `create` left when nothing is published at `path`, or the published store's
/// second link. That name never holds a store once it is published.
fn discard_staging(path: &Path) -> Result<(), JournalError> {
    let staging = staging(path);
    for name in [
        sidecar(&staging, "-journal"),
        sidecar(&staging, "-wal"),
        sidecar(&staging, "-shm"),
        staging.clone(),
    ] {
        match fs::remove_file(&name) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(JournalError::Io(error)),
        }
    }
    Ok(())
}

/// Builds a new store under the staging name, commits and validates it there,
/// then publishes it at `path`, which is absent: `path` never holds a partial
/// store, so a file found there is always inspected, never initialized. The
/// publish is a hard link, which fails rather than replace a file that has
/// appeared at `path`; the store's first commit was synced (synchronous=FULL)
/// before it, and on Unix the directory is synced after it. The profile's
/// volume must support hard links: there is no fallback that could replace a
/// file.
fn create(path: &Path) -> Result<(), JournalError> {
    // Once a store exists at `path`, SQLite would play a rollback journal back
    // into it and adopt WAL files: with no store to vouch for them, they are
    // refused rather than left for SQLite to act on.
    if vet_sidecars(path)?.is_some() {
        return Err(JournalError::InvalidStore(
            "rollback journal present without its journal database".into(),
        ));
    }
    let staging = staging(path);
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    let reserved = options.open(&staging)?;
    // The umask can narrow the mode of the file this call just created.
    #[cfg(unix)]
    reserved.set_permissions(fs::Permissions::from_mode(0o600))?;
    drop(reserved);
    let mut connection = writer(&staging)?;
    migrate(&mut connection, 0)?;
    validate_schema(&connection, SCHEMA_VERSION)?;
    connection
        .close()
        .map_err(|(_, error)| JournalError::sqlite("close new journal", error))?;
    fs::hard_link(&staging, path)?;
    fs::remove_file(&staging)?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let directory = File::open(parent)?;
        // SQLite syncs file contents, not the directory entry this link added.
        // Unlike SQLite's own directory syncs, a failure is returned: the store
        // is published, so the next open inspects it and does not create.
        // SAFETY: the descriptor stays open for the duration of the call.
        if unsafe { libc::fsync(directory.as_raw_fd()) } != 0 {
            return Err(JournalError::Io(std::io::Error::last_os_error()));
        }
    }
    Ok(())
}

fn private_regular_file(path: &Path, what: &str) -> Result<File, JournalError> {
    let named = fs::symlink_metadata(path)?;
    if !named.is_file() || named.file_type().is_symlink() {
        return Err(JournalError::InvalidStore(format!(
            "{what} must be a regular non-symlink file"
        )));
    }
    #[cfg(unix)]
    {
        // SAFETY: geteuid has no preconditions and does not mutate state.
        if named.uid() != unsafe { libc::geteuid() }
            || named.permissions().mode() & 0o777 != 0o600
            || named.nlink() != 1
        {
            return Err(JournalError::InvalidStore(format!(
                "{what} must be user-owned, private (0600), and single-link"
            )));
        }
    }
    // Windows: the name is identified and then opened without following a
    // reparse point (any tag, not only symlinks), and both must be one file.
    #[cfg(windows)]
    let file = {
        use crate::fs_identity::{id_of_path_no_follow, open_no_follow, NoFollowError, NodeKind};
        let refused = |error| match error {
            NoFollowError::Io(error) => JournalError::Io(error),
            _ => JournalError::InvalidStore(format!("{what} must be a regular non-symlink file")),
        };
        let named = id_of_path_no_follow(path, NodeKind::File).map_err(refused)?;
        let file = open_no_follow(path, NodeKind::File).map_err(refused)?;
        same_file(named, &file, what)?;
        // The Windows counterpart of the user-owned 0600 rule above.
        if !crate::engine::profile::owner_only::private_file(&file)? {
            return Err(JournalError::InvalidStore(format!(
                "{what} must be owned by and private to the current user (owner or ACL)"
            )));
        }
        file
    };
    #[cfg(not(windows))]
    let mut options = OpenOptions::new();
    #[cfg(not(windows))]
    options.read(true);
    // O_NONBLOCK keeps a FIFO swapped in after the lstat from blocking the
    // open; the identity check below then refuses it.
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(not(windows))]
    let file = options.open(path)?;
    #[cfg(unix)]
    {
        let opened = file.metadata()?;
        if !opened.is_file() || named.dev() != opened.dev() || named.ino() != opened.ino() {
            return Err(JournalError::InvalidStore(format!(
                "{what} identity changed"
            )));
        }
    }
    Ok(file)
}

/// Windows: the opened `file` must be the object its name identified.
#[cfg(windows)]
fn same_file(
    named: crate::fs_identity::WindowsFileId,
    file: &File,
    what: &str,
) -> Result<(), JournalError> {
    let opened = crate::fs_identity::id_of(file).map_err(std::io::Error::from)?;
    if opened != named {
        return Err(JournalError::InvalidStore(format!(
            "{what} identity changed"
        )));
    }
    Ok(())
}

/// Windows: the sidecar about to be played back must still be present and be
/// the vetted one. The vetted handle pins that file, so one renamed in since
/// has another identity.
#[cfg(windows)]
fn same_sidecar(vetted: &File, current: Option<&File>) -> Result<(), JournalError> {
    use crate::fs_identity::id_of;
    let vetted = id_of(vetted).map_err(std::io::Error::from)?;
    let current = current
        .map(|current| id_of(current).map_err(std::io::Error::from))
        .transpose()?;
    if current != Some(vetted) {
        return Err(JournalError::InvalidStore(
            "rollback journal identity changed".into(),
        ));
    }
    Ok(())
}

fn sidecar(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut sidecar = path.as_os_str().to_owned();
    sidecar.push(suffix);
    sidecar.into()
}

/// Vets the sidecars SQLite would act on before SQLite opens the store.
///
/// This journal never uses WAL, so a `-wal` or `-shm` beside it came from
/// another copy or another program; SQLite would merge (or, beside an empty
/// file, delete) it, so its presence refuses the store. A `-journal` is held
/// to the database's own private-file rules, because SQLite plays it back into
/// the store (or deletes it) on the first read. Returns the vetted journal.
fn vet_sidecars(path: &Path) -> Result<Option<File>, JournalError> {
    for suffix in ["-wal", "-shm"] {
        match fs::symlink_metadata(sidecar(path, suffix)) {
            Ok(_) => {
                return Err(JournalError::InvalidStore(format!(
                    "{suffix} sidecar present; WAL stores are not admitted"
                )))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(JournalError::Io(error)),
        }
    }
    let journal = sidecar(path, "-journal");
    match fs::symlink_metadata(&journal) {
        Ok(_) => private_regular_file(&journal, "rollback journal").map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(JournalError::Io(error)),
    }
}

/// Outcome of one read-only inspection of an existing journal file.
enum Inspection {
    /// Schema version of a verified store.
    Verified(i32),
    /// The store is ours but SQLite must replay a hot rollback journal first.
    HotJournal,
}

/// Returns the existing store's schema version. A file at the journal path
/// was published by `create` complete, so one that is empty, truncated or
/// otherwise unidentified is refused as found, never initialized (design D8).
fn preflight(path: &Path) -> Result<i32, JournalError> {
    match inspect(path)? {
        Inspection::Verified(version) => Ok(version),
        Inspection::HotJournal => {
            recover_hot_journal(path)?;
            // Playback rewrites pages, page 1 included, so every identity and
            // schema check runs again against the recovered bytes.
            match inspect(path)? {
                Inspection::Verified(version) => Ok(version),
                Inspection::HotJournal => Err(JournalError::InvalidStore(
                    "hot rollback journal survived crash recovery".into(),
                )),
            }
        }
    }
}

fn inspect(path: &Path) -> Result<Inspection, JournalError> {
    // Header inspection cannot create/recover/modify database sidecars. Reject
    // foreign/newer/WAL stores before SQLite is allowed to open them at all.
    let mut file = private_regular_file(path, "journal")?;
    let length = file.metadata()?.len();
    // An empty file is a store truncated outside SQLite, not a new one: SQLite
    // would treat it as an empty database and `open` would initialize it.
    let mut header = [0u8; 100];
    if length < header.len() as u64 {
        return Err(JournalError::InvalidStore("missing SQLite header".into()));
    }
    file.read_exact(&mut header)
        .map_err(|_| JournalError::InvalidStore("missing SQLite header".into()))?;
    if &header[..16] != b"SQLite format 3\0" {
        return Err(JournalError::InvalidStore("invalid SQLite header".into()));
    }
    let application = i32::from_be_bytes(header[68..72].try_into().expect("fixed header slice"));
    let version = i32::from_be_bytes(header[60..64].try_into().expect("fixed header slice"));
    if application != APPLICATION_ID {
        return Err(JournalError::ForeignStore { application });
    }
    if version > SCHEMA_VERSION {
        return Err(JournalError::NewerSchema { version });
    }
    if !(1..=SCHEMA_VERSION).contains(&version) {
        return Err(JournalError::InvalidStore(
            "unsupported schema version".into(),
        ));
    }
    if header[18] != 1 || header[19] != 1 {
        return Err(JournalError::InvalidStore(
            "journal requires DELETE format; WAL stores are not admitted".into(),
        ));
    }
    drop(vet_sidecars(path)?);
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| JournalError::sqlite("read-only preflight", error))?;
    connection
        .busy_timeout(BUSY_TIMEOUT)
        .map_err(|error| JournalError::sqlite("preflight busy timeout", error))?;
    let check: String = match connection.query_row("PRAGMA quick_check(1)", [], |row| row.get(0)) {
        Ok(check) => check,
        Err(error) if needs_rollback(&error) => return Ok(Inspection::HotJournal),
        Err(error) => return Err(JournalError::sqlite("check journal integrity", error)),
    };
    if check != "ok" {
        return Err(JournalError::InvalidStore(format!(
            "integrity check: {check}"
        )));
    }
    // SQLite writes whole pages, and it reads the missing tail of a cut-short
    // last page as zeros, which quick_check can pass. Checked only here, with
    // no hot journal pending: playback restores a torn extension's length. A
    // cut at a page boundary leaves the header counting pages the file lacks,
    // which SQLite itself reports as corruption at the check above.
    let page_size = match u16::from_be_bytes([header[16], header[17]]) {
        1 => 65_536,
        size => u64::from(size),
    };
    if length.checked_rem(page_size) != Some(0) {
        return Err(JournalError::InvalidStore(
            "journal is not a whole number of pages".into(),
        ));
    }
    validate_schema(&connection, version)?;
    Ok(Inspection::Verified(version))
}

/// A read-only connection cannot replay a hot rollback journal, so SQLite
/// refuses every read with this extended code until a writer recovers it.
fn needs_rollback(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _)
            if failure.extended_code.get() == rusqlite::ffi::SQLITE_READONLY_ROLLBACK
    )
}

/// Lets SQLite replay a hot rollback journal left by a crash mid-commit.
///
/// Reached only after the on-disk header identified this store as ours, so a
/// store whose on-disk header is foreign, newer, WAL or otherwise unidentified
/// is refused byte-for-byte. (A store's first commit happens under the staging
/// name in `create`, so a torn first commit never sits at the journal path.)
/// That header may be torn: playback restores the committed page 1, which can
/// itself be foreign, newer or WAL. The caller re-inspects after playback and
/// refuses such a store then, but only after SQLite's standard crash recovery
/// has rewritten it to its committed state and deleted the journal, as any
/// SQLite writer opening it would. Playback copies the journal's pages into the
/// database, so the sidecar is held to the same private-file rules as the
/// database itself, and checked again by name with the connection open, just
/// before the read that plays it back. SQLite then opens it by name itself, so
/// that last open is not bound to the vetted descriptor: a process that can
/// already write the private (0700) profile directory could still swap it in
/// that window. The check keeps out sidecars that are not private to this user,
/// not a same-user process racing SQLite.
fn recover_hot_journal(path: &Path) -> Result<(), JournalError> {
    let vetted = vet_sidecars(path)?.ok_or_else(|| {
        JournalError::InvalidStore("hot rollback journal disappeared before recovery".into())
    })?;
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| JournalError::sqlite("open journal for crash recovery", error))?;
    connection
        .busy_timeout(BUSY_TIMEOUT)
        .map_err(|error| JournalError::sqlite("crash recovery busy timeout", error))?;
    // Test builds only: lets a test act in the window the recheck below closes.
    #[cfg(test)]
    if let Some(swap) = tests::BEFORE_SIDECAR_RECHECK.get() {
        swap(path);
    }
    // Revalidate at the action boundary: the held descriptor pins the vetted
    // inode, so a sidecar renamed in since then has a different identity.
    let current = vet_sidecars(path)?;
    #[cfg(unix)]
    {
        let (vetted, current) = (
            vetted.metadata()?,
            current.as_ref().map(File::metadata).transpose()?,
        );
        if current
            .is_none_or(|current| current.dev() != vetted.dev() || current.ino() != vetted.ino())
        {
            return Err(JournalError::InvalidStore(
                "rollback journal identity changed".into(),
            ));
        }
    }
    #[cfg(windows)]
    same_sidecar(&vetted, current.as_ref())?;
    #[cfg(not(any(unix, windows)))]
    if current.is_none() {
        return Err(JournalError::InvalidStore(
            "rollback journal identity changed".into(),
        ));
    }
    // Every statement that reads the schema takes the shared lock that plays a
    // hot journal back (PRAGMA synchronous too), so this read is the playback.
    // It runs at the compiled-in default synchronous=FULL, which no pragma can
    // set first; `default_synchronous_is_full` pins that default.
    connection
        .query_row("SELECT COUNT(*) FROM sqlite_schema", [], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|error| JournalError::sqlite("replay hot rollback journal", error))?;
    drop(vetted);
    connection
        .close()
        .map_err(|(_, error)| JournalError::sqlite("close crash recovery", error))
}

fn normalized_sql(sql: &str) -> String {
    sql.trim_end_matches(';')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn validate_schema(connection: &Connection, version: i32) -> Result<(), JournalError> {
    for (kind, name, expected) in [
        ("table", "journal_meta", META_TABLE),
        ("table", "operation_events", EVENTS_TABLE),
        ("table", "operations", OPERATIONS_TABLE),
    ] {
        let sql: Option<String> = connection
            .query_row(
                "SELECT sql FROM sqlite_schema WHERE type = ?1 AND name = ?2",
                [kind, name],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| JournalError::sqlite("inspect journal schema", error))?;
        if sql.as_deref().map(normalized_sql) != Some(normalized_sql(expected)) {
            return Err(JournalError::InvalidStore(format!(
                "unrecognized {name} schema"
            )));
        }
    }
    let index: Option<String> = connection
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE type = 'index' AND name = 'operation_events_session'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| JournalError::sqlite("inspect session index", error))?;
    let valid_index = match version {
        1 => index.is_none(),
        2 => index.as_deref().map(normalized_sql) == Some(normalized_sql(SESSION_INDEX)),
        _ => false,
    };
    if !valid_index {
        return Err(JournalError::InvalidStore(
            "unexpected session index version".into(),
        ));
    }
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM journal_meta", [], |row| row.get(0))
        .map_err(|error| JournalError::sqlite("count journal identity", error))?;
    // A missing identity row is an unrecognized store, not a SQLite failure.
    let identity: Option<(String, i32, String)> = connection
        .query_row(
            "SELECT application, schema_version, producer FROM journal_meta WHERE singleton = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(|error| JournalError::sqlite("read journal identity", error))?;
    let Some((application, stored_version, producer)) = identity else {
        return Err(JournalError::InvalidStore(
            "journal identity mismatch".into(),
        ));
    };
    if count != 1 || application != APPLICATION || stored_version != version || producer.is_empty()
    {
        return Err(JournalError::InvalidStore(
            "journal identity mismatch".into(),
        ));
    }
    Ok(())
}

fn migrate(connection: &mut Connection, from: i32) -> Result<(), JournalError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| JournalError::sqlite("begin schema migration", error))?;
    if from == 0 {
        for sql in [META_TABLE, EVENTS_TABLE, OPERATIONS_TABLE] {
            transaction
                .execute_batch(sql)
                .map_err(|error| JournalError::sqlite("create journal tables", error))?;
        }
        transaction
            .execute(
                "INSERT INTO journal_meta VALUES (1, ?1, 1, ?2)",
                [
                    APPLICATION,
                    concat!("vfa-engine/", env!("CARGO_PKG_VERSION")),
                ],
            )
            .map_err(|error| JournalError::sqlite("initialize journal identity", error))?;
        transaction
            .pragma_update(None, "application_id", APPLICATION_ID)
            .map_err(|error| JournalError::sqlite("initialize application identity", error))?;
    }
    if from <= 1 {
        transaction
            .execute_batch(SESSION_INDEX)
            .map_err(|error| JournalError::sqlite("migrate session event index", error))?;
        transaction
            .execute(
                "UPDATE journal_meta SET schema_version = 2 WHERE singleton = 1",
                [],
            )
            .map_err(|error| JournalError::sqlite("advance journal schema", error))?;
        transaction
            .pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|error| JournalError::sqlite("advance SQLite schema identity", error))?;
    }
    transaction
        .commit()
        .map_err(|error| JournalError::sqlite("commit schema migration", error))
}

#[cfg(test)]
mod tests {
    use crate::engine::profile::private_temp_dir as private_dir;
    use std::cell::Cell;
    use std::path::Path;

    thread_local! {
        /// Runs in `recover_hot_journal` after the sidecar is vetted and the
        /// connection opened, just before the recheck. Test builds only.
        pub(super) static BEFORE_SIDECAR_RECHECK: Cell<Option<fn(&Path)>> = const { Cell::new(None) };
    }

    /// Gives a store at `path` a hot rollback journal, as a crash mid-commit
    /// would leave it: copied while a writer's spilled transaction is open.
    fn hot_journal_store(path: &Path) {
        let source = path.with_file_name("source.sqlite");
        let writer = rusqlite::Connection::open(&source).unwrap();
        writer
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS t (v BLOB); INSERT INTO t VALUES (zeroblob(64));",
            )
            .unwrap();
        writer
            .execute_batch(
                "PRAGMA cache_size = 10; BEGIN IMMEDIATE;
                 WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 512)
                 INSERT INTO t SELECT zeroblob(2048) FROM n;",
            )
            .unwrap();
        let journal = super::sidecar(&source, "-journal");
        assert!(
            std::fs::metadata(&journal).unwrap().len() > 0,
            "journal must be hot"
        );
        std::fs::write(path, std::fs::read(&source).unwrap()).unwrap();
        std::fs::write(
            super::sidecar(path, "-journal"),
            std::fs::read(&journal).unwrap(),
        )
        .unwrap();
        writer.execute_batch("ROLLBACK;").unwrap();
        #[cfg(unix)]
        for file in [path.to_path_buf(), super::sidecar(path, "-journal")] {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
    }

    /// The recheck in `recover_hot_journal` itself, not only the comparison it
    /// calls: a sidecar swapped for an identical copy after vetting is refused,
    /// and nothing is played back. Without the swap, the same store recovers.
    #[test]
    fn a_rollback_journal_swapped_after_vetting_is_not_played_back() {
        let (_temp, dir) = private_dir();
        let path = dir.join("operations.sqlite");
        let journal = super::sidecar(&path, "-journal");

        hot_journal_store(&path);
        super::recover_hot_journal(&path).unwrap();
        assert!(!journal.exists(), "an unswapped hot journal is played back");

        hot_journal_store(&path);
        let store = std::fs::read(&path).unwrap();
        let sidecar = std::fs::read(&journal).unwrap();
        BEFORE_SIDECAR_RECHECK.set(Some(|path: &Path| {
            let journal = super::sidecar(path, "-journal");
            let bytes = std::fs::read(&journal).unwrap();
            std::fs::rename(&journal, path.with_file_name("vetted-journal")).unwrap();
            std::fs::write(&journal, bytes).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&journal, std::fs::Permissions::from_mode(0o600)).unwrap();
            }
        }));
        let result = super::recover_hot_journal(&path);
        BEFORE_SIDECAR_RECHECK.set(None);
        assert!(
            matches!(&result, Err(super::JournalError::InvalidStore(reason)) if reason == "rollback journal identity changed"),
            "{result:?}"
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            store,
            "the store is not rewritten"
        );
        assert_eq!(
            std::fs::read(&journal).unwrap(),
            sidecar,
            "the swapped journal is not played"
        );
    }

    /// Hot-journal playback happens on the first schema read, before any
    /// pragma could raise `synchronous`, so it relies on the build's default.
    #[test]
    fn default_synchronous_is_full() {
        let connection = rusqlite::Connection::open_in_memory().unwrap();
        let level: i64 = connection
            .pragma_query_value(None, "synchronous", |row| row.get(0))
            .unwrap();
        assert_eq!(level, 2, "SQLITE_DEFAULT_SYNCHRONOUS must stay FULL");
    }

    /// Publication links the staged store in; it fails rather than replace a
    /// file that appeared at the journal path after `open` found it absent.
    #[test]
    fn creation_never_replaces_a_file_at_the_journal_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("operations.sqlite");
        std::fs::write(&path, b"not a journal").unwrap();
        let error = super::create(&path).unwrap_err();
        assert!(
            matches!(&error, super::JournalError::Io(io) if io.kind() == std::io::ErrorKind::AlreadyExists),
            "{error:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"not a journal");
    }

    /// Pins the writer's finite busy wait without a clock; rusqlite's own
    /// default would otherwise be 5000 ms.
    #[test]
    fn writer_busy_timeout_is_250_ms() {
        let (_temp, dir) = private_dir();
        let connection = super::open(&dir.join("operations.sqlite")).unwrap();
        let timeout: i64 = connection
            .pragma_query_value(None, "busy_timeout", |row| row.get(0))
            .unwrap();
        assert_eq!(timeout, 250);
    }

    /// Header inspection closes descriptors of the database, and close(2)
    /// drops every POSIX lock this process holds on it, SQLite's included. An
    /// open waits for a request in flight instead of releasing its locks.
    #[cfg(target_os = "linux")]
    #[test]
    fn open_keeps_the_sqlite_locks_of_a_request_in_flight() {
        use std::os::fd::AsRawFd;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("operations.sqlite");
        let writer = super::open(&path).unwrap();
        // Open to the end: closing it would drop the locks too.
        let probe = std::fs::File::open(&path).unwrap();
        // An open file description lock conflicts with this process's own
        // classic locks, so it sees SQLite's RESERVED byte (PENDING_BYTE + 1).
        let reserved = || {
            // SAFETY: all-zero is a valid `flock`; the fields are set below.
            let mut lock: libc::flock = unsafe { std::mem::zeroed() };
            lock.l_type = libc::F_WRLCK as libc::c_short;
            lock.l_whence = libc::SEEK_SET as libc::c_short;
            lock.l_start = 0x4000_0001;
            lock.l_len = 1;
            // SAFETY: the descriptor is open and `lock` outlives the call.
            let result = unsafe { libc::fcntl(probe.as_raw_fd(), libc::F_OFD_GETLK, &mut lock) };
            assert_eq!(result, 0);
            lock.l_type != libc::F_UNLCK as libc::c_short
        };
        let request = super::request_guard();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert!(reserved());
        let opener = std::thread::spawn({
            let path = path.clone();
            move || super::open(&path).map(drop)
        });
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(
            reserved(),
            "an open released the locks of a request in flight"
        );
        writer.execute_batch("ROLLBACK").unwrap();
        drop(request);
        opener.join().unwrap().unwrap();
    }

    /// No caller-visible seam sits between vetting a rollback journal and the
    /// recheck in `recover_hot_journal`, so the comparison it calls is driven
    /// directly: a sidecar renamed in after vetting is another file. The
    /// recheck itself is driven through the test-only `BEFORE_SIDECAR_RECHECK`.
    #[cfg(windows)]
    #[test]
    fn a_sidecar_swapped_after_vetting_has_another_identity() {
        let (_temp, dir) = private_dir();
        let sidecar = dir.join("operations.sqlite-journal");
        std::fs::write(&sidecar, b"vetted").unwrap();
        let vetted = super::private_regular_file(&sidecar, "rollback journal").unwrap();
        let again = super::private_regular_file(&sidecar, "rollback journal").unwrap();
        super::same_sidecar(&vetted, Some(&again)).unwrap();
        std::fs::rename(&sidecar, dir.join("moved")).unwrap();
        std::fs::write(&sidecar, b"vetted").unwrap();
        let swapped = super::private_regular_file(&sidecar, "rollback journal").unwrap();
        for current in [Some(&swapped), None] {
            let error = super::same_sidecar(&vetted, current).unwrap_err();
            assert!(
                matches!(&error, super::JournalError::InvalidStore(reason) if reason == "rollback journal identity changed"),
                "{error:?}"
            );
        }
    }

    /// The name-versus-handle comparison of `private_regular_file`, driven
    /// directly for the same reason: an identity taken before a swap differs.
    #[cfg(windows)]
    #[test]
    fn a_journal_swapped_between_naming_and_opening_is_refused() {
        use crate::fs_identity::{id_of_path_no_follow, NodeKind};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("operations.sqlite");
        std::fs::write(&path, b"store").unwrap();
        let named = id_of_path_no_follow(&path, NodeKind::File).unwrap();
        std::fs::rename(&path, dir.path().join("moved")).unwrap();
        std::fs::write(&path, b"store").unwrap();
        let opened = std::fs::File::open(&path).unwrap();
        let error = super::same_file(named, &opened, "journal").unwrap_err();
        assert!(
            matches!(&error, super::JournalError::InvalidStore(reason) if reason == "journal identity changed"),
            "{error:?}"
        );
        let renamed = std::fs::File::open(dir.path().join("moved")).unwrap();
        super::same_file(named, &renamed, "journal").unwrap();
    }

    /// The crash-left staging name is recognized only while it is a second
    /// link to the published store; a copy or a directory there is not one.
    #[cfg(windows)]
    #[test]
    fn only_a_hard_link_to_the_store_is_a_second_link() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("operations.sqlite");
        let staging = super::staging(&path);
        std::fs::write(&path, b"store").unwrap();
        assert!(!super::is_second_link(&staging, &path).unwrap());
        std::fs::hard_link(&path, &staging).unwrap();
        assert!(super::is_second_link(&staging, &path).unwrap());
        std::fs::remove_file(&staging).unwrap();
        std::fs::copy(&path, &staging).unwrap();
        assert!(!super::is_second_link(&staging, &path).unwrap());
        std::fs::remove_file(&staging).unwrap();
        std::fs::create_dir(&staging).unwrap();
        assert!(!super::is_second_link(&staging, &path).unwrap());
    }
}
