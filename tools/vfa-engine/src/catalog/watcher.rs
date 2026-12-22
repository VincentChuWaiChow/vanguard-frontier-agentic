//! Filesystem watcher integration for catalog, registry, and workspace paths.
//!
//! Uses `notify-debouncer-full` for intelligent rename/modify coalescing and
//! 500 ms debouncing (Req 1.6).  Debounced events are forwarded to a tokio
//! mpsc channel so the TUI event loop never blocks on notify callbacks (Req 1.7).
//!
//! # Re-establish logic (Req 1.4 / 25.5)
//!
//! When the underlying notify watcher signals an error (watch path deleted or
//! permission error) a warning is logged.  A background tokio task also checks
//! every 30 s whether any of the registered watch-roots still exist and, if so,
//! re-adds them to the watcher.  Callers can also invoke
//! [`WatcherHandle::reestablish`] explicitly.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use notify_debouncer_full::{
    file_id::{get_file_id, FileId},
    new_debouncer,
    notify::{RecursiveMode, WatchedPath},
    DebounceEventResult, Debouncer, RecommendedCache,
};
use tokio::sync::{mpsc, watch, Notify};
use tokio::task::JoinHandle;
use tracing::{debug, warn};

use crate::error::TuiError;

// ── Debounce window (Req 1.6) ─────────────────────────────────────────────────
const DEBOUNCE_TIMEOUT: Duration = Duration::from_millis(500);
/// How often the re-establish task retries failed watch paths (Req 1.4 / 25.5).
#[cfg(not(test))]
const REESTABLISH_INTERVAL: Duration = Duration::from_secs(30);
/// Unit tests observe several retry periods without waiting minutes.
#[cfg(test)]
const REESTABLISH_INTERVAL: Duration = Duration::from_millis(200);

// ── Public types ──────────────────────────────────────────────────────────────

/// A filesystem change that needs to be acted upon by the catalog subsystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatcherEvent {
    /// A file under the catalog directory changed.
    Catalog(PathBuf),
    /// The workspace registry file changed.
    Registry,
    /// A watched workspace changed, or a whole-root rescan is required after
    /// overflow/backend error. Consumers must refresh the complete observation.
    Workspace(PathBuf),
}

/// Configuration describing what to watch.
#[derive(Clone)]
pub struct WatchConfig {
    pub catalog_dir: PathBuf,
    pub registry_path: Option<PathBuf>,
    pub workspace_paths: Vec<PathBuf>,
}

type NativeDebouncer =
    Debouncer<notify_debouncer_full::notify::RecommendedWatcher, RecommendedCache>;
/// The file identity of each root when it was last watched.
type RootIds = Mutex<HashMap<PathBuf, RootId>>;

/// A root's file identity and the target it resolved to when it was watched.
type RootId = (FileId, Option<PathBuf>);

/// Opaque handle that keeps the debouncer alive and exposes shutdown /
/// re-establish operations.
pub struct WatcherHandle {
    /// The debouncer **must** stay alive for the duration of watching.
    /// Wrapped in `Arc<Mutex<…>>` so the re-establish task can borrow it.
    debouncer: Arc<Mutex<Option<NativeDebouncer>>>,
    root_ids: Arc<RootIds>,
    cancel: watch::Sender<bool>,
    worker: Option<JoinHandle<Result<(), String>>>,
    completion: Option<Result<(), String>>,
    dirty: Arc<DirtySignal>,
    #[cfg(test)]
    ingress: mpsc::Sender<WatcherEvent>,
    config: WatchConfig,
}

impl WatcherHandle {
    /// Attempt to re-add all configured watch roots to the underlying watcher.
    ///
    /// Silently ignores paths that do not exist yet (they will be retried on
    /// the next periodic call).  Logs a warning for any path that exists but
    /// cannot be watched. Requests one rescan only when a root was re-added
    /// or now names another directory.
    pub fn reestablish(&self) {
        if reestablish_roots(&self.debouncer, &self.root_ids, &self.config) {
            self.dirty.mark();
        }
    }

    /// Request shutdown without waiting. Kept for legacy callers; this does not
    /// acknowledge cleanup. Use `shutdown_async` when completion matters.
    pub fn shutdown(self) {
        self.cancel.send_replace(true);
    }

    /// Cancel and observe retry-worker exit and notification resource shutdown.
    /// The join stays in `self` while awaited: cancelling this future cannot
    /// lose ownership of cleanup, and a later call can observe its completion.
    pub async fn shutdown_async(&mut self) -> Result<(), String> {
        self.cancel.send_replace(true);
        self.wait_stopped().await
    }

    /// A sender into this watcher's own event channel, so in-crate tests can
    /// stage notifications deterministically. No behaviour change.
    #[cfg(test)]
    pub(crate) fn test_ingress(&self) -> mpsc::Sender<WatcherEvent> {
        self.ingress.clone()
    }

    /// Observe completion after receiver closure or a shutdown request.
    pub async fn wait_stopped(&mut self) -> Result<(), String> {
        let Some(worker) = self.worker.as_mut() else {
            return self.completion.clone().unwrap_or(Ok(()));
        };
        let result = worker
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);
        self.worker = None;
        self.completion = Some(result.clone());
        result
    }
}

impl Drop for WatcherHandle {
    fn drop(&mut self) {
        // Dropping a legacy owner requests finite cleanup rather than leaving
        // an unowned infinite retry task. Async callers must observe completion.
        self.cancel.send_replace(true);
    }
}

/// One bit retains all overflow, independent of the number of changed paths.
/// Notify is only a wakeup; the atomic bit is the authoritative pending state.
#[derive(Default)]
struct DirtySignal {
    pending: AtomicBool,
    wake: Notify,
}

impl DirtySignal {
    fn mark(&self) {
        self.pending.store(true, Ordering::Release);
        self.wake.notify_one();
    }
}

fn deliver(tx: &mpsc::Sender<WatcherEvent>, dirty: &DirtySignal, event: WatcherEvent) {
    if matches!(tx.try_send(event), Err(mpsc::error::TrySendError::Full(_))) {
        dirty.mark();
    }
}

// ── Path classification (pure, tested independently) ─────────────────────────

/// Classify a changed path into a [`WatcherEvent`].
///
/// This is a **pure function** with no filesystem I/O, making it easy to unit-
/// test independently of the notify backend (which can be timing-flaky in CI).
pub fn classify_path(
    changed: &Path,
    catalog_dir: &Path,
    registry_path: Option<&Path>,
    workspace_paths: &[PathBuf],
) -> Option<WatcherEvent> {
    // Registry file check (exact match or parent-dir match for temp-rename)
    if let Some(reg) = registry_path {
        if changed == reg {
            return Some(WatcherEvent::Registry);
        }
        // Handle parent-dir watch: notify may report the *final* path after a
        // temp-rename, which equals the registry path.
        if changed.parent() == reg.parent() && changed.file_name() == reg.file_name() {
            return Some(WatcherEvent::Registry);
        }
    }

    // Catalog directory
    if changed.starts_with(catalog_dir) {
        return Some(WatcherEvent::Catalog(changed.to_path_buf()));
    }

    // Workspace paths
    for ws in workspace_paths {
        if changed.starts_with(ws) {
            return Some(WatcherEvent::Workspace(changed.to_path_buf()));
        }
    }

    None
}

