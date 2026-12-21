//! Search, selection and refresh through the engine's `CatalogController`
//! (task 6.3, design D2). The controller binds every result to the
//! observation and request that produced it, so an obsolete result is
//! rejected instead of replacing the shown one.

use std::sync::{Arc, Mutex, MutexGuard};

use vfa_engine::engine::catalog::{CatalogController, EntityId, SearchQuery, SearchRequest};
use vfa_engine::engine::session::{ContextTag, RefreshTrigger, SourceSession};
use vfa_engine::engine::snapshot::CatalogSnapshot;

/// The source session and the search controller, always used together and
/// shared with background workers behind one mutex.
#[derive(Default)]
pub struct Engine {
    pub session: SourceSession,
    pub controller: CatalogController,
}

pub type SharedEngine = Arc<Mutex<Engine>>;

/// A poisoned lock means an earlier worker panicked while holding it; the
/// session state is no longer trustworthy.
pub const POISONED: &str = "The engine stopped after an earlier failure. Restart the Desktop.";

pub fn lock(engine: &Mutex<Engine>) -> Result<MutexGuard<'_, Engine>, String> {
    engine.lock().map_err(|_| POISONED.to_string())
}

#[derive(Debug)]
pub enum Outcome {
    /// The newest result for the current observation, now visible.
    /// The selection is not carried: the UI reads the controller's
    /// selection when it applies this, so a newer selection made on the UI
    /// thread is never overwritten by one captured on a worker.
    Published {
        snapshot: Arc<CatalogSnapshot>,
        sequence: u64,
        query: SearchQuery,
        entities: Vec<EntityId>,
    },
    /// A newer request, a refresh or a source change made this result
    /// obsolete. Nothing shown changes.
    Rejected,
    Failed(String),
}

/// Make the engine request on the caller's thread, so requests carry the
/// order in which the operator changed the query. Brief: no file access.
pub fn request(engine: &mut Engine, query: SearchQuery) -> Result<SearchRequest, String> {
    let Engine {
        session,
        controller,
    } = engine;
    controller
        .request(session, query)
        .map_err(|error| error.to_string())
}

/// Execute without the lock, then ask the controller to accept. Runs on a
/// background worker, never in a render callback (the engine's `execute`
/// contract). Only the newest request for the current observation is
/// accepted.
pub fn complete(engine: &Mutex<Engine>, request: SearchRequest) -> Outcome {
    let response = request.execute();
    let sequence = response.sequence();
    let mut guard = match lock(engine) {
        Ok(guard) => guard,
        Err(error) => return Outcome::Failed(error),
    };
    let Engine {
        session,
        controller,
    } = &mut *guard;
    if !controller.accept(session, response) {
        return Outcome::Rejected;
    }
    let (Some(snapshot), Some(visible)) = (session.snapshot(), controller.visible(session)) else {
        return Outcome::Rejected;
    };
    Outcome::Published {
        snapshot,
        sequence,
        query: visible.query().clone(),
        entities: visible.entities().to_vec(),
    }
}

/// The controller's current selection.
pub fn selection(engine: &Engine) -> Option<EntityId> {
    engine.controller.selection(&engine.session).cloned()
}

/// Select an ID of the current visible result. Returns the controller's
/// selection afterwards: the ID, or the previous selection if the engine
/// refused it.
pub fn select(engine: &mut Engine, id: EntityId) -> Option<EntityId> {
    let Engine {
        session,
        controller,
    } = engine;
    controller.select(session, id);
    controller.selection(session).cloned()
}

/// What asked for a refresh. Both go through the one reload path; only the
/// engine call and the Desktop's note differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reload {
    /// The operator's Refresh (R4.5).
    Manual,
    /// The engine host's source watch saw a change for this context. The
    /// session re-observes only if the tag is still its current context.
    External(ContextTag),
}

#[derive(Debug)]
pub struct Refreshed {
    /// The published snapshot after the attempt. After a source-level
    /// failure this is the engine's retained data, marked stale.
    pub snapshot: Option<Arc<CatalogSnapshot>>,
    pub error: Option<String>,
    /// False when the engine kept the published snapshot (unchanged content).
    pub changed: bool,
    pub selection: Option<EntityId>,
    pub reload: Reload,
    /// An external change for a context the session no longer holds: the
    /// engine re-observed nothing and nothing shown may change.
    pub skipped: bool,
}

/// Re-observe the selected checkout through the engine's shared reload path.
pub fn refresh(engine: &Mutex<Engine>, reload: Reload) -> Refreshed {
    let mut guard = match lock(engine) {
        Ok(guard) => guard,
        Err(error) => {
            return Refreshed {
                snapshot: None,
                error: Some(error),
                changed: false,
                selection: None,
                reload,
                skipped: false,
            };
        }
    };
    let Engine {
        session,
        controller,
    } = &mut *guard;
    let before = session.snapshot();
    let (error, skipped) = match &reload {
        Reload::Manual => (session.refresh(RefreshTrigger::Manual).err(), false),
        Reload::External(context) => match session.refresh_external(context) {
            Ok(Some(_)) => (None, false),
            // An older generation: never re-observe or invalidate (R1.5).
            Ok(None) => (None, true),
            Err(error) => (Some(error), false),
        },
    };
    let error = error.map(|error| error.to_string());
    controller.synchronize(session);
    let snapshot = session.snapshot();
    let changed = match (&before, &snapshot) {
        (Some(before), Some(after)) => !Arc::ptr_eq(before, after),
        (None, None) => false,
        _ => true,
    };
    Refreshed {
        snapshot,
        error,
        changed,
        selection: controller.selection(session).cloned(),
        reload,
        skipped,
    }
}
