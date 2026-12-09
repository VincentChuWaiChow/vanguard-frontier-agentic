//! Separate Desktop journal identity and transactional, forward-only schema.
//!
//! Version 1 is the initial table layout; version 2 adds a session-event index.
//! These are initial implementation fixtures, not claims about deployed history.
//! This journal deliberately supports DELETE-format databases, not WAL stores.

use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::Path;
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

/// The worker already owns the profile guard when this function is called.
pub(crate) fn open(path: &Path) -> Result<Connection, JournalError> {
    let existing = match fs::symlink_metadata(path) {
        Ok(_) => Some(preflight(path)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(JournalError::Io(error)),
    };
    if existing.is_none() {
        // SQLite discards the sidecars of a zero-page database, so they are
        // vetted before a new file is reserved beside them.
        drop(vet_sidecars(path)?);
        // Reserve a new private regular file. Never truncate an existing path.
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        drop(options.open(path)?);
    }
    let mut connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| JournalError::sqlite("open writer", error))?;
    connection
        .busy_timeout(BUSY_TIMEOUT)
        .map_err(|error| JournalError::sqlite("set busy timeout", error))?;
    // Existing identity/schema was inspected read-only before these settings,
    // after SQLite replayed any hot rollback journal of an identified store.
    // No WAL setup or fallback connection is used, including on failures.
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| JournalError::sqlite("enable foreign keys", error))?;
    connection
        .pragma_update(None, "synchronous", "FULL")
        .map_err(|error| JournalError::sqlite("set synchronous commits", error))?;
    if existing != Some(SCHEMA_VERSION) {
        migrate(&mut connection, existing.unwrap_or(0))?;
    }
    validate_schema(&connection, SCHEMA_VERSION)?;
    Ok(connection)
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
    let mut options = OpenOptions::new();
    options.read(true);
    // O_NONBLOCK keeps a FIFO swapped in after the lstat from blocking the
    // open; the identity check below then refuses it.
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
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
    /// Schema version of a verified store; 0 for an empty, never-committed file.
    Verified(i32),
    /// The store is ours but SQLite must replay a hot rollback journal first.
    HotJournal,
}

/// Returns the existing store's schema version, or 0 for an empty file.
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
    if length == 0 {
        // `open` reserves the file before SQLite's first commit writes page 1,
        // so a crash in between leaves it empty. An empty file holds no data,
        // foreign or ours; SQLite treats it as an empty database and discards
        // any rollback journal beside it, so it is initialized like a new store
        // once those sidecars pass the same vetting as any other.
        drop(vet_sidecars(path)?);
        return Ok(Inspection::Verified(0));
    }
    let mut header = [0u8; 100];
    let torn = if length < header.len() as u64 {
        Some("missing SQLite header")
    } else {
        file.read_exact(&mut header)
            .map_err(|_| JournalError::InvalidStore("missing SQLite header".into()))?;
        header[..16]
            .iter()
            .all(|byte| *byte == 0)
            .then_some("invalid SQLite header")
    };
    if let Some(reason) = torn {
        // A crash during the first commit can leave later pages on disk before
        // page 1 (the btree pins page 1 until commit), so the header is short
        // or zero. With a vetted rollback journal beside it, SQLite's playback
        // restores the committed state (an empty file); without one it is not
        // a store this journal can recover.
        if vet_sidecars(path)?.is_some() {
            return Ok(Inspection::HotJournal);
        }
        return Err(JournalError::InvalidStore(reason.into()));
    }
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
    validate_schema(&connection, version)?;
    Ok(Inspection::Verified(version))
}

/// A read-only connection cannot replay a hot rollback journal, so SQLite
/// refuses every read with this extended code until a writer recovers it.
fn needs_rollback(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _)
            if failure.extended_code == rusqlite::ffi::SQLITE_READONLY_ROLLBACK
    )
}

/// Lets SQLite replay a hot rollback journal left by a crash mid-commit.
///
/// Reached after the on-disk header identified this store as ours, or showed a
/// first commit torn before page 1 reached the file (no header to identify), so
/// a store whose on-disk header is foreign, newer or WAL is refused byte-for-byte.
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
    #[cfg(not(unix))]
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
    let (application, stored_version, producer): (String, i32, String) = connection
        .query_row(
            "SELECT application, schema_version, producer FROM journal_meta WHERE singleton = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|error| JournalError::sqlite("read journal identity", error))?;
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
                [APPLICATION, concat!("vfa-tui/", env!("CARGO_PKG_VERSION"))],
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
}