/// Classify every path in one debounced batch, dropping duplicates.
///
/// One write surfaces as several notify events for the same path (data
/// modify, close-after-write, metadata), and the debouncer delivers them in
/// the same batch. Forwarding each one would make the TUI reload the same
/// file several times per change, so each distinct [`WatcherEvent`] is
/// forwarded once per batch, in first-seen order. Pure, like [`classify_path`].
pub fn classify_batch<'a>(
    changed: impl IntoIterator<Item = &'a Path>,
    catalog_dir: &Path,
    registry_path: Option<&Path>,
    workspace_paths: &[PathBuf],
) -> Vec<WatcherEvent> {
    let mut out: Vec<WatcherEvent> = Vec::new();
    for path in changed {
        if let Some(ev) = classify_path(path, catalog_dir, registry_path, workspace_paths) {
            if !out.contains(&ev) {
                out.push(ev);
            }
        }
    }
    out
}

// ── Spawn function ────────────────────────────────────────────────────────────

/// Spawn a filesystem watcher and return a `(WatcherHandle, Receiver<WatcherEvent>)`.
///
/// The debouncer fires at most once per file per [`DEBOUNCE_TIMEOUT`] (500 ms).
/// All paths may be watched recursively; the registry parent directory is
/// watched non-recursively so that only the registry file's rename/modify events
/// are forwarded (avoiding noise from sibling files).
///
/// A background tokio task periodically calls [`WatcherHandle::reestablish`]
/// every [`REESTABLISH_INTERVAL`] (30 s) to recover from transient watch
/// failures such as watched-path deletion (Req 1.4 / 25.5).
pub fn spawn_watcher(
    catalog_dir: &Path,
    registry_path: Option<&Path>,
    workspace_paths: &[PathBuf],
) -> Result<(WatcherHandle, mpsc::Receiver<WatcherEvent>), TuiError> {
    // Tokio channel: the notify callback sends here; the TUI event loop reads.
    let (tx, rx) = mpsc::channel::<WatcherEvent>(256);

    let config = WatchConfig {
        catalog_dir: catalog_dir.to_path_buf(),
        registry_path: registry_path.map(|p| p.to_path_buf()),
        workspace_paths: workspace_paths.to_vec(),
    };

    // Clone config fields for use inside the notify callback closure.
    let cb_catalog_dir = config.catalog_dir.clone();
    let cb_registry = config.registry_path.clone();
    let cb_workspace_paths = config.workspace_paths.clone();
    let cb_tx = tx.clone();
    let dirty = Arc::new(DirtySignal::default());
    let cb_dirty = Arc::clone(&dirty);

    let debouncer = new_debouncer(
        DEBOUNCE_TIMEOUT,
        None, // tick_rate = None → 1/4 of timeout = 125 ms
        move |result: DebounceEventResult| {
            match result {
                Ok(events) => {
                    // Rescan notices and classified changes are the only
                    // callback inputs that reload; name each one so an
                    // unexpected reload can be traced to its trigger.
                    let mut rescan = false;
                    for event in events.iter().filter(|event| event.need_rescan()) {
                        debug!(paths = ?event.paths, info = ?event.info(), "watcher rescan notice");
                        rescan = true;
                    }
                    if rescan {
                        cb_dirty.mark();
                    }
                    let batch = classify_batch(
                        events
                            .iter()
                            .flat_map(|event| event.paths.iter().map(PathBuf::as_path)),
                        &cb_catalog_dir,
                        cb_registry.as_deref(),
                        &cb_workspace_paths,
                    );
                    for watcher_event in batch {
                        debug!(event = ?watcher_event, "watcher classified change");
                        // Use try_send to avoid blocking the notify
                        // callback thread (Req 1.7).
                        deliver(&cb_tx, &cb_dirty, watcher_event);
                    }
                }
                Err(errors) => {
                    // An error invalidates the prior observation as surely as a
                    // change. Retain a rescan even when the event queue is full.
                    cb_dirty.mark();
                    for e in errors {
                        warn!("filesystem watcher error: {e}");
                    }
                }
            }
        },
    )
    .map_err(|e| TuiError::LogDestination {
        path: catalog_dir.display().to_string(),
        reason: e.to_string(),
    })?;

    let debouncer_arc = Arc::new(Mutex::new(Some(debouncer)));
    let mut root_ids = HashMap::new();

    // Establish initial watches.
    {
        let mut guard = debouncer_arc.lock().map_err(|e| TuiError::LogDestination {
            path: "watcher-mutex".to_string(),
            reason: e.to_string(),
        })?;
        let guard = guard.as_mut().ok_or_else(|| TuiError::LogDestination {
            path: "watcher-mutex".into(),
            reason: "watcher already stopped".into(),
        })?;

        // A root inside another root is settled after the others: it is
        // covered only by a containing watch that took effect (Windows only).
        let mut nested = Vec::new();
        if catalog_dir.exists() {
            record_id(&mut root_ids, catalog_dir);
            let containing = containing_roots(catalog_dir, RecursiveMode::Recursive, &config);
            if !containing.is_empty() {
                nested.push((catalog_dir, RecursiveMode::Recursive, containing));
            } else {
                guard
                    .watch(catalog_dir, RecursiveMode::Recursive)
                    .map_err(|e| TuiError::LogDestination {
                        path: catalog_dir.display().to_string(),
                        reason: e.to_string(),
                    })?;
            }
        } else {
            warn!(
                path = %catalog_dir.display(),
                "catalog dir does not exist at watcher startup; will retry"
            );
        }

        if let Some(reg) = registry_path {
            // Watch parent dir (non-recursive) to catch atomic/rename writes.
            if let Some(parent) = reg.parent() {
                if parent.exists() {
                    record_id(&mut root_ids, parent);
                    let containing = containing_roots(parent, RecursiveMode::NonRecursive, &config);
                    if !containing.is_empty() {
                        nested.push((parent, RecursiveMode::NonRecursive, containing));
                    } else if let Err(e) = guard.watch(parent, RecursiveMode::NonRecursive) {
                        warn!(
                            path = %parent.display(),
                            "could not watch registry parent dir: {e}"
                        );
                    }
                }
            }
        }

        for ws in workspace_paths {
            if ws.exists() {
                record_id(&mut root_ids, ws);
                let containing = containing_roots(ws, RecursiveMode::Recursive, &config);
                if !containing.is_empty() {
                    nested.push((ws.as_path(), RecursiveMode::Recursive, containing));
                } else if let Err(e) = guard.watch(ws, RecursiveMode::Recursive) {
                    warn!(path = %ws.display(), "could not watch workspace path: {e}");
                }
            } else {
                warn!(
                    path = %ws.display(),
                    "workspace path does not exist at watcher startup; will retry"
                );
            }
        }

        // A nested root whose containing watches all failed keeps its own
        // watch, and its own failure: the catalog's is still an error.
        if !nested.is_empty() {
            let watched = guard.watched_paths().ok();
            for (path, mode, containing) in nested {
                if containing
                    .iter()
                    .any(|root| is_listed_recursively(watched.as_ref(), root))
                {
                    continue;
                }
                if let Err(e) = guard.watch(path, mode) {
                    if path == catalog_dir {
                        return Err(TuiError::LogDestination {
                            path: catalog_dir.display().to_string(),
                            reason: e.to_string(),
                        });
                    }
                    warn!(path = %path.display(), "could not watch nested root: {e}");
                }
            }
        }
    }

    let (cancel, mut cancelled) = watch::channel(false);
    let root_ids = Arc::new(Mutex::new(root_ids));
    let resources = Arc::clone(&debouncer_arc);
    let worker_ids = Arc::clone(&root_ids);
    let worker_config = config.clone();
    let cleanup_config = config.clone();
    let worker_dirty = Arc::clone(&dirty);
    #[cfg(test)]
    let ingress = tx.clone();
    let worker = tokio::spawn(async move {
        let dirty = worker_dirty;
        let mut retry = tokio::time::interval(REESTABLISH_INTERVAL);
        // A worker blocked on a full queue must not replay every missed tick.
        retry.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // interval's first tick is immediate; initial watches already exist.
        retry.tick().await;
        loop {
            tokio::select! {
                biased;
                _ = cancelled.changed() => break,
                _ = tx.closed() => break,
                _ = dirty.wake.notified() => {
                    if !dirty.pending.swap(false, Ordering::AcqRel) { continue; }
                    debug!(root = %worker_config.catalog_dir.display(), "watcher full rescan requested");
                    // Overflow loses path detail, never the final invalidation.
                    // One full-source invalidation is bounded independently of event rate.
                    // Workspace is already the legacy full-refresh signal.
                    // Catalog(directory) would instead attempt a single-file
                    // reload in existing consumers and silently miss the rescan.
                    tokio::select! {
                        biased;
                        _ = cancelled.changed() => {},
                        result = tx.send(WatcherEvent::Workspace(worker_config.catalog_dir.clone())) => {
                            if result.is_err() { break; }
                        }
                    }
                    if *cancelled.borrow() || tx.is_closed() { break; }
                }
                _ = retry.tick() => {
                    // Only a re-added or replaced root can have missed
                    // changes; an idle tree must not be reloaded every period.
                    if reestablish_roots(&resources, &worker_ids, &worker_config) {
                        dirty.mark();
                    }
                }
            }
        }
        // stop() joins the debouncer thread. Never perform this blocking join
        // on the async executor, and do not report completion before it returns.
        tokio::task::spawn_blocking(move || {
            let debouncer = resources.lock().unwrap_or_else(|e| e.into_inner()).take();
            let mut failure = None;
            if let Some(mut debouncer) = debouncer {
                // notify 9 (inotify) unwatch waits for the event-loop response:
                // acknowledge removal of subscriptions before joining callbacks.
                let mut roots = vec![cleanup_config.catalog_dir];
                if let Some(parent) = cleanup_config
                    .registry_path
                    .as_deref()
                    .and_then(Path::parent)
                {
                    roots.push(parent.to_path_buf());
                }
                roots.extend(cleanup_config.workspace_paths);
                for root in roots {
                    if let Err(error) = debouncer.unwatch(&root) {
                        if !matches!(
                            error.kind,
                            notify_debouncer_full::notify::ErrorKind::WatchNotFound
                        ) {
                            failure = Some(error.to_string());
                        }
                    }
                }
                debouncer.stop();
            }
            failure.map_or(Ok(()), Err)
        })
        .await
        .map_err(|error| error.to_string())??;
        Ok(())
    });

    Ok((
        WatcherHandle {
            debouncer: debouncer_arc,
            root_ids,
            config,
            cancel,
            worker: Some(worker),
            completion: None,
            dirty,
            #[cfg(test)]
            ingress,
        },
        rx,
    ))
}

/// Record `path`'s identity before it is watched: a swap in between then
/// shows as a mismatch on the next retry rather than being missed.
fn record_id(ids: &mut HashMap<PathBuf, RootId>, path: &Path) {
    if let Ok(id) = get_file_id(path) {
        ids.insert(path.to_path_buf(), (id, path.canonicalize().ok()));
    }
}

/// The roots, watched recursively, that strictly contain `path`: always none
/// off Windows. Windows needs this because its backend holds an open handle on
/// every watched directory, and Windows refuses to rename a directory while a
/// handle is open anywhere below it. A nested root's own watch would therefore
/// lock the containing root in place (swapping a workspace that holds the
/// catalog fails with "Access is denied"), while the containing root's
/// recursive watch already reports every change beneath it.
///
/// A root counts as containing only when the containing watch would report the
/// nested root's changes under the nested root's own spelling, since
/// `classify_path` compares spellings: the containing watch reports events as
/// its own path as written joined with the names found on disk. So `path` must
/// start with the root as written, and the rest of `path` must equal, component
/// by component and in exact case, the rest of its canonical form below the
/// root's canonical form. A nested root written in another case, with `..`, or
/// through a link or junction (to elsewhere, or to elsewhere inside the root)
/// keeps its own watch and so its own event class. Two limits remain: a nested
/// root written with a long name may be reported under its 8.3 short name,
/// which Windows leaves unspecified, and a covered root shares the containing
/// watch's buffer, so an overflow from churn elsewhere in it surfaces as a full
/// rescan.
///
/// A non-recursive root (the registry parent) is also covered by a recursive
/// root at the same path: watching that directory again non-recursively would
/// replace the recursive watch in the backend for a moment on every retry
/// tick, and changes beneath it (the catalog's included) could be missed.
#[cfg(windows)]
fn containing_roots<'a>(
    path: &Path,
    mode: RecursiveMode,
    config: &'a WatchConfig,
) -> Vec<&'a Path> {
    let Ok(target) = path.canonicalize() else {
        return Vec::new();
    };
    std::iter::once(&config.catalog_dir)
        .chain(&config.workspace_paths)
        .filter(|root| {
            let Ok(written) = path.strip_prefix(root) else {
                return false;
            };
            if written.as_os_str().is_empty() && mode == RecursiveMode::Recursive {
                return false;
            }
            root.canonicalize().is_ok_and(|canonical| {
                target
                    .strip_prefix(&canonical)
                    .is_ok_and(|on_disk| on_disk == written)
            })
        })
        .map(PathBuf::as_path)
        .collect()
}

/// inotify and FSEvents place no lock on a watched directory's ancestors, so
/// every root keeps its own watch.
#[cfg(not(windows))]
fn containing_roots<'a>(
    _path: &Path,
    _mode: RecursiveMode,
    _config: &'a WatchConfig,
) -> Vec<&'a Path> {
    Vec::new()
}

/// Whether `path` is among the listed watches; an unlisted backend lists none.
fn is_listed(watched: Option<&Vec<WatchedPath>>, path: &Path) -> bool {
    watched.is_some_and(|watched| watched.iter().any(|entry| entry.path == path))
}

/// Whether `root` is listed with a recursive watch, the only kind that covers
/// a nested root. A non-recursive watch of the same path (the registry parent)
/// replaces a recursive one in the backend, so its listing must not count.
fn is_listed_recursively(watched: Option<&Vec<WatchedPath>>, root: &Path) -> bool {
    watched.is_some_and(|watched| {
        watched
            .iter()
            .any(|entry| entry.path == root && entry.recursive_mode == RecursiveMode::Recursive)
    })
}

/// Re-watch every existing root. A root may stay listed while its watch
/// follows a moved-away or link-replaced directory, so listed roots are
/// re-watched too, and one whose identity changed is watched afresh.
/// Returns whether a root was re-added or replaced.
fn reestablish_roots(
    resources: &Mutex<Option<NativeDebouncer>>,
    root_ids: &RootIds,
    config: &WatchConfig,
) -> bool {
    let mut guard = resources.lock().unwrap_or_else(|e| e.into_inner());
    let Some(debouncer) = guard.as_mut() else {
        return false;
    };
    let mut ids = root_ids.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = vec![(config.catalog_dir.as_path(), RecursiveMode::Recursive)];
    if let Some(parent) = config.registry_path.as_deref().and_then(Path::parent) {
        roots.push((parent, RecursiveMode::NonRecursive));
    }
    roots.extend(
        config
            .workspace_paths
            .iter()
            .map(|p| (p.as_path(), RecursiveMode::Recursive)),
    );
    // Settle the roots no other root contains first, then the nested ones:
    // a nested root is covered only by a containing watch in place now.
    let (nested, direct): (Vec<_>, Vec<_>) = roots
        .into_iter()
        .map(|(path, mode)| (path, mode, containing_roots(path, mode, config)))
        .partition(|(_, _, containing)| !containing.is_empty());
    // A backend that cannot list its watches requests a rescan, as before.
    let watched = debouncer.watched_paths().ok();
    let mut re_added = false;
    for (path, mode, _) in direct {
        re_added |= rewatch_root(debouncer, &mut ids, watched.as_ref(), path, mode);
    }
    if nested.is_empty() {
        return re_added;
    }
    let watched = debouncer.watched_paths().ok();
    for (path, mode, containing) in nested {
        if !path.exists() {
            continue;
        }
        if !containing
            .iter()
            .any(|root| is_listed_recursively(watched.as_ref(), root))
        {
            re_added |= rewatch_root(debouncer, &mut ids, watched.as_ref(), path, mode);
            continue;
        }
        // The containing root's watch reports changes here. Drop any watch of
        // its own, which would lock the containing root in place, but still
        // rescan once when the directory is replaced.
        // A registry parent that is itself a recursive root shares its path,
        // and so its listing, with that root: never unwatch the root.
        if is_listed(watched.as_ref(), path) && !containing.contains(&path) {
            let _ = debouncer.unwatch(path);
        }
        let current = get_file_id(path).ok();
        let changed = current
            .as_ref()
            .is_some_and(|id| ids.get(path).is_none_or(|(known, _)| known != id));
        if let Some(id) = current {
            ids.insert(path.to_path_buf(), (id, path.canonicalize().ok()));
        }
        re_added |= changed;
    }
    re_added
}

/// Watch one root again; returns whether it was re-added or replaced.
fn rewatch_root(
    watcher: &mut NativeDebouncer,
    ids: &mut HashMap<PathBuf, RootId>,
    watched: Option<&Vec<WatchedPath>>,
    path: &Path,
    mode: RecursiveMode,
) -> bool {
    if !path.exists() {
        return false;
    }
    let lost = !is_listed(watched, path);
    // An unreadable identity never counts as a replacement, so it
    // cannot request a rescan every period.
    let current = get_file_id(path).ok();
    let replaced = !lost
        && current.is_some()
        && ids
            .get(path)
            .is_some_and(|(known, _)| Some(known) != current.as_ref());
    if replaced {
        // Drop the watches that follow the old directory. inotify keys a
        // watch by the requested path; FSEvents keys it by the target the
        // path resolved to, which a retargeted link no longer names, so
        // unwatch that recorded target when the path is not found.
        if watcher.unwatch(path).is_err() {
            if let Some((_, Some(target))) = ids.get(path) {
                let _ = watcher.unwatch(target);
            }
        }
    }
    match watcher.watch(path, mode) {
        Ok(()) => {
            if let Some(id) = current {
                ids.insert(path.to_path_buf(), (id, path.canonicalize().ok()));
            }
            lost || replaced
        }
        Err(error) => {
            warn!(path = %path.display(), "failed to re-establish watch: {error}");
            false
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tempfile::TempDir;
    use tokio::time::timeout;

    #[tokio::test]
    async fn closed_receiver_releases_retry_owned_resources() {
        let dir = TempDir::new().unwrap();
        let (handle, rx) = spawn_watcher(dir.path(), None, &[]).unwrap();
        let resources = Arc::downgrade(&handle.debouncer);
        drop(rx);
        handle.shutdown();
        timeout(Duration::from_secs(3), async {
            while resources.upgrade().is_some() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("closed receiver/shutdown retained retry-owned resources");
    }

    #[tokio::test]
    async fn overflow_coalesces_final_change_into_bounded_root_rescan() {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join("catalog")).unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
        )
        .unwrap();
        let agents = dir.path().join("catalog/agents.json");
        std::fs::write(
            &agents,
            include_bytes!("../../tests/fixtures/compatibility/core/catalog/agents.json"),
        )
        .unwrap();
        let mut session = crate::engine::session::SourceSession::new();
        let first = session.select(dir.path()).unwrap();
        assert_eq!(first.catalog().agents.len(), 3);
        // A separate watched root isolates the deterministic callback-injection
        // grader from incidental native event scheduling during fixture writes.
        let notifications = TempDir::new().unwrap();
        let (mut handle, mut events) = spawn_watcher(notifications.path(), None, &[]).unwrap();
        // No await: on this current-thread executor the worker cannot drain the
        // channel while the callback delivery path is deterministically flooded.
        for index in 0..10_000 {
            deliver(
                &handle.ingress,
                &handle.dirty,
                WatcherEvent::Catalog(dir.path().join(format!("{index}.json"))),
            );
        }
        // Final bytes differ from the acquired observation. The final callback
        // was dropped from the full queue; only its retained dirty signal remains.
        std::fs::write(&agents, "[]").unwrap();
        assert_eq!(events.len(), 256);
        assert!(handle.dirty.pending.load(Ordering::Acquire));
        // Handshake: let the supervisor take the first dirty bit while its
        // rescan send is blocked by the full queue. A later final invalidation
        // must survive this in-flight send (a wake-only design loses it).
        timeout(Duration::from_secs(3), async {
            while handle.dirty.pending.load(Ordering::Acquire) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        deliver(
            &handle.ingress,
            &handle.dirty,
            WatcherEvent::Catalog(agents.clone()),
        );
        assert!(handle.dirty.pending.load(Ordering::Acquire));
        for _ in 0..256 {
            events.recv().await.unwrap();
        }
        assert_eq!(
            timeout(Duration::from_secs(3), events.recv())
                .await
                .unwrap(),
            Some(WatcherEvent::Workspace(notifications.path().to_path_buf()))
        );
        assert_eq!(
            timeout(Duration::from_secs(3), events.recv())
                .await
                .unwrap(),
            Some(WatcherEvent::Workspace(notifications.path().to_path_buf()))
        );
        assert!(
            events.try_recv().is_err(),
            "overflow must not retain an unbounded path queue"
        );
        let refreshed = session.refresh_external(first.context()).unwrap().unwrap();
        assert!(refreshed.catalog().agents.is_empty());
        assert_eq!(refreshed.revision(), first.revision() + 1);
        handle.shutdown_async().await.unwrap();
    }

    #[tokio::test]
    async fn retry_ticks_on_an_idle_tree_send_nothing() {
        let dir = TempDir::new().unwrap();
        let (mut handle, mut events) = spawn_watcher(dir.path(), None, &[]).unwrap();
        // FSEvents can still report the root's own creation, made just before
        // the watch started; inotify cannot. Nothing else may arrive.
        let early = settle(&mut events).await;
        let creation = WatcherEvent::Catalog(dir.path().to_path_buf());
        assert!(
            early
                .iter()
                .all(|event| cfg!(target_os = "macos") && *event == creation),
            "idle retry tick sent {early:?}"
        );
        // Five retry periods pass with nothing changed on disk.
        let got = timeout(REESTABLISH_INTERVAL * 5, events.recv()).await;
        assert!(got.is_err(), "idle retry tick sent {got:?}");
        handle.shutdown_async().await.unwrap();
    }

    #[tokio::test]
    async fn retry_readds_a_lost_root_and_requests_one_rescan() {
        let dir = TempDir::new().unwrap();
        let root = dir.path().join("catalog");
        std::fs::create_dir(&root).unwrap();
        let (mut handle, mut events) = spawn_watcher(&root, None, &[]).unwrap();
        // FSEvents can still report the root's creation, made just before the
        // watch started; drain it so it cannot pass for the deletion below.
        let early = settle(&mut events).await;
        let creation = WatcherEvent::Catalog(root.clone());
        assert!(
            early
                .iter()
                .all(|event| cfg!(target_os = "macos") && *event == creation),
            "unexpected early events {early:?}"
        );
        // An intact root is not rescanned.
        assert!(!reestablish_roots(
            &handle.debouncer,
            &handle.root_ids,
            &handle.config
        ));
        std::fs::remove_dir(&root).unwrap();
        // The deletion is reported. inotify then ends the root's watch; FSEvents
        // keeps it for the path (notify: "FSEvents (macOS) | Delete: Watch kept").
        assert_eq!(
            timeout(Duration::from_secs(5), events.recv())
                .await
                .unwrap(),
            Some(WatcherEvent::Catalog(root.clone()))
        );
        let watching = |handle: &WatcherHandle| {
            let guard = handle.debouncer.lock().unwrap();
            let watched = guard.as_ref().unwrap().watched_paths().unwrap();
            watched.iter().any(|entry| entry.path == root)
        };
        assert_eq!(watching(&handle), cfg!(target_os = "macos"));
        std::fs::create_dir(&root).unwrap();
        // Changes made while unwatched surface as one full rescan.
        assert_eq!(
            timeout(Duration::from_secs(5), events.recv())
                .await
                .unwrap(),
            Some(WatcherEvent::Workspace(root.clone()))
        );
        assert!(watching(&handle));
        // The kept FSEvents watch may also report the root's re-creation.
        let late = settle(&mut events).await;
        assert!(
            late.iter()
                .all(|event| cfg!(target_os = "macos") && *event == creation),
            "re-added root kept sending {late:?}"
        );
        let extra = timeout(REESTABLISH_INTERVAL * 5, events.recv()).await;
        assert!(extra.is_err(), "re-added root kept sending {extra:?}");
        handle.shutdown_async().await.unwrap();
    }

    /// Receives until `wanted` arrives within `within`, skipping other events.
    async fn expect_event(
        events: &mut mpsc::Receiver<WatcherEvent>,
        wanted: &WatcherEvent,
        within: Duration,
    ) {
        let mut seen = Vec::new();
        let found = timeout(within, async {
            while let Some(event) = events.recv().await {
                if &event == wanted {
                    return true;
                }
                seen.push(event);
            }
            false
        })
        .await;
        assert!(
            matches!(found, Ok(true)),
            "{wanted:?} not received; saw {seen:?}"
        );
    }

    /// Lets debounced events of earlier changes arrive, and returns them.
    async fn settle(events: &mut mpsc::Receiver<WatcherEvent>) -> Vec<WatcherEvent> {
        tokio::time::sleep(DEBOUNCE_TIMEOUT * 2).await;
        let mut drained = Vec::new();
        while let Ok(event) = events.try_recv() {
            drained.push(event);
        }
        drained
    }

    /// Ten retry periods pass in silence, though `stale` is written to.
    async fn expect_quiet(events: &mut mpsc::Receiver<WatcherEvent>, stale: &Path) {
        std::fs::write(stale.join("stale.json"), "[]").unwrap();
        let extra = timeout(REESTABLISH_INTERVAL * 10, events.recv()).await;
        assert!(extra.is_err(), "after recovery the watcher sent {extra:?}");
    }

    #[tokio::test]
    async fn retry_rescans_a_root_swapped_by_rename() {
        let dir = TempDir::new().unwrap();
        let root = dir.path().join("catalog");
        std::fs::create_dir(&root).unwrap();
        let (mut handle, mut events) = spawn_watcher(&root, None, &[]).unwrap();
        let staged = dir.path().join("new");
        std::fs::create_dir(&staged).unwrap();
        std::fs::write(staged.join("agents.json"), "[]").unwrap();
        // The backend keeps listing the root while its watch follows the
        // moved-away directory; only the root's identity shows the swap.
        let old = dir.path().join("old");
        std::fs::rename(&root, &old).unwrap();
        std::fs::rename(&staged, &root).unwrap();
        let rescan = WatcherEvent::Workspace(root.clone());
        expect_event(&mut events, &rescan, REESTABLISH_INTERVAL * 5).await;
        let late = settle(&mut events).await;
        assert!(!late.contains(&rescan), "swap rescanned twice: {late:?}");
        let agents = root.join("agents.json");
        std::fs::write(&agents, "[{}]").unwrap();
        expect_event(
            &mut events,
            &WatcherEvent::Catalog(agents),
            Duration::from_secs(5),
        )
        .await;
        expect_quiet(&mut events, &old).await;
        handle.shutdown_async().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn retry_rescans_a_root_whose_link_was_retargeted() {
        let dir = TempDir::new().unwrap();
        let (first, second) = (dir.path().join("a"), dir.path().join("b"));
        std::fs::create_dir(&first).unwrap();
        std::fs::create_dir(&second).unwrap();
        std::fs::write(second.join("agents.json"), "[]").unwrap();
        let root = dir.path().join("catalog");
        std::os::unix::fs::symlink(&first, &root).unwrap();
        let (mut handle, mut events) = spawn_watcher(&root, None, &[]).unwrap();
        // Retarget the link atomically, as `ln -s b tmp && mv -T tmp catalog`.
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&second, &link).unwrap();
        std::fs::rename(&link, &root).unwrap();
        let rescan = WatcherEvent::Workspace(root.clone());
        expect_event(&mut events, &rescan, REESTABLISH_INTERVAL * 5).await;
        let late = settle(&mut events).await;
        assert!(
            !late.contains(&rescan),
            "retarget rescanned twice: {late:?}"
        );
        let agents = root.join("agents.json");
        std::fs::write(&agents, "[{}]").unwrap();
        expect_event(
            &mut events,
            &WatcherEvent::Catalog(agents),
            Duration::from_secs(5),
        )
        .await;
        expect_quiet(&mut events, &first).await;
        handle.shutdown_async().await.unwrap();
    }

    #[tokio::test]
    async fn retry_recovers_a_swapped_workspace_that_holds_the_catalog() {
        let dir = TempDir::new().unwrap();
        let workspace = dir.path().join("ws");
        let catalog = workspace.join("catalog");
        std::fs::create_dir_all(&catalog).unwrap();
        let (mut handle, mut events) =
            spawn_watcher(&catalog, None, std::slice::from_ref(&workspace)).unwrap();
        let staged = dir.path().join("new");
        std::fs::create_dir_all(staged.join("catalog")).unwrap();
        std::fs::write(staged.join("catalog/agents.json"), "[]").unwrap();
        // Both overlapping roots now name directories they did not watch.
        let old = dir.path().join("old");
        std::fs::rename(&workspace, &old).unwrap();
        std::fs::rename(&staged, &workspace).unwrap();
        let rescan = WatcherEvent::Workspace(catalog.clone());
        expect_event(&mut events, &rescan, REESTABLISH_INTERVAL * 5).await;
        let late = settle(&mut events).await;
        assert!(!late.contains(&rescan), "swap rescanned twice: {late:?}");
        let agents = catalog.join("agents.json");
        std::fs::write(&agents, "[{}]").unwrap();
        expect_event(
            &mut events,
            &WatcherEvent::Catalog(agents),
            Duration::from_secs(5),
        )
        .await;
        let notes = workspace.join("notes.txt");
        std::fs::write(&notes, "x").unwrap();
        expect_event(
            &mut events,
            &WatcherEvent::Workspace(notes),
            Duration::from_secs(5),
        )
        .await;
        std::fs::write(old.join("catalog/stale.json"), "[]").unwrap();
        expect_quiet(&mut events, &old).await;
        handle.shutdown_async().await.unwrap();
    }

    /// A nested root gives up its own watch only when the containing watch
    /// reports its changes under the same class: it must be contained both as
    /// written and canonically.
    #[cfg(windows)]
    #[test]
    fn containing_roots_requires_containment_as_written_and_canonically() {
        let dir = TempDir::new().unwrap();
        let workspace = dir.path().join("ws");
        let catalog = workspace.join("catalog");
        std::fs::create_dir_all(&catalog).unwrap();
        let config = |catalog: &Path, workspace: &Path| WatchConfig {
            catalog_dir: catalog.to_path_buf(),
            registry_path: None,
            workspace_paths: vec![workspace.to_path_buf()],
        };
        // Same spelling: the workspace's recursive watch covers the catalog.
        let same = config(&catalog, &workspace);
        assert_eq!(
            containing_roots(&catalog, RecursiveMode::Recursive, &same),
            [workspace.as_path()]
        );
        assert!(containing_roots(&workspace, RecursiveMode::Recursive, &same).is_empty());
        // Another case names the same directory, but its events would arrive
        // under the workspace's spelling and classify as Workspace.
        let upper = PathBuf::from(workspace.to_string_lossy().to_uppercase());
        assert_eq!(
            upper.canonicalize().unwrap(),
            workspace.canonicalize().unwrap()
        );
        assert!(containing_roots(
            &catalog,
            RecursiveMode::Recursive,
            &config(&catalog, &upper)
        )
        .is_empty());
        // A junction written inside the workspace that leads elsewhere is not
        // reported by the workspace's watch.
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let linked = workspace.join("linked");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&linked)
            .arg(&elsewhere)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        assert!(containing_roots(
            &linked,
            RecursiveMode::Recursive,
            &config(&linked, &workspace)
        )
        .is_empty());
        // The part below the root must match the disk too: the containing
        // watch reports it under its on-disk spelling, not the caller's.
        let other_case = workspace.join("CATALOG");
        assert!(containing_roots(
            &other_case,
            RecursiveMode::Recursive,
            &config(&other_case, &workspace)
        )
        .is_empty());
        let dotted = workspace.join("..").join("ws").join("catalog");
        assert!(containing_roots(
            &dotted,
            RecursiveMode::Recursive,
            &config(&dotted, &workspace)
        )
        .is_empty());
        // A junction to elsewhere inside the root: events arrive under the
        // target's path, not under the junction's.
        let real = workspace.join("real");
        std::fs::create_dir_all(real.join("catalog")).unwrap();
        let inner = workspace.join("inner");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&inner)
            .arg(&real)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        let through = inner.join("catalog");
        assert!(containing_roots(
            &through,
            RecursiveMode::Recursive,
            &config(&through, &workspace)
        )
        .is_empty());
    }

    /// A registry parent that is itself a recursive workspace root is covered
    /// by that root, so no retry ever watches it non-recursively, which would
    /// replace the recursive watch for a moment. Catalog and registry events
    /// keep their classes.
    #[cfg(windows)]
    #[tokio::test]
    async fn a_registry_parent_that_is_a_workspace_keeps_one_recursive_watch() {
        let dir = TempDir::new().unwrap();
        let workspace = dir.path().join("ws");
        let catalog = workspace.join("catalog");
        std::fs::create_dir_all(&catalog).unwrap();
        let registry = workspace.join("package.json");
        std::fs::write(&registry, "{}").unwrap();
        let config = WatchConfig {
            catalog_dir: catalog.clone(),
            registry_path: Some(registry.clone()),
            workspace_paths: vec![workspace.clone()],
        };
        assert_eq!(
            containing_roots(&workspace, RecursiveMode::NonRecursive, &config),
            [workspace.as_path()]
        );
        assert!(containing_roots(&workspace, RecursiveMode::Recursive, &config).is_empty());
        let (mut handle, mut events) =
            spawn_watcher(&catalog, Some(&registry), std::slice::from_ref(&workspace)).unwrap();
        tokio::time::sleep(REESTABLISH_INTERVAL * 3).await;
        let watched = handle
            .debouncer
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .watched_paths()
            .unwrap();
        assert_eq!(
            watched,
            [WatchedPath::new(
                workspace.clone(),
                RecursiveMode::Recursive
            )]
        );
        let agents = catalog.join("agents.json");
        std::fs::write(&agents, "[]").unwrap();
        expect_event(
            &mut events,
            &WatcherEvent::Catalog(agents),
            Duration::from_secs(5),
        )
        .await;
        std::fs::write(&registry, "{\"changed\":true}").unwrap();
        expect_event(&mut events, &WatcherEvent::Registry, Duration::from_secs(5)).await;
        handle.shutdown_async().await.unwrap();
    }

    /// Only a recursive watch covers a nested root; a non-recursive watch of
    /// the same path (the registry parent) does not.
    #[test]
    fn only_a_recursive_listing_covers_a_nested_root() {
        let root = PathBuf::from("ws");
        let flat = vec![WatchedPath::new(root.clone(), RecursiveMode::NonRecursive)];
        let deep = vec![WatchedPath::new(root.clone(), RecursiveMode::Recursive)];
        assert!(is_listed(Some(&flat), &root));
        assert!(!is_listed_recursively(Some(&flat), &root));
        assert!(is_listed_recursively(Some(&deep), &root));
        assert!(!is_listed_recursively(None, &root));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stalled_worker_does_not_replay_missed_retry_ticks() {
        let dir = TempDir::new().unwrap();
        let (mut handle, mut events) = spawn_watcher(dir.path(), None, &[]).unwrap();
        // FSEvents can still report the root's own creation, made just before
        // the watch started; let it arrive before the queue is filled.
        let early = settle(&mut events).await;
        let creation = WatcherEvent::Catalog(dir.path().to_path_buf());
        assert!(
            early
                .iter()
                .all(|event| cfg!(target_os = "macos") && *event == creation),
            "unexpected early events {early:?}"
        );
        for index in 0..256 {
            deliver(
                &handle.ingress,
                &handle.dirty,
                WatcherEvent::Catalog(dir.path().join(format!("{index}.json"))),
            );
        }
        // The next change does not fit, so the worker blocks on one rescan
        // send while ten retry periods pass.
        deliver(
            &handle.ingress,
            &handle.dirty,
            WatcherEvent::Catalog(dir.path().join("final.json")),
        );
        tokio::time::sleep(REESTABLISH_INTERVAL * 10).await;
        for _ in 0..256 {
            events.recv().await.unwrap();
        }
        assert_eq!(
            timeout(Duration::from_secs(3), events.recv())
                .await
                .unwrap(),
            Some(WatcherEvent::Workspace(dir.path().to_path_buf()))
        );
        let extra = timeout(REESTABLISH_INTERVAL * 3, events.recv()).await;
        assert!(extra.is_err(), "missed retry ticks replayed as {extra:?}");
        handle.shutdown_async().await.unwrap();
    }

    // ── Pure classification tests (no filesystem, no timing) ─────────────────

    #[test]
    fn classify_batch_forwards_each_distinct_event_once() {
        let cat = PathBuf::from("/tmp/catalog");
        let reg = PathBuf::from("/tmp/registry.json");
        let agents = cat.join("agents.json");
        let skills = cat.join("skills.json");
        let outside = PathBuf::from("/elsewhere/file.json");
        // One write to agents.json reported three times (modify, close, metadata),
        // then a registry change, a second catalog file and an unwatched path.
        let paths = [&agents, &agents, &reg, &agents, &skills, &outside, &reg];
        let got = classify_batch(paths.iter().map(|p| p.as_path()), &cat, Some(&reg), &[]);
        assert_eq!(
            got,
            vec![
                WatcherEvent::Catalog(agents.clone()),
                WatcherEvent::Registry,
                WatcherEvent::Catalog(skills.clone()),
            ]
        );
    }

    #[test]
    fn classify_batch_empty_and_unwatched_yield_nothing() {
        let cat = PathBuf::from("/tmp/catalog");
        let outside = PathBuf::from("/elsewhere/file.json");
        assert!(classify_batch(std::iter::empty(), &cat, None, &[]).is_empty());
        assert!(classify_batch([outside.as_path()], &cat, None, &[]).is_empty());
    }

    #[test]
    fn classify_catalog_file() {
        let cat = PathBuf::from("/tmp/catalog");
        let changed = cat.join("agents.json");
        let result = classify_path(&changed, &cat, None, &[]);
        assert_eq!(result, Some(WatcherEvent::Catalog(changed)));
    }

    #[test]
    fn classify_mods_catalog_without_a_filename_allowlist() {
        let catalog = PathBuf::from("/tmp/catalog");
        let changed = catalog.join("mods.json");
        assert_eq!(
            classify_path(&changed, &catalog, None, &[]),
            Some(WatcherEvent::Catalog(changed))
        );
    }

    #[test]
    fn classify_registry_path_exact() {
        let cat = PathBuf::from("/tmp/catalog");
        let reg = PathBuf::from("/home/user/.config/vfa/workspaces.toml");
        let result = classify_path(&reg, &cat, Some(&reg), &[]);
        assert_eq!(result, Some(WatcherEvent::Registry));
    }

    #[test]
    fn classify_workspace_path() {
        let cat = PathBuf::from("/tmp/catalog");
        let ws = PathBuf::from("/home/user/repos/my-app");
        let changed = ws.join(".claude").join("agents.md");
        let result = classify_path(&changed, &cat, None, &[ws]);
        assert_eq!(result, Some(WatcherEvent::Workspace(changed)));
    }

    #[test]
    fn classify_unrelated_path_is_none() {
        let cat = PathBuf::from("/tmp/catalog");
        let unrelated = PathBuf::from("/etc/hosts");
        let result = classify_path(&unrelated, &cat, None, &[]);
        assert!(result.is_none());
    }

    #[test]
    fn classify_registry_wins_over_workspace() {
        // If the registry file happens to live under a workspace path,
        // Registry classification should win.
        let cat = PathBuf::from("/tmp/catalog");
        let ws = PathBuf::from("/home/user");
        let reg = ws.join(".config/vfa/workspaces.toml");
        let result = classify_path(&reg, &cat, Some(&reg), &[ws]);
        assert_eq!(result, Some(WatcherEvent::Registry));
    }

    // ── End-to-end smoke tests (filesystem + tokio, timing-tolerant) ─────────
    //
    // NOTE: inotify on Linux should be reliable for these basic operations.
    // We use generous 3-second timeouts and test only the most fundamental
    // behavior to avoid CI flakiness from scheduling jitter.

    /// Helper: receive the next event with a timeout, draining duplicates.
    async fn recv_event(
        rx: &mut mpsc::Receiver<WatcherEvent>,
        timeout_dur: Duration,
    ) -> Option<WatcherEvent> {
        timeout(timeout_dur, rx.recv()).await.ok().flatten()
    }

    #[tokio::test]
    async fn e2e_catalog_file_modify_emits_event() {
        let dir = TempDir::new().unwrap();
        let catalog_dir = dir.path().join("catalog");
        std::fs::create_dir_all(&catalog_dir).unwrap();
        let file = catalog_dir.join("agents.json");
        std::fs::write(&file, b"[]").unwrap();

        let (_handle, mut rx) = spawn_watcher(&catalog_dir, None, &[]).unwrap();

        // Give notify time to set up the inotify watch before writing.
        tokio::time::sleep(Duration::from_millis(100)).await;

        std::fs::write(&file, b"[{}]").unwrap();

        // Wait up to 3 s for the debounced event (debounce = 500 ms, so allow
        // 500 ms + generous headroom for scheduling).
        let event = recv_event(&mut rx, Duration::from_secs(3)).await;
        assert!(
            matches!(event, Some(WatcherEvent::Catalog(_))),
            "expected Catalog event, got: {event:?}"
        );
    }

    #[tokio::test]
    async fn e2e_write_to_temp_then_rename_emits_event() {
        // Req 1.2: editors that use atomic write (write tmp → rename) must
        // still trigger an event.  notify-debouncer-full coalesces the
        // Rename(From) + Rename(To) pair into a single event for the final
        // path.
        let dir = TempDir::new().unwrap();
        let catalog_dir = dir.path().join("catalog");
        std::fs::create_dir_all(&catalog_dir).unwrap();
        let target = catalog_dir.join("agents.json");
        std::fs::write(&target, b"[]").unwrap();

        let (_handle, mut rx) = spawn_watcher(&catalog_dir, None, &[]).unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Atomic-write pattern: write to a sibling tmp file then rename over target.
        let tmp = catalog_dir.join("agents.json.tmp");
        std::fs::write(&tmp, b"[{}]").unwrap();
        std::fs::rename(&tmp, &target).unwrap();

        let event = recv_event(&mut rx, Duration::from_secs(3)).await;
        assert!(
            matches!(event, Some(WatcherEvent::Catalog(_))),
            "expected Catalog event after rename, got: {event:?}"
        );
    }

    #[tokio::test]
    async fn e2e_registry_file_change_emits_registry_event() {
        // Req 1.7 / path classification integration: a change to the registry
        // file must produce WatcherEvent::Registry.
        let dir = TempDir::new().unwrap();
        let catalog_dir = dir.path().join("catalog");
        std::fs::create_dir_all(&catalog_dir).unwrap();

        let reg_dir = dir.path().join("config");
        std::fs::create_dir_all(&reg_dir).unwrap();
        let reg_file = reg_dir.join("workspaces.toml");
        std::fs::write(&reg_file, b"").unwrap();

        let (_handle, mut rx) = spawn_watcher(&catalog_dir, Some(&reg_file), &[]).unwrap();
        // FSEvents can still report changes made just before the watch
        // started; drain them so only the write below is judged.
        settle(&mut rx).await;

        std::fs::write(&reg_file, b"# updated").unwrap();

        let event = recv_event(&mut rx, Duration::from_secs(3)).await;
        assert!(
            matches!(event, Some(WatcherEvent::Registry)),
            "expected Registry event, got: {event:?}"
        );
    }

    #[tokio::test]
    async fn e2e_debounce_rapid_writes_do_not_flood() {
        // Req 1.6: at most one event per file per 500 ms.
        // We perform N rapid writes and assert we receive >= 1 but a
        // reasonable bound (not N) of events within the window.
        let dir = TempDir::new().unwrap();
        let catalog_dir = dir.path().join("catalog");
        std::fs::create_dir_all(&catalog_dir).unwrap();
        let file = catalog_dir.join("agents.json");
        std::fs::write(&file, b"[]").unwrap();

        let (_handle, mut rx) = spawn_watcher(&catalog_dir, None, &[]).unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Rapid-fire 10 writes well inside the 500 ms debounce window.
        for i in 0u8..10 {
            std::fs::write(&file, [i]).unwrap();
        }

        // Drain events for up to 2 s (one full debounce period + headroom).
        let mut count = 0usize;
        let drain_deadline = Duration::from_secs(2);
        let per_poll = Duration::from_millis(100);
        let polls = drain_deadline.as_millis() / per_poll.as_millis();
        for _ in 0..polls {
            if let Ok(Some(_)) = timeout(per_poll, rx.recv()).await {
                count += 1;
            }
        }

        // We should have received at least 1 event (debouncer did fire) and
        // strictly fewer than one-per-write (coalescing occurred). The exact
        // count is timing-dependent — on a loaded CI runner the write loop can
        // straddle multiple 500 ms windows — so the robust invariant is "fewer
        // than the 10 writes", not a tight magic number. A removed/broken
        // debouncer would deliver ~one event per write (≈10).
        assert!(count >= 1, "expected at least 1 debounced event, got 0");
        assert!(
            count < 10,
            "expected debouncing (coalesced < 10): got {count} events for 10 rapid writes"
        );
    }
}
